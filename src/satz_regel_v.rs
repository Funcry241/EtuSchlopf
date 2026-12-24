//! Rule V joins a run of grace notes before one main note. Two or more of
//! them form one figure: sixteenths under a common beam, without a stroke.
//! A single grace note keeps its flag and its stroke. The master, the
//! sounding notes and their order stay as they are.
use super::*;

fn runs(p: &Plan) -> Result<Vec<Vec<Id>>> {
    let doc = document(&p.print_xml)?;
    let notes = doc
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .collect::<Vec<_>>();
    // Everything not named here has a meaning of its own and stays untouched.
    let plain = |i: usize| {
        notes.get(i).is_some_and(|n| {
            field(*n, "type").ok() == Some("eighth")
                && n.children().filter(|x| x.is_element()).all(|x| {
                    matches!(
                        x.tag_name().name(),
                        "grace" | "pitch" | "voice" | "type" | "accidental" | "stem" | "staff"
                    )
                })
        })
    };
    let linked = p
        .links
        .iter()
        .flat_map(|l| l.events.iter().copied())
        .collect::<Set<_>>();
    let mut row = p
        .events
        .iter()
        .filter(|e| pitched(e) && e.grace.is_some())
        .map(|e| Ok((e.print_note.context("Regel V: Ordnung")?, e)))
        .collect::<Result<Vec<_>>>()?;
    row.sort_by_key(|(i, _)| *i);
    Ok(row
        .chunk_by(|(i, a), (j, b)| {
            i + 1 == *j
                && a.grace.map(|g| g.0) == b.grace.map(|g| g.0)
                && (a.bar, a.staff, &a.voice) == (b.bar, b.staff, &b.voice)
        })
        .filter(|g| {
            g.len() > 1
                && g.iter()
                    .all(|(i, e)| e.visible && e.chord.is_none() && !linked.contains(&e.id) && plain(*i))
                && g.iter().map(|(_, e)| e.at).collect::<Vec<_>>().windows(2).all(|w| w[0] == w[1])
        })
        .map(|g| g.iter().map(|(_, e)| e.id).collect())
        .collect())
}

pub(in super::super) fn join(p: &mut Plan) -> Result<usize> {
    let groups = runs(p)?;
    let mut edits = Vec::new();
    {
        let doc = document(&p.print_xml)?;
        let notes = doc
            .descendants()
            .filter(|n| n.has_tag_name("note"))
            .collect::<Vec<_>>();
        for g in &groups {
            for (k, id) in g.iter().enumerate() {
                let n = notes[event(p, *id).print_note.context("Regel V: Ordnung")?];
                let child = |t: &str| {
                    n.children()
                        .find(|c| c.has_tag_name(t))
                        .map(|c| c.range())
                        .context("Regel V: Feld")
                };
                let label = if k == 0 {
                    "begin"
                } else if k + 1 == g.len() {
                    "end"
                } else {
                    "continue"
                };
                edits.push((child("grace")?, "<grace/>".to_owned()));
                edits.push((child("type")?, "<type>16th</type>".to_owned()));
                let end = child("staff")?.end;
                edits.push((
                    end..end,
                    format!("<beam number=\"1\">{label}</beam><beam number=\"2\">{label}</beam>"),
                ));
            }
        }
    }
    edits.sort_by_key(|(r, _)| (r.start, r.end));
    let mut xml = String::with_capacity(p.print_xml.len());
    let mut pos = 0;
    for (r, value) in edits {
        ensure!(pos <= r.start, "Regel V: Bereich");
        xml.push_str(&p.print_xml[pos..r.start]);
        xml.push_str(&value);
        pos = r.end;
    }
    xml.push_str(&p.print_xml[pos..]);
    p.print_xml = xml;
    let mut next = p.links.iter().map(|l| l.id).max().unwrap_or(0);
    for g in &groups {
        for level in 1..=2 {
            next = next.checked_add(1).context("Regel V: Kennung")?;
            p.links.push(Link {
                id: next,
                kind: LinkKind::Beam(level),
                events: g.clone(),
            });
        }
    }
    Ok(groups.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn plan(graces: usize, slur: bool) -> Plan {
        let t = |n: i64| Time::new(n, 1).unwrap();
        let mut xml = String::from("<score-partwise><part><measure>");
        let mut events = Vec::new();
        let head = |id: Id, end: i64, grace| Event {
            id,
            heads: vec![id],
            bar: 1,
            staff: 1,
            voice: "1".into(),
            at: t(0),
            end: t(end),
            kind: EventKind::Head { midi: 60, written: "C4".into() },
            print_note: Some(id as usize - 1),
            visible: true,
            grace,
            chord: None,
        };
        let host = graces as Id + 1;
        for k in 0..graces {
            xml += "<note><grace slash=\"yes\"/><pitch/><voice>1</voice><type>eighth</type><stem>up</stem><staff>1</staff></note>";
            events.push(head(k as Id + 1, 0, Some((host, (graces - 1 - k).try_into().unwrap()))));
        }
        xml += "<note><pitch/><duration>1</duration><voice>1</voice><type>quarter</type><staff>1</staff></note></measure></part></score-partwise>";
        events.push(head(host, 1, None));
        let links = if slur {
            vec![Link { id: 1, kind: LinkKind::Slur, events: vec![1, host] }]
        } else {
            vec![]
        };
        Plan {
            shared_stems: Default::default(),
            source: vec![],
            bindings: vec![],
            measures: vec![Bar { id: 1, start: t(0), end: t(1) }],
            events,
            links,
            warnings: vec![],
            master_xml: xml.clone(),
            print_xml: xml,
        }
    }
    #[test]
    fn only_a_run_gets_a_common_beam() {
        for n in 0..=4 {
            let mut p = plan(n, false);
            let before = p.master_xml.clone();
            assert_eq!(join(&mut p).unwrap(), usize::from(n > 1));
            assert_eq!(p.master_xml, before);
            assert_eq!(p.links.len(), if n > 1 { 2 } else { 0 });
            assert_eq!(p.print_xml.matches("slash").count(), usize::from(n == 1));
            assert_eq!(p.print_xml.matches("<beam number=\"2\">").count(), if n > 1 { n } else { 0 });
        }
    }
    #[test]
    fn a_grace_note_with_another_link_stays() {
        assert_eq!(join(&mut plan(3, true)).unwrap(), 0);
    }
}
