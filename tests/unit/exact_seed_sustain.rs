use super::*;
use crate::midi::{DecodedMidiSource, decode_standard_midi_bytes};

// (onset, duration, key, channel), 96 ticks per quarter.
// Channel 1 models a physical reattack removed by an earlier selection.
fn input(rows: &[(i64, i64, u8, u8)]) -> (DecodedMidiSource, NotationTimePlan, Vec<MidiSeedNote>) {
    let mut events = Vec::new();
    for &(onset, length, key, channel) in rows {
        events.push((onset, 144 + channel, key, 72));
        events.push((onset + length, 128 + channel, key, 0));
    }
    events.sort_by_key(|event| (event.0, event.1));
    let mut track = vec![0, 255, 88, 4, 4, 2, 24, 8];
    let mut prior = 0;
    for (tick, status, key, velocity) in events {
        let delta = tick - prior;
        if delta > 127 {
            track.push(128 | u8::try_from(delta >> 7).unwrap());
        }
        track.extend([(delta & 127) as u8, status, key, velocity]);
        prior = tick;
    }
    track.extend([0, 255, 47, 0]);
    let mut bytes = b"MThd\0\0\0\x06\0\0\0\x01\0\x60MTrk".to_vec();
    bytes.extend(u32::try_from(track.len()).unwrap().to_be_bytes());
    bytes.extend(track);
    let decoded = decode_standard_midi_bytes(&bytes).unwrap();
    let time = NotationTimePlan::from_source(&decoded).unwrap();
    let notes = time
        .events
        .iter()
        .map(|event| {
            let id = event.source_ordinal;
            let midi = time.source_event(id).unwrap().midi;
            MidiSeedNote {
                source_ordinal: id,
                pos: event.pos,
                len: event.len,
                midi,
                staff: if midi < 55 { 2 } else { 1 },
            }
        })
        .collect();
    (decoded, time, notes)
}

fn plan(
    data: &DecodedMidiSource,
    time: &NotationTimePlan,
    notes: &[MidiSeedNote],
) -> MidiSeedRhythmicCourses {
    MidiSeedRhythmicCourses::plan_metric_presentations(
        notes,
        &time.metric,
        None,
        time.preserves_attacks(),
        None,
        Some((time, data)),
    )
    .unwrap()
}

fn emit(mut rhythm: MidiSeedRhythmicCourses) -> String {
    let notes = rhythm.sources.clone();
    let measures = rhythm.metric.len();
    let (xml, _, attacks) =
        build_musicxml("Synthetic", &notes, measures, &mut rhythm, None).unwrap();
    let ids = attacks
        .iter()
        .map(|row| row.source_ordinal)
        .collect::<BTreeSet<_>>();
    assert_eq!(attacks.len(), notes.len());
    assert_eq!(ids, notes.iter().map(|note| note.source_ordinal).collect());
    let slots = rhythm.source_voice_continuation_slots();
    assert_eq!(slots.len(), xml.matches("<tie type=\"stop\"").count());
    assert_eq!(slots.len(), xml.matches("<tied type=\"stop\"").count());
    assert_eq!(slots.len(), xml.matches("<tie type=\"start\"").count());
    assert_eq!(slots.len(), xml.matches("<tied type=\"start\"").count());
    rhythm.validate_seed_binding(&xml).unwrap();
    xml
}

// Explicit staff, independent of transposition. Each tuple has a unique
// (onset, pitch) so reversing equal-onset attacks cannot relabel a part.
type KeyOnStaff = (i64, i64, u8, u8, u8);

