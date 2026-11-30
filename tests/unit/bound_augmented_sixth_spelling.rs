use super::*;

type WrittenPitch = (char, i32, i32);

fn note((step, alter, octave): WrittenPitch, duration: u8, staff: u8, chord: bool) -> String {
    let chord = if chord { "<chord/>" } else { "" };
    format!(
        "<note>{chord}<pitch><step>{step}</step><alter>{alter}</alter><octave>{octave}</octave></pitch><duration>{duration}</duration><voice>{staff}</voice><staff>{staff}</staff></note>"
    )
}

fn figure(closing: [WrittenPitch; 4], opening: [WrittenPitch; 4]) -> (String, String) {
    let mut upper = closing[3];
    upper.2 += 1;
    let mut before = note(upper, 12, 1, false);
    before.push_str(&note(upper, 24, 1, false));
    before.push_str("<backup><duration>36</duration></backup>");
    let mut initial = closing;
    initial[0].1 += 1;
    for (index, pitch) in initial.into_iter().enumerate() {
        before.push_str(&note(pitch, 12, 2, index != 0));
    }
    before.push_str(&note(opening[1], 12, 2, false));
    before.push_str(&note(closing[3], 12, 2, true));
    for (index, pitch) in closing.into_iter().enumerate() {
        before.push_str(&note(pitch, 12, 2, index != 0));
    }
    let after = opening
        .into_iter()
        .enumerate()
        .map(|(index, pitch)| note(pitch, 36, 2, index != 0))
        .collect();
    (before, after)
}

fn score(fifths: i32, number: i32, count: i32, (before, after): (String, String)) -> String {
    let mut contents = String::new();
    for copy in 0..count {
        let number = number + copy * 2;
        contents.push_str(&format!("<measure number=\"{number}\">"));
        if copy == 0 {
            contents.push_str(&format!("<attributes><divisions>12</divisions><key><fifths>{fifths}</fifths></key><staves>2</staves></attributes>"));
        }
        contents.push_str(&format!(
            "{before}</measure><measure number=\"{}\">{after}</measure>",
            number + 1
        ));
    }
    format!("<score-partwise><part id=\"P1\">{contents}</part></score-partwise>")
}

fn e_major_figure() -> (String, String) {
    figure(
        [('C', 0, 3), ('E', 0, 3), ('F', 1, 3), ('B', -1, 3)],
        [('B', 0, 2), ('E', 0, 3), ('G', 1, 3), ('B', 0, 3)],
    )
}

fn augmented_plans(xml: &str) -> Vec<FunctionalRespellingPlan> {
    bound_key_diatonic_plans(xml, &parse_atomic_notes(xml), None)
        .expect("fixed signature")
        .0
        .into_iter()
        .filter(|plan| plan.kind == FunctionalRespellingKind::AugmentedSixth)
        .collect()
}

#[test]
fn bound_cadence_transposes_and_duplicates_locally() {
    let a_major = || {
        figure(
            [('F', 0, 3), ('A', 0, 3), ('B', 0, 3), ('E', -1, 4)],
            [('E', 0, 3), ('A', 0, 3), ('C', 1, 4), ('E', 0, 4)],
        )
    };
    for (fifths, expected, example) in [(4, "A", e_major_figure()), (3, "D", a_major())] {
        for (number, count) in [(1, 1), (26, 2)] {
            let xml = score(fifths, number, count, example.clone());
            let plans = augmented_plans(&xml);
            assert_eq!(plans.len(), (5 * count) as usize);
            assert!(
                plans
                    .iter()
                    .all(|plan| (plan.step, plan.alter) == (expected, 1))
            );
            let ((written, audit), receipt) = apply_key_signature_enharmonic_spelling_render_write(
                &xml,
                "synthetic",
                Path::new("synthetic.render.musicxml"),
            );
            assert!(audit.written);
            assert_eq!(audit.augmented_sixth_respellings, plans.len());
            assert_eq!(
                functional_explicit_key_signatures(&written),
                functional_explicit_key_signatures(&xml)
            );
            assert!(augmented_plans(&written).is_empty());
            let mut receipts = crate::master_state_identity::RenderTransitionReceipts::new();
            receipts.push_block(receipt, &written);
            receipts.discard_unadopted(
                crate::master_state_identity::RenderDiscardReason::ReadOnlyProbe,
            );
        }
    }
}

#[test]
fn selected_major_context_projects_the_same_group_before_and_after_key_insertion() {
    use crate::arrangement::representation_transport::RepresentationStep;

    let xml = score(0, 31, 1, e_major_figure());
    let notes = parse_atomic_notes(&xml);
    let mut tonal = derive_tonal_spelling_decision(&xml, &notes);
    tonal.selected_profile = TONAL_EVIDENCE_PROFILES
        .iter()
        .copied()
        .find(|profile| profile.fifths == 4 && !profile.minor);
    tonal.scorewide_attempted = true;
    let keyed = xml.replacen("<fifths>0</fifths>", "<fifths>4</fifths>", 1);
    let count = |plans: Vec<FunctionalRespellingPlan>| {
        plans
            .iter()
            .filter(|plan| plan.kind == FunctionalRespellingKind::AugmentedSixth)
            .count()
    };
    for input in [&xml, &keyed] {
        let identity = RepresentationStep::recorded(input, input, Vec::new());
        assert_eq!(
            count(render_tonal_key_respelling_plans(&identity, &tonal, None)),
            5
        );
        assert_eq!(
            count(functional_respelling_plans_for_tonal_frame_from_measure(
                input, 4, 4, false, None
            )),
            5
        );
    }
}

#[test]
fn the_complete_group_is_refused_on_mixed_spelling_or_unproven_context() {
    let (before, after) = e_major_figure();
    let xml = score(4, 31, 1, (before.clone(), after.clone()));
    let plans = augmented_plans(&xml);
    assert_eq!(plans.len(), 5);
    for plan in plans {
        let mut mixed = xml.clone();
        let original = &xml[plan.note_start..plan.note_end];
        mixed.replace_range(
            plan.note_start..plan.note_end,
            &functional_note_pitch_candidate(original, plan.step, plan.alter, plan.octave),
        );
        assert!(augmented_plans(&mixed).is_empty());
        let mut editorial = xml.clone();
        editorial.replace_range(
            plan.note_start..plan.note_end,
            &original.replace(
                "</note>",
                "<accidental cautionary=\"yes\">flat</accidental></note>",
            ),
        );
        assert!(augmented_plans(&editorial).is_empty());
    }
    let wrong_resolution = after.replacen("<step>G</step><alter>1", "<step>G</step><alter>0", 1);
    let enharmonic_root = before.replacen("<step>F</step><alter>1", "<step>G</step><alter>-1", 1);
    let misaligned = before
        .replacen("<duration>12</duration>", "<duration>11</duration>", 1)
        .replacen("<duration>24</duration>", "<duration>25</duration>", 1);
    let gapped = before.replacen(&note(('B', -1, 3), 12, 2, true), "", 1);
    for rejected in [
        score(4, 31, 1, (before.clone(), wrong_resolution)),
        score(4, 31, 1, (enharmonic_root, after.clone())),
        score(4, 31, 1, (misaligned, after.clone())),
        score(4, 31, 1, (gapped, after)),
        xml.replace("</fifths></key>", "</fifths><mode>minor</mode></key>"),
    ] {
        assert!(augmented_plans(&rejected).is_empty());
    }
}
