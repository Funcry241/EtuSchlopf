use super::*;
use crate::midi_seed::boundary_rest_role::tests::declared_boundary_rest_fixture;

fn readback_row(before: &str, after: &str, source: Option<usize>) -> FinalChordCourseRow {
    FinalChordCourseRow {
        input: 0..before.len(),
        outputs: vec![(0..after.len(), false)],
        ordinals: vec![0],
        source,
        tied_chain: false,
        auxiliary: false,
        original_offset: 0,
        local_voice_transfer: None,
        written_lane_exchange: None,
    }
}

#[test]
fn boundary_flank_accepts_a_relabel_only_on_its_original_sounding_note() {
    let (_, stats) = declared_boundary_rest_fixture();
    let group = &stats.rhythmic_courses.boundary_rests[0];
    let member = &group.left;
    let before = "<note><pitch><step>E</step><octave>4</octave></pitch><duration>96</duration><voice>3</voice><staff>1</staff></note>";
    let relabelled = before.replace("<voice>3</voice>", "<voice>4</voice>");
    let read = |after: &str, row: &FinalChordCourseRow| {
        continue_boundary_note_from_final_chord(before, after, row, member, 3)
    };
    let row = readback_row(before, &relabelled, member.source);
    assert_eq!(read(&relabelled, &row), Some((0..relabelled.len(), 4)));

    let wrong_source = readback_row(before, &relabelled, group.right.source);
    assert!(read(&relabelled, &wrong_source).is_none());
    let tied = relabelled.replace("</note>", "<tie type=\"start\"/></note>");
    assert!(read(&tied, &readback_row(before, &tied, member.source)).is_none());
    let hidden = relabelled.replace("<note>", "<note print-object=\"no\">");
    assert!(read(&hidden, &readback_row(before, &hidden, member.source)).is_none());
}

#[test]
fn boundary_pause_needs_one_visible_note_in_its_existing_voice() {
    let (_, stats) = declared_boundary_rest_fixture();
    let member = &stats.rhythmic_courses.boundary_rests[0].rests[0];
    let before = "<note><rest/><duration>96</duration><voice>3</voice><staff>1</staff></note>";
    let read = |after: &str, row: &FinalChordCourseRow| {
        continue_boundary_note_from_final_chord(before, after, row, member, 3)
    };
    assert_eq!(
        read(before, &readback_row(before, before, None)),
        Some((0..before.len(), 3)),
    );
    let hidden = before.replace("<note>", "<note print-object=\"no\">");
    assert!(read(&hidden, &readback_row(before, &hidden, None)).is_none());
    let relabelled = before.replace("<voice>3</voice>", "<voice>4</voice>");
    assert!(read(&relabelled, &readback_row(before, &relabelled, None)).is_none());
    let forward = "<forward><duration>96</duration><voice>3</voice><staff>1</staff></forward>";
    let mut forward_row = readback_row(before, forward, None);
    forward_row.outputs[0].1 = true;
    assert!(read(forward, &forward_row).is_none());
}

#[test]
fn original_rest_display_execution_keeps_a_visible_boundary_carrier() {
    let (xml, stats) = declared_boundary_rest_fixture();
    let seed = &stats.rhythmic_courses;
    let original = OwnedRhythmicContinuation::receive_test_seed(seed, &xml).unwrap();
    let mut epoch = original.interior_role_epoch(&xml).unwrap();
    let before = epoch.rest_read_set(&xml).unwrap();
    let roots = before.boundary_carriers().map(|(_, root)| root).collect::<std::collections::BTreeSet<_>>();
    let (span, _) = before.boundary_carriers().next().unwrap();
    let replacement = crate::structural_write_authority::apply_standard_rest_display_pitch_authorized(
        &xml[span.clone()], "A", 4,
    );
    assert_ne!(replacement, xml[span.clone()]);
    assert!(only_rest_display_coordinates_changed(&xml[span.clone()], &replacement));
    let hidden = replacement.replacen("<note", "<note print-object=\"no\"", 1);
    assert!(!only_rest_display_coordinates_changed(&xml[span.clone()], &hidden));

    let (after, receipt) = crate::structural_write_authority::apply_final_rest_glyph_height_authorized(
        &xml, vec![(span.start, span.end, replacement.clone())],
    );
    let after = after.unwrap();
    epoch.carry_boundary_rest_display(
        &xml, &after, &[(span, &replacement)], &receipt.unwrap(), "generated glyph continuation",
    ).unwrap();
    let continued = epoch.rest_read_set(&after).unwrap();
    assert_eq!(
        continued.boundary_carriers().map(|(_, root)| root).collect::<std::collections::BTreeSet<_>>(),
        roots,
    );
}