fn checked_voices(rows: &[KeyOnStaff]) -> Vec<usize> {
    let mut baseline = None;
    for (offset, scale, transpose, reverse) in [
        (0, 1, 0, false),
        (96, 1, 0, false),
        (0, 1, 7, false),
        (0, 1, 0, true),
        (0, 2, 0, false),
        (96, 2, 5, true),
    ] {
        let at = |tick| offset + scale * tick;
        let mut events = rows
            .iter()
            .map(|&(on, dur, key, ch, _)| (at(on), scale * dur, key + transpose, ch))
            .collect::<Vec<_>>();
        if reverse {
            events.reverse();
        }
        let (data, time, mut notes) = input(&events);
        if reverse {
            notes.reverse();
        }
        let mut sources = Vec::new();
        for &(on, dur, key, _, staff) in rows {
            let note = notes
                .iter_mut()
                .find(|n| n.pos == at(on) && n.midi == i32::from(key + transpose))
                .unwrap();
            assert_eq!(note.len, scale * dur);
            note.staff = staff;
            sources.push(*note);
        }
        let rhythm = plan(&data, &time, &notes);
        bound_duration::validate_partition(&notes, &rhythm.planned).unwrap();
        let voice = |p: &PlannedSeedOccurrence, staff| p.source_voice.unwrap_or(usize::from(staff));
        let mut voices = Vec::new();
        for n in &sources {
            let parts = rhythm
                .planned
                .iter()
                .filter(|p| p.source == Some(n.source_ordinal))
                .collect::<Vec<_>>();
            let v = voice(parts[0], n.staff);
            assert!((1..=8).contains(&v));
            assert_eq!((v - 1) % 2, usize::from(n.staff - 1));
            let (start, end) = (n.pos, n.pos + n.len);
            assert_eq!(parts[0].interval.start, start);
            assert_eq!(parts.last().unwrap().interval.end, end);
            assert_eq!(parts.iter().filter(|p| !p.tie_stop).count(), 1);
            assert_eq!(parts.iter().filter(|p| !p.tie_start).count(), 1);
            for p in &parts {
                assert_eq!(voice(p, n.staff), v);
                let course = rhythm
                    .courses
                    .iter()
                    .find(|c| c.creation == p.course)
                    .unwrap();
                assert_eq!(course.staff, n.staff);
                let bar = time.metric.ordinal_at(p.interval.start).unwrap();
                assert!(rhythm.bound_written_sections.contains(&(bar, n.staff)));
                assert!(p.interval.end <= time.metric.measure(bar).unwrap().end);
            }
            for i in 1..time.metric.len() {
                let boundary = time.metric.measure(i).unwrap().start;
                if start < boundary && boundary < end {
                    assert!(
                        parts
                            .iter()
                            .any(|p| p.tie_start && p.interval.end == boundary)
                    );
                    assert!(
                        parts
                            .iter()
                            .any(|p| p.tie_stop && p.interval.start == boundary)
                    );
                }
            }
            // An unbroken short value remains a single note. A release
            // in a neighbouring voice does not justify another head.
            if [24, 48, 72, 96].contains(&n.len) && start / 96 == (end - 1) / 96 {
                assert_eq!(parts.len(), 1);
            }
            voices.push(v);
        }
        for (i, a) in sources.iter().enumerate() {
            for (j, b) in sources.iter().enumerate().take(i) {
                if a.staff != b.staff || a.pos >= b.pos + b.len || b.pos >= a.pos + a.len {
                    continue;
                }
                assert_eq!(voices[i] == voices[j], (a.pos, a.len) == (b.pos, b.len));
            }
        }
        // Every active voice partitions each bar exactly once, including
        // silent suffixes shared by voices with different release times.
        for i in 0..time.metric.len() {
            let bar = time.metric.measure(i).unwrap();
            for c in &rhythm.courses {
                let mut cursors = BTreeMap::new();
                let mut sounding = BTreeSet::new();
                for p in rhythm.planned.iter().filter(|p| {
                    p.course == c.creation && (bar.start..bar.end).contains(&p.interval.start)
                }) {
                    let v = voice(p, c.staff);
                    if p.source.is_some() {
                        sounding.insert(v);
                    }
                    if !p.chord {
                        let cursor = cursors.entry(v).or_insert(bar.start);
                        assert_eq!(*cursor, p.interval.start);
                        assert!(p.interval.end > p.interval.start);
                        *cursor = p.interval.end;
                    }
                }
                assert!(cursors.values().all(|&end| end == bar.end));
                if !sounding.is_empty() {
                    assert_eq!(cursors.keys().copied().collect::<BTreeSet<_>>(), sounding);
                }
            }
        }
        let _xml = emit(rhythm);
        assert_eq!(&voices, baseline.get_or_insert_with(|| voices.clone()));
    }
    baseline.unwrap()
}

#[test]
fn shared_rest_is_partitioned_once_in_either_chord_order() {
    for keys in [[64, 71], [71, 64]] {
        let v = checked_voices(&[
            (288, 120, keys[0], 0, 1),
            (288, 168, keys[1], 0, 1),
            (480, 96, 67, 0, 1),
        ]);
        assert_ne!(v[0], v[1]);
        assert_eq!(v[2], 1);
    }
}

#[test]
fn competing_sustain_keeps_the_earlier_release_on_either_staff() {
    for (pitch, other, staff) in [(67, 69, 1), (43, 47, 2)] {
        let v = checked_voices(&[
            (288, 120, 60, 0, 1),
            (480, 144, pitch, 0, staff),
            (576, 96, other, 0, staff),
            (1056, 120, 62, 0, 1),
            (1248, 96, 65, 0, 1),
        ]);
        assert_ne!(v[1], v[2]);
        assert_eq!((v[0], v[3], v[4]), (1, 1, 1));
    }
}

#[test]
fn held_key_is_continued_until_release_across_new_attacks() {
    let v = checked_voices(&[
        (0, 72, 64, 0, 1),
        (24, 48, 72, 0, 1),
        (48, 48, 76, 0, 1),
        (72, 24, 64, 0, 1),
    ]);
    assert_eq!(&v[..3], &[5, 3, 1]);
    assert_ne!(v[2], v[3]);
}

