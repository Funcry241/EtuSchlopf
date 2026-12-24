use super::*;
use super::super::tonal_spelling::SeedPitchPlan;
use crate::midi_seed::{
    midi_seed_solver_profiles, midi_to_musicxml_seed_with_profile_and_hotspots,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

type Attack = (u8, i64, i64);

struct Input(PathBuf);
impl Drop for Input {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn emitted(attacks: &[Attack]) -> (String, MidiSeedRhythmicCourses) {
    let (xml, stats) = emitted_in_meter(attacks, 4);
    (xml, stats.rhythmic_courses)
}

pub(crate) fn emitted_in_meter(
    attacks: &[Attack],
    meter: impl std::fmt::Display,
) -> (String, crate::midi_seed::MidiSeedStats) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let temp = Input(std::env::temp_dir().join(format!(
        "written-rest-role-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )));
    std::fs::create_dir_all(&temp.0).unwrap();
    let path = temp.0.join("voices.mid");
    let mut track = Vec::new();
    let mut map = Vec::new();
    for (id, &(pitch, start, duration)) in attacks.iter().enumerate() {
        track.extend([1, 144, pitch, 88, 1, 128, pitch, 0]);
        let tick = 2 * id + 1;
        if duration == 0 {
            let host = start;
            map.push(format!("{tick}\tv2 grace {id} 0 {pitch} {host}"));
        } else {
            map.push(format!("{tick}\tv2 note {id} 0 {pitch} {start} {duration}"));
        }
    }
    track.extend([0, 255, 47, 0]);
    let mut midi = b"MThd\0\0\0\x06\0\0\0\x01\0\x60MTrk".to_vec();
    midi.extend(u32::try_from(track.len()).unwrap().to_be_bytes());
    midi.extend(track);
    std::fs::write(&path, &midi).unwrap();
    std::fs::write(
        path.with_extension("notation-time"),
        format!(
            "ETUSCHLOPF-NOTATION-TIME-V1\nmidi-sha256 {}\nkey midi\n0\tv2 meter {meter} pickup 0\n{}\n",
            crate::sha256::hex(&midi),
            map.join("\n")
        ),
    )
    .unwrap();
    let (xml, stats) = midi_to_musicxml_seed_with_profile_and_hotspots(
        &path,
        "Written voices",
        midi_seed_solver_profiles()[0].clone(),
        None,
    )
    .unwrap();
    (xml, stats)
}

const MOTIF: [Attack; 3] = [(35, 0, 144), (45, 0, 48), (47, 72, 72)];

// The held countervoice tests graph recognition over sustained and scaled
// intervals. The second score exercises the carried-forward binding class
// with a fresh simultaneous notehead.
const PRINTABLE: [Attack; 5] = [
    (38, 0, 96),
    (45, 96, 96),
    (52, 24, 72),
    (55, 120, 72),
    (76, 0, 192),
];

pub(crate) fn printable_interior_role_fixture() -> (
    String,
    crate::arrangement::InteriorRoleEpoch,
    Range<usize>,
) {
    interior_role_fixture_for_attacks(&PRINTABLE)
}

pub(crate) fn interior_role_fixture_for_attacks(
    attacks: &[(u8, i64, i64)],
) -> (String, crate::arrangement::InteriorRoleEpoch, Range<usize>) {
    let (xml, stats) = emitted_in_meter(attacks, 2);
    let seed = stats.rhythmic_courses;
    let root = seed.interior_roles[0].flanks_and_rest[0][1];
    let span = seed.occurrences.iter().find(|row| row.creation == root).unwrap().bytes.clone();
    let note = roxmltree::Document::parse(&xml[span.clone()]).unwrap().root_element().range();
    let pause = span.start + note.start..span.start + note.end;
    let received = crate::arrangement::OwnedRhythmicContinuation::receive_test_seed(&seed, &xml)
        .unwrap();
    let roles = received.interior_role_epoch(&xml).unwrap();
    assert!(roles.rest_read_set(&xml).unwrap().contains_note(pause.start, pause.end));
    (xml, roles, pause)
}

fn planned_signatures(
    seed: &MidiSeedRhythmicCourses,
) -> Vec<(usize, Range<i64>, usize, WrittenRole, usize)> {
    let mut result = Vec::new();
    for group in plan(seed) {
        for &[left, pause, right] in group.pause_slots() {
            let left = &seed.planned[left];
            let rest = &seed.planned[pause];
            let right = &seed.planned[right];
            assert_eq!(left.course, rest.course);
            assert_eq!(rest.course, right.course);
            assert_eq!(left.interval.end, rest.interval.start);
            assert_eq!(rest.interval.end, right.interval.start);
            let role = group.role_of(rest);
            assert_eq!(group.role_of(left), role);
            assert_eq!(group.role_of(right), role);
            result.push((
                left.source.unwrap(),
                rest.interval.clone(),
                right.source.unwrap(),
                role,
                written_voice(rest, &group),
            ));
        }
    }
    result
}

fn signatures(roles: &[BoundInteriorRole]) -> Vec<(usize, Range<i64>, usize, WrittenRole, usize)> {
    let mut result = Vec::new();
    for group in roles {
        for triple in &group.flanks_and_rest {
            let [left, pause, right] =
                triple.map(|root| group.members.iter().find(|r| r.root == root).unwrap());
            assert!(pause.source.is_none() && pause.pitch.is_none());
            assert_eq!(pause.course, left.course);
            assert_eq!(pause.course, right.course);
            assert_eq!(left.interval.end, pause.interval.start);
            assert_eq!(pause.interval.end, right.interval.start);
            assert_eq!((left.role, right.role), (pause.role, pause.role));
            assert_eq!(
                (left.written_voice, right.written_voice),
                (pause.written_voice, pause.written_voice)
            );
            result.push((
                left.source.unwrap(),
                pause.interval.clone(),
                right.source.unwrap(),
                pause.role,
                pause.written_voice,
            ));
        }
    }
    result
}

#[test]
fn unrelated_third_lane_with_cursor_fill_preserves_the_bound_occurrences() {
    let (_, base) = emitted(&MOTIF);
    let expected = planned_signatures(&base);
    assert_eq!(expected.len(), 1);
    assert_eq!(
        (&expected[0].1, expected[0].3),
        (&(48..72), WrittenRole::Upper)
    );
    let mut independent = MOTIF.to_vec();
    independent.extend([(34, 240, 96), (41, 240, 48), (46, 240, 24)]);
    let (_, extra) = emitted(&independent);
    let staff = plan(&base)[0].staff_number();
    let course = extra.courses.iter().find(|c| c.staff == staff).unwrap();
    let lanes = extra
        .planned
        .iter()
        .filter(|r| r.course == course.creation)
        .map(|r| lane(r, staff).1)
        .collect::<BTreeSet<_>>();
    assert_eq!(lanes.len(), 3);
    assert_eq!(planned_signatures(&extra), expected);
}

#[test]
fn third_lane_touching_a_flank_opens_the_entire_group() {
    let mut connected = MOTIF.to_vec();
    connected.push((40, 24, 72));
    let (_, seed) = emitted(&connected);
    assert!(plan(&seed).is_empty());
    assert!(seed.interior_roles.is_empty());
}

#[test]
fn a_third_vocal_carrier_only_inside_the_pause_is_also_coupled() {
    // The lane allocator may normally reuse a silent written lane. Exercise a
    // different permitted cursor partition directly at the same selector.
    let (_, mut plan_state) = emitted(&MOTIF);
    let group = plan(&plan_state).remove(0);
    let pause_slot = group.pause_slots()[0][1];
    let mut extra = plan_state.planned[pause_slot].clone();
    extra.source_voice = Some(11);
    let source = plan_state.sources.len();
    extra.source = Some(source);
    extra.pitch = Some(41);
    let staff = group.staff_number();
    plan_state.sources.push(crate::midi_seed::MidiSeedNote {
        source_ordinal: source,
        pos: 48,
        len: 24,
        midi: 41,
        staff,
    });
    let mut preceding = plan_state.planned[pause_slot].clone();
    preceding.source_voice = extra.source_voice;
    preceding.interval = 0..48;
    let mut following = preceding.clone();
    following.interval = 72..384;
    plan_state.planned.extend([preceding, extra, following]);
    assert!(plan(&plan_state).is_empty());
}

#[test]
fn transposition_time_scaling_translation_and_lane_renaming_preserve_rank() {
    for (transpose, shift, scale) in [(0, 0, 1), (2, 24, 1), (1, 0, 2)] {
        let input = MOTIF
            .map(|(pitch, start, len)| (pitch + transpose, start * scale + shift, len * scale));
        let (_, mut seed) = emitted(&input);
        let actual = planned_signatures(&seed);
        assert_eq!(actual.len(), 1);
        assert_eq!(actual[0].1, shift + 48 * scale..shift + 72 * scale);
        assert_eq!(actual[0].3, WrittenRole::Upper);
        for row in &mut seed.planned {
            if row.source_voice.is_some() {
                row.source_voice = Some(29);
            }
        }
        let proposals = plan(&seed);
        assert_eq!(proposals.len(), 1);
        assert_eq!(proposals[0].upper.1, 29);
    }
}

#[test]
fn role_roots_follow_the_selected_master_and_the_original_render_fork() {
    use crate::arrangement::OwnedRhythmicContinuation;
    use crate::master_state_identity::tests::{
        permitted_exact_receipt_for_tests, synthetic_genesis_for_tests,
    };
    use crate::master_state_identity::{MasterLineage, RenderTransitionReceipts};
    use crate::structural_write_authority::{
        MasterAdoptedState, RenderSinkKind, RenderSovereignState,
    };
    use std::sync::Arc;

    let mut attacks = PRINTABLE.to_vec();
    attacks.push((52, 240, 48));
    let (xml, stats) = emitted_in_meter(&attacks, 2);
    let seed = stats.rhythmic_courses;
    let expected = &seed.interior_roles[0].flanks_and_rest;
    let owned = OwnedRhythmicContinuation::receive_test_seed(&seed, &xml).unwrap();
    let mut master = MasterAdoptedState::adopt_genesis_state(
        xml.clone(),
        MasterLineage::lineage_from_genesis(synthetic_genesis_for_tests(&xml)),
    );
    master.observe_selected_custody("Synthetic", Some(Arc::new(owned)), None);
    let selected = master.selected_interior_roles().unwrap();
    assert_eq!(
        &selected.live_triples(),
        expected,
        "{:?}",
        selected.first_open()
    );

    let folder =
        Input(std::env::temp_dir().join(format!("inner-role-fork-{}", std::process::id())));
    std::fs::create_dir_all(&folder.0).unwrap();
    let path = folder.0.join("notation.musicxml");
    let mut state = RenderSovereignState::begin_project_render(&path, &master);
    assert_eq!(
        &state.observed_inner_roles().unwrap().live_triples(),
        expected
    );
    let root = state.initial_trial_root(true);
    let independent = seed
        .occurrences
        .iter()
        .find(|row| row.source == Some(PRINTABLE.len()))
        .unwrap();
    let pitch = xml[independent.bytes.clone()]
        .find("<step>E</step>")
        .unwrap()
        + independent.bytes.start
        + "<step>".len();
    let mut changed = xml.clone();
    changed.replace_range(pitch..pitch + 1, "F");
    let mut receipts = RenderTransitionReceipts::new();
    receipts.push_exact(Some(permitted_exact_receipt_for_tests(&xml, &changed)));
    state
        .adopt_transition(
            root,
            &changed,
            receipts,
            RenderSinkKind::PrunedPdfTrial,
            |artifact, _, post| (std::fs::write(artifact, post), None),
        )
        .unwrap();
    let committed = state.observed_inner_roles().unwrap();
    assert_eq!(committed.source(), state.document().unwrap());
    assert_eq!(
        &committed.live_triples(),
        expected,
        "{:?}",
        committed.first_open()
    );

    let (second_xml, stats) = emitted_in_meter(&attacks, 2);
    let second_seed = stats.rhythmic_courses;
    assert_eq!(xml, second_xml);
    assert_ne!(&second_seed.interior_roles[0].flanks_and_rest, expected);
}

#[test]
fn an_executed_identical_splice_opens_the_group_and_remains_open() {
    use crate::arrangement::OwnedRhythmicContinuation;
    let (xml, stats) = emitted_in_meter(&PRINTABLE, 2);
    let seed = stats.rhythmic_courses;
    let root = seed.interior_roles[0].flanks_and_rest[0][1];
    let emitted = seed
        .occurrences
        .iter()
        .find(|o| o.creation == root)
        .unwrap();
    let location = xml[emitted.bytes.clone()].find("<rest").unwrap() + emitted.bytes.start;
    let end = location + "<rest/>".len();
    assert_eq!(&xml[location..end], "<rest/>");
    let owned = OwnedRhythmicContinuation::receive_test_seed(&seed, &xml).unwrap();
    let mut epoch = owned.interior_role_epoch(&xml).unwrap();
    let mut executed = xml.clone();
    executed.replace_range(location..end, &xml[location..end]);
    epoch
        .carry_operations(
            &xml,
            &executed,
            &[(location..end, &xml[location..end])],
            "writer",
        )
        .unwrap();
    assert!(epoch.live_triples().is_empty());
    let reason = epoch.first_open().unwrap().to_owned();
    epoch
        .carry_operations(&executed, &xml, &[], "later")
        .unwrap();
    assert_eq!(epoch.first_open(), Some(reason.as_str()));
}

#[test]
fn tied_fragments_extend_the_group_across_the_written_boundary() {
    let rows = [(34, 264, 240), (45, 264, 48), (47, 336, 168)];
    let (_, mut seed) = emitted(&rows);
    assert_eq!(planned_signatures(&seed)[0].1, 312..336);
    let carried = seed
        .planned
        .iter_mut()
        .find(|r| r.interval.start == 384 && r.pitch == Some(34))
        .unwrap();
    assert!(carried.tie_stop);
    carried.pitch = Some(61);
    assert!(plan(&seed).is_empty());
}

#[test]
fn a_crossing_invalid_chord_or_missing_cursor_keeps_its_group_open() {
    for variant in 0..3 {
        let (_, mut seed) = emitted(&MOTIF);
        let index = plan(&seed)[0].pause_slots()[0][1];
        match variant {
            0 => seed.planned[index + 1].pitch = Some(i32::from(MOTIF[0].0) - 1),
            1 => seed.planned[index - 1].chord = true,
            _ => seed.planned[index - 1].interval.end -= 1,
        }
        assert!(plan(&seed).is_empty());
    }
}

#[test]
fn duplication_preserves_each_group_and_a_disconnected_crossing_is_local() {
    let mut doubled = MOTIF.to_vec();
    doubled.extend(MOTIF.map(|(pitch, start, len)| (pitch + 1, start + 192, len)));
    let (_, mut seed) = emitted(&doubled);
    let summary = planned_signatures(&seed);
    assert_eq!(summary.len(), 2);
    assert_eq!((&summary[0].1, &summary[1].1), (&(48..72), &(240..264)));
    let last = seed
        .planned
        .iter_mut()
        .find(|r| r.source == Some(5))
        .unwrap();
    last.pitch = Some(30);
    let groups = plan(&seed);
    assert_eq!(groups.len(), 1);
    let rest = groups[0].pauses[0][1];
    assert_eq!(seed.planned[rest].interval, 48..72);
}

#[test]
fn removal_and_identical_recreation_leave_the_original_group_open() {
    use crate::arrangement::OwnedRhythmicContinuation;
    let (xml, stats) = emitted_in_meter(&PRINTABLE, 2);
    let seed = stats.rhythmic_courses;
    let rest = seed.interior_roles[0].flanks_and_rest[0][1];
    let span = seed
        .occurrences
        .iter()
        .find(|event| event.creation == rest)
        .unwrap()
        .bytes
        .clone();
    let source = OwnedRhythmicContinuation::receive_test_seed(&seed, &xml).unwrap();
    let mut state = source.interior_role_epoch(&xml).unwrap();
    let mut removed = xml.clone();
    removed.replace_range(span.clone(), "");
    state
        .carry_operations(&xml, &removed, &[(span.clone(), "")], "remove")
        .unwrap();
    assert!(state.live_triples().is_empty());
    let at = span.start;
    state
        .carry_operations(&removed, &xml, &[(at..at, &xml[span])], "recreate")
        .unwrap();
    assert_eq!(state.source(), xml);
    assert!(state.live_triples().is_empty());
    assert!(state.first_open().unwrap().starts_with("remove"));
}

#[test]
fn ir16_reads_the_original_rest_and_a_row30_display_write_opens_it() {
    use crate::arrangement::OwnedRhythmicContinuation;
    use crate::master_state_identity::ssc_exact_edit_spans;
    use crate::structural_write_authority::apply_final_rest_glyph_height_authorized;

    let (xml, stats) = emitted_in_meter(&PRINTABLE, 2);
    let seed = stats.rhythmic_courses;
    let owned = OwnedRhythmicContinuation::receive_test_seed(&seed, &xml).unwrap();
    let mut epoch = owned.interior_role_epoch(&xml).unwrap();
    let [left, pause, right] = seed.interior_roles[0].flanks_and_rest[0].map(|root| {
        let emitted = &seed
            .occurrences
            .iter()
            .find(|row| row.creation == root)
            .unwrap()
            .bytes;
        let fragment = roxmltree::Document::parse(&xml[emitted.clone()]).unwrap();
        let note = fragment.root_element();
        assert!(note.has_tag_name("note"));
        let local = note.range();
        emitted.start + local.start..emitted.start + local.end
    });
    let protected = epoch.rest_read_set(&xml).unwrap();
    assert!(protected.contains_note(pause.start, pause.end));
    assert!(!protected.contains_note(left.start, left.end));
    assert!(!protected.contains_note(right.start, right.end));
    assert!(!protected.contains_note(pause.start + 1, pause.end));
    assert!(epoch.rest_read_set(&format!("{xml}\n")).is_err());

    let rest = &xml[pause.clone()];
    let displayed = rest.replacen(
        "<rest/>",
        "<rest><display-step>B</display-step><display-octave>3</display-octave></rest>",
        1,
    );
    assert_ne!(displayed, rest);
    let (post, receipt) =
        apply_final_rest_glyph_height_authorized(&xml, vec![(pause.start, pause.end, displayed)]);
    let post = post.expect("the actual display-placement owner accepts the edit");
    let receipt = receipt.expect("the actual owner issues its row-30 receipt");
    let edits: Vec<_> = ssc_exact_edit_spans(&receipt)
        .into_iter()
        .map(|(start, end, replacement)| (start..end, replacement))
        .collect();
    assert_eq!(edits.len(), 1);
    assert_eq!(edits[0].0, pause);
    epoch
        .carry_operations(&xml, &post, &edits, "rest display placement")
        .unwrap();
    assert!(epoch.live_triples().is_empty());
    assert!(
        !epoch
            .rest_read_set(&post)
            .unwrap()
            .contains_note(pause.start, pause.end)
    );
}

#[test]
fn a_tie_may_fill_an_external_cursor_only_for_its_complete_interval() {
    // An original note crosses the bar line while the other written voice
    // starts its next attack later. Only complete coverage permits reuse.
    let (_, mut state) = emitted(&[(34, 264, 240), (45, 264, 48), (47, 336, 168)]);
    let groups = plan(&state);
    assert_eq!(groups.len(), 1);
    let group = &groups[0];
    let continuation = group
        .slots
        .iter()
        .copied()
        .filter(|&slot| {
            let row = &state.planned[slot];
            row.tie_stop && lane(row, group.staff) != group.upper
        })
        .max_by_key(|&slot| state.planned[slot].interval.end)
        .unwrap();
    let original_end = state.planned[continuation].interval.end;
    let end = original_end + 24;
    state.planned[continuation].interval.end = end;
    let source = state.planned[continuation].source.unwrap();
    state.sources[source].len += 24;
    for row in &mut state.planned {
        if row.source.is_none()
            && lane(row, group.staff) != group.upper
            && row.interval.start == original_end
        {
            row.interval.start = end;
        }
    }
    let cursor_slot = state
        .planned
        .iter()
        .position(|row| {
            row.source.is_none()
                && lane(row, group.staff) == group.upper
                && row.interval.start == original_end
        })
        .unwrap_or_else(|| {
            let mut cursor = state.planned[group.pauses[0][1]].clone();
            cursor.interval = original_end..end + 72;
            let slot = state.planned.len();
            state.planned.push(cursor);
            slot
        });
    state.planned[cursor_slot].interval = original_end..end + 72;
    assert!(accompanying_cursor_voices(&state, group).is_none());
    assert!(admitted_presentation(&state, SeedPitchPlan::base(None), &mut String::new())
            .unwrap()
            .0
            .is_empty());
    state.planned[cursor_slot].interval.end = end;
    assert!(
        accompanying_cursor_voices(&state, group).is_some(),
        "group={:?}; rows={:?}",
        group.slots,
        state.planned
    );
    state.planned[cursor_slot].interval = end..end + 72;
    assert!(accompanying_cursor_voices(&state, group).is_some());
}

#[test]
fn an_opening_companion_moves_only_with_free_bass_room_for_the_complete_beat() {
    use crate::arrangement::{OpeningCourseNote, opening_accompaniment_staff_moves};
    use crate::clef_readability_observation::observe_written_pitch;
    let note = |slot, staff, voice, start, duration, midi, step, octave, independent, tie_stop| {
        OpeningCourseNote {
            slot,
            staff,
            voice,
            start,
            duration,
            midi: Some(midi),
            pitch: observe_written_pitch(step, octave),
            independent,
            chord: false,
            tied: tie_stop,
            tie_stop,
        }
    };
    let mut notes = vec![
        note(0, 1, "1", 0, 96, 72, "C", 5, false, true),
        note(1, 1, "3", 0, 48, 50, "D", 3, true, false),
        note(2, 1, "3", 48, 48, 52, "E", 3, true, false),
        note(3, 2, "2", 0, 96, 36, "C", 2, false, false),
    ];
    let expected = [1, 2].into_iter().collect::<BTreeSet<_>>();
    assert_eq!(opening_accompaniment_staff_moves(&notes, 96), expected);
    notes[3].voice = "3";
    assert!(opening_accompaniment_staff_moves(&notes, 96).is_empty());
    notes[3].start = 96;
    assert_eq!(opening_accompaniment_staff_moves(&notes, 96), expected);
    notes[2].duration = 24;
    assert!(opening_accompaniment_staff_moves(&notes, 96).is_empty());
}

#[test]
fn an_opening_companion_stays_above_when_one_tone_would_need_more_ledger_lines() {
    use crate::arrangement::{OpeningCourseNote, opening_accompaniment_staff_moves};
    use crate::clef_readability_observation::observe_written_pitch;
    let moves = |tones: [(i32, &str, i64); 4]| {
        let note = |slot, staff, voice, start, duration, (midi, step, octave), melody: bool, chord| {
            OpeningCourseNote {
                slot,
                staff,
                voice,
                start,
                duration,
                midi: Some(midi),
                pitch: observe_written_pitch(step, octave),
                independent: staff == 1 && !melody,
                chord,
                tied: melody,
                tie_stop: melody,
            }
        };
        opening_accompaniment_staff_moves(
            &[
                note(0, 1, "1", 0, 96, (72, "C", 5), true, false),
                note(1, 1, "3", 0, 48, tones[0], false, false),
                note(2, 1, "3", 0, 48, tones[1], false, true),
                note(3, 1, "3", 48, 48, tones[2], false, false),
                note(4, 1, "3", 48, 48, tones[3], false, true),
                note(5, 2, "2", 0, 96, (36, "C", 2), false, false),
            ],
            96,
        )
    };
    let all = [1, 2, 3, 4].into_iter().collect::<BTreeSet<_>>();
    let (f, g, a, c) = ((53, "F", 3), (55, "G", 3), (57, "A", 3), (60, "C", 4));
    assert_eq!(moves([f, a, g, a]), all);
    // C4 needs one ledger line on either staff and does not forbid the transfer.
    assert_eq!(moves([f, a, g, c]), all);
    // D4 hangs below the upper staff without one. The sum would still favour the lower staff.
    assert!(moves([f, a, g, (62, "D", 4)]).is_empty());
    assert!(moves([(62, "D", 4), a, f, g]).is_empty());
}

#[test]
fn adjacent_sounding_fragments_transfer_one_whole_external_cursor() {
    let (_, mut seed) = emitted(&[(35, 0, 192), (48, 48, 24), (50, 96, 72)]);
    let mut group = plan(&seed).remove(0);
    let original = accompanying_cursor_voices(&seed, &group).unwrap();
    let (&cursor, &target) = original.iter().next().expect("existing opening cursor");
    let span = seed.planned[cursor].interval.clone();
    let lower = group
        .slots
        .iter()
        .copied()
        .find(|&i| {
            let row = &seed.planned[i];
            row.pitch.is_some()
                && row.interval.start <= span.start
                && row.interval.end >= span.end
                && lane(row, group.staff) != lane(&seed.planned[cursor], group.staff)
        })
        .unwrap();
    let middle = span.start + (span.end - span.start) / 2;
    assert!(span.start < middle && middle < span.end);
    let mut second = seed.planned[lower].clone();
    second.interval.start = middle;
    second.tie_stop = true;
    seed.planned[lower].interval.end = middle;
    seed.planned[lower].tie_start = true;
    let later = seed.planned.len();
    seed.planned.push(second);
    group.slots.push(later);
    group.cursor_voices = accompanying_cursor_voices(&seed, &group).expect("jointly complete");
    assert_eq!(group.cursor_voices.get(&cursor), Some(&target));
    assert_eq!(
        presentation_voices(&seed, std::slice::from_ref(&group)).unwrap()[&cursor],
        target
    );
    assert_eq!(seed.planned[cursor].interval, span);
    group.slots.reverse();
    assert_eq!(accompanying_cursor_voices(&seed, &group).unwrap(), original);
    seed.planned[later].interval.start += 1;
    assert!(accompanying_cursor_voices(&seed, &group).is_none(), "gap");
    seed.planned[later].interval.start -= 2;
    assert!(
        accompanying_cursor_voices(&seed, &group).is_none(),
        "double occupancy"
    );
}

#[test]
fn incompatible_cursor_claims_withdraw_the_coupled_groups_only() {
    let mut motifs = MOTIF.to_vec();
    for offset in [384, 768] {
        motifs.extend(MOTIF.map(|(pitch, start, length)| (pitch, start + offset, length)));
    }
    let (_, seed) = emitted(&motifs);
    let mut groups = plan(&seed);
    assert_eq!(groups.len(), 3);
    let independent = groups[2].slots.clone();
    let shared = seed
        .planned
        .iter()
        .enumerate()
        .find_map(|(slot, row)| {
            (row.source.is_none() && groups.iter().all(|group| !group.slots.contains(&slot)))
                .then_some(slot)
        })
        .expect("independent silent occurrence");
    groups[0].cursor_voices.insert(shared, 2);
    groups[1].cursor_voices.insert(shared, 4);
    let mut report = String::new();
    retain_compatible_claims(&seed, &mut groups, &mut report);
    assert_eq!(report.matches("reason=ClaimConflict").count(), 2);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].slots, independent);
}

#[test]
fn a_group_without_a_geometry_proof_gets_one_outcome_and_no_voice_change() {
    let mut attacks = MOTIF.to_vec();
    attacks.extend(MOTIF.map(|(pitch, start, duration)| (pitch, start + 384, duration)));
    let (_, seed) = emitted(&attacks);
    let mut report = String::new();
    let (bound, presentation) =
        admitted_presentation_with(&seed, SeedPitchPlan::base(None), &mut report, |group, _| {
            (seed.planned[group.pauses[0][1]].interval.start >= 384)
                .then_some(())
                .ok_or(NativeGeometryGap::NativeEngravingUnbound)
        })
        .unwrap();

    assert_eq!(bound.len(), 1);
    assert!(presentation.keys().all(|&slot| seed.planned[slot].interval.start >= 384));
    let outcomes = report
        .lines()
        .filter(|line| line.starts_with("WrittenRoleGroup:"))
        .collect::<Vec<_>>();
    assert_eq!(outcomes.len(), 2);
    assert!(outcomes.iter().any(|line| {
        line.contains("measures={1}")
            && line.contains("outcome=not_admitted; reason=NoProof; detail=kein Nachweis")
    }));
    assert!(outcomes.iter().any(|line| {
        line.contains("measures={2}") && line.contains("outcome=bound; changed=true")
    }));
}

#[test]
fn overlap_in_a_pause_lane_is_reported_as_missing_lane_coverage() {
    let (_, mut seed) = emitted(&MOTIF);
    let group = plan(&seed).remove(0);
    let [_, pause, right] = group.pauses[0];
    let mut extra_cursor = seed.planned[pause].clone();
    let start = seed.planned[right].interval.start + 1;
    extra_cursor.interval = start..start + 1;
    seed.planned.push(extra_cursor);

    let mut report = String::new();
    assert!(role_plan(&seed, &mut report).is_empty());
    assert_eq!(report.matches("WrittenRoleGroup:").count(), 1);
    assert!(report.contains("reason=LaneCoverage"));
}

#[test]
fn seed_retains_the_baseline_binding_class_and_leaves_new_proposals_unchanged() {
    let (_, held) = emitted(&MOTIF);
    assert_eq!(planned_signatures(&held).len(), 1);
    assert!(held.interior_roles.is_empty());
    assert!(held.presentation_voices.is_empty());
    let (_, stats) = emitted_in_meter(&PRINTABLE, 2);
    let printable = stats.rhythmic_courses;
    let first = signatures(&printable.interior_roles);
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].1, 96..120);
    assert_eq!(first[0].3, WrittenRole::Upper);
    assert_eq!(first[0].4, 2);
    let mut twice = PRINTABLE.to_vec();
    twice.extend(PRINTABLE.map(|(pitch, start, len)| (pitch, start + 192, len)));
    let (_, stats) = emitted_in_meter(&twice, 2);
    let doubled = stats.rhythmic_courses;
    let rows = signatures(&doubled.interior_roles);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0], first[0]);
    assert_eq!(rows[1].1, 288..312);
    assert_eq!((rows[1].3, rows[1].4), (WrittenRole::Upper, 2));
}

