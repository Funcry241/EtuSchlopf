use super::*;
use crate::{beispiel, z2};

const REST: &str =
    "<note><rest/><duration>1</duration><voice>1</voice><type>16th</type><staff>1</staff></note>";

fn bridge(shift: u16) -> Input {
    let mut i = beispiel::shifted_input(shift);
    let s = i
        .master_xml
        .replace("<divisions>2", "<divisions>4")
        .replace("<duration>4", "<duration>8")
        .replace("<duration>2", "<duration>4")
        .replace("<type>eighth", "<type>16th")
        .replace(
            ">begin</beam>",
            ">begin</beam><beam number=\"2\">begin</beam>",
        )
        .replace(">end</beam>", ">end</beam><beam number=\"2\">end</beam>")
        .replacen("</note>", &format!("</note>{REST}{REST}"), 1);
    i.master_xml = s.clone();
    i.print_xml = s;
    i.source[0].end = Time::new(1, 4).unwrap();
    i.source[1].onset = Time::new(3, 4).unwrap();
    for b in &mut i.bindings {
        for idx in b.master_notes.iter_mut().chain(&mut b.print_notes) {
            if *idx > 0 {
                *idx += 2;
            }
        }
    }
    i
}

fn groups() -> Vec<BeamGroup> {
    (1..=2)
        .map(|level| BeamGroup {
            level,
            members: vec![101, 102],
        })
        .collect()
}

#[test]
fn two_rests_keep_ink_and_columns_across_both_levels() -> Outcome<()> {
    for shift in [0, 17] {
        let i = bridge(shift);
        let a = read_bound(&i.master_xml, &i, false, &[])?;
        let b = read_bound(&i.print_xml, &i, true, &groups())?;
        a.check(&b)?;
        assert_eq!(a.beam_rests.len(), 4);
        for p in [plan(&i)?, plan_with_groups(&i, &groups())?] {
            let links = p
                .links
                .iter()
                .filter(|l| matches!(l.kind, LinkKind::Beam(_)))
                .collect::<Vec<_>>();
            assert_eq!(links.len(), 2);
            assert!(links.iter().all(|l| l.events == [1, 4]));
            let owners = links.iter().map(|l| (l.id, vec![101, 102])).collect();
            let (m, _) = z2::measure_with_groups(&p, &beispiel::style(), &owners)?;
            for id in [2, 3] {
                assert!(
                    m.signs
                        .iter()
                        .any(|sign| sign.event == id && !sign.ink.is_empty())
                );
                assert!(
                    m.columns
                        .iter()
                        .any(|c| c.at == p.events[id as usize - 1].at && c.events.contains(&id))
                );
            }
        }
    }
    Ok(())
}

#[test]
fn exchanged_equal_rests_do_not_transfer_a_level_receipt() -> Outcome<()> {
    let i = bridge(0);
    let a = read_bound(&i.master_xml, &i, false, &[])?;
    let mut b = read_bound(&i.print_xml, &i, true, &groups())?;
    b.beam_rests[0].2 = 3;
    b.beam_rests[3].2 = 2;
    assert_eq!(a.check(&b), Err(bad("changed rest inside beam")));
    Ok(())
}

#[test]
fn missing_secondary_continuation_does_not_close_a_bridge() {
    let mut i = bridge(8);
    i.print_xml = i.print_xml.replace("<beam number=\"2\">end</beam>", "");
    assert!(plan(&i).is_err());
    assert!(plan_with_groups(&i, &groups()).is_err());
}

#[test]
fn neither_hidden_rest_nor_forward_is_a_visible_bridge() {
    for variant in [
        REST.replace("<note>", "<note print-object=\"no\">"),
        "<forward><duration>1</duration></forward>".into(),
        REST.replace("<voice>1", "<voice>4"),
        REST.replace("<staff>1", "<staff>2"),
        REST.replace("</note>", "<beam number=\"1\">continue</beam></note>"),
    ] {
        let mut i = bridge(3);
        i.print_xml = i.print_xml.replacen(REST, &variant, 1);
        assert!(inspect_surface(&i.print_xml).is_err());
        assert!(plan_with_groups(&i, &groups()).is_err());
    }
}

#[test]
fn bridge_requires_exact_positive_time_and_own_lane_in_z2() -> Outcome<()> {
    let p = plan(&bridge(0))?;
    for mutation in 0..6 {
        let mut q = p.clone();
        let r = &mut q.events[1];
        match mutation {
            0 => r.end = r.at,
            1 => r.end = Time::new(7, 16)?,
            2 => r.visible = false,
            3 => r.voice = "other".into(),
            4 => r.bar += 1,
            _ => r.staff += 1,
        }
        assert!(beam_rests(&q.events, &q.events[0], &q.events[3]).is_none());
        assert!(z2::measure(&q, &beispiel::style()).is_err());
    }
    Ok(())
}

#[test]
fn reversed_or_duplicated_original_members_are_not_evidence() {
    let i = bridge(0);
    for members in [vec![102, 101], vec![101, 101]] {
        assert!(plan_with_groups(&i, &[BeamGroup { level: 1, members }]).is_err());
    }
}

