use super::super::material_conservation::{
    AttackRow, OriginRecord, SourceRow, append_material_conservation,
};
use super::super::notation_invariants::material_fragments;
use super::*;
use hands::{Path, Windows};

fn note(at: i64, end: i64, pitch: u8) -> Strike {
    Strike { at, end, pitch }
}
fn xml(body: &str) -> String {
    format!(
        "<score-partwise><part id='é'><measure number='X'><attributes><divisions>4</divisions><time><beats>4</beats><beat-type>4</beat-type></time></attributes>{body}</measure></part></score-partwise>"
    )
}
fn head(extra: &str) -> String {
    format!(
        "<note><pitch><step>C</step><octave>4</octave></pitch><duration>4</duration>{extra}</note>"
    )
}
fn source() -> SourceRow {
    SourceRow {
        ordinal: 0,
        retained: true,
        raw_onset: 0,
        raw_duration: 480,
        pitch: 60,
        removal_reason: None,
        restified_at_entry: Some(false),
    }
}
fn attack() -> AttackRow<'static> {
    AttackRow {
        source: 0,
        exists: true,
        grace: false,
        measure: 1,
        onset: 0,
        end: 96,
        pitch: 60,
        staff: "1",
        voice: "1",
        notated_duration: Some(96),
    }
}
fn report(
    row: &SourceRow,
    attacks: &[AttackRow<'_>],
    position: Option<i64>,
    interval: Option<Range<i64>>,
    bound: bool,
) -> String {
    let ids: &[usize] = if row.retained { &[0] } else { &[] };
    let origins = [OriginRecord {
        owner: "isolated",
        sources: &[0],
        existence_changes: 1,
        other_changes: 0,
    }];
    let input = MaterialPopulation {
        authority_bound: bound,
        canonical: 1,
        lineage: ids.len(),
        active: attacks.iter().filter(|a| a.exists).count(),
        source_divisions: 480,
        sources: std::slice::from_ref(row),
        retained_ids: ids,
        attacks,
        origins: &origins,
    };
    let x = xml(if attacks.iter().any(|a| a.exists) {
        "<note print-object='no'><pitch><step>C</step><octave>4</octave></pitch><duration>4</duration></note>"
    } else {
        ""
    });
    let mut s = String::new();
    let docs = append_material_conservation(&mut s, &input, &x, None);
    let spans: Vec<_> = docs
        .master
        .iter()
        .flatten()
        .map(|n| (0, n.span.0..n.span.1))
        .collect();
    let mut result = String::new();
    append(
        &mut result,
        &input,
        &docs,
        &Evidence {
            expected: &[interval],
            positions: &vec![position; attacks.len()],
            master: Some(&spans),
            render: None,
        },
    );
    result
}
#[test]
fn raw_scale_is_verified_and_unknown_does_not_count_as_clean() {
    for (interval, bound) in [
        (None, true),
        (Some(0..95), true),
        (Some(1..97), true),
        (Some(0..96), false),
    ] {
        let text = report(&source(), &[attack()], Some(0), interval, bound);
        assert!(text.contains("AttackPath unavailable"));
        assert!(!text.contains("AttackTotals"));
    }
    for row in [
        SourceRow {
            pitch: 128,
            ..source()
        },
        SourceRow {
            raw_duration: 481,
            ..source()
        },
        SourceRow {
            ordinal: 2,
            ..source()
        },
    ] {
        assert!(report(&row, &[attack()], Some(0), Some(0..96), true).contains("unavailable"));
    }
    assert!(
        report(&source(), &[attack(), attack()], Some(0), Some(0..96), true)
            .contains("population_or_authority")
    );
}
#[test]
fn active_is_distinct_from_a_visible_bound_attack() {
    let s = report(&source(), &[attack()], Some(0), Some(0..96), true);
    assert!(s.contains("stage=exact cause=- master=hidden render=unavailable"));
    assert!(s.contains("binding=bound absent=0 visible_deficit=1"));
    assert!(s.contains("AttackSplit source=0 at=0"));
    assert!(s.contains("cases=1 inactive=0 shifted=0 open=1"));
}
#[test]
fn position_pitch_and_sounding_end_checked_separately() {
    for (a, t, expected) in [
        (attack(), Some(1), "shifted"),
        (attack(), None, "unknown_position"),
        (
            AttackRow {
                pitch: 61,
                ..attack()
            },
            Some(0),
            "pitch",
        ),
        (
            AttackRow {
                end: 95,
                ..attack()
            },
            Some(0),
            "end",
        ),
        (
            AttackRow {
                onset: i64::MIN,
                end: i64::MAX,
                ..attack()
            },
            Some(0),
            "end",
        ),
    ] {
        assert!(
            report(&source(), &[a], t, Some(0..96), true).contains(&format!("stage={expected} "))
        );
    }
}
#[test]
fn missing_material_is_localized_without_guessing_an_owner() {
    let test = |r, a: &[AttackRow<'_>]| report(&r, a, Some(0), Some(0..96), true);
    assert!(
        test(
            SourceRow {
                retained: false,
                removal_reason: Some("why".into()),
                ..source()
            },
            &[]
        )
        .contains("stage=selection cause=why")
    );
    assert!(
        test(
            SourceRow {
                restified_at_entry: Some(true),
                ..source()
            },
            &[]
        )
        .contains("stage=entry_rest")
    );
    assert!(test(source(), &[]).contains("stage=unexplained_absence"));
    assert!(
        test(
            source(),
            &[AttackRow {
                exists: false,
                ..attack()
            }]
        )
        .contains("stage=disabled cause=isolated")
    );
}
#[test]
fn notation_only_stop_and_sound_stop_never_create_attacks() {
    for stop in [
        "<tie type='stop'/>",
        "<notations><tied type='stop'/></notations>",
        "<notations><tied type='continue'/></notations>",
    ] {
        let score = xml(&(head("") + &head(stop) + &head("")));
        let notes = material_fragments(&score).unwrap();
        let spans = [0, 0, 1]
            .into_iter()
            .zip(&notes)
            .map(|(i, n)| (i, n.span.0..n.span.1))
            .collect::<Vec<_>>();
        let view = View::read(Some(&notes), Some(&spans), &BTreeSet::from([0, 1])).unwrap();
        assert_eq!(view.total, Histogram::from([((0, 60), 1), ((192, 60), 1)]));
        assert_eq!(view.inspect(1, (192, 60), 1), ("visible", false));
        assert!(
            spans
                .iter()
                .all(|(_, r)| score[r.clone()].starts_with("<note>"))
        );
    }
}
#[test]
fn headless_note_and_duplicate_slots_keep_multiplicity() {
    let x = xml(&(head("")
        + "<backup><duration>4</duration></backup>"
        + &head("<notehead>none</notehead>")));
    let n = material_fragments(&x).unwrap();
    let view = View::read(Some(&n), None, &BTreeSet::new()).unwrap();
    assert_eq!(view.total[&(0, 60)], 2);
    assert_eq!(view.visible[&(0, 60)], 1);
    assert_eq!(view.inspect(1, (0, 60), 2), ("ambiguous_deficit", true));
    assert_eq!(deficit(&view.total, &view.visible), 1);
}
#[test]
fn duplicate_dangling_and_truncated_ranges_cannot_prove_identity() {
    let x = xml(&head(""));
    let notes = material_fragments(&x).unwrap();
    let (a, b) = notes[0].span;
    let active = BTreeSet::from([0, 1]);
    for spans in [
        vec![],
        vec![(0, a..b), (0, a..b)],
        vec![(0, a..b - 1)],
        vec![(2, a..b)],
        vec![(0, a..b), (1, b..b + 1)],
    ] {
        let view = View::read(Some(&notes), Some(&spans), &active).unwrap();
        assert_eq!(view.inspect(0, (0, 60), 1), ("slot_only", false));
        assert!(view.by_id.is_none());
    }
    let view = View::read(Some(&notes), Some(&[(1, a..b)]), &active).unwrap();
    assert_eq!(view.inspect(0, (0, 60), 1), ("no_head", true));
    assert_eq!(view.inspect(1, (0, 60), 1), ("visible", false));
    assert_eq!(view.inspect(1, (1, 60), 1), ("other_visible", true));
}
#[test]
fn fractional_onset_does_not_round_to_the_nearest_key() {
    let x = xml(&("<forward><duration>1</duration></forward>".to_owned() + &head("")))
        .replace("<divisions>4", "<divisions>7");
    let n = material_fragments(&x).unwrap();
    assert!(View::read(Some(&n), None, &BTreeSet::new()).is_none());
}
#[test]
fn keys_and_octave_boundaries_are_inclusive() {
    for (keys, expected) in [
        (vec![0, 12, 127], true),
        (vec![0, 13, 127], false),
        ((45..55).collect(), true),
        ((45..56).collect(), false),
    ] {
        let v = keys.into_iter().map(|k| note(0, 1, k)).collect::<Vec<_>>();
        let w = Windows::new(&v);
        assert_eq!(w.count().strikes == 0, expected);
        assert_eq!(w.compare(0).original == Path::Open, expected);
    }
}
#[test]
fn jump_of_nineteen_is_different_from_eighteen() {
    for (pitch, expected) in [(58, Path::Open), (59, Path::Change(1))] {
        let v = [note(0, 1, 40), note(0, 2, 90), note(1, 2, pitch)];
        let r = Windows::new(&v).compare(2);
        assert_eq!(r.original, expected);
        assert_eq!(r.without, Path::Open);
        assert_eq!(r.witness.is_some(), expected == Path::Open);
    }
}
#[test]
fn releases_precede_attacks_and_overlapping_duplicates_remain_held() {
    let v = [
        note(0, 2, 0),
        note(0, 1, 24),
        note(0, 2, 48),
        note(1, 3, 96),
        note(1, 2, 96),
    ];
    let w = Windows::new(&v);
    assert_eq!(
        w.count(),
        hands::Counts {
            ticks: 2,
            strikes: 1,
            occupied: 2
        }
    );
    assert_eq!(w.compare(3).without, Path::Strikes(0));
    let live = [note(0, 1, 40), note(0, 2, 64), note(1, 2, 52)];
    assert_eq!(Windows::new(&live).compare(2).original, Path::Open);
}
#[test]
fn long_hold_and_renumbering_preserve_the_first_local_obstruction() {
    let mut v = [
        note(0, 10, 20),
        note(1, 2, 21),
        note(2, 3, 22),
        note(3, 5, 45),
        note(3, 4, 80),
        note(5, 6, 40),
    ];
    let x = Windows::new(&v).compare(4);
    assert_eq!(
        (x.start, x.end, x.original, x.without),
        (2, 5, Path::Occupied(3), Path::Open)
    );
    v.reverse();
    let y = Windows::new(&v).compare(1);
    assert_eq!(
        (x.start, x.end, x.original, x.without),
        (y.start, y.end, y.original, y.without)
    );
}
#[test]
fn omission_is_local_and_never_mutates_or_shortens_the_reference() {
    let v = [
        note(2, 5, 60),
        note(1, 2, 50),
        note(3, 4, 72),
        note(9, 10, 79),
    ];
    let w = Windows::new(&v);
    let r = w.compare(0);
    assert_eq!((r.start, r.end), (1, 9));
    let (a, b) = r.witness.unwrap();
    let keys = a.into_iter().chain(b).collect::<BTreeSet<_>>();
    assert_eq!(keys, BTreeSet::from([60]));
    assert_eq!(w.count().ticks, 4);
    assert_eq!((v[0].at, v[0].end), (2, 5));
}

#[test]
fn pairwise_feasibility_does_not_invent_a_complete_path() {
    // The middle pair must share one hand upon entry. Only a split can
    // reach the final pair from separate keys.
    let v = [
        note(0, 1, 25),
        note(0, 1, 36),
        note(1, 2, 47),
        note(1, 2, 58),
        note(2, 3, 36),
        note(2, 3, 69),
    ];
    let w = Windows::new(&v);
    assert_eq!(w.compare(0).original, Path::Open);
    assert_eq!(w.compare(4).original, Path::Open);
    let whole = w.compare(2);
    assert_eq!(whole.original, Path::History(2));
    assert!(whole.witness.is_none());
}

#[test]
fn inventory_is_independent_of_grace_and_time_eligibility() {
    let absent = SourceRow {
        retained: false,
        removal_reason: Some("playback".into()),
        ..source()
    };
    let s = report(&absent, &[], None, None, true);
    assert!(s.contains("AttackInactive source=0 stage=selection cause=playback"));
    assert!(s.contains(
        "sources=1 active=0 inactive=1 selection=1 entry_rest=0 disabled=0 unexplained=0"
    ));
    assert!(s.contains("AttackPath unavailable"));
    assert!(!s.contains("AttackWindows"));
    let disabled = AttackRow {
        exists: false,
        ..attack()
    };
    let s = report(&source(), &[disabled], Some(0), Some(0..96), true);
    assert!(s.contains("selection=0 entry_rest=0 disabled=1 unexplained=0"));
    assert!(s.contains("AttackTotals cases=1 inactive=1 shifted=0"));
    let s = report(
        &source(),
        &[AttackRow {
            grace: true,
            ..attack()
        }],
        None,
        None,
        true,
    );
    assert!(s.contains("sources=1 active=1 inactive=0"));
    assert!(!s.contains("AttackWindows"));
    assert!(!report(&source(), &[], None, None, false).contains("AttackInventory"));
}

#[test]
fn two_missing_rows_do_not_share_an_explanation() {
    let a = SourceRow {
        restified_at_entry: Some(true),
        ..source()
    };
    let b = SourceRow {
        ordinal: 1,
        restified_at_entry: None,
        ..source()
    };
    let input = MaterialPopulation {
        authority_bound: true,
        canonical: 2,
        lineage: 2,
        active: 0,
        source_divisions: 480,
        sources: &[a, b],
        retained_ids: &[0, 1],
        attacks: &[],
        origins: &[],
    };
    let mut s = String::new();
    inventory(&mut s, &input);
    assert!(s.contains("source=0 stage=entry_rest"));
    assert!(s.contains("source=1 stage=unexplained_absence"));
    assert!(s.contains("entry_rest=1 disabled=0 unexplained=1"));
}

fn sequence_report(score: &str, ids: &[usize], strikes: &[Strike]) -> String {
    let notes = material_fragments(score).unwrap();
    let spans = ids
        .iter()
        .zip(&notes)
        .map(|(&id, n)| (id, n.span.0..n.span.1))
        .collect::<Vec<_>>();
    let active = (0..strikes.len()).collect();
    let view = View::read(Some(&notes), Some(&spans), &active);
    let mut s = String::new();
    sequence::append(
        &mut s,
        "master",
        view.as_ref().and_then(|v| v.by_id.as_ref()),
        strikes,
        strikes.len(),
    );
    s
}

#[test]
fn continuation_visibility_follows_the_bound_id_through_a_restrike() {
    let visible = head("<tie type='start'/>");
    let stop = head("<tie type='stop'/>");
    for hidden in [
        stop.replace("<note>", "<note print-object = 'n&#111;'>"),
        head("<tie type='stop'/><notehead>none</notehead>"),
    ] {
        let start = visible.replace("<note>", "<note print-object='no'>");
        let body = visible.clone() + &hidden + &start + &stop;
        let s = sequence_report(
            &xml(&body),
            &[0, 0, 1, 1],
            &[note(0, 192, 60), note(192, 384, 60)],
        );
        assert!(s.contains("source=0 heads=10 end=192 mixed"));
        assert!(s.contains("source=1 heads=01 end=384 mixed"));
        assert!(s.contains("multipart=2 visible=0 hidden=0 mixed=2"));
    }
}

#[test]
fn all_hidden_and_visible_groups_stay_separate_across_a_barline() {
    let h = head("<tie type='start'/>");
    let t = head("<tie type='stop'/>");
    let body = "<forward><duration>12</duration></forward>".to_owned()
        + &h
        + "</measure><measure number='Y'>"
        + &t;
    let original = [note(288, 481, 60)];
    let s = sequence_report(&xml(&body), &[0, 0], &original);
    assert!(s.contains("heads=11 end=480 visible"));
    assert!(s.contains("earlier=1 later=0"));
    let s = sequence_report(
        &xml(&body.replace("<note>", "<note print-object='no'>")),
        &[0, 0],
        &[note(288, 479, 60)],
    );
    assert!(s.contains("heads=00 end=480 hidden"));
    assert!(s.contains("earlier=0 later=1"));
    let s = sequence_report(&xml(&body), &[0, 0], &[note(287, 479, 60)]);
    assert!(s.contains("earlier=0 later=0 other_attack=1"));
}

#[test]
fn an_orphan_gap_key_change_or_fraction_cannot_prove_a_contiguous_group() {
    let h = head("<tie type='start'/>");
    let t = head("<tie type='stop'/>");
    for body in [
        t.clone(),
        h.clone() + "<forward><duration>4</duration></forward>" + &t,
        h.clone() + "<backup><duration>4</duration></backup>" + &t,
        h.clone() + &t.replace(">C<", ">D<"),
        h.clone() + "<attributes><divisions>7</divisions></attributes>" + &t,
    ] {
        let s = sequence_report(&xml(&body), &[0, 0], &[note(0, 192, 60)]);
        assert!(s.contains("source=0 unresolved"), "{s}");
        assert!(!s.contains("printed_end="));
    }
    let body = xml(&(h.clone() + &t));
    for spans in [vec![0], vec![0, 1]] {
        assert!(sequence_report(&body, &spans, &[note(0, 192, 60)]).contains("unavailable"));
    }
    assert!(
        sequence_report(&xml(&(h.clone() + &h)), &[0, 0], &[note(0, 192, 60)])
            .contains("unavailable")
    );
}

#[test]
fn four_outcomes_include_the_open_path_lost_by_omission() {
    let mut counts = hands::Outcomes::default();
    for (lo, hi, expected) in [
        (54, 60, (Path::Open, Path::Change(96))),
        (54, 61, (Path::Change(96), Path::Change(96))),
    ] {
        let v = [
            note(0, 96, 36),
            note(0, 96, 42),
            note(0, 192, 84),
            note(96, 192, lo),
            note(96, 192, hi),
        ];
        let x = Windows::new(&v).compare(3);
        assert_eq!((x.original, x.without), expected);
        counts.record(&x, 96);
    }
    for (pitch, expected) in [(58, Path::Open), (59, Path::Change(1))] {
        let v = [note(0, 1, 40), note(0, 2, 90), note(1, 2, pitch)];
        let x = Windows::new(&v).compare(2);
        assert_eq!((x.original, x.without), (expected, Path::Open));
        counts.record(&x, 1);
    }
    let mut s = String::new();
    counts.describe(&mut s, "all");
    assert!(s.contains(
        "both_open=1 both_blocked=1 only_with_open=1 only_without_open=1 stopped_before_attack=0"
    ));
}

#[test]
fn original_failure_before_the_attack_survives_a_successful_restart() {
    let v = [
        note(1, 2, 24),
        note(1, 2, 48),
        note(1, 2, 72),
        note(2, 3, 44),
        note(3, 4, 50),
    ];
    let w = Windows::new(&v);
    let x = w.compare(3);
    let mut s = String::new();
    w.probes(&mut s, 3, &x);
    assert!(s.contains("window=original at=2 from=1 through=3 with=Strikes(1) without=Strikes(1) stopped_before_attack=true"));
    assert!(s.contains("window=restart at=2 from=2 through=3 with=Open without=Open"));
    assert_eq!(s.lines().count(), 5);
}

#[test]
fn extending_one_distinct_tick_uses_the_same_bounds_for_both_runs() {
    let v = [
        note(0, 1, 50),
        note(1, 2, 40),
        note(1, 5, 90),
        note(2, 3, 59),
        note(3, 4, 41),
        note(4, 5, 20),
        note(4, 5, 21),
    ];
    let w = Windows::new(&v);
    let x = w.compare(3);
    let mut s = String::new();
    w.probes(&mut s, 3, &x);
    assert!(
        s.contains("window=original at=2 from=1 through=3 with=Change(2) without=Open"),
        "{s}"
    );
    assert!(s.contains("window=left at=2 from=0 through=3"));
    assert!(s.contains("window=right at=2 from=1 through=4 with=Change(2) without=Change(4)"));
    assert!(s.contains("window=both at=2 from=0 through=4"));
}

#[test]
fn reverse_probe_is_visible_even_outside_the_case_list() {
    let v = [
        note(0, 96, 36),
        note(0, 96, 42),
        note(0, 192, 84),
        note(96, 192, 54),
        note(96, 192, 60),
    ];
    let sources = v
        .iter()
        .enumerate()
        .map(|(ordinal, n)| SourceRow {
            ordinal,
            raw_onset: n.at,
            raw_duration: n.end - n.at,
            pitch: i32::from(n.pitch),
            ..source()
        })
        .collect::<Vec<_>>();
    let attacks = v
        .iter()
        .enumerate()
        .map(|(source, n)| AttackRow {
            source,
            onset: n.at,
            end: n.end,
            pitch: i32::from(n.pitch),
            ..attack()
        })
        .collect::<Vec<_>>();
    let input = MaterialPopulation {
        authority_bound: true,
        canonical: v.len(),
        lineage: v.len(),
        active: v.len(),
        source_divisions: 96,
        sources: &sources,
        retained_ids: &[0, 1, 2, 3, 4],
        attacks: &attacks,
        origins: &[],
    };
    let mut s = String::new();
    append(
        &mut s,
        &input,
        &Documents {
            valid_population: true,
            ..Documents::default()
        },
        &Evidence {
            expected: &v.map(|n| Some(n.at..n.end)),
            positions: &v.map(|n| Some(n.at)),
            master: None,
            render: None,
        },
    );
    assert!(s.contains("AttackTotals cases=0"));
    assert!(s.contains(
        "AttackProbe source=3 window=original at=96 from=0 through=192 with=Open without=Change(96)"
    ));
    assert!(s.contains(
        "AttackWindows scope=cases both_open=0 both_blocked=0 only_with_open=0 only_without_open=0"
    ));
    assert!(s.contains("AttackSequences master unavailable"));
    assert!(!s.contains("AttackCase "));
}
