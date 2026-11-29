use super::*;
use crate::midi_seed::boundary_rest_role::tests::declared_boundary_rest_fixture;

#[test]
fn original_final_chord_local_carrier_requires_exact_voice_and_source() {
    let (_, stats) = declared_boundary_rest_fixture();
    let group = &stats.rhythmic_courses.boundary_rests[0];
    let member = &group.left;
    let before = "<note><pitch><step>E</step><octave>4</octave></pitch><duration>288</duration><voice>3</voice><staff>1</staff></note>";
    let map = |after: &str, source| FinalChordCourseRow {
        input: 0..before.len(), outputs: vec![(0..after.len(), false)], ordinals: vec![0],
        source, tied_chain: false, auxiliary: true, original_offset: 0, local_voice_transfer: None,
        written_lane_exchange: None,
    };

    let row = map(before, member.source);
    assert_eq!(continue_local_note_from_final_chord(before, before, &row, member, 3, true),
        Some((0..before.len(), 3)));
    let altered = before.replace("<voice>3</voice>", "<voice>4</voice>");
    let row = map(&altered, member.source);
    assert!(continue_local_note_from_final_chord(before, &altered, &row, member, 3, true).is_none());
    let authorized = FinalChordCourseRow { local_voice_transfer: Some((3, 4)), ..row };
    assert_eq!(continue_local_note_from_final_chord(before, &altered, &authorized, member, 3, true),
        Some((0..altered.len(), 4)));
    let wrong_source = map(before, group.right.source);
    assert!(continue_local_note_from_final_chord(before, before, &wrong_source, member, 3, true).is_none());

    let span_bound_only = map(before, None);
    assert!(continue_local_note_from_final_chord(before, before, &span_bound_only, member, 3, true).is_none());
    assert!(continue_local_note_from_final_chord(before, before, &span_bound_only, member, 3, false).is_some());
}

#[test]
fn an_authentic_tie_partition_preserves_both_pitched_fragments() {
    let (_, stats) = declared_boundary_rest_fixture();
    let member = &stats.rhythmic_courses.boundary_rests[0].left;
    let note = |ticks, direction: Option<&str>, graphical: bool| {
        let tie = direction.map_or(String::new(), |kind| format!("<tie type=\"{kind}\"/>"));
        let notation = direction.filter(|_| graphical).map_or(String::new(), |kind| {
            format!("<notations><tied type=\"{kind}\"/></notations>")
        });
        format!("<note><pitch><step>E</step><octave>4</octave></pitch><duration>{ticks}</duration>{tie}<voice>3</voice><staff>1</staff>{notation}</note>")
    };
    let before = note(192, None, false);
    let piece = RoleLocation { carrier: RoleCarrier::Member(0), interval: 0..192,
        bytes: 0..before.len(), written_voice: 3 };
    for (label, has_final_tie, graphical) in [(54, true, true), (65, true, false), (72, false, true)] {
        let tail = has_final_tie.then_some("stop");
        let after = format!("<score-partwise><part id=\"mixed\"><measure number=\"{label}\"><attributes><divisions>96</divisions><time><beats>2</beats><beat-type>4</beat-type></time></attributes>{}{}</measure></part></score-partwise>",
            note(96, Some("start"), true), note(96, tail, graphical));
        let physical = physical_inventory(&after).unwrap();
        let output = physical.iter().map(|note| ((note.bytes.start, note.bytes.end), note)).collect();
        let row = FinalChordCourseRow { input: piece.bytes.clone(),
            outputs: physical.iter().map(|note| (note.bytes.clone(), false)).collect(),
            ordinals: vec![0, 1], source: member.source, tied_chain: true,
            auxiliary: false, original_offset: 0, local_voice_transfer: None, written_lane_exchange: None };
        let continued = continue_local_tied_pieces(&before, &after, &row, member, &piece, &output);
        assert_eq!(continued.map(|notes| notes.into_iter().map(|note| note.interval).collect::<Vec<_>>()),
            has_final_tie.then_some(vec![0..96, 96..192]));
    }
}

