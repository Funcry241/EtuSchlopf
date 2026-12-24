//! Rule R spells silence by the metre. Two equal rests which together fill
//! one binary position of the bar become one rest. A leading rest must not
//! hide the middle of a compound bar. Sounding notes and master stay as they are.
use super::*;

struct Join {
    first: Id,
    second: Id,
    kind: &'static str,
}

/// A plain rest carries nothing except its time, its place and its value.
fn plain(n: roxmltree::Node<'_, '_>) -> bool {
    n.children().filter(|x| x.is_element()).all(|x| {
        matches!(
            x.tag_name().name(),
            "duration" | "voice" | "type" | "dot" | "staff"
        ) || x.has_tag_name("rest")
            && x.attributes().len() == 0
            && x.children().filter(|q| q.is_element()).all(|q| {
                matches!(q.tag_name().name(), "display-step" | "display-octave")
            })
    })
}

/// The value of the pair, in quarters. A half rest needs a bar of four
/// quarters. Bars of three keep their beats visible.
fn value(len: i128, at: i128, beats: u32, d: i128) -> Option<&'static str> {
    let pair = 2 * len;
    let name = if pair == 2 * d && beats == 4 {
        "half"
    } else if pair == d {
        "quarter"
    } else if pair * 2 == d {
        "eighth"
    } else {
        return None;
    };
    (at % pair == 0).then_some(name)
}

/// Rests under a beam belong to its rhythm.
fn bridges(p: &Plan) -> Vec<Id> {
    p.links
        .iter()
        .filter(|l| matches!(l.kind, LinkKind::Beam(_)))
        .flat_map(|l| l.events.windows(2))
        .filter_map(|w| crate::z1::beam_rests(&p.events, event(p, w[0]), event(p, w[1])))
        .flatten()
        .collect()
}

fn simple(m: &str) -> Option<u32> {
    if m == "common" {
        return Some(4);
    }
    let (a, b) = m.split_once('/')?;
    (b == "4").then(|| a.parse().ok()).flatten()
}

fn joins(p: &Plan) -> Result<Vec<Join>> {
    let d = scale(p).context("Regel R: Raster")?;
    let tick = |t: Time| i128::from(t.num) * (d / i128::from(t.den));
    let doc = document(&p.print_xml)?;
    let notes = doc
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .collect::<Vec<_>>();
    let bound = p
        .links
        .iter()
        .flat_map(|l| l.events.iter().copied())
        .chain(bridges(p))
        .collect::<Set<_>>();
    let mut out = Vec::new();
    let mut beats = None;
    for bar in &p.measures {
        for e in p.events.iter().filter(|e| e.bar == bar.id) {
            if let EventKind::Meter(m) = &e.kind {
                beats = simple(m);
            }
        }
        let Some(beats) = beats else { continue };
        if tick(bar.end) - tick(bar.start) != i128::from(beats) * d {
            continue;
        }
        let mut rests = Vec::new();
        for e in p.events.iter().filter(|e| {
            e.bar == bar.id && e.kind == EventKind::Rest && e.visible && !bound.contains(&e.id)
        }) {
            if plain(notes[e.print_note.context("Regel R: Ordnung")?]) {
                rests.push(e);
            }
        }
        rests.sort_by_key(|e| tick(e.at));
        let mut used = Set::new();
        for a in &rests {
            let len = tick(a.end) - tick(a.at);
            let Some(kind) = value(len, tick(a.at) - tick(bar.start), beats, d) else {
                continue;
            };
            let Some(b) = rests.iter().find(|b| {
                (b.staff, &b.voice, b.at) == (a.staff, &a.voice, a.end)
                    && tick(b.end) - tick(b.at) == len
            }) else {
                continue;
            };
            // The second rest may be the only witness of an entry in another
            // voice. Such an entry keeps it.
            let lost = p.events.iter().any(|x| {
                (x.staff, x.at) == (b.staff, b.at)
                    && x.voice != b.voice
                    && x.visible
                    && x.grace.is_none()
                    && (pitched(x) || x.kind == EventKind::Rest)
                    && !p.events.iter().any(|y| {
                        (y.staff, &y.voice, y.end) == (x.staff, &x.voice, x.at)
                            && y.visible
                            && before(y.at, y.end)
                    })
            });
            if lost || used.contains(&a.id) || used.contains(&b.id) {
                continue;
            }
            used.extend([a.id, b.id]);
            out.push(Join {
                first: a.id,
                second: b.id,
                kind,
            });
        }
    }
    Ok(out)
}

fn edit(xml: &str, mut edits: Vec<(std::ops::Range<usize>, String)>) -> Result<String> {
    edits.sort_by_key(|(r, _)| (r.start, r.end));
    let mut out = String::with_capacity(xml.len());
    let mut pos = 0;
    for (r, value) in edits {
        ensure!(pos <= r.start, "Regel R: Bereich");
        out.push_str(&xml[pos..r.start]);
        out.push_str(&value);
        pos = r.end;
    }
    out.push_str(&xml[pos..]);
    Ok(out)
}

