use crate::midi_seed::interior_rest_role::tests::emitted_in_meter;

#[test]
fn emits_and_binds_both_edges_of_one_measure_local_line() {
    for (meter, measure_length) in [("3", 288), ("4", 384), ("6/8", 288)] {
        let (xml, stats) = emitted_in_meter(&[(77, 0, measure_length), (65, 96, 96)], meter);
        let seed = &stats.rhythmic_courses;
        let [group] = seed.local_voice_rests.as_slice() else {
            panic!(
                "expected one authored auxiliary line in {meter}: {}",
                stats.written_role_report
            );
        };
        assert_eq!(group.physical_measure, 0..measure_length);
        assert_eq!(
            group
                .sounding
                .iter()
                .map(|row| row.interval.end - row.interval.start)
                .sum::<i64>(),
            96
        );
        assert!(group.sounding.iter().all(|row| row.source == Some(1)));
        assert_eq!(group.rests.first().unwrap().interval.start, 0);
        assert_eq!(group.rests.last().unwrap().interval.end, measure_length);
        assert_eq!(
            group
                .rests
                .iter()
                .map(|rest| rest.interval.end - rest.interval.start)
                .sum::<i64>(),
            measure_length - 96
        );
        for rest in &group.rests {
            let actual = seed
                .occurrences
                .iter()
                .find(|row| row.creation == rest.root)
                .unwrap();
            assert_eq!(actual.interval, rest.interval);
            assert!(actual.source.is_none());
            let node = roxmltree::Document::parse(xml[actual.bytes.clone()].trim()).unwrap();
            let note = node.root_element();
            assert!(note.children().any(|child| child.has_tag_name("rest")));
            assert_ne!(note.attribute("print-object"), Some("no"));
            assert_eq!(
                note.children()
                    .find(|child| child.has_tag_name("voice"))
                    .and_then(|voice| voice.text())
                    .unwrap()
                    .parse::<usize>()
                    .unwrap(),
                group.sounding[0].written_voice
            );
        }
        assert!(
            stats
                .written_role_report
                .contains("LocalVoiceRestAdmission: groups=1")
        );
        assert!(stats.written_role_report.contains(
            "register=below; seed_prior_tie_sources={}; seed_next_tie_sources={}"
        ), "{}", stats.written_role_report);
    }
}

#[test]
fn does_not_extend_a_line_into_a_measure_where_it_has_no_sounding_source() {
    let (_, stats) = emitted_in_meter(&[(77, 0, 288), (65, 0, 96), (79, 288, 288)], "3");
    let groups = &stats.rhythmic_courses.local_voice_rests;
    assert_eq!(groups.len(), 1, "{}", stats.written_role_report);
    let group = &groups[0];
    assert_eq!(group.physical_measure, 0..288);
    assert_eq!(group.rests[0].interval.start, 96);
    assert_eq!(group.rests.last().unwrap().interval.end, 288);
}

#[test]
fn does_not_infer_a_common_line_from_a_reused_cursor() {
    let (xml, stats) = emitted_in_meter(
        &[(77, 0, 144), (65, 48, 48), (79, 192, 192), (67, 240, 48)],
        "4",
    );
    assert!(stats.rhythmic_courses.local_voice_rests.is_empty());
    assert!(
        stats
            .written_role_report
            .contains("outcome=no_proof; reason=IndependentLine"),
        "{}",
        stats.written_role_report
    );
    let music = roxmltree::Document::parse(&xml).unwrap();
    assert!(
        music
            .descendants()
            .filter(|node| node.has_tag_name("rest"))
            .count()
            > 1
    );
}

#[test]
fn distinguishes_the_other_lines_sound_at_the_same_pitch_in_the_gap() {
    let (_, stats) = emitted_in_meter(&[(67, 0, 384), (67, 96, 96)], "4");
    let [group] = stats.rhythmic_courses.local_voice_rests.as_slice() else {
        panic!("expected distinct written-time source occurrences: {}", stats.written_role_report);
    };
    assert!(group.sounding.iter().all(|member| member.source == Some(1)));
    assert_eq!(group.rests.first().unwrap().interval.start, 0);
    assert_eq!(group.rests.last().unwrap().interval.end, 384);
    assert!(stats.written_role_report.contains("register=open;"), "{}", stats.written_role_report);
}

#[test]
fn boundary_report_requires_a_unique_matching_source_fragment() {
    use super::{BTreeMap, BTreeSet, plan, tied_boundary_sources};

    let (_, stats) = emitted_in_meter(&[(77, 0, 384), (65, 96, 96)], 4);
    let mut seed = stats.rhythmic_courses;
    let groups = plan(&seed, &stats.notation_time, &mut String::new());
    let [group] = groups.as_slice() else { panic!("expected one authored line"); };
    let staff_by_course = seed.courses.iter().map(|course| (course.creation, course.staff))
        .collect::<BTreeMap<_, _>>();
    let row = &mut seed.planned[group.sounding[0]];
    let source = row.source.unwrap();
    row.tie_start = true;
    row.interval.end = group.physical_measure.end;
    let mut continuation = row.clone();
    continuation.interval = group.physical_measure.end..group.physical_measure.end + 96;
    continuation.tie_stop = true;
    continuation.tie_start = false;
    seed.planned.push(continuation.clone());
    assert_eq!(
        tied_boundary_sources(&seed, group, &staff_by_course),
        (BTreeSet::new(), BTreeSet::from([source]))
    );
    seed.planned.push(continuation);
    assert_eq!(
        tied_boundary_sources(&seed, group, &staff_by_course),
        (BTreeSet::new(), BTreeSet::new())
    );
}
