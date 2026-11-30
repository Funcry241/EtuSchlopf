use super::*;

fn note(fifths: i32, midi: i32, duration: i64, staff: usize, voice: usize, chord: bool) -> String {
    let (step, alter, octave) = crate::model::key_spelling::diatonic_pitch(fifths, midi)
        .unwrap_or_else(|| {
            let (step, alter, octave) =
                crate::model::key_spelling::diatonic_pitch(fifths, midi + 1)
                    .expect("test accidental has a diatonic upper neighbor");
            (step, alter - 1, octave)
        });
    let prefix = if duration == 0 {
        "<grace slash=\"yes\"/>"
    } else if chord {
        "<chord/>"
    } else {
        ""
    };
    let duration = if duration == 0 {
        String::new()
    } else {
        format!("<duration>{duration}</duration>")
    };
    format!(
        "<note>{prefix}<pitch><step>{step}</step><alter>{alter}</alter><octave>{octave}</octave></pitch>{duration}<voice>{voice}</voice><staff>{staff}</staff></note>"
    )
}

fn cadence(fifths: i32, tonic: i32, number: i32, grace: bool) -> String {
    let head = |relative, duration, chord| note(fifths, tonic + relative, duration, 1, 1, chord);
    let mut upper = [
        head(14, 10, false),
        head(12, 10, false),
        head(18, if grace { 0 } else { 10 }, false),
        head(16, 10, !grace),
        head(14, 10, false),
        head(19, 20, false),
        head(11, 20, true),
    ]
    .concat();
    upper.push_str("<backup><duration>60</duration></backup>");
    for (relative, chord, voice) in [
        (-3, false, 2),
        (6, true, 2),
        (2, false, 2),
        (6, false, 4),
        (2, false, 2),
        (5, false, 2),
        (2, false, 2),
    ] {
        let mut written = note(fifths, tonic + relative, 10, 2, voice, chord);
        if relative == 5 {
            written = written.replace("</note>", "<accidental>natural</accidental></note>");
        }
        upper.push_str(&written);
    }
    upper.push_str("<backup><duration>20</duration></backup>");
    upper.push_str(&note(fifths, tonic - 5, 20, 2, 4, false));
    let final_chord = [
        head(12, 20, false),
        head(16, 20, true),
        "<backup><duration>20</duration></backup>".to_string(),
        note(fifths, tonic - 12, 20, 2, 2, false),
    ]
    .concat();
    format!(
        "<score-partwise><part id=\"P\"><measure number=\"{number}\"><attributes><divisions>10</divisions><key><fifths>{fifths}</fifths><mode>major</mode></key><staves>2</staves></attributes>{upper}</measure><measure number=\"{}\">{final_chord}</measure></part></score-partwise>",
        number + 1
    )
}

fn plans(xml: &str) -> Vec<FunctionalRespellingPlan> {
    bound_key_diatonic_plans(xml, &parse_atomic_notes(xml), None)
        .map(|(plans, _)| plans)
        .unwrap_or_default()
        .into_iter()
        .filter(|plan| plan.kind == FunctionalRespellingKind::SecondaryDominant)
        .collect()
}

#[test]
fn complete_applied_dominant_triad_supports_written_third_in_bound_major_keys() {
    for (fifths, tonic, third) in [(4, 52, "A"), (3, 57, "D"), (0, 48, "F")] {
        let xml = cadence(fifths, tonic, 12 + fifths, false);
        let passing_seventh = note(fifths, tonic + 12, 10, 1, 1, false);
        let fifth = note(fifths, tonic + 9, 10, 1, 1, false);
        let triad_only = xml.replace(&passing_seventh, &fifth);
        assert_eq!(plans(&triad_only).len(), 3);
        assert_eq!(plans(&xml).len(), 3);
        let ((written, audit), receipt) = apply_key_signature_enharmonic_spelling_render_write(
            &xml,
            "secondary dominant fixture",
            Path::new("synthetic.render.musicxml"),
        );
        assert_eq!(audit.secondary_dominant_respellings, 3);
        assert_eq!(
            written
                .matches(&format!("<step>{third}</step><alter>1</alter>"))
                .count(),
            3
        );
        assert_eq!(
            written.matches("<accidental>natural</accidental>").count(),
            1
        );
        assert!(plans(&written).is_empty());
        let mut receipts = crate::master_state_identity::RenderTransitionReceipts::new();
        receipts.push_block(receipt, &written);
        receipts
            .discard_unadopted(crate::master_state_identity::RenderDiscardReason::ReadOnlyProbe);
    }
}

#[test]
fn missing_function_or_grace_refuses_the_entire_group() {
    let xml = cadence(4, 52, 29, false);
    let candidates = plans(&xml);
    assert_eq!(candidates.len(), 3);
    for plan in candidates {
        let block = &xml[plan.note_start..plan.note_end];
        let mut mixed = xml.clone();
        mixed.replace_range(
            plan.note_start..plan.note_end,
            &functional_note_pitch_candidate(block, plan.step, plan.alter, plan.octave),
        );
        assert!(plans(&mixed).is_empty());
    }
    for rejected in [
        cadence(4, 52, 29, true),
        xml.replacen(
            &note(4, 66, 10, 1, 1, false),
            &note(4, 64, 10, 1, 1, false),
            1,
        ),
        xml.replace(&note(4, 68, 10, 1, 1, true), &note(4, 68, 10, 1, 9, true)),
        xml.replace(&note(4, 47, 20, 2, 4, false), &note(4, 49, 20, 2, 4, false)),
        xml.replace(&note(4, 40, 20, 2, 2, false), &note(4, 47, 20, 2, 2, false)),
        cadence(0, 48, 29, false).replace("<mode>major</mode>", "<mode>minor</mode>"),
        cadence(0, 48, 29, false).replace("<mode>major</mode>", ""),
    ] {
        assert!(plans(&rejected).is_empty(), "{rejected}");
    }
}

#[test]
fn independent_candidate_duplication_changes_each_complete_group() {
    const END: &str = "</part></score-partwise>";
    let first = cadence(4, 52, 12, false);
    let second = cadence(4, 52, 14, false);
    let first_measures = first.strip_suffix(END).expect("score end");
    let second_measures = second[second.find("<measure ").expect("measure start")..]
        .strip_suffix(END)
        .expect("score end");
    let (opening, after_key) = second_measures
        .split_once("<attributes>")
        .expect("opening attributes");
    let (_, contents) = after_key
        .split_once("</attributes>")
        .expect("attributes end");
    let combined = format!("{first_measures}{opening}{contents}{END}");
    let selected = plans(&combined);
    assert_eq!(selected.len(), 6);
    assert_eq!(
        selected
            .iter()
            .filter(|plan| plan.note_start < first_measures.len())
            .count(),
        3
    );
    assert_eq!(
        selected
            .iter()
            .filter(|plan| plan.note_start >= first_measures.len())
            .count(),
        3
    );
}