#[test]
fn a_foreign_same_voice_emission_opens_the_whole_local_rest_group() {
    let (source, stats) = declared_boundary_rest_fixture();
    let mut seed = stats.rhythmic_courses;
    let [declared] = seed.boundary_rests.as_slice() else { panic!("expected one generated gap") };
    let local = BoundLocalVoiceRest {
        sounding: vec![declared.left.clone()],
        rests: vec![declared.rests[0].clone()],
        physical_measure: 0..384,
    };
    let original_root = local.rests[0].root;
    seed.boundary_rests.clear();
    seed.local_voice_rests.push(local);

    let owned = OwnedRhythmicContinuation::receive_test_seed(&seed, &source).unwrap();
    let mut epoch = owned.interior_role_epoch(&source).unwrap();
    let reads = epoch.rest_read_set(&source).unwrap();
    let (original, root) = reads.boundary_carriers().next().expect("original visible local rest");
    assert_eq!(root, original_root);

    let foreign = format!("<backup><duration>96</duration></backup>{}", &source[original.clone()]);
    let edited = [&source[..original.end], &foreign, &source[original.end..]].concat();
    epoch.carry_operations(&source, &edited, &[(original.end..original.end, &foreign)],
        "synthetic same-lane insertion").unwrap();
    assert!(!epoch.has_bound_groups());
    assert!(epoch.rest_read_set(&edited).unwrap().boundary_carriers().next().is_none());
}

#[test]
fn exchanged_local_lane_requires_exact_reciprocal_sources_and_complete_support() {
    for label in [9, 73] {
        check_reciprocal_lane_at_measure(label);
    }
}

