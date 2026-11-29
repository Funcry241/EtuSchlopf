#[test]
fn ir17_keeps_an_owned_rest_and_consolidates_an_independent_chain() {
    let (seed, mut roles, pause) =
        crate::midi_seed::interior_rest_role::tests::printable_interior_role_fixture();
    let at = pause.end + seed[pause.end..].find("</measure>").unwrap();
    let after_measure = at + "</measure>".len();
    let independent = measure(37);
    // An unowned rest in a separate cursor run would let the historical
    // same-voice coalescer absorb the still-bound interior rest.
    let adjacent = "<backup><duration>72</duration></backup><note><rest/><duration>24</duration><voice>2</voice><type>16th</type><staff>2</staff></note><forward><duration>48</duration></forward>";
    let xml = [&seed[..at], adjacent, &seed[at..after_measure], &independent, &seed[after_measure..]].concat();
    roles.carry_operations(
        &seed,
        &xml,
        &[(at..at, adjacent), (after_measure..after_measure, &independent)],
        "synthetic incoming operations",
    ).unwrap();
    let p = path("ir17-role");
    let (unprotected, _, unprotected_receipts) =
        build_strict_visible_rest_arithmetic_materializer_trial_prepared(&xml, "test", &p, None).unwrap();
    unprotected_receipts.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
    assert_eq!(unprotected.consolidation_attempted, 2);

    let (trial, post, receipts) =
        build_strict_visible_rest_arithmetic_materializer_trial_prepared(&xml, "test", &p, Some(&roles)).unwrap();
    assert_eq!(trial.consolidation_adopted, 1);
    assert_eq!(trial.actions[0].scope, 37);
    let post = post.unwrap();
    assert_eq!(&post[pause.clone()], &seed[pause.clone()]);
    let continued = receipts.interior_rest_reads_after(Some(&roles), &xml, &post, "IR17 test").unwrap();
    assert!(continued.contains_note(pause.start, pause.end));
    receipts.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
}

#[test]
fn ir17_legacy_group_guard_blocks_a_second_forward_when_the_edge_rest_survives() {
    for first_scope in [11, 63] {
        check_independent_forward_with_retained_edge(first_scope);
    }
}

fn check_independent_forward_with_retained_edge(first_scope: usize) {
    let second_scope = first_scope + 1;
    let pitch = |step: &str, voice, duration, note_type: &str| {
        format!(
            "<note><pitch><step>{step}</step><octave>4</octave></pitch><duration>{duration}</duration><voice>{voice}</voice><type>{note_type}</type><staff>1</staff></note>"
        )
    };
    let edge_rest = "<note><rest/><duration>96</duration><voice>3</voice><type>quarter</type><staff>1</staff></note>";
    let second_forward = "<forward><duration>96</duration></forward>";
    let meter = "<attributes><divisions>96</divisions><time><beats>4</beats><beat-type>4</beat-type></time></attributes>";
    let previous_prefix = "<note><rest/><duration>288</duration><voice>3</voice><type>half</type><dot/><staff>1</staff></note>";
    let previous_attack = pitch("C", 3, 96, "quarter");
    let upper_attack = pitch("G", 1, 384, "whole");
    let following_attack = pitch("D", 3, 96, "quarter");
    let last_attack = pitch("E", 3, 96, "quarter");
    let source = format!(
        "<score-partwise><part id=\"P1\"><measure number=\"{first_scope}\">{meter}{previous_prefix}{previous_attack}</measure><measure number=\"{second_scope}\">{upper_attack}<backup><duration>384</duration></backup>{edge_rest}{following_attack}{second_forward}{last_attack}</measure></part></score-partwise>"
    );

    let rest_onsets = |xml: &str| {
        let (events, balanced) = collect_render_xml_note_events(xml);
        assert!(balanced);
        events
            .into_iter()
            .filter(|event| {
                event.scope == second_scope && event.staff == "1" && event.voice == "3"
                    && event.is_rest && !event.is_hidden
            })
            .map(|event| (event.onset, event.duration))
            .collect::<Vec<_>>()
    };
    assert_eq!(rest_onsets(&source), [(0, 96)]);

    let (purged, ir16, receipts, retained) =
        apply_final_visible_rest_role_purge_and_vertical_placement_write_with_receipts(
            &source, "generated edge rest and same-lane forward", &Default::default(),
        );
    receipts.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
    assert!(retained.is_empty());
    assert!(ir16.written);
    assert!(rest_onsets(&purged).is_empty());

    let p = path("ir17-same-lane-forward");
    let (legacy, post, receipts) = build_strict_visible_rest_arithmetic_materializer_trial_prepared(
        &purged, "generated old IR16 output", &p, None,
    ).unwrap();
    receipts.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
    assert_eq!(legacy.missing_inserted, 2);
    assert_eq!(rest_onsets(&post.unwrap()), [(0, 96), (192, 96)]);

    // Keeping the edge carrier simulates the input of the new IR17 path. The
    // old grouping rule loses the otherwise eligible forward at [192,288).
    let (legacy_with_rest, post, receipts) =
        build_strict_visible_rest_arithmetic_materializer_trial_prepared(
            &source, "generated preserved edge rest", &p, None,
        ).unwrap();
    receipts.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
    assert_eq!(legacy_with_rest.missing_inserted, 0);
    assert!(post.is_none());

    let edge_start = source.find(edge_rest).unwrap();
    let view = BoundaryForwardProjection::bind(
        &source, vec![edge_start..edge_start + edge_rest.len()],
    ).unwrap();
    assert_eq!(view.selection_xml, purged, "read-only view matches the positive legacy writer result");
    for (budget, expected_actions, expected_onsets) in [
        (1, 0, vec![(0, 96)]),
        (2, 1, vec![(0, 96), (192, 96)]),
    ] {
        let (actual, actions, candidate_count, _, receipt) =
            apply_pianistic_missing_rest_insert_in_view(&source, Some(&view), budget, &mut Vec::new())
                .unwrap();
        let mut receipts = RenderTransitionReceipts::new();
        receipts.push_exact(receipt);
        receipts.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
        assert_eq!(actions.len(), expected_actions);
        assert_eq!(candidate_count, 1);
        assert_eq!(rest_onsets(&actual), expected_onsets);
        assert!(actual.contains(edge_rest), "the original carrier bytes remain untouched");
    }

    // If the independent forward immediately follows the original carrier, the
    // legacy planner sees one gap with two physical forwards and grants neither.
    let adjacent = source.replace(
        &format!("{following_attack}{second_forward}"),
        &format!("{second_forward}{following_attack}"),
    );
    let edge_start = adjacent.find(edge_rest).unwrap();
    let view = BoundaryForwardProjection::bind(
        &adjacent, vec![edge_start..edge_start + edge_rest.len()],
    ).unwrap();
    let (actual, actions, candidate_count, _, receipt) =
        apply_pianistic_missing_rest_insert_in_view(&adjacent, Some(&view), 64, &mut Vec::new())
            .unwrap();
    let mut receipts = RenderTransitionReceipts::new();
    receipts.push_exact(receipt);
    receipts.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
    assert_eq!(actual, adjacent);
    assert!(actions.is_empty());
    assert_eq!(candidate_count, 0);
}