#[test]
fn occupied_later_bar_cannot_shorten_a_sounding_note() {
    for onset in [792, 384] {
        let v = checked_voices(&[
            (288, 528, 64, 0, 1),
            (onset, 48, 67, 0, 1),
            (864, 96, 69, 0, 1),
        ]);
        assert_ne!(v[0], v[1]);
        assert_eq!(v[2], 1);
    }
}

#[test]
fn omitted_restrike_inside_an_exact_interval_reports_its_time_without_truncation() {
    for (offset, scale, key, reverse) in [
        (0, 1, 64, false),
        (96, 1, 64, false),
        (0, 1, 71, false),
        (0, 1, 64, true),
        (0, 2, 64, false),
        (96, 2, 69, true),
    ] {
        let at = |t| offset + scale * t;
        for next in [408, 816, 864] {
            let mut rows = [
                (at(288), 528 * scale, key, 0),
                (at(next), 48 * scale, key, 1),
                (at(864), 96 * scale, key + 5, 0),
            ];
            if reverse {
                rows.reverse();
            }
            let (d, t, mut notes) = input(&rows);
            notes.retain(|n| !(n.pos == at(next) && n.midi == i32::from(key)));
            for n in &mut notes {
                n.staff = 1;
            }
            let source = notes.iter().find(|n| n.pos == at(288)).unwrap();
            assert_eq!(
                t.exact_midi_written_interval(source.source_ordinal),
                Some(at(288)..at(816))
            );
            let result = MidiSeedRhythmicCourses::plan_metric_presentations(
                &notes,
                &t.metric,
                None,
                t.preserves_attacks(),
                None,
                Some((&t, &d)),
            );
            if next < 816 {
                let err = result
                    .err()
                    .expect("unresolved filtered reattack must be reported");
                assert!(
                    err.to_string()
                        .contains(&format!("Filtered reattack at {} ", at(next)))
                );
            } else {
                let rhythm = result.unwrap();
                bound_duration::validate_partition(&notes, &rhythm.planned).unwrap();
                let _xml = emit(rhythm);
            }
        }
    }
}

#[test]
fn a_voice_can_hold_through_a_barline_without_reassigning_an_attack() {
    let v = checked_voices(&[
        (336, 48, 63, 0, 1),
        (360, 48, 69, 0, 1),
        (384, 24, 71, 1, 1),
        (408, 24, 69, 0, 1),
    ]);
    assert_eq!(v[0], v[2]);
    assert_ne!(v[0], v[1]);
    assert_eq!(v[3], 1);
}

#[test]
fn reattack_on_another_staff_ends_the_original_key_before_tie_generation() {
    for short in [52, 60] {
        let v = checked_voices(&[
            (24, 24, short, 0, 2),
            (24, 48, 57, 0, 2),
            (48, 24, short, 0, 1),
            (240, 24, 50, 0, 2),
        ]);
        assert_ne!(v[0], v[1]);
        assert_eq!((v[2], v[3]), (1, 2));
    }
}

#[test]
fn release_at_the_barline_cannot_join_the_next_hand_plan() {
    let v = checked_voices(&[
        (312, 48, 60, 0, 1),
        (336, 48, 65, 0, 1),
        (384, 48, 80, 0, 1),
        (408, 48, 83, 0, 1),
    ]);
    assert_eq!(v, [3, 1, 3, 1]);
}

#[test]
fn shared_attack_and_end_on_different_staves_does_not_create_an_extra_voice() {
    let rows = [
        (0, 48, 72, 0, 1),
        (0, 48, 64, 0, 1),
        (24, 48, 39, 1, 2),
        (24, 48, 44, 1, 2),
        (48, 24, 45, 1, 2),
        (48, 48, 67, 0, 1),
        (48, 48, 76, 0, 1),
        (72, 24, 70, 0, 1),
    ];
    let both = checked_voices(&rows);
    for staff in [1, 2] {
        let separate = rows
            .iter()
            .copied()
            .filter(|r| r.4 == staff)
            .collect::<Vec<_>>();
        let original = rows
            .iter()
            .zip(&both)
            .filter_map(|(r, &v)| (r.4 == staff).then_some(v))
            .collect::<Vec<_>>();
        assert_eq!(checked_voices(&separate), original);
        assert_eq!(original.iter().collect::<BTreeSet<_>>().len(), 2);
    }
}

#[test]
fn touching_runs_and_octave_extents_keep_their_own_voice() {
    let v = checked_voices(&[
        (0, 48, 60, 0, 1),
        (24, 48, 66, 0, 1),
        (48, 48, 72, 0, 1),
        (96, 48, 85, 0, 1),
    ]);
    assert_eq!(v[0], v[2]);
    assert_ne!(v[0], v[1]);
    assert_eq!(v[3], 1);
}

#[test]
fn crossing_a_barline_and_changing_the_hand_span_do_not_change_voice_count() {
    for shift in [0, 12] {
        for start in [0, 288] {
            for step in [2, 3] {
                let rows = (0..6)
                    .map(|n| (start + 24 * n, 48, 60 + shift + step * n as u8, 0, 1))
                    .collect::<Vec<_>>();
                let v = checked_voices(&rows);
                assert_eq!(v, [1, 3, 1, 3, 1, 3]);
            }
        }
    }
}

