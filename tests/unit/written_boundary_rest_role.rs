use super::BoundaryRestOccurrence;
use crate::midi_seed::{
    MidiSeedStats, midi_seed_solver_profiles, midi_to_musicxml_seed_with_profile_and_hotspots,
};
use std::ops::Range;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

type Attack = (u8, u32, u32);

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write_delta(out: &mut Vec<u8>, mut value: u32) {
    let mut bytes = [0; 4];
    let mut index = 3;
    bytes[index] = (value & 127) as u8;
    value >>= 7;
    while value != 0 {
        index -= 1;
        bytes[index] = (value & 127) as u8 | 128;
        value >>= 7;
    }
    out.extend_from_slice(&bytes[index..]);
}

fn track(name: &str, channel: u8, attacks: &[Attack], meter: Option<u8>) -> Vec<u8> {
    let mut body = vec![0, 255, 3, u8::try_from(name.len()).unwrap()];
    body.extend_from_slice(name.as_bytes());
    if let Some(beats) = meter {
        body.extend([0, 255, 88, 4, beats, 2, 24, 8]);
    }
    let mut edges = Vec::new();
    for &(pitch, start, end) in attacks {
        edges.extend([(start, true, pitch), (end, false, pitch)]);
    }
    edges.sort_unstable();
    let mut previous = 0;
    for (tick, onset, pitch) in edges {
        write_delta(&mut body, tick - previous);
        previous = tick;
        body.extend([
            if onset { 144 } else { 128 } | channel,
            pitch,
            if onset { 80 } else { 0 },
        ]);
    }
    body.extend([0, 255, 47, 0]);
    let mut out = b"MTrk".to_vec();
    out.extend(u32::try_from(body.len()).unwrap().to_be_bytes());
    out.extend(body);
    out
}

fn emit(
    beats: u8,
    first: (&str, &[Attack]),
    second: (&str, &[Attack]),
) -> (String, MidiSeedStats) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let fixture = Fixture(std::env::temp_dir().join(format!(
        "boundary-rest-owner-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )));
    std::fs::create_dir_all(&fixture.0).unwrap();
    let path = fixture.0.join("roles.mid");
    let mut midi = b"MThd\0\0\0\x06\0\x01\0\x02\0\x60".to_vec();
    midi.extend(track(first.0, 0, first.1, Some(beats)));
    midi.extend(track(second.0, 1, second.1, None));
    std::fs::write(&path, midi).unwrap();
    midi_to_musicxml_seed_with_profile_and_hotspots(
        &path,
        "Generated declared voice gap",
        midi_seed_solver_profiles()[0].clone(),
        None,
    )
    .unwrap()
}

pub(crate) fn declared_boundary_rest_fixture() -> (String, MidiSeedStats) {
    emit(
        4,
        ("Soprano", &[(76, 0, 384), (77, 384, 768)]),
        ("Alto", &[(64, 0, 288), (65, 480, 768)]),
    )
}

fn assert_bound_rest(
    xml: &str,
    stats: &MidiSeedStats,
    ranges: &[Range<i64>],
    staff: u8,
    voice: usize,
) {
    let course = &stats.rhythmic_courses;
    let [group] = &course.boundary_rests[..] else {
        panic!("expected one bound boundary gap: {}", stats.written_role_report);
    };
    assert_eq!(group.left.interval.end, ranges.first().unwrap().start);
    assert_eq!(group.right.interval.start, ranges.last().unwrap().end);
    assert_ne!(group.left.source, group.right.source);
    assert!(group.left.pitch.is_some() && group.right.pitch.is_some());
    assert!(course.interior_roles.is_empty());
    assert!(course.presentation_voices.is_empty());
    assert_eq!(
        group.rests.iter().map(|rest| rest.interval.clone()).collect::<Vec<_>>(),
        ranges,
    );
    for rest in &group.rests {
        let BoundaryRestOccurrence { root, course: origin, source, staff: origin_staff, written_voice, pitch, .. } = rest;
        assert_eq!((*origin_staff, *written_voice), (staff, voice));
        assert_eq!((*source, *pitch), (None, None));
        assert_eq!(*origin, group.left.course);
        assert_eq!(*origin, group.right.course);
        let emitted = course.occurrences.iter().find(|item| item.creation == *root).unwrap();
        let note = roxmltree::Document::parse(xml[emitted.bytes.clone()].trim()).unwrap();
        let note = note.root_element();
        assert!(note.children().any(|child| child.has_tag_name("rest")));
        assert_ne!(note.attribute("print-object"), Some("no"));
    }
    assert!(stats.written_role_report.contains(&format!("outcome=bound; rest_parts={}", ranges.len())));
}

#[test]
fn binds_an_existing_visible_rest_at_either_edge_without_assigning_a_voice() {
    let (xml, stats) = emit(
        4,
        ("Soprano", &[(76, 0, 384), (77, 384, 768)]),
        ("Alto", &[(64, 192, 288), (65, 384, 480)]),
    );
    assert_bound_rest(&xml, &stats, std::slice::from_ref(&(288..384)), 1, 3);

    let (xml, stats) = emit(
        3,
        ("Bass", &[(48, 192, 288), (50, 384, 480)]),
        ("Soprano", &[(76, 0, 288), (77, 288, 576)]),
    );
    assert_bound_rest(&xml, &stats, std::slice::from_ref(&(288..384)), 2, 2);
}

#[test]
fn binds_both_existing_partial_rests_as_one_gap_even_when_track_order_changes() {
    let (xml, stats) = declared_boundary_rest_fixture();
    assert_bound_rest(&xml, &stats, &[288..384, 384..480], 1, 3);

    let (xml, permuted) = emit(
        4,
        ("Alto", &[(64, 192, 288), (65, 480, 576)]),
        ("Soprano", &[(76, 0, 384), (77, 384, 768)]),
    );
    assert_bound_rest(&xml, &permuted, &[288..384, 384..480], 1, 3);
}

#[test]
fn technical_tracks_and_a_sounded_gap_supply_no_boundary_rest_binding() {
    let (_, unqualified) = emit(
        4,
        ("Track 1", &[(76, 0, 384), (77, 384, 768)]),
        ("Track 2", &[(64, 192, 288), (65, 480, 576)]),
    );
    assert!(unqualified.rhythmic_courses.boundary_rests.is_empty());

    let (_, held) = emit(
        4,
        ("Soprano", &[(76, 0, 384), (77, 384, 768)]),
        ("Alto", &[(64, 192, 480), (65, 480, 576)]),
    );
    assert!(held.rhythmic_courses.boundary_rests.is_empty());
}

#[test]
fn a_rest_with_unsupported_written_value_stays_outside_custody() {
    let (_, stats) = emit(
        4,
        ("Soprano", &[(76, 0, 384), (77, 384, 768)]),
        ("Alto", &[(64, 192, 294), (65, 384, 480)]),
    );
    assert!(stats.rhythmic_courses.boundary_rests.is_empty());
    assert!(stats.written_role_report.contains("reason=RestPartition; detail=kein Nachweis"));
}

#[test]
fn a_chord_at_the_right_edge_supplies_no_unique_flank() {
    let (_, stats) = emit(
        4,
        ("Soprano", &[(76, 0, 384), (77, 384, 768)]),
        ("Alto", &[(64, 192, 288), (65, 384, 480), (69, 384, 480)]),
    );
    assert!(stats.rhythmic_courses.boundary_rests.is_empty());
    assert!(stats.written_role_report.contains("reason=Flanks; detail=kein Nachweis"));
}