/// Lengthens each first rest and returns the seconds. The time cursor still
/// passes over them until the caller removes them.
pub(in super::super) fn join(p: &mut Plan) -> Result<Set<Id>> {
    let pairs = joins(p)?;
    let mut edits = Vec::new();
    {
        let doc = document(&p.print_xml)?;
        let notes = doc
            .descendants()
            .filter(|n| n.has_tag_name("note"))
            .collect::<Vec<_>>();
        for x in &pairs {
            let n = notes[event(p, x.first).print_note.context("Regel R: Ordnung")?];
            let child = |t: &str| {
                n.children()
                    .find(|c| c.has_tag_name(t))
                    .context("Regel R: Feld")
            };
            let d = field(n, "duration")?.parse::<u64>()?;
            let twice = d.checked_mul(2).context("Regel R: Dauer")?;
            edits.push((
                child("duration")?.range(),
                format!("<duration>{twice}</duration>"),
            ));
            edits.push((child("type")?.range(), format!("<type>{}</type>", x.kind)));
            for dot in n.children().filter(|c| c.has_tag_name("dot")) {
                edits.push((dot.range(), String::new()));
            }
            let end = n.range().end;
            edits.push((end..end, format!("<backup><duration>{d}</duration></backup>")));
        }
    }
    p.print_xml = edit(&p.print_xml, edits)?;
    for x in &pairs {
        let end = event(p, x.second).end;
        let e = p
            .events
            .iter_mut()
            .find(|e| e.id == x.first)
            .context("Regel R: Pause")?;
        e.end = end;
    }
    Ok(pairs.iter().map(|x| x.second).collect())
}