#[test]
fn each_member_of_a_split_attack_keeps_its_complete_interval() {
    let v = checked_voices(&[
        (288, 168, 60, 0, 1),
        (288, 120, 67, 0, 1),
        (432, 48, 69, 0, 1),
    ]);
    assert_ne!(v[0], v[1]);
    assert_eq!(v[1], v[2]);
}

#[test]
fn unbound_completion_partitions_the_original_course_in_either_chord_order() {
    for keys in [[64, 71], [71, 64]] {
        for reverse in [false, true] {
            let (_, t, mut notes) = input(&[
                (288, 120, keys[0], 0),
                (288, 168, keys[1], 0),
                (480, 96, 67, 0),
            ]);
            if reverse {
                notes.reverse();
            }
            let mut rhythm = MidiSeedRhythmicCourses::create_metric_presentations(
                &notes, &t.metric, None, false,
            )
            .unwrap();
            let indices = rhythm
                .planned
                .iter()
                .enumerate()
                .filter(|(_, n)| n.pitch.is_some() && n.interval.start == 288)
                .map(|(i, _)| i)
                .collect::<Vec<_>>();
            if reverse {
                rhythm.planned.swap(indices[0], indices[1]);
                rhythm.planned[indices[0]].chord = false;
                rhythm.planned[indices[1]].chord = true;
            }
            exact_sustain::complete(&mut rhythm.planned, &notes, &t.metric, &t).unwrap();
            let mut releases = BTreeMap::new();
            for n in rhythm.planned.iter().filter(|n| n.tie_stop) {
                releases.insert(n.pitch.unwrap(), n.interval.end);
            }
            assert_eq!(
                releases,
                BTreeMap::from([(i32::from(keys[0]), 408), (i32::from(keys[1]), 456)])
            );
            let gaps = rhythm
                .planned
                .iter()
                .filter(|n| {
                    n.course == rhythm.planned[indices[0]].course
                        && n.interval.start >= 384
                        && n.interval.start < 480
                        && !n.chord
                })
                .map(|n| (n.interval.clone(), n.source.is_some()))
                .collect::<Vec<_>>();
            assert_eq!(
                gaps,
                [(384..408, true), (408..456, true), (456..480, false)]
            );
            assert_eq!(rhythm.source_voice_continuation_slots().len(), 3);
            let _xml = emit(rhythm);
        }
    }
}

#[test]
fn complete_chain_across_two_boundaries_is_stable_and_ends_on_reattack() {
    let (d, t, notes) = input(&[(288, 528, 64, 0), (384, 96, 44, 0), (816, 48, 64, 0)]);
    let mut rhythm = plan(&d, &t, &notes);
    let slots = rhythm.source_voice_continuation_slots();
    assert_eq!(slots.len(), 2);
    let id = slots[0].0;
    let parts = rhythm
        .planned
        .iter()
        .filter(|n| n.source == Some(id))
        .map(|n| (n.interval.clone(), n.tie_stop, n.tie_start))
        .collect::<Vec<_>>();
    assert_eq!(
        parts,
        [
            (288..384, false, true),
            (384..768, true, true),
            (768..816, true, false)
        ]
    );
    exact_sustain::complete(&mut rhythm.planned, &notes, &t.metric, &t).unwrap();
    assert_eq!(slots, rhythm.source_voice_continuation_slots());
    emit(rhythm);
}

#[test]
fn independent_copies_keep_their_own_releases_and_unrelated_voices() {
    for copies in [1, 2] {
        let rows = (0..copies)
            .flat_map(|i| {
                [
                    (i * 768 + 288, 126, 60, 0),
                    (i * 768 + 384, 48, 43, 0),
                    (i * 768 + 480, 96, 65, 0),
                ]
            })
            .collect::<Vec<_>>();
        let (d, t, notes) = input(&rows);
        let mut rhythm =
            MidiSeedRhythmicCourses::create_metric_presentations(&notes, &t.metric, None, false)
                .unwrap();
        for n in rhythm.planned.iter_mut().filter(|n| n.pitch == Some(43)) {
            n.independent = true;
            n.course = rhythm
                .courses
                .iter()
                .find(|c| c.staff == 1)
                .unwrap()
                .creation;
        }
        exact_sustain::complete(&mut rhythm.planned, &notes, &t.metric, &t).unwrap();
        for i in 0..copies {
            let start = i * 768 + 384;
            assert!(rhythm.planned.iter().any(|n| n.independent
                && n.pitch == Some(43)
                && n.interval.start == start
                && !n.tie_stop));
            assert!(rhythm.planned.iter().any(|n| n.pitch == Some(60)
                && n.interval.end == start + 30
                && n.tie_stop
                && !n.tie_start));
        }
        let ordinary = plan(&d, &t, &notes);
        assert_eq!(
            ordinary.source_voice_continuation_slots().len(),
            (2 * copies) as usize
        );
        emit(ordinary);
    }
}

