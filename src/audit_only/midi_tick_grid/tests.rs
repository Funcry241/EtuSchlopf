use super::*;
use crate::midi::decode_standard_midi_bytes;

fn section(ppq: u64) -> PulseSection {
    PulseSection {
        start: 0,
        end: ppq * 32,
        pulse: ppq * 2,
        vocabulary: SIMPLE,
    }
}

fn ledger(intervals: &[(u64, u64, usize)]) -> SourceEventCausalLedger {
    use crate::source_event::{CanonicalSourceEvent, SourceEventCausalEntry};
    let locator = |tick, track_index, event_index| SourceEventLocator {
        tick,
        track_index,
        event_index,
        channel: 0,
        key: 60,
    };
    SourceEventCausalLedger {
        entries: intervals
            .iter()
            .enumerate()
            .map(|(ordinal, &(on, off, track))| SourceEventCausalEntry {
                source_ordinal: ordinal,
                note_on: locator(on, track, 2 * ordinal),
                note_off: locator(off, track, 2 * ordinal + 1),
                canonical: CanonicalSourceEvent {
                    source_ordinal: ordinal,
                    pos: i64::try_from(on).unwrap(),
                    len: i64::try_from(off - on).unwrap(),
                    midi: 60,
                },
            })
            .collect(),
        ..Default::default()
    }
}

fn notes(ppq: u64, divisions: u64) -> Vec<(u64, u64, usize)> {
    (0..divisions)
        .map(|index| (ppq * index / divisions, ppq * (index + 1) / divisions, 0))
        .collect()
}

fn fit(ppq: u64, data: &[(u64, u64, usize)]) -> Readback {
    inspect(&[section(ppq)], &ledger(data)).unwrap()
}

fn file(ppq: u16, events: &[u8]) -> Vec<u8> {
    let mut bytes = b"MThd\x00\x00\x00\x06\x00\x00\x00\x01".to_vec();
    bytes.extend(ppq.to_be_bytes());
    bytes.extend(b"MTrk");
    bytes.extend(u32::try_from(events.len() + 4).unwrap().to_be_bytes());
    bytes.extend(events);
    bytes.extend(b"\x00\xff\x2f\x00");
    bytes
}

#[test]
fn individual_denominators_agree_with_the_existing_exact_time_domain() {
    use crate::midi::source_time::SourceTimeDomain;
    let mut state = 8128u64;
    for ppq in [12, 24, 48, 96, 480, 1024] {
        let pulse = section(ppq);
        for _ in 0..257 {
            state = (state * 1_664_525 + 1_013_904_223) & 0xffff_ffff;
            let tick = state % (8 * ppq);
            let old = SourceTimeDomain::from_raw_boundaries(ppq.try_into().unwrap(), [tick], &[])
                .unwrap();
            // Existing historical divisions may contribute other factors.
            let denominator = pulse.boundary(tick).unwrap().0;
            assert_eq!(
                old.divisions as u64,
                96 * denominator / gcd(96, denominator)
            );
        }
    }
}

#[test]
fn equivalent_resolutions_and_performance_lengths_are_only_grid_evidence() {
    for ppq in [96, 192, 384, 480, 960] {
        assert_eq!(fit(ppq, &notes(ppq, 3)).fit, Fit::Exact);
        assert_eq!(section(ppq).boundary(ppq / 3).unwrap().0, 3);
    }
    assert_eq!(fit(480, &[(0, 360, 0)]).fit, Fit::Exact);
    assert_eq!(section(480).boundary(360).unwrap().0, 4);
}

#[test]
fn tempo_does_not_change_the_midi_tick_observation_or_the_notation_plan() {
    let base = file(96, b"\x00\x90\x3c\x7f\x60\x80\x3c\x00");
    let tempo = file(
        96,
        b"\x00\xff\x51\x03\x03\xd0\x90\x00\x90\x3c\x7f\x60\x80\x3c\x00",
    );
    let original = decode_standard_midi_bytes(&base).unwrap();
    let adjusted = decode_standard_midi_bytes(&tempo).unwrap();
    let before = NotationTimePlan::from_midi(&original).unwrap().events;
    assert_eq!(report(&original), report(&adjusted));
    assert_eq!(
        before,
        NotationTimePlan::from_midi(&original).unwrap().events
    );
    assert_eq!(
        before,
        NotationTimePlan::from_midi(&adjusted).unwrap().events
    );
}

