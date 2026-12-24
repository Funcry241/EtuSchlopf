use super::*;
use anyhow::{Context, Result, ensure};
use roxmltree::{Document, Node};
fn field<'a>(n: Node<'a, '_>, tag: &str) -> Option<&'a str> {
    n.children().find(|c| c.has_tag_name(tag))?.text()
}
fn shift(t: Time, n: i64, d: u64) -> Result<Time> {
    let num = (i128::from(t.num) * i128::from(d))
        .checked_add(i128::from(n) * i128::from(t.den))
        .context("time overflow")?;
    Time::new(
        num.try_into()?,
        d.checked_mul(t.den).context("den overflow")?,
    )
    .map_err(|_| anyhow::anyhow!("time"))
}
pub(super) fn read(i: &Input, p: &Plan, data: &str, print: bool, a: &mut Audit) -> Result<()> {
    let doc = Document::parse(data)?;
    let ms: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("measure"))
        .collect();
    ensure!(
        ms.len() == p.measures.len() && !ms.is_empty(),
        "measure count"
    );
    let mut div = 0;
    let mut notes = Vec::new();

    let mut expected = Vec::new();
    for (m, bar) in ms.into_iter().zip(&p.measures) {
        let mut cursor = bar.start;
        let mut last = None;
        for n in m.children().filter(Node::is_element) {
            let tag = n.tag_name().name();
            if tag == "attributes" {
                if let Some(d) = field(n, "divisions") {
                    div = d.parse()?;
                }
                continue;
            }
            if !matches!(tag, "backup" | "forward" | "note") {
                if matches!(tag, "direction" | "transpose") {
                    a.open("Richtungszeichen gesondert prüfen");
                }
                continue;
            }
            let has = |t: &str| n.children().any(|c| c.has_tag_name(t));
            let grace = has("grace");
            let dur = if grace {
                0
            } else {
                field(n, "duration").context("duration")?.parse::<i64>()?
            };
            ensure!(div > 0 && (dur > 0 || grace), "duration/divisions");
            let at = if has("chord") {
                last.context("chord")?
            } else {
                cursor
            };
            let end = shift(at, if tag == "backup" { -dur } else { dur }, div)?;
            ensure!(
                !before(end, bar.start) && !before(bar.end, end),
                "bar overrun"
            );
            if !has("chord") {
                cursor = end;
            }
            if tag != "note" {
                last = None;
                continue;
            }
            last = Some(at);
            let idx = notes.len();
            let voice = field(n, "voice").context("voice")?;
            let staff = field(n, "staff").context("staff")?.parse::<u8>()?;
            let pitch = if has("rest") {
                None
            } else {
                let q = n
                    .children()
                    .find(|c| c.has_tag_name("pitch"))
                    .context("pitch")?;
                let step = match field(q, "step") {
                    Some("C") => 0,
                    Some("D") => 2,
                    Some("E") => 4,
                    Some("F") => 5,
                    Some("G") => 7,
                    Some("A") => 9,
                    Some("B") => 11,
                    _ => anyhow::bail!("step"),
                };
                let oct = field(q, "octave").context("octave")?.parse::<i16>()?;
                let alt = field(q, "alter").unwrap_or("0").parse::<i16>()?;
                Some(u8::try_from(
                    12 * (i32::from(oct) + 1) + step + i32::from(alt),
                )?)
            };
            let visible =
                n.attribute("print-object") != Some("no") && field(n, "notehead") != Some("none");
            let tie = |t: &str| {
                n.children()
                    .any(|c| c.has_tag_name("tie") && c.attribute("type") == Some(t))
            };
            let mut sound = n
                .children()
                .filter(|t| t.has_tag_name("tie"))
                .map(|t| t.attribute("type"))
                .collect::<Vec<_>>();
            let mut drawn = n
                .descendants()
                .filter(|t| t.has_tag_name("tied"))
                .map(|t| t.attribute("type"))
                .collect::<Vec<_>>();
            sound.sort();
            drawn.sort();
            ensure!(
                sound == drawn
                    && unique(&sound)
                    && sound.iter().all(|t| matches!(t, Some("start" | "stop"))),
                "tie/tied {idx}"
            );
            notes.push((at, end, pitch, visible, tie("start"), tie("stop")));
            if !print {
                continue;
            }
            let e = p
                .events
                .iter()
                .find(|e| e.print_note == Some(idx))
                .context("ordinal")?;
            ensure!(
                e.bar == bar.id
                    && e.at == at
                    && e.end == end
                    && e.voice == voice
                    && e.staff == staff
                    && visible == e.visible
                    && has("chord") == e.chord.is_some()
                    && grace == e.grace.is_some(),
                "note {idx}"
            );
            ensure!(
                matches!((&e.kind,pitch),(EventKind::Head{midi,..},Some(v)) if *midi==v)
                    || matches!((&e.kind, pitch), (EventKind::Rest, None)),
                "pitch/rest {idx}"
            );
            for b in n.children().filter(|c| c.has_tag_name("beam")) {
                let level = b.attribute("number").unwrap_or("1").parse::<u8>()?;
                match b.text() {
                    Some(t @ ("begin" | "continue" | "end")) => expected.push((level, e.id, t)),
                    _ => a.open(format!("Balkenhaken {idx}")),
                }
            }
        }
    }
    if print {
        let mut actual = vec![];
        for l in &p.links {
            if let LinkKind::Beam(k) = l.kind {
                ensure!(k > 0 && l.events.len() >= 2, "Balkengruppengröße");
                for (j, id) in l.events.iter().enumerate() {
                    actual.push((
                        k,
                        *id,
                        if j == 0 {
                            "begin"
                        } else if j + 1 == l.events.len() {
                            "end"
                        } else {
                            "continue"
                        },
                    ));
                }
            }
        }
        if !actual.is_empty() {
            a.open("Balkenmitgliedschaft gegen authentische Originalgruppen mit z6::beams prüfen");
        }
        actual.sort();
        expected.sort();
        ensure!(actual == expected, "Balkenkante");
        ensure!(
            notes.len() == p.events.iter().filter(|e| e.print_note.is_some()).count(),
            "extra notes"
        );
    }
    let ends = if print {
        crate::z1::kurzwert::printed_ends(&i.master_xml, data, &i.source, &i.bindings)
            .map_err(|e| anyhow::anyhow!("Kurzwert {e:?}"))?
    } else {
        Map::new()
    };
    let mut seen = Set::new();
    for b in &i.bindings {
        let src = i
            .source
            .iter()
            .find(|s| s.id == b.source)
            .context("source")?;
        let ids = if print {
            &b.print_notes
        } else {
            &b.master_notes
        };
        if src.inactive.is_some() {
            continue;
        }
        let mut time = src.onset;
        for (j, id) in ids.iter().enumerate() {
            let &(start, end, pitch, visible, next, prev) =
                notes.get(*id).context("missing ordinal")?;
            ensure!(
                time == start
                    && pitch == Some(src.midi)
                    && visible
                    && next == (j + 1 < ids.len())
                    && prev == (j > 0),
                "Quelle {} XML-Bindung {id}",
                src.id
            );
            time = end;
            seen.insert(*id);
        }
        ensure!(time == *ends.get(&src.id).unwrap_or(&src.end), "Quelle {} Tonende", src.id);
    }
    ensure!(
        notes
            .iter()
            .enumerate()
            .all(|(j, n)| n.2.is_none() || seen.contains(&j)),
        "unbound head"
    );
    Ok(())
}