#[test]
fn no_new_chain_for_a_boundary_release_or_unverified_duration() {
    let (d, t, mut notes) = input(&[(288, 96, 60, 0), (480, 96, 69, 0)]);
    for length in [96, 120] {
        notes.iter_mut().find(|n| n.midi == 60).unwrap().len = length;
        let rhythm = plan(&d, &t, &notes);
        assert!(rhythm.source_voice_continuation_slots().is_empty());
        emit(rhythm);
    }
}

#[test]
fn decoded_chord_cannot_lose_attacks_under_hand_pressure() {
    use crate::arrangement::{
        ArrangementMaterialDispositionKind::VisiblePitched, ArrangementProfile,
        arrange_piano_musicxml_with_profile,
    };
    let (data, time, notes) = input(&[
        (0, 384, 60, 0), (0, 384, 64, 0), (0, 384, 69, 0), (0, 384, 74, 0),
    ]);
    let mut rhythm = plan(&data, &time, &notes);
    assert!(!rhythm.preserves_attacks());
    let (xml, _, attacks) =
        build_musicxml("Synthetic", &notes, rhythm.metric.len(), &mut rhythm, None).unwrap();
    let result = arrange_piano_musicxml_with_profile(&xml, ArrangementProfile {
        rhythmic_courses: Some(&rhythm),
        preserve_reference: true,
        ..ArrangementProfile::default()
    });
    assert_eq!(attacks.len(), notes.len());
    for attack in attacks {
        assert!(result.stats.material_disposition_rows.iter().any(|row| {
            row.measure_ordinal == attack.measure_ordinal
                && row.raw_note_index == attack.raw_note_index
                && row.disposition == VisiblePitched
        }));
    }
}

#[test]
fn across_pulse_only_keys_still_held_continue_as_a_chord() {
    for shift in [0, 96] {
        let at = 72 + shift;
        let (data, time, mut notes) = input(&[
            (at, 24, 50, 0), (at, 48, 55, 0), (at, 48, 59, 0),
            (at, 24, 64, 0), (at + 24, 24, 64, 0), (at + 144, 24, 47, 0),
        ]);
        for note in &mut notes {
            note.staff = if note.pos == at + 24 { 1 } else { 2 };
        }
        let mut rhythm = plan(&data, &time, &notes);
        for source in notes.iter().filter(|n| n.pos == at) {
            let group = rhythm.planned.iter()
                .filter(|n| n.source == Some(source.source_ordinal)).collect::<Vec<_>>();
            assert_eq!(group[0].interval, at..at + 24);
            assert!(!group[0].tie_stop);
            if source.len == 24 {
                assert_eq!(group.len(), 1);
                assert!(!group[0].tie_start);
            } else {
                assert_eq!(group.len(), 2);
                assert!(group[0].tie_start && group[1].tie_stop && !group[1].tie_start);
                assert_eq!(group[1].interval, at + 24..at + 48);
            }
        }
        let (xml, _, attacks) =
            build_musicxml("Synthetic", &notes, rhythm.metric.len(), &mut rhythm, None).unwrap();
        assert_eq!(attacks.len(), notes.len());
        let arranged = crate::arrangement::arrange_piano_musicxml_with_profile(
            &xml, crate::arrangement::ArrangementProfile {
                rhythmic_courses: Some(&rhythm), preserve_reference: true,
                ..Default::default()
            },
        );
        arranged.stats.rhythmic_courses.as_ref().unwrap().validate_binding(&arranged.xml).unwrap();
    }
}

#[test]
fn a_wide_grip_ends_when_the_source_releases_the_outer_keys() {
    for shift in [0, 7] {
        let (data, time, mut notes) = input(&[
            (72, 24, 45 + shift, 0), (72, 48, 52 + shift, 0),
            (72, 24, 59 + shift, 0), (144, 24, 48 + shift, 0),
        ]);
        for note in &mut notes {
            note.staff = 2;
        }
        let rhythm = plan(&data, &time, &notes);
        for attack in notes.iter().filter(|n| n.pos == 72) {
            let ends = rhythm.planned.iter()
                .filter(|row| row.source == Some(attack.source_ordinal))
                .map(|row| row.interval.end).collect::<Vec<_>>();
            assert_eq!(ends.last(), Some(&(attack.pos + attack.len)));
        }
        let kept = rhythm.planned.iter().filter(|n| n.tie_stop && n.interval.start == 96)
            .map(|n| n.pitch.unwrap()).collect::<Vec<_>>();
        assert_eq!(kept, vec![i32::from(52 + shift)]);
        let _xml = emit(rhythm);
    }
}

