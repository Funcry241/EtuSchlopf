// v0.10.725 FoundationIoRealModuleSplitNoBehaviorChange.
// Real crate-root module split from the former mechanical IO grouping.
// Preserves original module path `reference` and behavior; no wrapper/include shell.
// --- mechanical module boundary: former src/reference.rs ---
use crate::midi::notation_time::{NotationEventKind, NotationTimePlan};
use crate::midi::DecodedMidiSource;
use std::path::{Path, PathBuf};
#[derive(Debug, Clone, Default)]
pub struct ReferenceReport {
    pub wav: Option<WavReference>,
    midi_timing_admitted: bool,
}
#[derive(Debug, Clone)]
pub struct WavReference {
    pub path: PathBuf,
}
impl ReferenceReport {
    /// Set at the successful project timing admission, after MIDI time is established.
    pub(crate) fn with_admitted_midi_timing(mut self) -> Self {
        self.midi_timing_admitted = true;
        self
    }

    pub fn guard_active(&self) -> bool {
        self.midi_timing_admitted
    }
}
pub(crate) fn inspect_reference_wav(wav_path: Option<&Path>) -> ReferenceReport {
    ReferenceReport {
        wav: wav_path.map(|path| WavReference { path: path.to_path_buf() }),
        midi_timing_admitted: false,
    }
}
use crate::arrangement::ArrangementStats;
use crate::model::Score;
#[derive(Debug, Clone)]
pub struct ReferenceSignature {
    pub active: bool,
    pub wav_authoritative: bool,
    pub measures: usize,
    pub(crate) opening_tempo: Option<OpeningTempoDecision>,
}
#[derive(Debug, Clone)]
pub struct FidelityCheck {
    pub retained_note_percent: Option<f64>,
    pub verdict: FidelityVerdict,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FidelityVerdict {
    Inactive,
    Plausible,
    Check,
    Critical,
}
pub fn build_reference_signature(reference: &ReferenceReport, score: &Score) -> ReferenceSignature {
    ReferenceSignature {
        active: reference.guard_active(),
        wav_authoritative: reference.wav.is_some(),
        measures: score.parts.first().map_or(0, |part| part.measures.len()),
        opening_tempo: None,
    }
}
pub fn check_reference_fidelity(
    reference: &ReferenceReport,
    signature: &ReferenceSignature,
    arrangement: &ArrangementStats,
) -> FidelityCheck {
    if !reference.guard_active() || !signature.active {
        return FidelityCheck {
            retained_note_percent: None,
            verdict: FidelityVerdict::Inactive,
        };
    }
    let retained_note_percent = if arrangement.notes_seen > 0 {
        let kept = arrangement.notes_seen.saturating_sub(arrangement.notes_hidden) as f64;
        Some(kept * 100.0 / arrangement.notes_seen as f64)
    } else {
        None
    };
    let verdict = match retained_note_percent {
        Some(value) if value < 55.0 => FidelityVerdict::Critical,
        Some(value) if value < 68.0 => FidelityVerdict::Check,
        Some(_) => FidelityVerdict::Plausible,
        None => FidelityVerdict::Check,
    };
    FidelityCheck {
        retained_note_percent,
        verdict,
    }
}

#[cfg(test)]
#[path = "../tests/unit/reference_midi_retention.rs"]
mod reference_midi_retention_tests;

#[derive(Debug, Clone)]
pub(crate) enum OpeningTempoDecision {
    Missing(&'static str),
    Authored { unit: &'static str, dotted: bool, rate: u16 },
    Measured { mark: TempoMark, evidence: TempoMeasurement },
}

#[derive(Debug, Clone)]
pub(crate) struct TempoMark {
    pub(crate) beat_unit: &'static str,
    pub(crate) dotted: bool,
    pub(crate) per_minute: u32,
    pub(crate) quarter_bpm: f64,
    pub(crate) approximate: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct TempoMeasurement {
    first: TempoAttack,
    last: TempoAttack,
    quarter_rate_numerator: i128,
    quarter_rate_denominator: i128,
    written_divisions: i64,
    elapsed_tick_micros: i128,
    source_ppq: i64,
}

impl OpeningTempoDecision {
    pub(crate) fn report(&self) -> String {
        match self {
            Self::Missing(reason) => format!("source=none; reason={reason}"),
            Self::Authored { unit, dotted, rate } => {
                format!("source=authored; unit={unit}; dotted={dotted}; per_minute={rate}")
            }
            Self::Measured { mark, evidence } => {
                let TempoMeasurement {
                    first, last, quarter_rate_numerator, quarter_rate_denominator,
                    written_divisions, elapsed_tick_micros, source_ppq,
                } = evidence;
                let written_delta = i128::from(last.written_tick) - i128::from(first.written_tick);
                format!(
                    "source={}; unit={}; dotted={}; per_minute={}; quarter_bpm={}; exact_rate={}/{}; raw_ticks={}..{}; written_ticks={}..{}; written_quarters={}/{}; seconds={}/{}",
                    if mark.approximate { "regular_attack_average" } else { "bound_constant_midi_clock" },
                    mark.beat_unit,
                    mark.dotted,
                    mark.per_minute,
                    mark.quarter_bpm,
                    quarter_rate_numerator,
                    quarter_rate_denominator,
                    first.raw_tick,
                    last.raw_tick,
                    first.written_tick,
                    last.written_tick,
                    written_delta,
                    written_divisions,
                    elapsed_tick_micros,
                    i128::from(*source_ppq) * 1_000_000,
                )
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct TempoAttack {
    raw_tick: u64,
    written_tick: i64,
}

fn regular_attacks(
    source: &DecodedMidiSource,
    plan: &NotationTimePlan,
) -> Result<(Vec<TempoAttack>, bool), &'static str> {
    let events = &source.source_event_causal_ledger.entries;
    if plan.events.len() != events.len() || plan.source_domain != source.time_domain {
        return Err("unbound_timing_plan");
    }
    let mut regular = Vec::new();
    let mut exact_midi = true;
    for entry in events {
        let ordinal = entry.source_ordinal;
        let written = plan.event(ordinal).map_err(|_| "unbound_attack")?;
        if plan.source_event(ordinal).map_err(|_| "unbound_attack")? != entry.canonical {
            return Err("unbound_attack");
        }
        if written.kind == NotationEventKind::Regular && written.len > 0 {
            regular.push(TempoAttack { raw_tick: entry.note_on.tick, written_tick: written.pos });
            exact_midi &= plan.exact_midi_written_interval(ordinal).is_some();
        }
    }
    Ok((regular, exact_midi))
}

fn attack_span(attacks: &[TempoAttack]) -> Result<(TempoAttack, TempoAttack), &'static str> {
    let first = attacks.iter().min_by_key(|attack| attack.raw_tick).ok_or("no_regular_attack")?;
    let last = attacks.iter().max_by_key(|attack| attack.raw_tick).ok_or("no_regular_attack")?;
    if attacks.iter().any(|attack| {
        (attack.raw_tick == first.raw_tick && attack.written_tick != first.written_tick)
            || (attack.raw_tick == last.raw_tick && attack.written_tick != last.written_tick)
    }) {
        return Err("ambiguous_attack_boundary");
    }
    if first.raw_tick >= last.raw_tick || first.written_tick >= last.written_tick {
        return Err("no_positive_attack_span");
    }
    Ok((*first, *last))
}

struct ClockSpan {
    elapsed_tick_micros: i128,
    explicit_at_first: bool,
    explicit_constant: bool,
}

fn midi_clock_span(
    changes: &[(u64, u32)],
    first: u64,
    last: u64,
) -> Result<ClockSpan, &'static str> {
    if changes.iter().any(|&(_, tempo)| tempo == 0)
        || changes.windows(2).any(|pair| pair[0].0 >= pair[1].0)
    {
        return Err("ambiguous_midi_clock");
    }
    let effective = changes.partition_point(|&(tick, _)| tick <= first);
    let at_first = effective.checked_sub(1).map(|index| changes[index].1);
    let mut tempo = at_first.unwrap_or(500_000);
    let explicit_at_first = at_first.is_some();
    let mut explicit_constant = explicit_at_first;
    let mut position = first;
    let mut elapsed_tick_micros = 0_i128;
    for &(tick, next_tempo) in changes[effective..].iter().take_while(|&&(tick, _)| tick < last) {
        elapsed_tick_micros += i128::from(tick - position) * i128::from(tempo);
        explicit_constant &= next_tempo == tempo;
        position = tick;
        tempo = next_tempo;
    }
    elapsed_tick_micros += i128::from(last - position) * i128::from(tempo);
    Ok(ClockSpan { elapsed_tick_micros, explicit_at_first, explicit_constant })
}

fn tempo_mark_for_meter(
    beats: u8,
    beat_type: u16,
    quarter_rate_numerator: i128,
    quarter_rate_denominator: i128,
    approximate: bool,
) -> Option<TempoMark> {
    if quarter_rate_numerator <= 0 || quarter_rate_denominator <= 0 {
        return None;
    }
    let dotted = matches!((beats, beat_type), (6 | 9 | 12, 8 | 16));
    let unit_denominator = if dotted { beat_type / 2 } else { beat_type };
    let beat_unit = match unit_denominator {
        1 => "whole",
        2 => "half",
        4 => "quarter",
        8 => "eighth",
        16 => "16th",
        32 => "32nd",
        64 => "64th",
        128 => "128th",
        256 => "256th",
        512 => "512th",
        1024 => "1024th",
        _ => return None,
    };
    let pulse_rate_num = quarter_rate_numerator.checked_mul(i128::from(beat_type))?;
    let pulse_rate_den = quarter_rate_denominator.checked_mul(if dotted { 12 } else { 4 })?;
    let remainder = pulse_rate_num % pulse_rate_den;
    let rounded = pulse_rate_num / pulse_rate_den + i128::from(remainder >= pulse_rate_den - remainder);
    let per_minute = u32::try_from(rounded).ok().filter(|&value| value > 0)?;
    Some(TempoMark {
        beat_unit,
        dotted,
        per_minute,
        quarter_bpm: quarter_rate_numerator as f64 / quarter_rate_denominator as f64,
        approximate,
    })
}

pub(crate) fn opening_tempo(source: &DecodedMidiSource, plan: &NotationTimePlan) -> OpeningTempoDecision {
    match measure_opening_tempo(source, plan) {
        Ok((mark, evidence)) => OpeningTempoDecision::Measured { mark, evidence },
        Err(reason) => OpeningTempoDecision::Missing(reason),
    }
}

fn measure_opening_tempo(
    source: &DecodedMidiSource,
    plan: &NotationTimePlan,
) -> Result<(TempoMark, TempoMeasurement), &'static str> {
    let (attacks, exact_midi) = regular_attacks(source, plan)?;
    let (first, last) = attack_span(&attacks)?;
    let clock = midi_clock_span(&source.tempo_changes, first.raw_tick, last.raw_tick)?;
    if exact_midi && !clock.explicit_at_first {
        return Err("default_clock_without_tempo_evidence");
    }
    let metric = plan.written_metric();
    let opening = metric.measure(0).ok_or("missing_opening_meter")?;
    if !(1..=32767).contains(&source.source_ppq)
        || source.source_ppq != plan.source_domain.source_ppq
        || metric.divisions <= 0
    {
        return Err("invalid_tick_domain");
    }
    let written_delta = i128::from(last.written_tick) - i128::from(first.written_tick);
    let quarter_rate_numerator = 60_000_000 * i128::from(source.source_ppq) * written_delta;
    let quarter_rate_denominator = i128::from(metric.divisions)
        .checked_mul(clock.elapsed_tick_micros)
        .ok_or("unrepresentable_rate")?;
    let mark = tempo_mark_for_meter(
        opening.beats,
        opening.beat_type,
        quarter_rate_numerator,
        quarter_rate_denominator,
        !(exact_midi && clock.explicit_constant),
    )
    .ok_or("unrepresentable_mark")?;
    let evidence = TempoMeasurement {
        first,
        last,
        quarter_rate_numerator,
        quarter_rate_denominator,
        written_divisions: metric.divisions,
        elapsed_tick_micros: clock.elapsed_tick_micros,
        source_ppq: source.source_ppq,
    };
    Ok((mark, evidence))
}


#[cfg(test)]
mod opening_tempo_tests {
    use super::*;
    use crate::midi::decode_standard_midi_bytes;

    fn synthetic_source() -> DecodedMidiSource {
        synthetic_source_with_first_attack(0)
    }

    fn synthetic_source_with_first_attack(first_attack: u8) -> DecodedMidiSource {
        let track = [
            0, 0xff, 0x58, 4, 6, 3, 24, 8,
            0, 0xff, 0x51, 3, 0x07, 0xa1, 0x20,
            first_attack, 0x90, 60, 80,
            0, 0x90, 64, 80,
            48, 0x80, 60, 0,
            0, 0x80, 64, 0,
            48, 0x90, 67, 80,
            48, 0x80, 67, 0,
            48, 0x90, 69, 80,
            48, 0x80, 69, 0,
            0, 0xff, 0x2f, 0,
        ];
        let mut bytes = b"MThd\0\0\0\x06\0\0\0\x01\0\x60MTrk".to_vec();
        bytes.extend_from_slice(&(track.len() as u32).to_be_bytes());
        bytes.extend_from_slice(&track);
        decode_standard_midi_bytes(&bytes).unwrap()
    }

    fn set_markers(source: &mut DecodedMidiSource, markers: &[(u64, &str)]) {
        source.timing_markers = markers.iter().map(|&(tick, marker)| (tick, marker.to_owned())).collect();
    }

    #[test]
    fn exact_clock_binds_one_opening_pulse_per_three_denominator_notes() {
        for first_attack in [0, 48] {
            let mut source = synthetic_source_with_first_attack(first_attack);
            let first = u64::from(first_attack);
            let last = first + 192;
            source.tempo_changes.push((last, 900_000));
            let plan = NotationTimePlan::from_source(&source).unwrap();
            let OpeningTempoDecision::Measured { mark, evidence } = opening_tempo(&source, &plan) else {
                panic!("expected bound constant clock");
            };
            assert_eq!((mark.beat_unit, mark.dotted, mark.per_minute), ("quarter", true, 80));
            assert_eq!(mark.quarter_bpm, 120.0);
            assert!(!mark.approximate);
            assert_eq!((evidence.first.raw_tick, evidence.last.raw_tick), (first, last));
        }
    }

    #[test]
    fn boundary_decision_is_independent_of_order_and_equivalent_same_onset_attacks() {
        let first = TempoAttack { raw_tick: 10, written_tick: 6 };
        let last = TempoAttack { raw_tick: 106, written_tick: 102 };
        for events in [vec![first, last], vec![last, first, last, first]] {
            let (left, right) = attack_span(&events).unwrap();
            assert_eq!((left.raw_tick, left.written_tick), (10, 6));
            assert_eq!((right.raw_tick, right.written_tick), (106, 102));
        }
    }

    #[test]
    fn regular_attack_average_uses_the_piecewise_clock_until_the_last_attack() {
        let mut source = synthetic_source();
        source.tempo_changes.extend([(96, 750_000), (192, 20_000_000)]);
        let plan = NotationTimePlan::from_source(&source).unwrap();
        let OpeningTempoDecision::Measured { mark, evidence } = opening_tempo(&source, &plan) else {
            panic!("expected measured opening tempo");
        };
        assert_eq!(evidence.quarter_rate_numerator, 96 * evidence.quarter_rate_denominator);
        assert_eq!(mark.per_minute, 64);
        assert_eq!(mark.quarter_bpm, 96.0);
        assert!(mark.approximate);
    }

    #[test]
    fn mapped_timing_observes_only_regular_attacks_and_can_use_the_standard_clock() {
        let mut source = synthetic_source();
        source.tempo_changes.clear();
        set_markers(&mut source, &[
            (0, "v2 meter 6/8 pickup 0"),
            (0, "v2 grace 0 0 60 2"),
            (0, "v2 playback 1 0 64"),
            (96, "v2 note 2 0 67 0 48"),
            (192, "v2 note 3 0 69 48 48"),
        ]);
        let plan = NotationTimePlan::from_source(&source).unwrap();
        let OpeningTempoDecision::Measured { mark, evidence } = opening_tempo(&source, &plan) else {
            panic!("expected measured performance tempo");
        };
        assert_eq!((evidence.first.raw_tick, evidence.last.raw_tick), (96, 192));
        assert_eq!(mark.quarter_bpm, 60.0);
        assert_eq!(mark.per_minute, 40);
        assert!(mark.approximate);
    }

    #[test]
    fn conflicting_written_positions_at_a_shared_boundary_do_not_choose_a_source_id() {
        let mut source = synthetic_source();
        set_markers(&mut source, &[
            (0, "v2 meter 6/8 pickup 0"),
            (0, "v2 note 0 0 60 0 48"),
            (0, "v2 note 1 0 64 6 48"),
            (96, "v2 note 2 0 67 96 48"),
            (192, "v2 note 3 0 69 192 48"),
        ]);
        let plan = NotationTimePlan::from_source(&source).unwrap();
        assert!(matches!(opening_tempo(&source, &plan), OpeningTempoDecision::Missing("ambiguous_attack_boundary")));
    }

    #[test]
    fn tick_bound_midi_requires_an_unambiguous_tempo_effective_at_the_first_attack() {
        let mut source = synthetic_source();
        for first_tempo in [None, Some(96), Some(192), Some(193)] {
            source.tempo_changes = first_tempo.into_iter().map(|tick| (tick, 750_000)).collect();
            let plan = NotationTimePlan::from_source(&source).unwrap();
            assert!(matches!(opening_tempo(&source, &plan), OpeningTempoDecision::Missing("default_clock_without_tempo_evidence")));
        }
        source.tempo_changes = vec![(0, 500_000), (0, 700_000)];
        let plan = NotationTimePlan::from_source(&source).unwrap();
        assert!(matches!(opening_tempo(&source, &plan), OpeningTempoDecision::Missing("ambiguous_midi_clock")));
    }

    #[test]
    fn display_rounds_after_conversion_to_the_actual_printed_unit() {
        let mark = tempo_mark_for_meter(6, 8, 312, 5, true).unwrap();
        assert_eq!((mark.beat_unit, mark.dotted, mark.per_minute), ("quarter", true, 42));
        assert_eq!(mark.quarter_bpm, 62.4);
        let mark = tempo_mark_for_meter(12, 16, 312, 5, true).unwrap();
        assert_eq!((mark.beat_unit, mark.dotted, mark.per_minute), ("eighth", true, 83));
        let mark = tempo_mark_for_meter(3, 4, 63, 2, true).unwrap();
        assert_eq!((mark.beat_unit, mark.dotted, mark.per_minute), ("quarter", false, 32));
        assert_eq!(tempo_mark_for_meter(3, 4, 30, 1, true).unwrap().per_minute, 30);
        assert_eq!(tempo_mark_for_meter(3, 4, 240, 1, true).unwrap().per_minute, 240);
    }
}