/// In 6/8 a leading half rest hides the second main beat. Its first part is
/// omitted where the staff is covered, the rest begins on the main beat.
pub(in super::super) fn compound(p: &mut Plan) -> Result<usize> {
    let d = scale(p).context("Regel R: Raster")?;
    let tick = |t: Time| i128::from(t.num) * (d / i128::from(t.den));
    let mut change = Vec::new();
    {
        let mut meter = None;
        for bar in &p.measures {
            for e in p.events.iter().filter(|e| e.bar == bar.id) {
                if let EventKind::Meter(m) = &e.kind {
                    meter = Some(m.clone());
                }
            }
            if meter.as_deref() != Some("6/8") || tick(bar.end) - tick(bar.start) != 3 * d {
                continue;
            }
            for e in p.events.iter().filter(|e| {
                e.bar == bar.id
                    && e.kind == EventKind::Rest
                    && e.visible
                    && e.at == bar.start
                    && tick(e.end) - tick(e.at) == 2 * d
                    && !p.links.iter().any(|l| l.events.contains(&e.id))
            }) {
                let row = p
                    .events
                    .iter()
                    .filter(|x| {
                        x.bar == bar.id
                            && x.staff == e.staff
                            && x.voice != e.voice
                            && x.visible
                            && x.grace.is_none()
                            && x.chord.is_none()
                            && (pitched(x) || x.kind == EventKind::Rest)
                    })
                    .collect::<Vec<_>>();
                // The main beat must be written by another voice, and the
                // time before it must be covered without a hole.
                let mut at = e.at;
                while 2 * (tick(at) - tick(bar.start)) < 3 * d {
                    let Some(x) = row.iter().find(|x| x.at == at) else {
                        break;
                    };
                    at = x.end;
                }
                if 2 * (tick(at) - tick(bar.start)) == 3 * d && row.iter().any(|x| x.at == at) {
                    change.push((e.id, at));
                }
            }
        }
    }
    let mut edits = Vec::new();
    {
        let doc = document(&p.print_xml)?;
        let notes = doc
            .descendants()
            .filter(|n| n.has_tag_name("note"))
            .collect::<Vec<_>>();
        change.retain(|(id, _)| event(p, *id).print_note.is_some_and(|i| plain(notes[i])));
        for (id, _) in &change {
            let n = notes[event(p, *id).print_note.context("Regel R: Ordnung")?];
            let child = |t: &str| {
                n.children()
                    .find(|c| c.has_tag_name(t))
                    .context("Regel R: Feld")
            };
            let old = field(n, "duration")?.parse::<u64>()?;
            ensure!(old.is_multiple_of(4), "Regel R: Dauer");
            let (gone, left) = (old / 4 * 3, old / 4);
            let start = n.range().start;
            edits.push((
                start..start,
                format!("<forward><duration>{gone}</duration></forward>"),
            ));
            edits.push((
                child("duration")?.range(),
                format!("<duration>{left}</duration>"),
            ));
            edits.push((child("type")?.range(), "<type>eighth</type>".to_owned()));
        }
    }
    p.print_xml = edit(&p.print_xml, edits)?;
    for &(id, at) in &change {
        let e = p
            .events
            .iter_mut()
            .find(|e| e.id == id)
            .context("Regel R: Pause")?;
        e.at = at;
    }
    Ok(change.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    /// voice, start and length in sixteenths, key or rest
    type Sign = (&'static str, i64, i64, Option<u8>);
    fn plan(meter: &str, len: i64, signs: &[Sign]) -> Plan {
        let t = |n: i64| Time::new(n, 4).unwrap();
        let mut xml = String::from("<score-partwise><part><measure>");
        let base = |id, kind| Event {
            id,
            heads: vec![],
            bar: 1,
            staff: 1,
            voice: String::new(),
            at: t(0),
            end: t(0),
            kind,
            print_note: None,
            visible: true,
            grace: None,
            chord: None,
        };
        let mut events = vec![base(90, EventKind::Meter(meter.into()))];
        for (i, &(voice, at, n, key)) in signs.iter().enumerate() {
            let body = if key.is_some() { "<pitch/>" } else { "<rest/>" };
            xml += &format!("<note>{body}<duration>{n}</duration><voice>{voice}</voice><type>x</type><staff>1</staff></note>");
            events.push(Event {
                voice: voice.into(),
                at: t(at),
                end: t(at + n),
                print_note: Some(i),
                ..base(
                    i as Id + 1,
                    key.map_or(EventKind::Rest, |midi| EventKind::Head {
                        midi,
                        written: "C4".into(),
                    }),
                )
            });
        }
        xml += "</measure></part></score-partwise>";
        Plan {
            shared_stems: Default::default(),
            source: vec![],
            bindings: vec![],
            measures: vec![Bar { id: 1, start: t(0), end: t(len) }],
            events,
            links: vec![],
            warnings: vec![],
            master_xml: xml.clone(),
            print_xml: xml,
        }
    }
    fn gone(meter: &str, len: i64, signs: &[Sign]) -> Vec<Id> {
        join(&mut plan(meter, len, signs)).unwrap().into_iter().collect()
    }
    #[test]
    fn half_rest_only_on_a_half_of_four_quarters() {
        let pair = |at| [("1", at, 4, None), ("1", at + 4, 4, None)];
        assert_eq!(gone("common", 16, &pair(0)), [2]);
        assert_eq!(gone("4/4", 16, &pair(8)), [2]);
        assert!(gone("4/4", 16, &pair(4)).is_empty());
        assert!(gone("3/4", 12, &pair(0)).is_empty());
        assert!(gone("6/8", 12, &pair(0)).is_empty());
    }
    #[test]
    fn three_quarters_become_half_and_quarter() {
        let v = [("1", 0, 4, None), ("1", 4, 4, None), ("1", 8, 4, None)];
        assert_eq!(gone("4/4", 16, &v), [2]);
        let mut p = plan("4/4", 16, &v);
        join(&mut p).unwrap();
        assert_eq!(p.events[1].end, Time::new(2, 1).unwrap());
        assert_eq!(p.events[3].end, Time::new(3, 1).unwrap());
        assert!(p.print_xml.contains("<duration>8</duration>"));
        assert!(p.print_xml.contains("<type>half</type>"));
    }
    #[test]
    fn other_voices_and_notes_stay_apart() {
        assert!(gone("4/4", 16, &[("1", 0, 4, None), ("3", 4, 4, None)]).is_empty());
        assert!(gone("4/4", 16, &[("1", 0, 4, None), ("1", 4, 4, Some(60))]).is_empty());
        assert!(gone("4/4", 16, &[("1", 0, 4, None), ("1", 4, 2, None)]).is_empty());
        assert_eq!(gone("4/4", 16, &[("1", 4, 2, None), ("1", 6, 2, None)]), [2]);
        assert!(gone("4/4", 16, &[("1", 2, 2, None), ("1", 4, 2, None)]).is_empty());
    }
    #[test]
    fn compound_rest_starts_on_a_written_main_beat() {
        let v = [
            ("3", 0, 8, None),
            ("3", 8, 2, Some(61)),
            ("1", 0, 6, Some(57)),
            ("1", 6, 6, Some(57)),
        ];
        let mut p = plan("6/8", 12, &v);
        assert_eq!(compound(&mut p).unwrap(), 1);
        assert_eq!(p.events[1].at, Time::new(3, 2).unwrap());
        let mut held = plan("6/8", 12, &[v[0], v[1], ("1", 0, 12, Some(57))]);
        assert_eq!(compound(&mut held).unwrap(), 0);
        let mut other = plan("3/4", 12, &v);
        assert_eq!(compound(&mut other).unwrap(), 0);
    }
}
