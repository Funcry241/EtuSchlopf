use super::*;

#[test]
fn k4_beam_may_not_merge_two_early_places() {
    for (offset, scale, shift, reverse) in [
        (0, 1, 0, false),
        (96, 1, 0, false),
        (0, 1, 7, false),
        (0, 1, 0, true),
        (0, 2, 0, false),
        (96, 2, 7, true),
    ] {
        let mut ordered = [(8, 0, 71), (5, 1, 65)];
        if reverse {
            ordered.reverse();
        }
        let places = ordered
            .into_iter()
            .map(|(id, slot, pitch)| {
                let start = offset + scale * i64::from(slot) * 12;
                let end = start + 48 * scale;
                (
                    id,
                    ExactVoicePlace {
                        isolated_edges: false,
                        staff: 1,
                        slot,
                        voice: 1 + usize::from(slot) * 2,
                        start,
                        end,
                        pitch: pitch + shift,
                        parts: std::iter::once(start..end).collect(),
                        ranked: true,
                        open_reason: None,
                        relaxed: false,
                    },
                )
            })
            .collect::<Places>();
        let mut groups = Groups::default();
        let a = places[&ordered[0].0].voice;
        let b = places[&ordered[1].0].voice;
        groups.observe((1, 2, 0), a).unwrap();
        groups.observe((1, 2, 0), a).unwrap();
        groups.observe((2, 2, 0), b).unwrap();
        assert!(groups.observe((1, 2, 0), b).is_err());
        assert!(check_places(&places, &BTreeMap::from([(8, 1), (5, 3)])).is_ok());
        assert!(check_places(&places, &BTreeMap::from([(8, 1), (5, 1)])).is_err());
        assert!(check_places(&places, &BTreeMap::from([(8, 1)])).is_err());
    }
}