#[test]
fn a_rest_linked_isolated_note_preserves_the_baseline_binding() {
    let (_, stats) = emitted_in_meter(&PRINTABLE, 2);
    let mut seed = stats.rhythmic_courses;
    let original = plan(&seed).remove(0);
    let pause_slot = original.pauses[0][1];
    let counter_slot = original
        .slots
        .iter()
        .copied()
        .find(|&slot| seed.planned[slot].interval == (96..192))
        .unwrap();
    let counter_voice = seed.planned[counter_slot].source_voice;
    let counter_source = seed.planned[counter_slot].source.unwrap();
    seed.planned[counter_slot].interval.end = 120;
    seed.sources
        .iter_mut()
        .find(|source| source.source_ordinal == counter_source)
        .unwrap()
        .len = 24;

    let next_source = seed.sources.len();
    let next_note = crate::midi_seed::MidiSeedNote {
        source_ordinal: next_source,
        pos: 120,
        len: 48,
        midi: 45,
        staff: 2,
    };
    seed.sources.push(next_note);
    let mut next_counter = seed.planned[counter_slot].clone();
    next_counter.interval = 120..168;
    next_counter.source = Some(next_source);
    let mut tail_rest = seed.planned[pause_slot].clone();
    tail_rest.interval = 168..192;
    tail_rest.source_voice = counter_voice;
    seed.planned.extend([next_counter, tail_rest]);

    let groups = plan(&seed);
    assert_eq!(groups.len(), 1);
    let group = &groups[0];
    let components = graph::classify(group.slots.iter().filter_map(|&slot| {
        let row = &seed.planned[slot];
        Some((row.source?, row.interval.clone(), row.pitch?))
    }));
    assert!(components.iter().any(|component| {
        component.outcome == Outcome::Isolated && component.members == [(counter_source, false)]
    }));
    assert!(group.baseline_orientation);

    let mut report = String::new();
    let (bound, presentation) = admitted_presentation(
        &seed, SeedPitchPlan::base(None), &mut report,
    ).unwrap();
    assert_eq!(bound.len(), 1, "{report}");
    assert_eq!(
        presentation[&pause_slot],
        written_voice(&seed.planned[pause_slot], group)
    );
    assert_eq!(report.matches("outcome=bound").count(), 1, "{report}");
}

