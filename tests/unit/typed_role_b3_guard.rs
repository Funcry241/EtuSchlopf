#[test]
fn frozen_voice_closure_keeps_the_owned_rest_and_replaces_an_independent_shadow() {
    use crate::master_state_identity::{RenderDiscardReason, RenderTransitionReceipts};

    let (seed, mut roles, pause) =
        crate::midi_seed::interior_rest_role::tests::printable_interior_role_fixture();
    let after_measure = pause.end + seed[pause.end..].find("</measure>").unwrap() + "</measure>".len();
    // A balanced insertion in a different voice interrupts physical
    // adjacency without changing any interval of the original role.
    let interruption = "<note><rest/><duration>24</duration><voice>1</voice><type>16th</type><staff>1</staff></note><backup><duration>24</duration></backup>";
    let independent_scope = parse_atomic_notes(&seed).iter().map(|note| note.measure.as_str()
        .parse::<usize>().unwrap()).max().unwrap() + 1;
    let independent = format!(
        r#"<measure number="{independent_scope}"><note><rest/><duration>192</duration><voice>2</voice><type>half</type><staff>2</staff></note><backup><duration>192</duration></backup><note><pitch><step>A</step><octave>3</octave></pitch><duration>192</duration><voice>4</voice><type>half</type><staff>2</staff></note></measure>"#
    );
    let xml = [&seed[..pause.end], interruption, &seed[pause.end..after_measure], &independent, &seed[after_measure..]].concat();
    roles.carry_operations(
        &seed,
        &xml,
        &[(pause.end..pause.end, interruption), (after_measure..after_measure, &independent)],
        "synthetic incoming operations",
    ).unwrap();
    let voices =
        crate::structural_write_authority::frozen_serialized_voice_plan_for_rest_role_replay_test("4", "2");
    let unprotected = final_visible_shadow_bookkeeping_replacements_with_voice_binding(&xml, &voices).unwrap();
    let owned = roles.rest_read_set(&xml).unwrap();
    let protected = super::final_visible_shadow_bookkeeping_replacements_protecting_roles(&xml, &voices, &owned).unwrap();
    assert!(unprotected.iter().any(|(start, end, _)| (*start..*end) == pause));
    assert_eq!(unprotected.len(), protected.len() + 1);
    assert!(protected.iter().any(|(start, _, _)| *start > after_measure + interruption.len()));

    let (post, receipt) = crate::structural_write_authority::apply_final_visible_rest_role_rewrite_authorized(
        &xml, protected,
    );
    let mut receipts = RenderTransitionReceipts::new();
    receipts.push_exact(receipt);
    let post = post.unwrap();
    let continued = receipts.interior_rest_reads_after(Some(&roles), &xml, &post, "Frozen voice closure test").unwrap();
    assert!(parse_atomic_notes(&post).iter().any(|note| {
        continued.contains_note(note.note_start, note.note_end)
            && &post[note.note_start..note.note_end] == &seed[pause.clone()]
    }));
    receipts.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
}
