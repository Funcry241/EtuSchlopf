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