#[test]
fn seed_ownership_accepts_a_rest_with_a_display_pitch() {
    let (mut xml, stats) = emitted_in_meter(&PRINTABLE, 2);
    let mut seed = stats.rhythmic_courses;
    let root = seed.interior_roles[0].flanks_and_rest[0][1];
    let index = seed
        .occurrences
        .iter()
        .position(|row| row.creation == root)
        .unwrap();
    let bytes = &seed.occurrences[index].bytes;
    let empty = "<rest/>";
    let explicit = "<rest><display-step>A</display-step><display-octave>3</display-octave></rest>";
    let start = bytes.start + xml[bytes.clone()].find(empty).unwrap();
    xml.replace_range(start..start + empty.len(), explicit);
    let added = explicit.len() - empty.len();
    seed.occurrences[index].bytes.end += added;
    for later in &mut seed.occurrences[index + 1..] {
        later.bytes.start += added;
        later.bytes.end += added;
    }
    seed.validate_occurrences(&xml).unwrap();
    let bytes = &seed.occurrences[index].bytes;
    let voice = bytes.start + xml[bytes.clone()].find("<voice>2").unwrap() + "<voice>".len();
    xml.replace_range(voice..voice + 1, "4");
    assert!(seed.validate_occurrences(&xml).is_err());
}

