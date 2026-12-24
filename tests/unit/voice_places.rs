use super::*;

fn cases(
    rows: &[(i64, i64, u8, u8)],
    mut test: impl FnMut(&MidiSeedRhythmicCourses, &str, &[usize]),
) {
    for (offset, scale, shift, reverse) in [
        (0, 1, 0, false),
        (96, 1, 0, false),
        (0, 1, 7, false),
        (0, 1, 0, true),
        (0, 2, 0, false),
        (96, 2, 7, true),
    ] {
        let mut events = rows
            .iter()
            .map(|&(a, n, k, _)| (offset + scale * a, scale * n, k + shift, 0))
            .collect::<Vec<_>>();
        if reverse {
            events.reverse();
        }
        let (data, time, mut notes) = input(&events);
        if reverse {
            notes.reverse();
        }
        let mut ids = Vec::new();
        for &(a, _, k, staff) in rows {
            let item = notes
                .iter_mut()
                .find(|t| t.pos == offset + scale * a && t.midi == i32::from(k + shift))
                .unwrap();
            item.staff = staff;
            ids.push(item.source_ordinal);
        }
        let mut rhythm = plan(&data, &time, &notes);
        let receipt = rhythm.voice_plan_v().unwrap();
        let seal = receipt.fingerprint();
        assert_eq!(receipt.read(seal).unwrap().len(), rows.len());
        let (_, mapping) = interior_rest_role::admitted_presentation(
            &rhythm,
            tonal_spelling::SeedPitchPlan::base(None),
            &mut String::new(),
        )
        .unwrap();
        assert!(mapping.is_empty());
        let (xml, _, _) =
            build_musicxml("Synthetic", &notes, rhythm.metric.len(), &mut rhythm, None).unwrap();
        rhythm.validate_seed_binding(&xml).unwrap();
        for stage in ["Seed", "Freeze", "Master", "Print"] {
            let receipt = rhythm.voice_plan_v().unwrap();
            assert!(receipt.read(seal).is_ok());
            receipt
                .verify_xml(
                    stage,
                    &xml,
                    rhythm
                        .occurrences
                        .iter()
                        .filter_map(|o| o.source.map(|id| (id, o.bytes.clone()))),
                )
                .unwrap();
        }
        test(&rhythm, &xml, &ids);
    }
}
fn slots(c: &MidiSeedRhythmicCourses, keys: &[usize]) -> Vec<usize> {
    let receipt = c.voice_plan_v().unwrap();
    let places = receipt.read(receipt.fingerprint()).unwrap();
    keys.iter().map(|i| places[i].voice).collect()
}
fn change_one(c: &MidiSeedRhythmicCourses, xml: &str, index: usize, old: &str, new: &str) {
    assert_eq!(old.len(), new.len());
    let mut changed = xml.to_owned();
    let range = c.occurrences[index].bytes.clone();
    let original = &xml[range.clone()];
    assert!(original.contains(old));
    changed.replace_range(range, &original.replace(old, new));
    assert_ne!(changed, xml);
    let error = c.verify_first_voices(&changed).unwrap_err();
    assert!(format!("{error:#}").contains("VoicePlanV/Seed"));
}

#[test]
fn k1_reject_detached_continuation() {
    cases(&[(48, 432, 75, 1), (96, 24, 67, 1)], |c, xml, ids| {
        let i = c
            .planned
            .iter()
            .position(|p| p.source == Some(ids[0]) && p.tie_stop)
            .unwrap();
        change_one(c, xml, i, "<staff>1", "<staff>2");
    });
}

#[test]
fn k2_four_independent_places() {
    cases(
        &[
            (0, 192, 77, 1),
            (0, 144, 72, 1),
            (0, 96, 68, 1),
            (48, 24, 63, 1),
        ],
        |c, _, ids| {
            assert_eq!(slots(c, ids), [1, 3, 5, 7]);
        },
    );
}

#[test]
fn k3_crossing_keeps_interval_slots() {
    cases(
        &[(0, 24, 76, 1), (0, 72, 67, 1), (48, 24, 61, 1)],
        |c, _, ids| {
            let v = slots(c, ids);
            assert_eq!(v[0], v[2]);
            assert_ne!(v[0], v[1]);
            let plan = c.voice_plan_v().unwrap();
            assert!(
                plan.read(plan.fingerprint())
                    .unwrap()
                    .values()
                    .all(|p| !p.ranked)
            );
        },
    );
}

#[test]
fn k5_inner_rest_does_not_assign_a_voice() {
    cases(
        &[(0, 144, 78, 1), (0, 24, 69, 1), (72, 24, 67, 1)],
        |c, _, ids| {
            assert!(c.presentation_voices.is_empty());
            assert_eq!(slots(c, ids), [1, 3, 3]);
            assert!(
                c.planned
                    .iter()
                    .any(|r| r.source.is_none() && r.source_voice == Some(3))
            );
        },
    );
}

#[test]
fn k6_disconnected_components_reuse_places() {
    cases(
        &[
            (0, 72, 74, 1),
            (0, 48, 70, 1),
            (0, 24, 63, 1),
            (96, 24, 66, 1),
            (96, 48, 75, 1),
        ],
        |c, _, ids| {
            assert_eq!(slots(c, ids), [1, 3, 5, 3, 1]);
        },
    );
}

#[test]
fn k7_reject_swaps_chord_drift_false_attack_and_foreign_receipt() {
    let mut previous = None;
    cases(
        &[(0, 432, 75, 1), (0, 432, 71, 1), (48, 24, 63, 1)],
        |c, xml, ids| {
            let receipt = c.voice_plan_v().unwrap();
            let seal = receipt.fingerprint();
            assert!(receipt.read(seal ^ 1).is_err());
            if let Some(other) = previous
                && other != seal
            {
                assert!(receipt.read(other).is_err());
            }
            previous = Some(seal);
            let swapped = xml
                .replace("<voice>1", "<voice>9")
                .replace("<voice>3", "<voice>1")
                .replace("<voice>9", "<voice>3");
            assert!(c.verify_first_voices(&swapped).is_err());
            let chord = c
                .planned
                .iter()
                .position(|p| p.source.is_some() && p.chord)
                .unwrap();
            change_one(c, xml, chord, "<voice>1", "<voice>3");
            let tied = c
                .planned
                .iter()
                .position(|p| p.source == Some(ids[0]) && p.tie_stop)
                .unwrap();
            change_one(c, xml, tied, "type=\"stop\"", "type=\"open\"");
            let mut heads = c
                .occurrences
                .iter()
                .filter_map(|o| o.source.map(|id| (id, o.bytes.clone())))
                .collect::<Vec<_>>();
            heads[0].0 = usize::MAX;
            assert!(receipt.verify_xml("Print", xml, heads).is_err());
        },
    );
}

#[test]
fn k8_separate_staff_preserves_all_upper_places() {
    let upper = [(0, 96, 68, 1), (0, 48, 74, 1), (24, 48, 61, 1)];
    let mut initial = vec![];
    cases(&upper, |c, _, ids| initial.push(slots(c, ids)));
    let mut both = upper.to_vec();
    both.extend([(0, 48, 58, 2), (24, 48, 52, 2)]);
    let mut expected = initial.into_iter();
    cases(&both, |c, _, ids| {
        let v = slots(c, ids);
        assert_eq!(&v[..3], expected.next().unwrap());
        assert_eq!(&v[3..], &[2, 4]);
    });
    assert!(expected.next().is_none());
}
