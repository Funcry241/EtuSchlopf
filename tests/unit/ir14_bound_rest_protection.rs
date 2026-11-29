use crate::midi_seed::interior_rest_role::tests::interior_role_fixture_for_attacks;

#[test]
fn bound_duplicate_stays_visible_and_unbound_duplicate_can_be_suppressed() {
    let (source, mut roles, pause) = interior_role_fixture_for_attacks(&[
        (64, 0, 96),
        (65, 96, 96),
        (72, 24, 72),
        (74, 120, 72),
        (40, 0, 192),
    ]);
    let rest = &source[pause.clone()];
    let note = roxmltree::Document::parse(rest).unwrap();
    let note = note.root_element();
    let staff = note
        .children()
        .find(|child| child.has_tag_name("staff"))
        .unwrap();
    assert_eq!(staff.text(), Some("1"));
    let duration = note
        .children()
        .find(|child| child.has_tag_name("duration"))
        .unwrap();
    let duration = duration.text().unwrap();

    // Keep the cursor in place while inserting a second physical rest
    // before the bound one at the same staff, voice and interval.
    let duplicate = format!("{rest}<backup><duration>{duration}</duration></backup>");
    let mut xml = source.clone();
    xml.insert_str(pause.start, &duplicate);
    roles
        .carry_operations(
            &source,
            &xml,
            &[(pause.start..pause.start, &duplicate)],
            "synthetic IR14 duplicate",
        )
        .unwrap();
    assert!(roles.first_open().is_none());
    let owned = roles.rest_read_set(&xml).unwrap();
    let bound_start = pause.start + duplicate.len();
    let bound_end = pause.end + duplicate.len();
    assert!(owned.contains_note(bound_start, bound_end));
    assert!(!owned.contains_note(pause.start, pause.end));

    let ((protected, seen, suppressed, _, _, _), receipts) =
        apply_upper_staff_duplicate_visible_rest_suppression_with_receipts(&xml, 8, &owned);
    assert_eq!(seen, 1);
    assert_eq!(suppressed, 0);
    assert_eq!(protected, xml);
    assert!(receipts.is_empty());
    receipts.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);

    let ((unbound, seen, suppressed, _, _, _), receipts) =
        apply_upper_staff_duplicate_visible_rest_suppression_with_receipts(
            &xml,
            8,
            &InteriorRestReadSet::default(),
        );
    assert_eq!(seen, 1);
    assert_eq!(suppressed, 1);
    assert!(unbound[bound_start..].trim_start().starts_with("<forward>"));
    assert!(unbound[pause.start..].starts_with(rest));
    assert_eq!(receipts.len(), 1);
    receipts.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
}

#[test]
fn a_bound_barline_rest_does_not_spend_the_unbound_duplicate_budget() {
    let (source, stats) =
        crate::midi_seed::boundary_rest_role::tests::declared_boundary_rest_fixture();
    let seed = &stats.rhythmic_courses;
    let received =
        crate::arrangement::OwnedRhythmicContinuation::receive_test_seed(seed, &source).unwrap();
    let mut roles = received.interior_role_epoch(&source).unwrap();
    let original = roles.rest_read_set(&source).unwrap();
    let carriers: Vec<_> = original.boundary_carriers().collect();
    let [(first, first_root), (second, second_root)] = carriers.as_slice() else {
        panic!("expected the two separately carried rests at the barline");
    };
    let first_rest = &source[first.clone()];
    let second_rest = &source[second.clone()];
    let earlier = format!(
        "{first_rest}<backup><duration>{}</duration></backup>",
        ir14_test_rest_duration(first_rest),
    );
    let later = format!(
        "<backup><duration>{}</duration></backup>{second_rest}",
        ir14_test_rest_duration(second_rest),
    );
    let mut xml = source.clone();
    xml.insert_str(second.end, &later);
    xml.insert_str(first.start, &earlier);
    roles
        .carry_operations(
            &source,
            &xml,
            &[
                (first.start..first.start, &earlier),
                (second.end..second.end, &later),
            ],
            "synthetic IR14 barline duplicates",
        )
        .unwrap();
    let owned = roles.rest_read_set(&xml).unwrap();
    let shift = earlier.len();
    let protected_span = first.start + shift..first.end + shift;
    let extra_start = second.end + shift + later.len() - second_rest.len();
    let unbound_span = extra_start..extra_start + second_rest.len();
    assert_eq!(
        owned.boundary_root(protected_span.start, protected_span.end),
        Some(*first_root)
    );
    assert_eq!(
        owned.boundary_root(second.start + shift, second.end + shift),
        Some(*second_root)
    );

    let candidates = super::upper_staff_duplicate_visible_rest_suppression_candidates(&xml);
    let candidate_spans: Vec<_> = candidates
        .iter()
        .map(|(_, start, end, ..)| *start..*end)
        .collect();
    assert_eq!(candidate_spans, [protected_span.clone(), unbound_span]);
    let candidates_with_rest_duty: Vec<_> = candidate_spans
        .iter()
        .filter(|span| owned.contains_rest_duty(span.start, span.end))
        .collect();
    assert_eq!(candidates_with_rest_duty, [&protected_span]);

    let ((after, seen, suppressed, _, _, _), receipts) =
        apply_upper_staff_duplicate_visible_rest_suppression_with_receipts(&xml, 1, &owned);
    assert_eq!(seen, 2);
    assert_eq!(suppressed, 1);
    assert_eq!(&after[first.start + shift..first.end + shift], first_rest);
    assert_eq!(
        &after[second.start + shift..second.end + shift],
        second_rest
    );
    assert_eq!(&after[..extra_start], &xml[..extra_start]);
    assert!(after[extra_start..].trim_start().starts_with("<forward>"));
    assert!(after.ends_with(&xml[extra_start + second_rest.len()..]));
    assert_eq!(receipts.len(), 1);
    let continued = receipts
        .interior_rest_reads_after(Some(&roles), &xml, &after, "synthetic IR14 handover")
        .unwrap();
    assert_eq!(
        continued.boundary_root(first.start + shift, first.end + shift),
        Some(*first_root)
    );
    assert_eq!(
        continued.boundary_root(second.start + shift, second.end + shift),
        Some(*second_root)
    );
    receipts.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
}

fn ir14_test_rest_duration(rest: &str) -> u32 {
    roxmltree::Document::parse(rest)
        .unwrap()
        .root_element()
        .children()
        .find(|child| child.has_tag_name("duration"))
        .unwrap()
        .text()
        .unwrap()
        .parse()
        .unwrap()
}