fn across_backup(bar: u16, stop: &str, extra: &str) -> String {
    format!(
        r#"<score-partwise><part id="P1"><measure number="{bar}">
    <attributes><divisions>1</divisions><staves>2</staves></attributes>
    <note><rest/><duration>1</duration><voice>2</voice><type>quarter</type><staff>2</staff></note>
    <direction><direction-type><octave-shift type="stop" number="{stop}"/></direction-type><staff>1</staff></direction>
    <backup><duration>1</duration></backup>
    <direction><direction-type><octave-shift type="down" number="1"/></direction-type><staff>1</staff></direction>
    {extra}
    <note><pitch><step>C</step><octave>6</octave></pitch><duration>1</duration><voice>1</voice><type>quarter</type><staff>1</staff></note>
    </measure></part></score-partwise>"#
    )
}

#[test]
fn octave_endpoint_in_earlier_xml_lane_is_sorted_in_score_time() -> Outcome<()> {
    for bar in [2, 19, u16::MAX] {
        let s = read::read(&across_backup(bar, "1", ""), Map::new())?;
        let link = s
            .links
            .iter()
            .find(|l| l.kind == LinkKind::Octave(12))
            .unwrap();
        assert_eq!(link.events.len(), 2);
        assert!(link.events[0] > link.events[1]);
        assert_eq!(s.event(link.events[0]).at, Time::new(0, 1)?);
        assert_eq!(s.event(link.events[1]).at, Time::new(1, 1)?);
        assert_eq!(
            s.event(2).kind,
            EventKind::Head {
                midi: 84,
                written: "C5".into()
            }
        );
    }
    Ok(())
}

#[test]
fn time_order_never_licenses_overlapping_or_wrong_octave_marks() {
    let overlap = r#"<direction><direction-type><octave-shift type="up" number="2"/></direction-type><staff>1</staff></direction>"#;
    assert!(inspect_surface(&across_backup(8, "2", "")).is_err());
    assert!(inspect_surface(&across_backup(8, "1", overlap)).is_err());
    assert!(
        inspect_surface(&across_backup(8, "1", "").replace("type=\"stop\"", "type=\"continue\""))
            .is_err()
    );
}

#[test]
fn unchanged_beam_rest_edges_survive_the_projection_bijection() -> Outcome<()> {
    for shift in [0,17] {
        let i=bridge(shift);
        let snap=|xml:&str|{
            let doc=Document::parse(xml).expect("fixture");
            doc.descendants().filter(|n|n.has_tag_name("note")
                && n.children().any(|e|e.has_tag_name("pitch")))
                .zip([(101,0),(102,0),(103,0),(104,0),(103,1),(105,0)])
                .map(|(n,(source,part))|HeadReceipt{source,attack:source,fragment:source,part,bytes:n.range()})
                .collect::<Vec<_>>()
        };
        let view=Snapshot{xml:&i.master_xml,heads:snap(&i.master_xml)};
        let compare_sample_bridge=|target:&str|projection::project(&i.source,&[],&view,&view,
            &Snapshot{xml:target,heads:snap(target)},&[vec![],vec![]],|_,_|false);
        let (_,plan,owners,_,original)=compare_sample_bridge(&i.print_xml)?;
        assert_eq!(owners.len(),2);
        assert_eq!(original,groups());
        assert_eq!(plan.events[1].kind,EventKind::Rest);
        for changed in [
            i.print_xml.replacen(REST,"",1),
            i.print_xml.replacen(REST,&REST.replace("<voice>1","<voice>2"),1),
            i.print_xml.replacen("<beam number=\"2\">end</beam>","",1),
            i.print_xml.replacen(REST,&REST.replace("<rest/>","<rest/><dot/>"),1),
        ] {
            assert_ne!(changed,i.print_xml);
            assert!(compare_sample_bridge(&changed).is_err());
        }
    }
    Ok(())
}

#[test]
fn shared_octave_attack_preserves_both_voices_and_requires_matching_scope() -> Outcome<()> {
    let extra = r#"<note><pitch><step>E</step><octave>6</octave></pitch><duration>1</duration><voice>4</voice><type>quarter</type><staff>1</staff></note>
    <backup><duration>1</duration></backup>"#;
    let xml = across_backup(7, "1", extra);
    let s = read::read(&xml, Map::new())?;
    let heads: Vec<_> = s.events.iter().filter_map(|e| match &e.kind {
        EventKind::Head { midi, written } => Some((e.voice.as_str(), *midi, written.as_str())),
        _ => None,
    }).collect();
    assert_eq!(heads, [("4", 88, "E5"), ("1", 84, "C5")]);
    let line = s.links.iter().find(|l| l.kind == LinkKind::Octave(12)).unwrap();
    assert!(line.events.iter().all(|id| s.event(*id).voice.is_empty()));
    let bound = xml.replace("</direction-type>", "</direction-type><voice>1</voice>");
    assert!(read::read(&bound, Map::new()).is_err());
    let split = xml.replace("<duration>1</duration><voice>4</voice><type>quarter", "<duration>2</duration><voice>4</voice><type>half")
        .replace("  <backup><duration>1</duration></backup>\n    <note><pitch><step>C", "  <backup><duration>2</duration></backup>\n    <note><pitch><step>C");
    assert!(read::read(&split, Map::new()).is_err());
    Ok(())
}
