use super::super::RhythmicCreationIdentity;
use super::*;

type Case = (u8, u16, i64, i64, &'static [i64], &'static [i64]);
const CASES: &[Case] = &[
    (2, 4, 0, 144, &[144], &[144]),
    (2, 4, 0, 192, &[192], &[192]),
    (2, 4, 0, 120, &[96, 24], &[96, 24]),
    (2, 4, 48, 144, &[96], &[48, 48]),
    (2, 4, 72, 120, &[24, 24], &[24, 24]),
    (2, 4, 24, 96, &[72], &[72]),
    (3, 4, 0, 144, &[144], &[144]),
    (3, 4, 96, 240, &[144], &[144]),
    (3, 4, 96, 288, &[192], &[192]),
    (3, 4, 0, 288, &[288], &[288]),
    (3, 4, 48, 288, &[48, 192], &[48, 192]),
    (3, 4, 144, 240, &[96], &[48, 48]),
    (4, 4, 0, 288, &[288], &[288]),
    (4, 4, 0, 384, &[384], &[384]),
    (4, 4, 192, 336, &[144], &[144]),
    (4, 4, 96, 240, &[96, 48], &[96, 48]),
    (4, 4, 96, 288, &[96, 96], &[96, 96]),
    (4, 4, 96, 384, &[96, 192], &[96, 192]),
    (4, 4, 0, 336, &[192, 144], &[192, 144]),
    (4, 4, 48, 144, &[96], &[48, 48]),
    (4, 4, 240, 336, &[96], &[48, 48]),
    (4, 4, 144, 240, &[48, 48], &[48, 48]),
    (4, 4, 72, 120, &[24, 24], &[24, 24]),
    (4, 4, 264, 360, &[24, 72], &[24, 72]),
    (4, 4, 120, 216, &[72, 24], &[72, 24]),
    (4, 4, 144, 216, &[48, 24], &[48, 24]),
    (4, 4, 24, 72, &[48], &[48]),
    (6, 8, 0, 144, &[144], &[144]),
    (6, 8, 48, 144, &[96], &[96]),
    (6, 8, 96, 192, &[48, 48], &[48, 48]),
    (6, 8, 48, 192, &[96, 48], &[96, 48]),
    (6, 8, 0, 288, &[288], &[288]),
];

#[test]
fn written_values_observe_meter_and_pickup_in_both_modes() {
    for &(beats, beat_type, a, b, spelling, strict) in CASES {
        let full = 4 * DIVISIONS * i64::from(beats) / i64::from(beat_type);
        for (start, trim) in [(0, 0), (full, 0), (7 * full, 0), (0, a)] {
            let bar = MetricMeasure {
                start,
                end: start + full - trim,
                beats,
                beat_type,
                truncated_by_change: false,
            };
            let from = start + a - trim;
            let until = start + b - trim;
            for (syncope, want) in [(true, spelling), (false, strict)] {
                let v = parts(&bar, from..until, syncope).unwrap();
                assert_eq!(v[0].start, from);
                assert_eq!(v.last().unwrap().end, until);
                assert!(v.windows(2).all(|p| p[0].end == p[1].start));
                assert_eq!(v.iter().map(|r| r.end - r.start).collect::<Vec<_>>(), want);
            }
        }
    }
}

#[test]
fn same_meter_for_chords_and_crossing_activity() {
    for &(beats, beat_type, a, b, want, _) in CASES {
        let full = 4 * DIVISIONS * i64::from(beats) / i64::from(beat_type);
        for (start, trim) in [(0, 0), (full, 0), (7 * full, 0), (0, a)] {
            let metric = MetricTimeline::from_written_meter(
                beats,
                beat_type,
                if trim == 0 { 0 } else { full - trim },
                9 * full - trim,
            )
            .unwrap();
            let from = start + a - trim;
            let until = start + b - trim;
            for staff in [1, 2] {
                for shift in [-13, 0, 7] {
                    for count in 1..=3 {
                        for companion in [false, true] {
                            let course = RhythmicCreationIdentity::create().unwrap();
                            let mut rows = (0..count)
                                .map(|i| PlannedSeedOccurrence {
                                    course,
                                    interval: from..until,
                                    source: Some(i),
                                    pitch: Some(67 + shift + 4 * i as i32),
                                    chord: i != 0,
                                    independent: false,
                                    opposite_stem: false,
                                    source_voice: Some(staff),
                                    tie_stop: false,
                                    tie_start: false,
                                })
                                .collect::<Vec<_>>();
                            if companion {
                                let other = PlannedSeedOccurrence {
                                    interval: from + 12..from + 24,
                                    source: Some(count),
                                    pitch: Some(54 + shift),
                                    source_voice: Some(staff + 2),
                                    independent: true,
                                    ..rows[0].clone()
                                };
                                rows.push(other);
                            }
                            let out = write_cohorts(&metric, rows).unwrap();
                            for i in 0..count {
                                let v = out
                                    .iter()
                                    .filter(|n| n.source == Some(i))
                                    .collect::<Vec<_>>();
                                assert!(v.iter().all(|n| n.chord == (i != 0)
                                    && n.source_voice == Some(staff)
                                    && n.pitch == Some(67 + shift + 4 * i as i32)
                                    && n.tie_stop == (n.interval.start > from)
                                    && n.tie_start == (n.interval.end < until)));
                                assert_eq!(
                                    v.iter()
                                        .map(|n| n.interval.end - n.interval.start)
                                        .collect::<Vec<_>>(),
                                    want
                                );
                            }
                            read_back(&metric, &out, None).unwrap();
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn refuse_hidden_pulse_and_spurious_ties_without_a_second_writer() {
    for (beats, a, b, bad) in [
        (4, 72, 120, std::iter::once(72..120).collect::<Vec<_>>()),
        (2, 0, 192, vec![0..96, 96..192]),
        (3, 0, 144, vec![0..96, 96..144]),
    ] {
        let bar = MetricMeasure {
            start: 0,
            end: i64::from(beats) * DIVISIONS,
            beats,
            beat_type: 4,
            truncated_by_change: false,
        };
        assert!(check_parts(&bar, a..b, &bad).is_err());
    }
}

#[test]
fn only_a_physical_chord_release_may_subdivide_a_carrier() {
    let metric=MetricTimeline::from_written_meter(2,4,0,384).unwrap();
    for shift in [0,192] {
        let carrier=PlannedSeedOccurrence{course:RhythmicCreationIdentity::create().unwrap(),
            interval:shift+48..shift+96,source:Some(0),pitch:Some(60),chord:false,
            independent:false,opposite_stem:false,source_voice:None,tie_start:false,tie_stop:false};
        let member=PlannedSeedOccurrence{interval:shift+48..shift+72,source:Some(1),
            pitch:Some(64),chord:true,..carrier.clone()};
        let mut split=write_cohorts(&metric,vec![carrier,member]).unwrap();
        assert_eq!(split.len(),3);
        read_back(&metric,&split,None).unwrap();
        split[1].chord=false;
        assert!(read_back(&metric,&split,None).is_err());
        split[1].chord=true;
        split[2].tie_stop=false;
        assert!(read_back(&metric,&split,None).is_err());
    }
}
