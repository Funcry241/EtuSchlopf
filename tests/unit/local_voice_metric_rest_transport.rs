use super::*;
use crate::arrangement::{ArrangementProfile, arrange_piano_musicxml_with_profile};
use crate::midi_seed::interior_rest_role::tests::emitted_in_meter;

#[test]
fn the_local_rest_authorization_continues_through_actual_arrangement_metric_fragments() {
    for (meter, length) in [("3", 288), ("4", 384)] {
        let (source, stats) = emitted_in_meter(&[(77, 0, length), (65, 144, 96)], meter);
        let seed = &stats.rhythmic_courses;
        let [group] = seed.local_voice_rests.as_slice() else {
            panic!(
                "expected an authored local line in {meter}: {}",
                stats.written_role_report
            );
        };
        let input_rest = group
            .rests
            .iter()
            .find(|rest| rest.interval == (0..144))
            .unwrap();
        let arranged = arrange_piano_musicxml_with_profile(
            &source,
            ArrangementProfile {
                rhythmic_courses: Some(seed),
                preserve_reference: true,
                ..Default::default()
            },
        );
        let courses = arranged.stats.rhythmic_courses.as_ref().unwrap();
        let state = OwnedRhythmicContinuation::receive(courses, &arranged.xml).unwrap();
        let mut pieces = state
            .occurrences
            .iter()
            .filter(|note| note.origin.root == input_rest.root)
            .collect::<Vec<_>>();
        pieces.sort_by_key(|piece| piece.origin.interval.start);
        let [first, second] = pieces.as_slice() else {
            panic!("expected metric normalization of one original rest into two pieces");
        };
        assert_eq!(
            (
                first.origin.interval.clone(),
                second.origin.interval.clone()
            ),
            (0..96, 96..144)
        );
        assert_ne!(first.creation, second.creation);

        let mut epoch = state.interior_role_epoch(&arranged.xml).unwrap();
        let reads = epoch.rest_read_set(&arranged.xml).unwrap();
        for piece in &pieces {
            assert!(reads.contains_local_line_duty(piece.bytes.start, piece.bytes.end));
            assert_eq!(
                reads.boundary_root(piece.bytes.start, piece.bytes.end),
                Some(piece.creation)
            );
            assert_ne!(piece.creation, input_rest.root);
        }

        let retain = BTreeSet::from([first.creation]);
        let selected = reads.with_retained_boundaries(&retain);
        assert_eq!(
            selected.boundary_carriers().collect::<Vec<_>>(),
            vec![(first.bytes.clone(), first.creation)]
        );
        let hidden =
            arranged.xml[first.bytes.clone()].replacen("<note", "<note print-object=\"no\"", 1);
        let edited = [
            &arranged.xml[..first.bytes.start],
            &hidden,
            &arranged.xml[first.bytes.end..],
        ]
        .concat();
        epoch
            .carry_operations(
                &arranged.xml,
                &edited,
                &[(first.bytes.clone(), &hidden)],
                "synthetic foreign metric rest edit",
            )
            .unwrap();
        let readings = epoch.rest_read_set(&edited).unwrap();
        assert!(readings.boundary_carriers().next().is_none());
    }
}

#[test]
fn forecast_filters_only_local_rest_carriers_by_exact_creation() {
    let state = OwnedRhythmicContinuation::synthetic_pitched_received_for_test(
        &[(0, 24, 1, 65), (1, 144, 1, 69), (2, 240, 1, 72)],
        1,
    );
    let [historical, local_first, local_second, unrelated] =
        std::array::from_fn(|index| state.occurrences[index].creation);
    let written = (10, 20);
    let boundary = (30, 40);
    let first = (50, 60);
    let second = (70, 80);

    for (proof, accepted_local) in [(unrelated, None), (local_second, Some(local_second))] {
        let reads = InteriorRestReadSet {
            written: BTreeSet::from([written]),
            boundary: BTreeMap::from([
                (boundary, historical),
                (first, local_first),
                (second, local_second),
            ]),
            local_lines: BTreeSet::from([first, second]),
        };
        let filtered = reads.with_proven_local_rest_carriers(&BTreeSet::from([proof]));

        assert!(filtered.contains_placement_note(written.0, written.1));
        assert!(filtered.contains_rest_duty(written.0, written.1));
        assert_eq!(
            filtered.boundary_root(boundary.0, boundary.1),
            Some(historical)
        );
        assert!(filtered.contains_rest_duty(boundary.0, boundary.1));
        assert!(!filtered.contains_local_line_duty(boundary.0, boundary.1));
        assert!(!filtered.contains_rest_duty(first.0, first.1));
        assert!(!filtered.contains_local_line_duty(first.0, first.1));
        assert_eq!(filtered.boundary_root(second.0, second.1), accepted_local);
        assert_eq!(
            filtered.contains_rest_duty(second.0, second.1),
            accepted_local.is_some()
        );
        assert_eq!(
            filtered.contains_local_line_duty(second.0, second.1),
            accepted_local.is_some()
        );
    }
}

#[test]
fn local_stem_write_requires_the_exact_complete_sounding_note() {
    let before = "<note><pitch><step>E</step><octave>4</octave></pitch><duration>48</duration><voice>3</voice><stem>down</stem><staff>1</staff></note>";
    let after = before.replace("<stem>down</stem>", "<stem>up</stem>");
    assert!(only_plain_stem_direction_changed(before, &after));
    assert!(only_plain_stem_direction_changed(&after, before));
    for foreign in [
        after.replace("<step>E</step>", "<step>F</step>"),
        after.replace("<voice>3</voice>", "<voice>5</voice>"),
        after.replace("<duration>48</duration>", "<duration>24</duration>"),
        after.replace("<note>", "<note print-object=\"no\">"),
        after.replace("<stem>up</stem>", "<stem default-y=\"10\">up</stem>"),
        after.replace("</note>", "<beam number=\"1\">end</beam></note>"),
    ] {
        assert!(!only_plain_stem_direction_changed(before, &foreign));
    }
    let rest = "<note><rest/><duration>48</duration><voice>3</voice><stem>down</stem><staff>1</staff></note>";
    assert!(!only_plain_stem_direction_changed(
        rest,
        &rest.replace("<stem>down</stem>", "<stem>up</stem>")
    ));
}