#[test]
fn shared_release_before_a_gap_keeps_the_rest_in_both_orders() {
    for shift in [0, 5] {
        let (data, time, mut notes) = input(&[
            (48, 24, 60 + shift, 0), (48, 24, 67 + shift, 0),
            (120, 24, 64 + shift, 0),
        ]);
        for _ in 0..2 {
            notes.reverse();
            let rhythm = plan(&data, &time, &notes);
            for key in notes.iter().filter(|n| n.pos == 48) {
                let rows = rhythm.planned.iter().filter(|p| p.source == Some(key.source_ordinal))
                    .map(|p| p.interval.clone()).collect::<Vec<_>>();
                assert_eq!(rows, vec![48..72]);
            }
            let rests = rhythm.planned.iter()
                .filter(|p| p.source.is_none() && p.interval.start >= 72 && p.interval.end <= 120)
                .map(|p| p.interval.clone()).collect::<Vec<_>>();
            assert_eq!(rests, vec![72..96, 96..120]);
            let _ = emit(rhythm);
        }
    }
}

#[test]
fn simultaneous_equal_keys_keep_both_releases_and_all_partners() {
    for shift in [0, 7] {
        let (data, time, mut notes) = input(&[
            (48, 24, 63 + shift, 0), (48, 24, 67 + shift, 0),
            (48, 48, 67 + shift, 0), (48, 48, 58 + shift, 0),
            (72, 24, 72 + shift, 0), (96, 24, 67 + shift, 0),
        ]);
        for _ in 0..2 {
            notes.reverse();
            let rhythm = plan(&data, &time, &notes);
            for note in notes.iter().filter(|n| n.pos == 48) {
                let heads = rhythm.planned.iter().filter(|p| p.source == Some(note.source_ordinal))
                    .map(|p| (p.interval.clone(), p.independent)).collect::<Vec<_>>();
                assert_eq!(heads, vec![(48..48 + note.len, note.len == 48)]);
            }
            let _ = emit(rhythm);
        }
    }
}

#[test]
fn a_new_strike_before_release_excludes_the_two_chord_plan() {
    let (_, time, notes) = input(&[
        (0, 24, 64, 0), (0, 72, 64, 0), (24, 24, 64, 1),
    ]);
    let group = notes.iter().filter(|n| n.pos == 0).cloned().collect::<Vec<_>>();
    assert_eq!(unison_release_split(&group, 24, 384, &notes, &time), None);
}

#[test]
fn shared_release_requires_a_complete_metric_decomposition() {
    let (data, time, notes) = input(&[
        (0, 24, 60, 0), (0, 24, 65, 0), (144, 24, 61, 0),
    ]);
    let rhythm = plan(&data, &time, &notes);
    let rests = rhythm.planned.iter()
        .filter(|p| p.source.is_none() && p.interval.start >= 24 && p.interval.end <= 144)
        .map(|p| p.interval.clone()).collect::<Vec<_>>();
    assert_eq!(rests, vec![24..96, 96..144]);
    let _ = emit(rhythm);
    let bar = time.metric.measure(0).unwrap();
    let mut keys = [notes[0], notes[1]];
    let gap = |pair: &[MidiSeedNote; 2], next, beat| {
        shared_chord_gap(&[&pair[0], &pair[1]], next, &bar, beat)
    };
    for key in &mut keys { key.pos = 66; }
    assert!(gap(&keys, 99, 96).is_empty());
    for key in &mut keys { key.pos = 48; }
    assert_eq!(gap(&keys, 81, 96), vec![9]);
    assert!(gap(&keys, 81, 48).is_empty());
    keys[0].len = 12;
    assert!(gap(&keys, 81, 96).is_empty());
}

#[test]
fn same_key_uses_complete_lanes_even_with_a_held_partner() {
    for outside in [58, 76] {
        let (data, time, notes) = input(&[
            (0, 24, 62, 0), (0, 96, 62, 0),
            (24, 24, 63, 0), (24, 24, 67, 0), (24, 48, outside, 0),
            (24, 48, 67, 0), (48, 24, 72, 0), (72, 24, 67, 0),
        ]);
        for reverse in [false, true] {
            let mut rows = notes.to_vec();
            if reverse { rows.reverse(); }
            let rhythm = plan(&data, &time, &rows);
            for note in &rows {
                let bar = time.metric.ordinal_at(note.pos).unwrap();
                assert!(rhythm.bound_written_sections.contains(&(bar, note.staff)));
                let mut cursor = note.pos;
                let end = cursor + note.len;
                for part in rhythm.planned.iter().filter(|p| p.source == Some(note.source_ordinal)) {
                    assert_eq!(part.pitch, Some(note.midi));
                    assert_eq!(part.interval.start, cursor);
                    assert_eq!(part.tie_stop, cursor != note.pos);
                    cursor = part.interval.end;
                    assert_eq!(part.tie_start, cursor != end);
                }
                assert_eq!(cursor, end);
            }
            let voices = rhythm.planned.iter()
                .filter(|p| p.source.is_some() && p.interval.contains(&24))
                .map(|p| p.source_voice)
                .collect::<std::collections::BTreeSet<_>>();
            assert_eq!(voices.len(), 3);
            let _ = emit(rhythm);
        }
    }
}