#[test]
fn qualified_boundary_carriers_do_not_enter_the_ir16_ir17_loop() {
    let (source, stats) =
        crate::midi_seed::boundary_rest_role::tests::declared_boundary_rest_fixture();
    let seed = &stats.rhythmic_courses;
    let [obligation] = &seed.boundary_rests[..] else {
        panic!("expected the actual owner to authenticate one two-measure gap");
    };
    let original = crate::arrangement::OwnedRhythmicContinuation::receive_test_seed(seed, &source)
        .unwrap();
    let epoch = original.interior_role_epoch(&source).unwrap();
    let owned = epoch.rest_read_set(&source).unwrap();
    let [tail, head] = &obligation.rests[..] else {
        panic!("the fixture must expose both sides of the barline");
    };
    let held_roots = BTreeSet::from([tail.root, head.root]);
    assert_eq!(
        owned.boundary_carriers().map(|(_, root)| root).collect::<BTreeSet<_>>(),
        held_roots,
    );
    let foreign_roots = BTreeSet::from([obligation.left.root]);
    assert!(BoundaryForwardProjection::from_custody(&source, &owned, &held_roots).unwrap().is_some());
    assert!(BoundaryForwardProjection::from_custody(&source, &owned, &foreign_roots).is_err());

    let written_gap_parts = |xml: &str| {
        let (notes, balanced) = collect_render_xml_note_events(xml);
        assert!(balanced);
        notes.into_iter().filter_map(|note| {
            let target = (note.scope, note.onset);
            (matches!(target, (1, 288) | (2, 0))
                && note.staff == "1" && note.voice == "3" && note.duration == 96
                && note.is_rest && !note.is_hidden).then_some(target)
        }).collect::<Vec<_>>()
    };
    assert_eq!(written_gap_parts(&source), [(1, 288), (2, 0)]);

    let p = path("qualified-boundary-rests");
    let (purged, before_ir16, receipts, unbound_roots) =
        apply_final_visible_rest_role_purge_and_vertical_placement_write_with_receipts(
            &source, "before boundary custody", &Default::default(),
        );
    receipts.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
    assert!(unbound_roots.is_empty());
    assert!(before_ir16.written);
    assert!(written_gap_parts(&purged).is_empty());
    let (before_ir17, restored, receipts) =
        build_strict_visible_rest_arithmetic_materializer_trial_prepared(
            &purged, "before boundary custody", &p, None,
        ).unwrap();
    receipts.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
    assert!(before_ir17.written);
    assert_eq!(written_gap_parts(&restored.unwrap()), [(1, 288), (2, 0)]);

    let (held, after_ir16, receipts, retained) =
        apply_final_visible_rest_role_purge_and_vertical_placement_write_with_receipts(
            &source, "bound boundary custody", &owned,
        );
    receipts.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
    assert_eq!(retained, held_roots);
    assert!(!after_ir16.written);
    assert_eq!(held, source);

    let (_, after_ir17, receipts) = build_strict_visible_rest_arithmetic_materializer_trial_with_retained_boundaries(
        &held, "bound boundary custody", &p, Some(&epoch), &retained,
    ).unwrap();
    let after_ir17 = after_ir17.as_deref().unwrap_or(&held);
    let continued = receipts.interior_rest_reads_after(Some(&epoch), &held, after_ir17, "keeper proof");
    receipts.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
    assert!(continued.is_ok());
    assert_eq!(written_gap_parts(after_ir17), [(1, 288), (2, 0)]);
}

