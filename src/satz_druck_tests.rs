use super::*;
fn voices(step: &str, midi: u8) -> Outcome<Input> {
    let mut i = tests::input();
    let mut xml = i.master_xml.split_once("<note>").unwrap().0.to_owned();
    let back = "<backup><duration>4</duration></backup>";
    i.source.truncate(2);
    i.bindings.truncate(2);
    for (n, (s, pitch, dir)) in [(step, midi, "up"), ("B", 71, "down")].iter().enumerate() {
        if n > 0 {
            xml.push_str(back)
        }
        let oct = if *pitch < 72 { 4 } else { 5 };
        xml.push_str(&format!("<note><pitch><step>{s}</step><octave>{oct}</octave></pitch><duration>4</duration><voice>{}</voice><type>half</type><stem>{dir}</stem><staff>1</staff></note>",n+1));
        i.source[n].onset = Time::new(0, 1)?;
        i.source[n].end = Time::new(2, 1)?;
        i.source[n].midi = *pitch;
    }
    for voice in [3, 4] {
        xml.push_str(back);
        xml.push_str(&format!("<note><rest/><duration>4</duration><voice>{voice}</voice><type>half</type><staff>2</staff></note>"));
    }
    xml.push_str(
        "<barline><bar-style>light-heavy</bar-style></barline></measure></part></score-partwise>",
    );
    xml = xml.replace("<fifths>0", "<fifths>1");
    i.master_xml = xml.clone();
    i.print_xml = xml;
    Ok(i)
}
#[test]
fn separate_voices_share_rests_and_align_thirds() -> Outcome<()> {
    for (s, midi) in [("D", 74), ("E", 76), ("C", 72)] {
        let i = voices(s, midi)?;
        let p = z1::plan(&i)?;
        let q = prepare(&i, &p)?;
        let scene = q.scene();
        let at = |n| {
            scene
                .layout
                .anchors
                .iter()
                .find(|a| a.event == n)
                .unwrap()
                .point
        };
        if midi == 72 {
            assert!(((at(1).x - at(2).x).abs() - 1.18).abs() < 1e-6)
        } else {
            assert_eq!(at(1).x, at(2).x)
        }
        assert_eq!(at(3), at(4));
        assert_eq!(
            scene.pages[0]
                .paths
                .iter()
                .filter(|v| v.fill
                    && v.owners.len() == 2
                    && v.owners.contains(&3)
                    && v.owners.contains(&4))
                .count(),
            1
        );
        assert!(q.audit().failures.is_empty());
        let mut sheet = zulassung::certify(&i, &p, &q, &BTreeMap::new(), &[]).unwrap();
        let changed = i.print_xml.replacen("<stem>up", "<stem>down", 1);
        assert!(sheet.verify_xml(&i.master_xml, &changed).is_err());
        sheet.commit_stems(&changed).unwrap();
        sheet.verify_xml(&i.master_xml, &changed).unwrap();
        assert_ne!(q.snapshot(), sheet.prepared().snapshot());
    }
    Ok(())
}
#[test]
fn held_head_and_unequal_silence_block_fusion() -> Outcome<()> {
    let mut p = z1::plan(&voices("D", 74)?)?;
    let ids = [3, 4];
    let a = p.events.iter().position(|e| e.id == 3).unwrap();
    let b = p.events.iter().position(|e| e.id == 4).unwrap();
    p.events[b].end = Time::new(1, 1)?;
    assert!(!z2::silent_group(p.events.iter(), &ids, &p.events[a]));
    p.events[b].end = p.events[a].end;
    p.events[a].at = Time::new(1, 1)?;
    p.events[b].at = p.events[a].at;
    p.events.iter_mut().find(|e| e.id == 1).unwrap().staff = 2;
    assert!(!z2::silent_group(p.events.iter(), &ids, &p.events[a]));
    Ok(())
}
