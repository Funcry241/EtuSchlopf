use super::*;
use crate::{beispiel, z1, z2, z5};

fn chord(up: bool, reversed: bool) -> Outcome<Plan> {
    chord_value(up, reversed, false)
}

fn chord_value(up: bool, reversed: bool, whole: bool) -> Outcome<Plan> {
    let mut i = beispiel::input();
    let mut xml = i.master_xml.split_once("<note>").unwrap().0.to_owned();
    let mut heads = if whole { [("G", 55), ("E", 64)] } else { [("E", 64), ("B", 71)] };
    if reversed {
        heads.reverse();
    }
    i.source.truncate(2);
    i.bindings.truncate(2);
    for (n, (step, midi)) in heads.iter().enumerate() {
        let chord = if n == 0 { "" } else { "<chord/>" };
        let octave = *midi / 12 - 1;
        let stem = if up { "up" } else { "down" };
        xml.push_str(&format!("<note>{chord}<pitch><step>{step}</step><octave>{octave}</octave></pitch><duration>4</duration><voice>1</voice><type>half</type><stem>{stem}</stem><staff>1</staff></note>"));
        let src = &mut i.source[n];
        src.onset = Time::new(0, 1)?;
        src.end = Time::new(if whole { 4 } else { 2 }, 1)?;
        src.midi = *midi;
    }
    xml.push_str("<backup><duration>4</duration></backup><note><rest/><duration>4</duration><voice>2</voice><type>half</type><staff>2</staff></note></measure></part></score-partwise>");
    if whole {
        xml = xml.replace("<beats>2", "<beats>4").replace("<duration>4", "<duration>8")
            .replace("<type>half", "<type>whole");
    }
    i.master_xml = xml.clone();
    i.print_xml = xml;
    z1::plan(&i)
}

fn inspect_chord(up: bool, reversed: bool, wrong: bool) -> Outcome<(Point, Point)> {
    let p = chord(up, reversed)?;
    let style = beispiel::style();
    let mut m = z2::measure(&p, &style)?;
    let l = z5::arrange(&p, &m, &style, &[])?;
    let a = l.anchors.iter().find(|a| a.event == 1).unwrap();
    let root = m.signs.iter_mut().find(|sign| sign.event == 1).unwrap();
    let path=root.ink.iter_mut().find(|path| matches!(path.commands.as_slice(), [Command::Move(b), Command::Line(t)] if b.x==t.x)).unwrap();
    let [Command::Move(base), Command::Line(tip)] = path.commands.as_mut_slice() else {
        unreachable!()
    };
    if wrong {
        base.y += if up { -2.0 } else { 2.0 };
    }
    let abs = |v: &Point| Point {
        x: v.x + a.point.x,
        y: v.y + a.point.y,
    };
    let result = (abs(base), abs(tip));
    inspect(&p, &m, &l, &style)?;
    Ok(result)
}

#[test]
fn chord_stem_foot_follows_extreme_head_in_both_source_orders() -> Outcome<()> {
    for up in [false, true] {
        let a = inspect_chord(up, false, false)?;
        let b = inspect_chord(up, true, false)?;
        assert_eq!(a, b);
        assert_eq!(a.0.y > a.1.y, up);
    }
    Ok(())
}

#[test]
fn attached_to_wrong_chord_head_is_rejected_in_both_directions() {
    for up in [false, true] {
        for reversed in [false, true] {
            assert_eq!(inspect_chord(up, reversed, true), Err(bad("Halsanker")));
        }
    }
}

#[test]
fn whole_chord_ledger_clears_the_other_head_in_either_order() -> Outcome<()> {
    for reversed in [false, true] {
        let p = chord_value(true, reversed, true)?;
        let style = beispiel::style();
        let m = z2::measure(&p, &style)?;
        let l = z5::arrange(&p, &m, &style, &[])?;
        assert!(matches!(inspect(&p, &m, &l, &style)?, Inspection::Complete(_)));
        let mut wrong = p.clone();
        wrong.events.iter_mut().find(|e| e.chord.is_some()).unwrap().voice = "x".into();
        assert!(inspect(&wrong, &m, &l, &style).is_err());
    }
    Ok(())
}

#[test]
fn shared_ledger_is_bound_to_the_head_on_its_row() -> Outcome<()> {
    for up in [false, true] {
        let mut p = chord(up, false)?;
        for xml in [&mut p.master_xml, &mut p.print_xml] {
            *xml = xml.replace("<step>E</step>", "<step>G</step>")
                .replace("<octave>4</octave>", "<octave>6</octave>");
        }
        let mut input = beispiel::input();
        input.master_xml = p.master_xml;
        input.print_xml = p.print_xml;
        input.bindings = p.bindings;
        input.source = p.source;
        input.source[0].midi = 91;
        input.source[1].midi = 95;
        let p = z1::plan(&input)?;
        let style = beispiel::style();
        let m = z2::measure(&p, &style)?;
        let l = z5::arrange(&p, &m, &style, &[])?;
        assert!(matches!(inspect(&p, &m, &l, &style)?, Inspection::Complete(_)));
        let lower = m.signs.iter().find(|x| x.event == 1).unwrap();
        assert!(lower.ink.iter().any(|path| matches!(path.commands.as_slice(),
            [Command::Move(a),Command::Line(b)] if a.y == 0. && b.y == 0. && a.x != b.x)));
    }
    Ok(())
}