#[test]
fn synthetic_beat_boundary_inventory_covers_the_whole_seed_measure() {
    let attacks = [
        (36, 0, 384),
        (65, 0, 96),
        (76, 0, 96),
        (65, 96, 96),
        (76, 96, 96),
        (76, 192, 96),
        (65, 264, 24),
        (74, 288, 48),
        (65, 312, 24),
        (69, 336, 48),
    ];
    let (xml, stats) = emitted_in_meter(&attacks, 4);
    let seed = &stats.rhythmic_courses;
    assert_eq!(
        planned_signatures(seed),
        vec![(6, 288..312, 8, WrittenRole::Lower, 3)],
    );
    let alignment = stats
        .written_role_report
        .lines()
        .find(|line| line.starts_with("WrittenRestAlignmentInput:"))
        .expect("the owner inspects the full measure before writing");
    assert!(alignment.contains("staff=1; measure=1; target_ticks={288};"), "{alignment}");
    assert!(alignment.contains("(1, 3, 288, 312)"), "{alignment}");
    assert!(alignment.contains("(1, 3, 336, 384)"), "{alignment}");
    assert!(alignment.contains("native_binding=unresolved"), "{alignment}");
    let written = roxmltree::Document::parse(&xml).unwrap();
    let actual_staff_voices: BTreeSet<(u8, usize)> = written
        .descendants()
        .filter(|node| node.has_tag_name("note"))
        .map(|note| {
            let field = |name| note.children().find(|node| node.has_tag_name(name))
                .and_then(|node| node.text()).unwrap();
            (field("staff").parse().unwrap(), field("voice").parse().unwrap())
        })
        .collect();
    let report = &stats.written_role_report;
    assert!(report.contains(&format!(
        "WrittenRestSelectedSeedPart: staff_voices={actual_staff_voices:?}; native_tracks=unresolved"
    )));
    let measure = report.lines()
        .find(|line| line.starts_with("WrittenRestSelectedSeedMeasure: measure=1;"))
        .expect("the selected written plan includes both staves");
    assert!(measure.contains("(288, 1, 3, 312, None, false)"), "{measure}");
    assert!(measure.contains("(336, 1, 3, 384, None, false)"), "{measure}");
    assert!(measure.contains("(0, 2, 2, 384, Some(0), false)"), "{measure}");
    assert_eq!(stats.written_role_report.matches("reason=NoProof").count(), 1);
    assert!(seed.interior_roles.is_empty());
    assert!(seed.presentation_voices.is_empty());
}

