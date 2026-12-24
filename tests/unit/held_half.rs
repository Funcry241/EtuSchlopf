use super::*;

fn part(step: &str, head: bool, member: bool, divisions: i64) -> String {
    let (ticks, kind, tie) = if head {
        (divisions * 2, "half", "start")
    } else {
        (divisions / 4, "16th", "stop")
    };
    let chord = if member { "<chord/>" } else { "" };
    format!(
        r#"<note>{chord}<pitch><step>{step}</step><octave>4</octave></pitch><duration>{ticks}</duration><tie type="{tie}"/><voice>2</voice><type>{kind}</type><staff>2</staff><notations><tied type="{tie}"/></notations></note>"#
    )
}

fn written(body: &str, divisions: i64) -> String {
    format!(
        r#"<measure number="SyntheticMeasure">{body}<note><rest/><duration>{}</duration><voice>2</voice><staff>2</staff></note></measure>"#,
        divisions * 7 / 4
    )
}

fn parts(xml: &str, divisions: i64) -> Vec<i64> {
    let mut stats = VisibleLedgerStats::default();
    let (out, _) = normalize_visible_note_values(
        xml,
        RhythmContext {
            divisions,
            ..Default::default()
        },
        &mut stats,
        None,
        false,
    );
    collect_raw_notes(&out)
        .iter()
        .filter(|n| n.text.contains("<pitch>"))
        .map(|n| extract_first_i64(&n.text, "duration").unwrap())
        .collect()
}

#[test]
fn written_release_survives_either_chord_order_and_equivalent_divisions() {
    for div in [48, 96, 480] {
        let start = part("C", true, false, div) + &part("G", true, true, div);
        for (lower, upper) in [("G", "C"), ("C", "G")] {
            let body =
                start.clone() + &part(lower, false, false, div) + &part(upper, false, true, div);
            assert_eq!(
                parts(&written(&body, div), div),
                [div * 2, div * 2, div / 4, div / 4]
            );
        }
    }
}

#[test]
fn a_new_attack_or_incomplete_tie_cannot_authorize_the_half() {
    let head = part("C", true, false, 96);
    let tail = part("C", false, false, 96);
    assert_eq!(parts(&written(&(head.clone() + &tail), 96), 96), [192, 24]);
    for invalid in [
        part("D", false, false, 96),
        tail.replace("<tie type=\"stop\"/>", ""),
        tail.replace("<tied type=\"stop\"/>", ""),
        tail.replace(
            "<tied type=\"stop\"/>",
            "<tied type=\"stop\"/><tied type=\"stop\"/>",
        ),
        tail.replace("<tie type=\"stop\"/>", "")
            .replace("<notations><tied type=\"stop\"/></notations>", ""),
        tail.replace("<voice>2", "<voice>3"),
        tail.replace("<staff>2", "<staff>1"),
        tail.replace("<type>16th", "<type>eighth"),
        tail.replace("</notations>", "<slur type=\"stop\"/></notations>"),
        tail.replace("<note>", "<note print-object=\"no\">"),
        tail.clone() + &part("G", false, true, 96),
    ] {
        let changed = written(&(head.clone() + &invalid), 96);
        assert_eq!(parts(&changed, 96)[0], 96, "{invalid}");
    }
}

#[test]
fn incomplete_chords_and_ambiguous_continuations_keep_the_previous_split() {
    let head = part("D", true, false, 96);
    let tail = part("D", false, false, 96);
    let backup = "<backup><duration>24</duration></backup>";
    for body in [
        head.clone() + &part("A", true, true, 96) + &tail,
        head.clone() + &tail + backup + &tail,
        head.clone()
            + &tail
            + backup
            + "<note><rest/><duration>24</duration><voice>2</voice><staff>2</staff></note>",
        head.clone() + &part("D", true, true, 96) + &tail + &part("D", false, true, 96),
    ] {
        assert_eq!(parts(&written(&body, 96), 96)[0], 96);
    }
    let xml = written(&(head + &tail), 96);
    assert_eq!(
        parts(&xml.replace("<measure ", "<measure implicit=\"yes\" "), 96)[0],
        96
    );
    assert_eq!(
        parts(&xml.replace("<duration>168", "<duration>120"), 96)[0],
        96
    );
}

#[test]
fn original_interval_and_creations_survive_repeated_normalization() {
    use crate::midi_seed::rhythmic_course_creation_tests::arrangement_source_lengths_fixture;
    for tail in [24, 48, 72] {
        for copies in [1, 2] {
            let rows = (0..copies)
                .flat_map(|i| {
                    let at = i as i64 * 384;
                    [
                        (i * 2, at, 192 + tail, 2, 48),
                        (i * 2 + 1, at + 192 + tail, 192 - tail, 2, 50),
                    ]
                })
                .collect::<Vec<_>>();
            let (input, seed) = arrangement_source_lengths_fixture(&rows, copies);
            let result = arrange_piano_musicxml_with_profile(
                &input,
                ArrangementProfile {
                    rhythmic_courses: Some(&seed),
                    preserve_reference: true,
                    ..Default::default()
                },
            );
            let courses = result.stats.rhythmic_courses.as_ref().unwrap();
            let mut state = OwnedRhythmicContinuation::receive(courses, &result.xml).unwrap();
            let mut xml = result.xml;
            for _ in 0..2 {
                let repeated = normalize_visible_rhythm_musicxml(&xml);
                let durations = collect_raw_notes(&repeated.xml)
                    .into_iter()
                    .filter(|n| n.text.contains("<step>C</step>"))
                    .map(|n| extract_first_i64(&n.text, "duration").unwrap())
                    .collect::<Vec<_>>();
                assert_eq!(durations, [192, tail].repeat(copies));
                if let Some(births) = repeated.stats.physical_births.first() {
                    let carried = state.continue_visible(births).unwrap();
                    assert!(carried.same_identities_as(&state));
                    carried.validate_binding(&repeated.xml).unwrap();
                    state = carried;
                } else {
                    state.validate_binding(&repeated.xml).unwrap();
                }
                xml = repeated.xml;
            }
        }
    }
}