#[test]
fn exact_unison_requires_evidence_for_the_whole_section() {
    let (data, time, notes) = input(&[
        (0, 24, 65, 0), (0, 48, 65, 0), (24, 24, 72, 0),
    ]);
    let rhythm = plan(&data, &time, &notes);
    assert!(bound_duration::plan_joint_sections(
        &notes, &time.metric, &rhythm.courses, None,
    ).is_err());
    let mut altered = notes.to_vec();
    altered.iter_mut().find(|n| n.midi == 72).unwrap().len += 24;
    assert!(bound_duration::plan_joint_sections(
        &altered, &time.metric, &rhythm.courses, Some(&time),
    ).is_err());
    let joint = bound_duration::plan_joint_sections(
        &notes, &time.metric, &rhythm.courses, Some(&time),
    ).unwrap();
    let mut changed = rhythm.planned.clone();
    changed.iter_mut().find(|p| p.source.is_some()).unwrap().interval.end += 1;
    assert!(bound_duration::verify_joint_sections(
        &joint, &changed, &time.metric, &rhythm.courses,
    ).is_err());
}

#[test]
fn filtered_restrike_cannot_authorize_a_longer_unison_chain() {
    let (_, time, mut notes) = input(&[
        (0, 144, 60, 0), (0, 48, 60, 0), (96, 24, 60, 1),
    ]);
    notes.retain(|n| n.pos != 96);
    let ordinary = MidiSeedRhythmicCourses::create_metric_presentations(
        &notes, &time.metric, None, false,
    ).unwrap();
    assert!(ordinary.bound_written_sections.is_empty());
    let result = bound_duration::plan_joint_sections(
        &notes, &time.metric, &ordinary.courses, Some(&time),
    );
    assert!(result.unwrap_err().to_string().contains("Filtered reattack"));
}

#[test]
fn staggered_sustained_chords_keep_their_own_releases() {
    let (data, time, notes) = input(&[
        (0, 72, 72, 0), (0, 72, 64, 0),
        (48, 48, 67, 1), (48, 48, 76, 1), (72, 24, 70, 0),
    ]);
    for reverse in [false, true] {
        let mut ordered = notes.clone();
        if reverse { ordered.reverse(); }
        let rhythm = plan(&data, &time, &ordered);
        let rows = bound_duration::plan_joint_sections(
            &ordered, &time.metric, &rhythm.courses, Some(&time),
        ).unwrap();
        assert_eq!(rows.len(), 1);
        for n in &ordered {
            let last = rhythm.planned.iter()
                .filter(|p| p.source == Some(n.source_ordinal))
                .map(|p| p.interval.end).max();
            assert_eq!(last, Some(n.pos + n.len));
        }
        let _ = emit(rhythm);
    }
}

#[test]
fn touching_chords_and_opposite_staves_do_not_request_joint_lanes() {
    for second in [48, 96] {
        let (data, time, notes) = input(&[
            (0, 48, 72, 0), (0, 48, 64, 0),
            (24, 48, 39, 1), (24, 48, 44, 1), (48, 24, 45, 1),
            (second, 48, 67, 0), (second, 48, 76, 0), (second + 24, 24, 70, 0),
        ]);
        let rhythm = plan(&data, &time, &notes);
        assert!(bound_duration::plan_joint_sections(
            &notes, &time.metric, &rhythm.courses, Some(&time),
        ).unwrap().is_empty());
    }
}

#[test]
fn occupied_primary_lane_still_separates_unison_stems() {
    let (data, time, notes) = input(&[
        (0, 96, 72, 0), (24, 24, 76, 0), (24, 24, 76, 1),
    ]);
    let rhythm = plan(&data, &time, &notes);
    let unisons = rhythm.planned.iter().filter(|p| p.pitch == Some(76)).collect::<Vec<_>>();
    assert_eq!(unisons.len(), 2);
    assert_ne!(unisons[0].source_voice, unisons[1].source_voice);
    assert_ne!(unisons[0].opposite_stem, unisons[1].opposite_stem);
    let _ = emit(rhythm);
}

#[test]
fn short_chord_tones_do_not_own_another_keys_tied_continuation() {
    for base in [36, 65] {
        let (data, time, notes) = input(&[
            (288, 48, base, 0), (288, 144, base + 4, 0), (288, 48, base + 7, 0),
            (336, 48, base + 7, 0), (432, 48, base + 4, 0),
        ]);
        let rhythm = plan(&data, &time, &notes);
        let mut voices = BTreeSet::new();
        for n in &notes {
            let parts = rhythm.planned.iter().filter(|p| p.source == Some(n.source_ordinal))
                .collect::<Vec<_>>();
            assert_eq!(parts[0].interval.start, n.pos);
            assert_eq!(parts.last().unwrap().interval.end, n.pos + n.len);
            assert!(!parts[0].tie_stop && !parts.last().unwrap().tie_start);
            if n.pos == 288 { voices.insert(parts[0].source_voice); }
            if n.len == 144 {
                assert!(parts.iter().any(|p| p.interval.start == 384 && p.tie_stop));
                assert!(parts.iter().all(|p| p.source_voice == parts[0].source_voice));
            }
        }
        assert_eq!(voices.len(), 2);
        let _ = emit(rhythm);
    }
}