fn terminal_fixture_attacks() -> Vec<Attack> {
    // Three paired quarter notes establish a fully notated lead-in. The fourth
    // lower attack lags its upper counterpart so its own short rest has flanks.
    let mut attacks = Vec::new();
    for quarter in [0, 96, 192] {
        attacks.extend([(76, quarter, 96), (65, quarter, 96)]);
    }
    attacks.extend([
        (76, 288, 24),
        (65, 294, 18),
        (74, 312, 48),
        (65, 336, 24),
        (69, 360, 24),
    ]);
    attacks
}

#[test]
fn terminal_fixture_without_early_geometry_keeps_both_visible_rests_on_the_original_voice() {
    assert_terminal_fallback(&terminal_fixture_attacks(), 9, None);
}

#[test]
fn unmeasured_grace_at_the_counterattack_keeps_the_early_role_open() {
    let mut attacks = terminal_fixture_attacks();
    // The ornament immediately precedes the D5 counterattack in the MIDI.
    // Its notation-time entry binds it to that source's written onset.
    attacks.insert(8, (72, 9, 0));
    assert_terminal_fallback(&attacks, 10, Some(8));
}

fn assert_terminal_fallback(attacks: &[Attack], right_source: usize, grace_source: Option<usize>) {
    let (xml, stats) = emitted_in_meter(attacks, 4);
    let seed = stats.rhythmic_courses;
    assert_eq!(
        planned_signatures(&seed),
        vec![(7, 312..336, right_source, WrittenRole::Lower, 3)],
    );
    let decisions: Vec<_> = stats
        .written_role_report
        .lines()
        .filter(|line| line.starts_with("WrittenRoleGroup:"))
        .collect();
    assert_eq!(decisions.len(), 1, "{decisions:?}");
    assert!(decisions[0].contains("staff=1; measures={1}; rest_ticks={312};"));
    let outcome = "outcome=not_admitted; reason=NoProof; detail=kein Nachweis";
    if let Some(source) = grace_source {
        assert!(decisions[0].ends_with(&format!(
            "{outcome}; unmeasured_neighbor=GraceNote; neighbor_source={source}"
        )));
    } else {
        assert!(decisions[0].ends_with(outcome));
    }
    assert_eq!(stats.written_role_report.matches("kein Nachweis").count(), 1);
    assert!(seed.interior_roles.is_empty());
    assert!(seed.presentation_voices.is_empty());

    let document = roxmltree::Document::parse(&xml).unwrap();
    let measure = document
        .descendants()
        .find(|node| node.has_tag_name("measure"))
        .unwrap();
    let mut cursor = 0;
    let mut prior_start = 0;
    let mut lower_tail = Vec::new();
    let mut counterattack = None;
    let mut target_bytes = None;
    let mut exported_grace = None;
    for node in measure.children().filter(|node| node.is_element()) {
        let child = |tag| node.children().find(|n| n.has_tag_name(tag));
        match node.tag_name().name() {
            "backup" | "forward" => {
                let ticks: i64 = child("duration").unwrap().text().unwrap().parse().unwrap();
                cursor += if node.has_tag_name("backup") { -ticks } else { ticks };
            }
            "note" if child("grace").is_some() => {
                assert!(exported_grace.is_none());
                let pitch = child("pitch").unwrap();
                let step = pitch.children().find(|n| n.has_tag_name("step")).unwrap();
                let octave = pitch.children().find(|n| n.has_tag_name("octave")).unwrap();
                exported_grace = Some((
                    cursor,
                    child("staff").and_then(|n| n.text()),
                    child("voice").and_then(|n| n.text()),
                    step.text(),
                    octave.text(),
                ));
                assert!(child("duration").is_none());
            }
            "note" => {
                let ticks: i64 = child("duration").unwrap().text().unwrap().parse().unwrap();
                let onset = if child("chord").is_some() {
                    prior_start
                } else {
                    let start = cursor;
                    prior_start = start;
                    cursor += ticks;
                    start
                };
                let staff = child("staff").unwrap().text().unwrap();
                let voice = child("voice").unwrap().text().unwrap();
                let pitch = child("pitch").and_then(|p| {
                    let step = p.children().find(|c| c.has_tag_name("step"))?.text()?;
                    let octave = p.children().find(|c| c.has_tag_name("octave"))?.text()?;
                    Some((step, octave))
                });
                if onset == 312 && (staff, voice) == ("1", "1") {
                    counterattack = Some((onset..onset + ticks, pitch));
                }
                if onset >= 288 && (staff, voice) == ("1", "3") {
                    let rest = child("rest");
                    if let Some(rest) = rest {
                        assert_ne!(node.attribute("print-object"), Some("no"));
                        assert!(rest.attribute("display-step").is_none());
                        assert!(rest.attribute("display-octave").is_none());
                        assert!(rest.children().all(|c| !c.is_element()));
                    }
                    if onset == 312 {
                        target_bytes = Some(node.range());
                    }
                    lower_tail.push((onset..onset + ticks, rest.is_some(), pitch));
                }
            }
            _ => {}
        }
    }
    assert_eq!(counterattack, Some((312..360, Some(("D", "5")))));
    assert_eq!(
        exported_grace,
        grace_source.map(|_| (312, Some("1"), Some("1"), Some("C"), Some("5"))),
    );
    assert_eq!(
        lower_tail,
        vec![
            (288..294, true, None),
            (294..312, false, Some(("F", "4"))),
            (312..336, true, None),
            (336..360, false, Some(("F", "4"))),
            (360..384, true, None),
        ],
    );
    let continued = crate::arrangement::OwnedRhythmicContinuation::receive_test_seed(&seed, &xml)
        .unwrap();
    let epoch = continued.interior_role_epoch(&xml).unwrap();
    let target_bytes = target_bytes.unwrap();
    assert!(!epoch
        .rest_read_set(&xml)
        .unwrap()
        .contains_note(target_bytes.start, target_bytes.end));
}
