use super::*;

const SCORE: &str = "<score-partwise><part><measure><note><rest/></note><note><pitch>D</pitch></note></measure></part></score-partwise>";

fn located(source: &str, text: &str) -> Range<usize> {
    let start = source.find(text).unwrap();
    start..start + text.len()
}

#[test]
fn complete_renderer_projection_ignores_only_inter_element_whitespace() {
    let indented = SCORE.replace("<note><rest", "<note>\n <rest");
    assert!(same_native_score_inputs(SCORE, &indented));

    let changed_beam = SCORE.replace("</pitch>", "</pitch><beam>begin</beam>");
    assert!(!same_native_score_inputs(SCORE, &changed_beam));
    let changed_tempo = SCORE.replace("<measure>", "<measure><direction tempo='80'/>");
    assert!(!same_native_score_inputs(SCORE, &changed_tempo));
    let changed_note = SCORE.replace("<pitch>D", "<pitch> D");
    assert!(!same_native_score_inputs(SCORE, &changed_note));
    let preserved = SCORE.replace("<note>", "<note xml:space='preserve'>");
    let preserved_indented = preserved.replace("<rest/>", " <rest/>");
    assert!(!same_native_score_inputs(&preserved, &preserved_indented));
}

#[test]
fn only_the_original_copy_may_carry_a_reformatted_neighbour() {
    let rest = "<note><rest/></note>";
    let chord = "<note><pitch>D</pitch></note>";
    let formatted = "<note> <pitch>D</pitch></note>";
    let rest_span = located(SCORE, rest);
    let chord_span = located(SCORE, chord);
    let source = FrozenNativeScope::new(vec![rest_span.clone(), chord_span.clone()]).unwrap();
    assert!(source.carry_operations(SCORE, SCORE, &[(chord_span.clone(), chord)]).is_none());

    let rendered = SCORE.replace(chord, formatted);
    let rest_target = located(&rendered, rest);
    let chord_target = located(&rendered, formatted);
    let copies = BTreeMap::from([
        ((rest_span.start, rest_span.end), &rest_target),
        ((chord_span.start, chord_span.end), &chord_target),
    ]);
    assert!(source.carry_copies(SCORE, &rendered, &copies).is_some());
    assert!(source.carry_copies(SCORE, &rendered, &BTreeMap::new()).is_none());

    let untracked = SCORE.replace("</measure>", "<barline/></measure>");
    assert!(source.carry_copies(SCORE, &untracked, &copies).is_none());
}

#[test]
fn exact_operations_shift_untouched_occurrences() {
    let rest_text = "<note><rest/></note>";
    let rest = located(SCORE, rest_text);
    let insertion = rest.start..rest.start;
    let rendered = SCORE.replace(rest_text, &format!("\n{rest_text}"));
    let source = FrozenNativeScope::new(vec![rest]).unwrap();
    let carried = source.carry_operations(SCORE, &rendered, &[(insertion, "\n")]).unwrap();
    assert_eq!(carried.0, vec![located(&rendered, rest_text)]);
}

#[test]
fn the_selected_source_reports_a_continued_pause_and_an_open_engraving_context_separately() {
    let (original, mut roles, _) =
        crate::midi_seed::interior_rest_role::tests::printable_interior_role_fixture();
    let first = roles.native_rest_binding_report(&original, "master").unwrap();
    assert_eq!(first.lines().count(), 1);
    assert!(first.contains("route=master"));
    assert!(first.contains("binding=continued; frozen_scope=unchanged"));

    let position = original.find("</attributes>").unwrap() + "</attributes>".len();
    let addition = "<direction><direction-type><words>Andante</words></direction-type></direction>";
    let mut edited = original.clone();
    edited.insert_str(position, addition);
    roles.carry_operations(&original, &edited, &[(position..position, addition)], "synthetic tempo")
        .unwrap();
    assert!(roles.native_rest_binding_report(&original, "render").is_err());
    let selected = roles.native_rest_binding_report(&edited, "render").unwrap();
    assert!(selected.contains("route=render"));
    assert!(selected.contains("binding=continued; frozen_scope=open; renderer_profile=unqualified"));
}

#[test]
fn beam_formatting_preserves_frozen_scope_only_with_the_actual_owner_copies() {
    use crate::pipeline::actual_beam_owner_capture_tests::{execute, input};

    let (normalized, _, _) = execute(&input());
    let before = normalized.replacen("<beam", "\n  <beam", 1);
    let (after, receipt, owner) = execute(&before);
    assert_ne!(before, after);
    assert!(same_native_score_inputs(&before, &after));
    let first = Document::parse(&before).unwrap();
    let spans = first.descendants().filter(|node| node.has_tag_name("note"))
        .map(|node| node.range()).collect();
    let frozen = FrozenNativeScope::new(spans).unwrap();
    let owner_copies = owner.original_copied_notes(&receipt, &before, &after).unwrap();
    let copies = owner_copies.iter().map(|(span, target)|
        ((span.start, span.end), target)).collect::<BTreeMap<_, _>>();
    assert!(frozen.carry_copies(&before, &after, &copies).is_some());

    let (other_after, other_receipt, _) = execute(&before);
    assert_eq!(other_after, after);
    assert!(owner.original_copied_notes(&other_receipt, &before, &after).is_err());
}