#[test]
fn no_optional_chord_lane_without_original_time_evidence() {
    let (data, time, mut notes) = input(&[
        (288, 48, 71, 0), (288, 144, 75, 0), (288, 48, 80, 0),
    ]);
    let rhythm = plan(&data, &time, &notes);
    assert!(bound_duration::plan_joint_sections(
        &notes, &time.metric, &rhythm.courses, None,
    ).unwrap().is_empty());
    notes.iter_mut().find(|n| n.midi == 75).unwrap().len += 24;
    assert!(bound_duration::plan_joint_sections(
        &notes, &time.metric, &rhythm.courses, Some(&time),
    ).unwrap().is_empty());
}


#[test]
fn exact_rests_follow_the_last_released_key() {
    for mut events in [
        vec![(0, 24, 67, 0), (96, 24, 68, 0)],
        vec![(0, 24, 67, 0), (0, 48, 62, 0), (96, 24, 68, 0)],
        vec![(0, 96, 67, 0), (0, 48, 62, 0), (96, 24, 68, 0)],
    ] {
        for _ in 0..2 {
            events.reverse();
            let (data, time, notes) = input(&events);
            let rhythm = plan(&data, &time, &notes);
            for n in notes.iter().filter(|n| n.pos == 0) {
                let last = rhythm.planned.iter().filter(|p| p.source == Some(n.source_ordinal))
                    .map(|p| p.interval.end).max();
                assert_eq!(last, Some(n.pos + n.len));
            }
            let _ = emit(rhythm);
        }
    }
}

#[test]
fn overlapping_activity_does_not_cut_a_dotted_value_in_another_place() {
    for mut events in [
        vec![(0, 144, 63, 0), (24, 120, 72, 0), (144, 48, 69, 0)],
        vec![(0, 144, 63, 0), (24, 24, 72, 0), (144, 48, 69, 0)],
    ] {
        for _ in 0..2 {
            events.reverse();
            let (data, time, notes) = input(&events);
            let rhythm = plan(&data, &time, &notes);
            bound_duration::validate_partition(&notes, &rhythm.planned).unwrap();
            let held = rhythm.planned.iter().filter(|n| n.pitch == Some(63)).collect::<Vec<_>>();
            assert_eq!(held.len(), 1);
            assert_eq!(held[0].interval, 0..144);
            assert!(!held[0].tie_start && !held[0].tie_stop);
            let other = rhythm.planned.iter().filter(|n| n.pitch == Some(72)).collect::<Vec<_>>();
            assert_eq!(other[0].interval.start, 24);
            let other_end = notes.iter().find(|n| n.midi == 72).unwrap().len + 24;
            assert_eq!(other.last().unwrap().interval.end, other_end);
            assert_eq!(other.len(), if other_end > 96 { 2 } else { 1 });
            for n in rhythm.planned.iter().filter(|p| p.tie_stop || p.tie_start) {
                assert_eq!(n.interval.start / 96, (n.interval.end - 1) / 96);
            }
            let _ = emit(rhythm);
        }
    }
}

#[test]
fn split_wide_attack_cannot_bind_two_hand_choices_through_a_release() {
    for base in [31, 59, 67] {
        let mut events = [(0, 24, base, 0), (0, 48, base + 5, 0),
            (0, 48, base + 9, 0), (0, 24, base + 16, 0), (24, 24, base + 2, 0)];
        for _ in 0..2 {
            events.reverse();
            let (data, time, notes) = input(&events);
            let rhythm = plan(&data, &time, &notes);
            bound_duration::validate_partition(&notes, &rhythm.planned).unwrap();
            let tones = rhythm.planned.iter().filter(|n| n.pitch.is_some()).collect::<Vec<_>>();
            assert_eq!(tones.len(), events.len());
            assert!(tones.iter().all(|n| !n.tie_start && !n.tie_stop));
            assert!(tones.iter().any(|n| n.independent));
            let _ = emit(rhythm);
        }
    }
}

#[test]
fn octave_or_released_chord_does_not_consume_a_spare_course() {
    for (width, next) in [(12, 24), (15, 48)] {
        let (data, time, notes) = input(&[
            (0, 24, 62, 0), (0, 48, 62 + width, 0), (next, 24, 68, 0),
        ]);
        let rhythm = plan(&data, &time, &notes);
        let joint = bound_duration::plan_joint_sections(&notes, &time.metric, &rhythm.courses, Some(&time)).unwrap();
        assert!(joint.is_empty());
        bound_duration::validate_partition(&notes, &rhythm.planned).unwrap();
        let _ = emit(rhythm);
    }
}

#[path = "voice_places.rs"]
mod voice_places;
