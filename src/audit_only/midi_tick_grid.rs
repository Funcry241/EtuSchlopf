//! Report-only fit of original MIDI boundary ticks to an explicit vocabulary.

use std::collections::{BTreeMap, BTreeSet};

use crate::midi::{
    DecodedMidiSource, notation_time::NotationTimePlan, source_time::supported_notation_meter,
};
use crate::source_event::{SourceEventCausalLedger, SourceEventLocator};

const SIMPLE: &[u64] = &[1, 2, 3, 4, 6, 8, 12, 16];
const COMPOUND: &[u64] = &[1, 2, 3, 4, 6, 8, 12, 24];

#[derive(Debug, Clone, Copy)]
struct PulseSection {
    // Count in half a raw MIDI tick, including dotted-quarter pulses at odd PPQ.
    start: u64,
    end: u64,
    pulse: u64,
    vocabulary: &'static [u64],
}

impl PulseSection {
    fn every_tick_fits(self) -> bool {
        self.vocabulary.contains(&(self.pulse / gcd(self.pulse, 2)))
    }

    fn boundary(self, tick: u64) -> Option<(u64, bool, bool)> {
        let position = tick.checked_mul(2)?.checked_sub(self.start)? % self.pulse;
        let denominator = self.pulse / gcd(self.pulse, position);
        let exact = self.vocabulary.contains(&denominator);
        // Compare distances to both adjacent rational grid points exactly.
        let near = exact
            || self.vocabulary.iter().any(|&units| {
                let remainder = (position * units) % self.pulse;
                remainder.min(self.pulse - remainder) <= 2 * units
            });
        Some((denominator, exact, near))
    }
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn pulse_sections(midi: &DecodedMidiSource) -> Result<Vec<PulseSection>, &'static str> {
    let domain = midi.time_domain;
    let twice_raw_tick = |value: i64| {
        let numerator = 2 * i128::from(value) * i128::from(domain.source_ppq);
        let divisions = i128::from(domain.divisions);
        (divisions > 0 && numerator % divisions == 0)
            .then(|| u64::try_from(numerator / divisions).ok())
            .flatten()
            .ok_or("Taktgrenze außerhalb der MIDI-Zeitbasis")
    };
    let ppq = u64::try_from(midi.source_ppq).map_err(|_| "MIDI-Auflösung ungültig")?;
    if !(1..=32767).contains(&ppq) {
        return Err("MIDI-Auflösung ungültig");
    }
    midi.metric_timeline
        .segments()
        .map(|segment| {
            if segment.truncated_last {
                return Err("Taktartwechsel mitten im Takt");
            }
            if !supported_notation_meter(segment.beats, segment.beat_type) {
                return Err("Taktart im Befund nicht unterstützt");
            }
            let (pulse, vocabulary) = match segment.beat_type {
                8 => (3 * ppq, COMPOUND),
                _ => (2 * ppq, SIMPLE),
            };
            Ok(PulseSection {
                start: twice_raw_tick(segment.start)?,
                end: twice_raw_tick(segment.end)?,
                pulse,
                vocabulary,
            })
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fit {
    Empty,
    Exact,
    Near,
    Partial,
    Outside,
}

impl Fit {
    fn description(self) -> &'static str {
        match self {
            Self::Empty => "offen · Test ohne Aussage bei dieser Auflösung",
            Self::Exact => "rastertreu",
            Self::Near => "offen · rastertreu nur bis auf einen Tick",
            Self::Partial => "offen · teilweise rastertreu",
            Self::Outside => "offen · nicht rastertreu im Vokabular",
        }
    }
}

#[derive(Debug)]
struct Readback {
    fit: Fit,
    exact_onsets: bool,
    exact_ends: bool,
    exact_tracks: Vec<(usize, u8)>,
    off_grid: BTreeMap<u64, BTreeSet<u64>>,
}

fn inspect(
    pulses: &[PulseSection],
    ledger: &SourceEventCausalLedger,
) -> Result<Readback, &'static str> {
    if pulses.is_empty() || ledger.entries.is_empty() {
        return Err("Kein gebundener Taktverlauf mit MIDI-Grenzen");
    }
    let mut exact_onsets = true;
    let mut exact_ends = true;
    let mut all_near = true;
    let mut every_observed_tick_fits = true;
    let mut tracks = BTreeMap::new();
    let mut off_grid = BTreeMap::<u64, BTreeSet<u64>>::new();
    let boundaries = ledger
        .entries
        .iter()
        .flat_map(|entry| [(entry.note_on, true), (entry.note_off, false)])
        .chain(
            ledger
                .redundant_note_offs
                .iter()
                .map(|&entry| (entry, false)),
        );
    for (boundary, onset) in boundaries {
        let raw_position = boundary.tick.checked_mul(2).ok_or("MIDI-Tick zu groß")?;
        let section = pulses
            .partition_point(|section| section.start <= raw_position)
            .checked_sub(1)
            .and_then(|index| pulses.get(index))
            .filter(|section| raw_position <= section.end)
            .ok_or("MIDI-Grenze ohne Taktbezug")?;
        let (denominator, exact, near) = section
            .boundary(boundary.tick)
            .ok_or("MIDI-Grenze außerhalb der Zählzeit")?;
        every_observed_tick_fits &= section.every_tick_fits();
        all_near &= near;
        if onset {
            exact_onsets &= exact;
        } else {
            exact_ends &= exact;
        }
        *tracks
            .entry((boundary.track_index, boundary.channel))
            .or_insert(true) &= exact;
        if !exact {
            off_grid
                .entry(denominator)
                .or_default()
                .insert(boundary.tick);
        }
    }
    let exact_tracks: Vec<_> = tracks
        .into_iter()
        .filter_map(|(track, exact)| exact.then_some(track))
        .collect();
    let fit = if every_observed_tick_fits {
        Fit::Empty
    } else if exact_onsets && exact_ends {
        Fit::Exact
    } else if all_near {
        Fit::Near
    } else if exact_onsets || exact_ends || !exact_tracks.is_empty() {
        Fit::Partial
    } else {
        Fit::Outside
    };
    Ok(Readback {
        fit,
        exact_onsets,
        exact_ends,
        exact_tracks,
        off_grid,
    })
}

/// Two independently paired, positive intervals with different starts and
/// ends can exchange their releases when both starts precede both releases.
/// Track is intentionally excluded from the key, as in the decoder.
fn open_pairing(ledger: &SourceEventCausalLedger) -> Vec<(u8, u8, u64, u64)> {
    let mut lanes = BTreeMap::<_, Vec<(SourceEventLocator, SourceEventLocator)>>::new();
    for entry in &ledger.entries {
        lanes
            .entry((entry.note_on.channel, entry.note_on.key))
            .or_default()
            .push((entry.note_on, entry.note_off));
    }
    let mut witnesses = Vec::new();
    for ((channel, key), mut notes) in lanes {
        // Decoder FIFO orders releases by onset. Equal ticks need no total order.
        notes.sort_unstable_by_key(|(on, off)| (on.tick, off.tick));
        let mut earlier = 0;
        let mut first = 0;
        for group in notes.chunk_by(|left, right| left.0.tick == right.0.tick) {
            let onset = group[0].0.tick;
            let latest_release = group.last().expect("nonempty onset group").1.tick;
            while earlier < first && notes[earlier].1.tick <= onset {
                earlier += 1;
            }
            if earlier < first && notes[earlier].1.tick != latest_release {
                witnesses.push((channel, key, notes[earlier].0.tick, onset));
                break;
            }
            first += group.len();
        }
    }
    witnesses
}

fn read_timing_path(midi: &DecodedMidiSource) -> String {
    let attempted_exact = NotationTimePlan::from_source(midi);
    match (&attempted_exact, midi.timing_markers.is_empty()) {
        (Ok(_), true) => "ExactMidi".to_owned(),
        (Ok(plan), false) if plan.binds_written_intervals() => {
            "Gebundene Notationszeitkarte (Noten)".to_owned()
        }
        (Ok(_), false) => "Gebundene Notationszeitkarte (Anker)".to_owned(),
        (Err(reason), true) => {
            // The existing caller reached the diagnostic only after either
            // from_midi succeeded or WAV preparation completed successfully.
            let path = if NotationTimePlan::from_midi(midi).is_ok() {
                "Performance-Rundung 1,10"
            } else {
                "WAV-gestützt"
            };
            format!("{path} · Direktimport offen · {reason:#}")
        }
        (Err(reason), false) => format!("offen · Notationszeitkarte · {reason:#}"),
    }
}

pub(super) fn report(midi: &DecodedMidiSource) -> String {
    let result = pulse_sections(midi)
        .and_then(|sections| inspect(&sections, &midi.source_event_causal_ledger));
    let mut detail = match result {
        Ok(result) => {
            let mut parts = Vec::new();
            if result.fit == Fit::Partial {
                if result.exact_onsets {
                    parts.push("Einsätze".to_owned());
                }
                if result.exact_ends {
                    parts.push("Enden".to_owned());
                }
                for (track, channel) in result.exact_tracks {
                    parts.push(format!("Track {} Kanal {}", track + 1, channel + 1));
                }
            }
            let mut detail = result.fit.description().to_owned();
            if !parts.is_empty() {
                detail.push_str(&format!(" · exakt {}", parts.join(", ")));
            }
            for (denominator, ticks) in result.off_grid {
                let shown = ticks.iter().take(8).map(u64::to_string).collect::<Vec<_>>();
                let total = ticks.len();
                let more = total - shown.len();
                detail.push_str(&format!(
                    " · außerhalb q={denominator} bei Tick {}",
                    shown.join(",")
                ));
                if more > 0 {
                    detail.push_str(&format!(" (+{more} weitere Ticklagen)"));
                }
            }
            detail
        }
        Err(reason) => format!("offen · {reason}"),
    };
    if midi.time_signatures.is_empty() {
        detail.push_str(" · Taktart 4/4 angenommen");
    }
    for (channel, pitch, first, second) in open_pairing(&midi.source_event_causal_ledger) {
        detail.push_str(&format!(
            " · Paarung offen Kanal {} Ton {pitch} Einsätze {first},{second}",
            channel + 1
        ));
    }
    format!(
        "MIDI-Rastertreue (Q1) · {detail} · Weg {}",
        read_timing_path(midi)
    )
}

#[cfg(test)]
#[path = "midi_tick_grid/tests.rs"]
mod tests;