fn check_reciprocal_lane_at_measure(label: usize) {
    use crate::master_state_identity::FinalChordWrittenLaneExchange;

    let (_, stats) = declared_boundary_rest_fixture();
    let group = &stats.rhythmic_courses.boundary_rests[0];
    let mut members = vec![group.left.clone(), group.rests[0].clone()];
    members[0].interval = 0..12;
    members[1].interval = 12..24;
    for member in &mut members {
        member.written_voice = 7;
    }
    let note = |step, voice, length, tie: &str| {
        format!("<note><pitch><step>{step}</step><octave>4</octave></pitch><duration>{length}</duration>{tie}<voice>{voice}</voice><staff>1</staff></note>")
    };
    let score = |first: &str, second: &str| {
        format!("<score-partwise><part id=\"Test\"><measure number=\"{label}\"><attributes><divisions>12</divisions><time><beats>2</beats><beat-type>4</beat-type></time></attributes>{first}<backup><duration>24</duration></backup>{second}</measure></part></score-partwise>")
    };
    let rest = "<note><rest/><duration>12</duration><voice>7</voice><staff>1</staff></note>";
    let continuation = note("F", 5, 12, "");
    let before = score(&format!("{}{rest}", note("E", 7, 12, "")),
        &format!("{}{continuation}", note("D", 5, 12, "")));
    let after = score(&format!("{}{rest}", note("D", 7, 12, "")),
        &format!("{}{continuation}", note("E", 5, 12, "")));
    let old = physical_inventory(&before).unwrap();
    let new = physical_inventory(&after).unwrap();
    let row = |input: &PhysicalOccurrence, output: &PhysicalOccurrence, source, transfer| {
        FinalChordCourseRow {
            input: input.bytes.clone(), outputs: vec![(output.bytes.clone(), false)],
            ordinals: vec![0], source, tied_chain: false, auxiliary: false,
            original_offset: 0, local_voice_transfer: Some(transfer), written_lane_exchange: None,
        }
    };
    let source = group.right.source.unwrap();
    let moved = row(&old[0], &new[2], group.left.source, (7, 5));
    let counterpart = row(&old[2], &new[0], Some(source), (5, 7));
    let mut rest_row = row(&old[1], &new[1], None, (7, 7));
    let payload = |anchors| Arc::new(FinalChordWrittenLaneExchange {
        original_voice: 7, other_voice: 5, anchors,
    });
    rest_row.written_lane_exchange = Some(payload(vec![(old[2].bytes.clone(), source)]));
    let rows = map_rows([&moved, &rest_row, &counterpart]);
    let input = map_notes(&old);
    let output = map_notes(&new);
    let exchange = read_local_lane_exchange(&rest_row, &rows, &input, &output).unwrap();
    let mut locations = vec![
        RoleLocation { carrier: RoleCarrier::Member(0), interval: 0..12,
            bytes: new[2].bytes.clone(), written_voice: 5 },
        RoleLocation { carrier: RoleCarrier::Member(1), interval: 12..24,
            bytes: new[1].bytes.clone(), written_voice: 7 },
    ];
    for anchor in &exchange.anchors {
        locations.push(exchange_location(&exchange, anchor, anchor.emitted.clone()));
    }
    assert!(verify_complete_local_voice(&members, &locations, &(0..24), &new, Some((7, 5))).is_ok());
    assert!(verify_complete_local_voice(&members, &locations, &(0..24), &new, None).is_err());
    assert!(verify_complete_local_voice(&members, &locations[..2], &(0..24), &new, Some((7, 5))).is_err());
    let mut wrong_voice = locations.clone();
    wrong_voice[0].written_voice = 7;
    assert!(verify_complete_local_voice(&members, &wrong_voice, &(0..24), &new, Some((7, 5))).is_err());

    let anchor = locations.last().unwrap().bytes.clone();
    let mut continued = InteriorRoleEpoch { source: Arc::from(after.as_str()),
        groups: vec![InteriorRoleGroup {
            binding: Arc::new(RestBinding { members, written: None, local_measure: Some(0..24) }),
            locations: Ok(locations), exchange: Some((7, 5)),
        }],
        native_scope: None };
    continued.inspect_material(&after, "synthetic exchange").unwrap();
    assert!(continued.has_bound_groups());
    let shifted = format!(" {} ", &after);
    let copies = new.iter().map(|note| (note.bytes.clone(), note.bytes.start + 1..note.bytes.end + 1))
        .collect::<Vec<_>>();
    continued.carry_emitted_copies(&after, &shifted, &copies, "exact new emitter").unwrap();
    assert!(continued.has_bound_groups());
    let shifted_anchor = anchor.start + 1..anchor.end + 1;
    let changed = shifted[shifted_anchor.clone()].replace("<step>D</step>", "<step>G</step>");
    let edited = [&shifted[..shifted_anchor.start], &changed, &shifted[shifted_anchor.end..]].concat();
    continued.carry_operations(&shifted, &edited, &[(shifted_anchor, &changed)], "foreign edit").unwrap();
    assert!(!continued.has_bound_groups());

    let unilateral = FinalChordCourseRow { local_voice_transfer: None, ..counterpart.clone() };
    let rows = map_rows([&moved, &rest_row, &unilateral]);
    assert!(read_local_lane_exchange(&rest_row, &rows, &input, &output).is_none());
    for anchors in [
        vec![],
        vec![(old[2].bytes.clone(), group.left.source.unwrap())],
        vec![(old[2].bytes.clone(), source), (old[2].bytes.clone(), source)],
    ] {
        rest_row.written_lane_exchange = Some(payload(anchors));
        let rows = map_rows([&moved, &rest_row, &counterpart]);
        assert!(read_local_lane_exchange(&rest_row, &rows, &input, &output).is_none());
    }
}

fn map_rows(rows: [&FinalChordCourseRow; 3]) -> BTreeMap<(usize, usize), &FinalChordCourseRow> {
    rows.into_iter().map(|row| ((row.input().start, row.input().end), row)).collect()
}

fn map_notes(notes: &[PhysicalOccurrence]) -> PhysicalBySpan<'_> {
    notes.iter().map(|note| ((note.bytes.start, note.bytes.end), note)).collect()
}
