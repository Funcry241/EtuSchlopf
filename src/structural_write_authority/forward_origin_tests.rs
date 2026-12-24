use super::*;
use etuschlopf::z1::HeadReceipt;

fn score(body: &str) -> String {
    format!(
        "<score-partwise><part><measure><attributes><divisions>8</divisions></attributes>{body}</measure></part></score-partwise>"
    )
}
fn rest(len: i64) -> String {
    format!("<note><rest/><duration>{len}</duration><voice>1</voice><staff>1</staff></note>")
}
fn forward(len: i64) -> String {
    format!("<forward><duration>{len}</duration><voice>1</voice><staff>1</staff></forward>")
}
fn pitch(len: i64, voice: u8, extra: &str) -> String {
    let dur = if len == 0 {
        "<grace/>".to_string()
    } else {
        format!("<duration>{len}</duration>")
    };
    format!(
        "<note>{extra}<pitch><step>D</step><octave>4</octave></pitch>{dur}<voice>{voice}</voice><staff>1</staff></note>"
    )
}
fn example(extra: &str) -> (String, String, Rows) {
    let part = format!(
        "<backup><duration>12</duration></backup>{}{}{}",
        pitch(4, 1, ""),
        extra,
        pitch(8, 1, "")
    );
    let old = score(&format!("{}{}{part}", rest(8), rest(4)));
    let new = score(&format!("{}{}{}{part}", rest(4), forward(4), forward(4)));
    let before = Tape::parse(&old).unwrap();
    let after = Tape::parse(&new).unwrap();
    let mut rows = Rows::new();
    rows.insert(
        key(&before.spans[0]),
        Emissions {
            source: None,
            parts: vec![
                (after.spans[0].clone(), false, 0),
                (after.spans[1].clone(), true, 1),
            ],
        },
    );
    rows.insert(
        key(&before.spans[1]),
        Emissions {
            source: None,
            parts: vec![(after.spans[2].clone(), true, 0)],
        },
    );
    for (i, r) in before.spans.iter().enumerate().skip(3) {
        rows.insert(
            key(r),
            Emissions {
                source: Some(i - 3),
                parts: vec![(after.spans[i + 1].clone(), false, 0)],
            },
        );
    }
    (old, new, rows)
}
fn snapshot(s: &str) -> Snapshot<'_> {
    let t = Tape::parse(s).unwrap();
    let heads = t
        .spans
        .iter()
        .zip(&t.steps)
        .filter(|(_, s)| matches!(s.kind, Kind::Tone { .. }))
        .enumerate()
        .map(|(i, (span, _))| HeadReceipt {
            bytes: span.clone(),
            source: i as u64,
            fragment: i as u64 + 1,
            part: 0,
            attack: i as u64,
        })
        .collect();
    Snapshot { xml: s, heads }
}

#[test]
fn one_unsplit_attack_can_cross_two_half_open_windows() {
    for extra in [String::new(), pitch(0, 1, "")] {
        let (old, new, rows) = example(&extra);
        let book = Book::from_rows(&old, &new, &rows).unwrap();
        let original = snapshot(&new);
        let changed = new.replace(&pitch(8, 1, ""), &pitch(8, 3, ""));
        let print = snapshot(&changed);
        let mut pair = book.bind(&book, &original, &print).unwrap();
        let facts = pair.verify(&book, &book, &original, &print).unwrap();
        let early = book.bind(&book, &original, &original).unwrap();
        assert_eq!(early.compare_endpoint(&pair).unwrap(), (1, 1));
        assert!(early.verify(&book, &book, &original, &print).is_err());
        let mut foreign = book.bind(&book, &original, &print).unwrap();
        foreign.print.slices[1][0].attack += 1;
        assert!(early.compare_endpoint(&foreign).is_err());
        assert_eq!(facts[0].len(), 2);
        let slices = &pair.print.slices;
        assert_eq!(slices.iter().map(Vec::len).sum::<usize>(), 2);
        assert_eq!(slices[0][0].source, slices[1][0].source);
        assert_eq!(slices[0][0].to, slices[1][0].from);
        assert_eq!(slices[0][0].voice, "3");
        pair.print.slices[1][0].source += 1;
        assert!(pair.verify(&book, &book, &original, &print).is_err());
    }
}

#[test]
fn same_duration_does_not_transfer_an_owner() {
    let (a, b, mut rows) = example("");
    let book = Book::from_rows(&a, &b, &rows).unwrap();
    assert!(Book::capture(None, &a, &b).is_err());
    let current = snapshot(&b);
    let mut pair = book.bind(&book, &current, &current).unwrap();
    pair.master.cuts.swap(0, 1);
    assert!(pair.verify(&book, &book, &current, &current).is_err());
    let mut wrong = snapshot(&b);
    wrong.heads[0].source = 1;
    wrong.heads[1].source = 0;
    assert!(book.check(&wrong).is_err());
    let span = Tape::parse(&a).unwrap().spans[0].clone();
    rows.get_mut(&key(&span)).unwrap().parts[1].2 = 0;
    assert!(Book::from_rows(&a, &b, &rows).is_err());
}

#[test]
fn shifted_cut_missing_tone_changed_backup_and_bar_crossing_are_rejected() {
    let (a, b, rows) = example("");
    let book = Book::from_rows(&a, &b, &rows).unwrap();
    let original = snapshot(&b);
    let pair = book.bind(&book, &original, &original).unwrap();
    for altered in [
        b.replace(&(forward(4) + &forward(4)), &(forward(3) + &forward(5))),
        b.replace("<duration>12", "<duration>11"),
        b.replace(&pitch(8, 1, ""), &forward(8)),
        b.replace(&pitch(8, 1, ""), &(pitch(4, 1, "") + &pitch(4, 1, ""))),
        b.replace(&pitch(8, 1, ""), &pitch(8, 2, "")),
        b.replace(&pitch(8, 1, ""), &pitch(8, 1, "<tie type=\"start\"/>")),
        b.replacen(&forward(4), &(forward(4) + "</measure><measure>"), 1)
            .replace("<duration>12", "<duration>4"),
    ] {
        assert!(
            pair.verify(&book, &book, &original, &snapshot(&altered))
                .is_err()
        );
    }
}

#[test]
fn chord_members_use_the_same_anchor_and_grace_has_no_extent() {
    let doc = score(&(pitch(4, 1, "") + &pitch(4, 1, "<chord/>") + &pitch(0, 1, "") + &forward(4)));
    let tape = Tape::parse(&doc).unwrap();
    let v = &tape.steps;
    assert!(matches!(v[1].kind, Kind::Tone { anchor: 0, .. }));
    assert_eq!((v[0].at, v[0].end), (v[1].at, v[1].end));
    assert_eq!(overlap(&v[3], &v[1]), None);
    assert_eq!(overlap(&v[3], &v[2]), None);
    let mut longer = v[1].clone();
    longer.end += 1;
    assert_eq!(overlap(&v[3], &longer), Some((4, 5)));
    longer.bar += 1;
    assert_eq!(overlap(&v[3], &longer), None);
}