#[test]
fn an_exact_quintuplet_is_outside_and_low_ppq_is_not_automatically_vacuous() {
    let five = fit(480, &notes(480, 5));
    assert_eq!(five.fit, Fit::Outside);
    assert!(five.off_grid.contains_key(&5));
    assert!(!section(24).every_tick_fits());
    assert_eq!(section(24).boundary(1), Some((24, false, true)));
    assert_eq!(fit(24, &[(1, 4, 0)]).fit, Fit::Near);
    assert_eq!(fit(12, &[(1, 4, 0)]).fit, Fit::Empty);
}

#[test]
fn silent_informative_meter_does_not_make_observed_vacuous_boundaries_informative() {
    let data = file(
        12,
        b"\x00\xff\x58\x04\x06\x03\x18\x08\x24\xff\x58\x04\x04\x02\x18\x08\x00\x90\x3c\x7f\x0c\x80\x3c\x00",
    );
    let midi = decode_standard_midi_bytes(&data).unwrap();
    let sections = pulse_sections(&midi).unwrap();
    assert!(!sections[0].every_tick_fits());
    assert!(sections[1].every_tick_fits());
    assert_eq!(
        inspect(&sections, &midi.source_event_causal_ledger)
            .unwrap()
            .fit,
        Fit::Empty
    );
}

#[test]
fn short_releases_and_one_raster_faithful_track_are_reported_as_partial() {
    let shortened = fit(480, &[(0, 432, 0), (480, 912, 0)]);
    assert_eq!(shortened.fit, Fit::Partial);
    assert!(shortened.exact_onsets);
    assert!(!shortened.exact_ends);
    let tracks = fit(480, &[(0, 240, 0), (7, 247, 1)]);
    assert_eq!(tracks.fit, Fit::Partial);
    assert_eq!(tracks.exact_tracks, [(0, 0)]);
}

#[test]
fn rounded_triplets_are_near_and_compound_pulses_can_span_half_a_tick() {
    assert_eq!(fit(1024, &notes(1024, 3)).fit, Fit::Near);
    let grid = PulseSection {
        start: 0,
        end: 3 * 95 * 2,
        pulse: 3 * 95,
        vocabulary: COMPOUND,
    };
    assert_eq!(grid.boundary(95), Some((3, true, true)));
    assert_eq!(grid.boundary(190), Some((3, true, true)));
    assert_eq!(grid.boundary(285), Some((1, true, true)));
}

#[test]
fn overlapping_releases_can_be_ambiguous_across_tracks() {
    let pairs = ledger(&[(0, 480, 0), (240, 960, 1)]);
    assert_eq!(open_pairing(&pairs), [(0, 60, 0, 240)]);
    assert!(open_pairing(&ledger(&[(0, 240, 0), (240, 960, 1)])).is_empty());
    assert!(open_pairing(&ledger(&[(0, 480, 0), (240, 480, 1)])).is_empty());
    assert!(open_pairing(&ledger(&[(0, 480, 0), (0, 960, 1)])).is_empty());
    assert_eq!(
        open_pairing(&ledger(&[(0, 480, 0), (240, 480, 1), (240, 960, 1)])),
        [(0, 60, 0, 240)]
    );
}

#[test]
fn whole_measure_shift_transposition_and_track_relabeling_preserve_the_fit() {
    let source = ledger(&[(0, 480, 0), (240, 960, 1)]);
    let mut shifted = ledger(&[(2160, 2880, 0), (1920, 2400, 1)]);
    for entry in &mut shifted.entries {
        entry.note_on.key += 5;
        entry.note_off.key += 5;
    }
    assert_eq!(
        inspect(&[section(480)], &source).unwrap().fit,
        inspect(&[section(480)], &shifted).unwrap().fit
    );
    assert_eq!(open_pairing(&shifted), [(0, 65, 1920, 2160)]);
}
