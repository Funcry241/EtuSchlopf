use super::*;
fn t(id: usize, on: i64, end: i64, pitch: i32) -> Tone {
    Tone {
        id,
        on,
        end,
        pitch,
        staff: 1,
    }
}
fn find(p: &[Placement], id: usize) -> &Placement {
    p.iter()
        .find(|q| q.node.tones.iter().any(|t| t.id == id))
        .unwrap()
}
fn transformed(v: &[Tone], mut test: impl FnMut(&[Tone], i64, i64, bool)) {
    for (x, k, shift, flip, rev) in [
        (0, 1, 0, false, false),
        (0, 1, 5, false, false),
        (53, 1, 0, false, false),
        (0, 2, 0, false, false),
        (0, 1, 0, false, true),
        (0, 1, 0, true, false),
        (71, 2, -3, true, true),
    ] {
        let mut input = v
            .iter()
            .map(|n| Tone {
                on: x + k * n.on,
                end: x + k * n.end,
                pitch: shift + if flip { 128 - n.pitch } else { n.pitch },
                ..*n
            })
            .collect::<Vec<_>>();
        if rev {
            input.reverse();
        }
        test(&input, x, k, flip);
    }
}
#[test]
fn t1_three_releases() {
    transformed(
        &[t(0, 0, 1, 60), t(1, 0, 2, 64), t(2, 0, 3, 68)],
        |v, _, _, inv| {
            let p = plan(v).unwrap();
            assert_eq!(p.len(), 3);
            for i in 0..3 {
                let n = find(&p, i);
                assert!(n.ranked);
                assert_eq!(n.slot, if inv { i } else { 2 - i } as u8);
            }
        },
    );
}
#[test]
fn t2_touching_sections() {
    transformed(
        &[
            t(0, 0, 1, 62),
            t(1, 0, 2, 64),
            t(2, 0, 3, 68),
            t(3, 3, 5, 50),
        ],
        |v, _, _, _| {
            let p = plan(v).unwrap();
            assert_eq!(find(&p, 3).slot, 0);
            assert!(p.iter().all(|n| n.ranked));
        },
    );
}
#[test]
fn t3_five_releases_with_local_relaxation() {
    let mut tones = (0..5)
        .map(|i| t(i, 0, i as i64 + 1, 60 + i as i32))
        .collect::<Vec<_>>();
    tones.extend([t(5, 6, 7, 48), t(6, 6, 9, 65)]);
    transformed(&tones, |v, x, k, _| {
        let p = plan(v).unwrap();
        assert!(find(&p, 0).relaxed);
        assert_eq!(find(&p, 0).node.tones.len(), 5);
        assert!(!find(&p, 5).relaxed);
        assert_ne!(find(&p, 5).slot, find(&p, 6).slot);
        let lanes = timeline(&p, 1, x, x + 5 * k);
        assert_eq!(lanes.len(), 1);
        assert_eq!(
            lanes[&0].iter().map(|x| x.2.len()).collect::<Vec<_>>(),
            [5, 4, 3, 2, 1]
        );
        for note in v.iter().filter(|t| t.id < 5) {
            assert_eq!(
                lanes[&0]
                    .iter()
                    .filter(|q| q.2.contains(note))
                    .map(|q| q.1 - q.0)
                    .sum::<i64>(),
                note.end - note.on
            );
        }
    });
}
#[test]
fn t4_capacity_and_witness() {
    let v = (0..5)
        .map(|i| t(i, i as i64, 7, 60 + i as i32))
        .collect::<Vec<_>>();
    transformed(&v, |v, _, _, _| {
        let e = plan(v).unwrap_err();
        assert_eq!(e.why, "Kapazität");
        assert_eq!(e.witness.len(), 5);
        assert!(e.witness.iter().all(|n| n.end > e.witness[4].on));
    });
}
#[test]
fn t5_crossing_no_rank() {
    transformed(
        &[t(0, 0, 1, 68), t(1, 0, 3, 64), t(2, 2, 3, 60)],
        |v, _, _, _| {
            let p = plan(v).unwrap();
            assert!(p.iter().all(|a| !a.ranked));
            assert_eq!(find(&p, 0).slot, find(&p, 2).slot);
            assert_ne!(find(&p, 0).slot, find(&p, 1).slot);
        },
    );
}
#[test]
fn t6_tied_section_has_one_origin() {
    transformed(&[t(0, 1, 8, 66), t(1, 1, 2, 75)], |v, x, k, _| {
        let p = plan(v).unwrap();
        let key = find(&p, 0).slot;
        for (u, w) in [(0, 4), (4, 9)] {
            let seq = timeline(&p, 1, x + k * u, x + k * w);
            assert!(seq[&key].iter().any(|q| q.2.iter().any(|n| n.id == 0)));
            assert!(timeline(&p, 2, x + k * u, x + k * w).is_empty());
        }
    });
}
#[test]
fn t7_no_rest_only_lanes() {
    transformed(
        &[t(0, 0, 1, 62), t(1, 0, 3, 68), t(2, 5, 6, 58)],
        |v, x, k, _| {
            let p = plan(v).unwrap();
            let lanes = timeline(&p, 1, x + 4 * k, x + 8 * k);
            assert_eq!(lanes.len(), 1);
            assert_eq!(
                lanes[&0].iter().map(|q| q.2.is_empty()).collect::<Vec<_>>(),
                [true, false, true]
            );
            assert!(timeline(&p, 1, x + 8 * k, x + 12 * k).is_empty());
        },
    );
}
#[test]
fn t8_transfer_requires_same_span() {
    transformed(
        &[
            t(0, 0, 3, 55),
            t(1, 0, 1, 59),
            t(2, 0, 3, 61),
            t(3, 1, 3, 60),
        ],
        |v, _, _, _| {
            let p = plan(v).unwrap();
            assert_eq!(find(&p, 0).slot, find(&p, 2).slot);
            for i in [1, 3] {
                assert_ne!(find(&p, 0).slot, find(&p, i).slot);
            }
            for n in v {
                let q = find(&p, n.id);
                assert_eq!((q.node.on, q.node.end), (n.on, n.end));
            }
        },
    );
}
#[test]
fn duplicate_attacks_are_distinct() {
    transformed(
        &[t(0, 0, 3, 55), t(1, 0, 3, 55), t(2, 0, 3, 60)],
        |v, _, _, _| {
            let p = plan(v).unwrap();
            assert_eq!(p.len(), 2);
            assert_ne!(find(&p, 0).slot, find(&p, 1).slot);
            assert!(p.iter().all(|n| !n.ranked));
        },
    );
}
#[test]
fn high_chain_in_three_lanes_is_not_a_rank() {
    let p = plan(&[
        t(0, 0, 2, 70),
        t(1, 0, 3, 67),
        t(2, 1, 4, 61),
        t(3, 3, 5, 50),
    ])
    .unwrap();
    assert!(p.iter().all(|n| !n.ranked && n.slot < 3));
}

#[test]
fn relaxed_unisons_pair_later_releases_without_using_an_extra_slot() {
    // At time 4 the two longer notes of the first attack can share
    // one slot. Pairing its shortest copy with the other key instead
    // would need two slots and incorrectly reject the whole section.
    transformed(
        &[
            t(0, 0, 1, 60),
            t(1, 0, 9, 60),
            t(2, 0, 8, 64),
            t(3, 2, 7, 67),
            t(4, 3, 7, 69),
            t(5, 4, 7, 71),
        ],
        |v, x, k, _| {
            let p = plan(v).unwrap();
            assert!(p.iter().all(|q| q.relaxed));
            assert_ne!(find(&p, 0).slot, find(&p, 1).slot);
            assert_eq!(find(&p, 1).slot, find(&p, 2).slot);
            let lanes = timeline(&p, 1, x, x + 9 * k);
            assert_eq!(lanes.len(), 4);
            for note in v {
                let seq = &lanes[&find(&p, note.id).slot];
                let mut cursor = note.on;
                for (start, end, _) in seq.iter().filter(|part| part.2.contains(note)) {
                    assert_eq!(*start, cursor);
                    cursor = *end;
                }
                assert_eq!(cursor, note.end);
            }
        },
    );
}