#[test]
fn ir17_defers_when_a_retained_carrier_would_change_consolidation() {
    let label = 19usize;
    let attributes = "<attributes><divisions>96</divisions><time><beats>4</beats><beat-type>4</beat-type></time></attributes>";
    let rest = "<note><rest/><duration>24</duration><voice>3</voice><type>16th</type><staff>1</staff></note>";
    let notes = "<note><pitch><step>D</step><octave>4</octave></pitch><duration>48</duration><voice>3</voice><type>eighth</type><staff>1</staff></note><note><pitch><step>E</step><octave>4</octave></pitch><duration>288</duration><voice>3</voice><type>half</type><dot/><staff>1</staff></note>";
    let xml = format!(
        "<score-partwise><part id=\"P1\"><measure number=\"{label}\">{attributes}{rest}{rest}{notes}</measure></part></score-partwise>"
    );
    let start = xml.find(rest).unwrap();
    let projection =
        BoundaryForwardProjection::bind(&xml, vec![start..start + rest.len()]).unwrap();
    let mismatch = require_unchanged_ir17_consolidation(
        &xml,
        Some(&projection),
        &Default::default(),
    ).unwrap_err();
    assert!(mismatch.is::<BoundaryRestConsolidationOpen>());
}

#[test]
fn local_voice_rest_stays_visible_through_paired_ir16_and_ir17() {
    let (source, stats) = crate::midi_seed::boundary_rest_role::tests::declared_boundary_rest_fixture();
    let mut seed = stats.rhythmic_courses;
    let [declared] = seed.boundary_rests.as_slice() else { panic!("expected one generated gap") };
    let local = crate::midi_seed::local_voice_rest::BoundLocalVoiceRest {
        sounding: vec![declared.left.clone()],
        rests: vec![declared.rests[0].clone()],
        physical_measure: 0..384,
    };
    let required_root = local.rests[0].root;
    seed.boundary_rests.clear();
    seed.local_voice_rests.push(local);
    let owned = crate::arrangement::OwnedRhythmicContinuation::receive_test_seed(&seed, &source).unwrap();
    let epoch = owned.interior_role_epoch(&source).unwrap();
    let local_reads = epoch.rest_read_set(&source).unwrap();
    let (span, root) = local_reads.boundary_carriers().next().expect("original rest is retained");
    assert_eq!(root, required_root);

    let (after_ir16, _, receipts, retained) =
        apply_final_visible_rest_role_purge_and_vertical_placement_write_with_receipts(
            &source, "generated local voice", &local_reads,
        );
    let continued = receipts.interior_role_epoch_after(&epoch, &source, &after_ir16, "IR16 local voice").unwrap();
    receipts.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
    assert_eq!(retained, BTreeSet::from([required_root]));

    let path = path("qualified-local-voice-rest");
    let (_, final_candidate, receipts) = build_strict_visible_rest_arithmetic_materializer_trial_with_retained_boundaries(
        &after_ir16, "generated local voice", &path, Some(&continued), &retained,
    ).unwrap();
    let after_ir17 = final_candidate.as_deref().unwrap_or(&after_ir16);
    let readback = receipts.interior_rest_reads_after(Some(&continued), &after_ir16, after_ir17, "IR17 local voice").unwrap();
    receipts.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
    let (actual, root) = readback.boundary_carriers().next().expect("original rest survives the pair");
    assert_eq!(root, required_root);
    assert_eq!(&source[span], &after_ir17[actual]);
}
