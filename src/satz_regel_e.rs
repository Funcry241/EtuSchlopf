//! Rule E writes a sixteenth and its equal rest as one eighth with a
//! staccato dot. Attack, pitch, voice, staff and the master stay as they are.
//! Every place owns its own eighth, so one pass decides all of them.
use super::*;

struct Place {
    heads: Vec<Id>,
    rest: Id,
}

fn places(p: &Plan) -> Result<Vec<Place>> {
    let witness = crate::z1::kurzwert::candidates(&p.master_xml).map_err(error)?;
    let master = p
        .bindings
        .iter()
        .filter(|b| b.master_notes.len() == 1 && b.print_notes.len() == 1)
        .map(|b| (b.source, b.master_notes[0]))
        .collect::<Map<_, _>>();
    let doc = document(&p.print_xml)?;
    let notes = doc
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .collect::<Vec<_>>();
    // Only these fields are understood here. Everything else stays untouched.
    let plain = |e: &Event| -> Result<bool> {
        let n = notes[e.print_note.context("ordinal")?];
        Ok(field(n, "type").ok() == Some("16th")
            && n.children().filter(|c| c.is_element()).all(|c| {
                matches!(
                    c.tag_name().name(),
                    "rest"
                        | "pitch"
                        | "chord"
                        | "duration"
                        | "voice"
                        | "type"
                        | "accidental"
                        | "stem"
                        | "staff"
                        | "beam"
                )
            }))
    };
    let bound = p
        .links
        .iter()
        .filter(|l| {
            !matches!(l.kind, LinkKind::Beam(_))
                && !matches!(&l.kind, LinkKind::Other(k) if k.starts_with("hook:2:"))
        })
        .flat_map(|l| l.events.iter().copied())
        .collect::<Set<_>>();
    let mut bars = Map::<Id, Vec<&Event>>::new();
    for e in &p.events {
        bars.entry(e.bar).or_default().push(e);
    }
    let mut out = Vec::new();
    for row in bars.values() {
        let mut own = Vec::new();
        for r in row
            .iter()
            .filter(|e| e.visible && e.kind == EventKind::Rest)
        {
            let heads = row
                .iter()
                .filter(|e| {
                    pitched(e)
                        && e.visible
                        && e.grace.is_none()
                        && (e.staff, &e.voice, e.end) == (r.staff, &r.voice, r.at)
                })
                .collect::<Vec<_>>();
            let Some(first) = heads.first() else { continue };
            let mut allowed = plain(r)? && !bound.contains(&r.id);
            for e in &heads {
                allowed &= e.at == first.at
                    && plain(e)?
                    && !bound.contains(&e.id)
                    && matches!(e.heads.as_slice(), [s] if master.get(s).is_some_and(|n| witness.contains(n)));
            }
            // The longer note may neither meet its own key in another voice
            // nor cross a sign which changes the reading of the staff.
            let free = row.iter().all(|e| {
                let inner = before(first.at, e.at) && before(e.at, r.end);
                match &e.kind {
                    EventKind::Head { midi, .. } => e.voice == r.voice
                        || !before(e.at, r.end)
                        || !before(r.at, e.end)
                        || heads.iter().all(
                            |h| !matches!(h.kind, EventKind::Head { midi: k, .. } if k == *midi),
                        ),
                    EventKind::Clef(_) => e.staff != r.staff || !inner,
                    EventKind::Other(k) if k.starts_with("octave:") => e.staff != r.staff || !inner,
                    _ => true,
                }
            });
            if allowed && free {
                own.push((
                    *r,
                    first.at,
                    Place {
                        heads: heads.iter().map(|e| e.id).collect(),
                        rest: r.id,
                    },
                ));
            }
        }
        // Within its eighth a place shares the staff only with other places.
        // Places with a common staff and attack see the same attacks, so all
        // of them pass or none does. A foreign attack would need the omitted
        // rest as its time witness or could be read as owner of the dot.
        let written = own
            .iter()
            .flat_map(|(_, at, x)| x.heads.iter().map(|id| (*id, *at)))
            .collect::<Map<_, _>>();
        out.extend(own.into_iter().filter_map(|(r, at, x)| {
            row.iter()
                .filter(|e| pitched(e) && e.visible && e.grace.is_none() && e.staff == r.staff)
                .filter(|e| !before(e.at, at) && before(e.at, r.end))
                .all(|e| written.get(&e.id) == Some(&at))
                .then_some(x)
        }));
    }
    Ok(out)
}

/// The second beam level ends at an eighth. The first level is unchanged.
fn beams(p: &mut Plan, long: &Set<Id>) -> Result<Map<Id, Option<&'static str>>> {
    let mut label = Map::new();
    let mut links = Vec::new();
    let mut next = p.links.iter().map(|l| l.id).max().unwrap_or(0);
    for l in &p.links {
        let touched = l.events.iter().any(|id| long.contains(id));
        match &l.kind {
            LinkKind::Other(k) if touched && k.starts_with("hook:2:") => {
                label.insert(l.events[0], None);
            }
            LinkKind::Beam(2) if touched => {
                let group = p
                    .links
                    .iter()
                    .find(|g| g.kind == LinkKind::Beam(1) && g.events.contains(&l.events[0]))
                    .context("Regel E: Grundbalken")?;
                for id in l.events.iter().filter(|id| long.contains(id)) {
                    label.insert(*id, None);
                }
                for part in l
                    .events
                    .split(|id| long.contains(id))
                    .filter(|g| !g.is_empty())
                {
                    next = next.checked_add(1).context("link")?;
                    let kind = if let [id] = part {
                        // A lone sixteenth turns to the neighbour with which
                        // it fills an eighth. The edge has only one neighbour.
                        let e = event(p, *id);
                        let half = e.at.den.is_multiple_of(4);
                        let forward = group.events.first() == Some(id)
                            || group.events.last() != Some(id) && !half;
                        let side = if forward { "forward" } else { "backward" };
                        label.insert(
                            *id,
                            Some(if forward {
                                "forward hook"
                            } else {
                                "backward hook"
                            }),
                        );
                        LinkKind::Other(format!("hook:2:{side}"))
                    } else {
                        for (i, id) in part.iter().enumerate() {
                            label.insert(
                                *id,
                                Some(if i == 0 {
                                    "begin"
                                } else if i + 1 == part.len() {
                                    "end"
                                } else {
                                    "continue"
                                }),
                            );
                        }
                        LinkKind::Beam(2)
                    };
                    links.push(Link {
                        id: next,
                        kind,
                        events: part.to_vec(),
                    });
                }
            }
            _ => links.push(l.clone()),
        }
    }
    p.links = links;
    Ok(label)
}

/// Lengthens the notes and returns the rests which they replace. The time
/// cursor still passes over each rest until the caller removes it.
pub(in super::super) fn apply(p: &mut Plan) -> Result<Set<Id>> {
    let places = places(p)?;
    let long = places
        .iter()
        .flat_map(|x| x.heads.iter().copied())
        .collect::<Set<_>>();
    let rests = places.iter().map(|x| x.rest).collect::<Set<_>>();
    if places.is_empty() {
        return Ok(rests);
    }
    let label = beams(p, &long)?;
    let at = p
        .events
        .iter()
        .filter_map(|e| Some((e.print_note?, e.id)))
        .collect::<Map<_, _>>();
    let mut tails = Set::new();
    for x in &places {
        let last = x.heads.iter().max_by_key(|id| event(p, **id).print_note);
        tails.insert(*last.context("Regel E: Akkord")?);
    }
    let doc = document(&p.print_xml)?;
    let mut edits = Vec::<(std::ops::Range<usize>, String)>::new();
    for (i, n) in doc
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .enumerate()
    {
        let id = at.get(&i).context("ordinal")?;
        let child = |t: &str| n.children().find(|c| c.has_tag_name(t));
        let level = |c: &roxmltree::Node<'_, '_>| c.attribute("number").unwrap_or("1").to_owned();
        let mut ink = n.children().filter(|c| c.has_tag_name("beam"));
        if let Some(text) = label.get(id) {
            for c in ink.clone().filter(|c| level(c) == "2") {
                edits.push((c.range(), String::new()));
            }
            if let Some(text) = text {
                let c = ink
                    .clone()
                    .find(|c| level(c) == "1")
                    .context("Regel E: Balken")?;
                let end = c.range().end;
                edits.push((end..end, format!("<beam number=\"2\">{text}</beam>")));
            }
        }
        if !long.contains(id) {
            continue;
        }
        let d = field(n, "duration")?.parse::<u64>()?;
        let twice = d.checked_mul(2).context("duration")?;
        edits.push((
            child("duration").context("duration")?.range(),
            format!("<duration>{twice}</duration>"),
        ));
        edits.push((
            child("type").context("type")?.range(),
            "<type>eighth</type>".to_owned(),
        ));
        let end = ink
            .next_back()
            .or_else(|| child("staff"))
            .context("staff")?
            .range()
            .end;
        edits.push((
            end..end,
            "<notations><articulations><staccato/></articulations></notations>".to_owned(),
        ));
        if tails.contains(id) {
            let end = n.range().end;
            edits.push((
                end..end,
                format!("<backup><duration>{d}</duration></backup>"),
            ));
        }
    }
    edits.sort_by_key(|(r, _)| (r.start, r.end));
    let mut xml = String::with_capacity(p.print_xml.len() + 128 * long.len());
    let mut pos = 0;
    for (r, value) in edits {
        ensure!(pos <= r.start, "Regel E: Bereich");
        xml.push_str(&p.print_xml[pos..r.start]);
        xml.push_str(&value);
        pos = r.end;
    }
    xml.push_str(&p.print_xml[pos..]);
    p.print_xml = xml;
    let ends = places
        .iter()
        .flat_map(|x| x.heads.iter().map(|id| (*id, event(p, x.rest).end)))
        .collect::<Map<_, _>>();
    for e in &mut p.events {
        if let Some(end) = ends.get(&e.id) {
            e.end = *end;
        }
    }
    Ok(rests)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// voice, staff, start and length in sixteenths, key or rest
    type Sign = (&'static str, u8, i64, i64, Option<u8>);

    fn time(n: i64) -> Time {
        Time::new(n, 4).unwrap()
    }
    fn plan(signs: &[Sign], extra: Vec<Event>, tie: Option<Id>) -> Plan {
        let mut xml = String::from(
            "<score-partwise><part><measure><attributes><divisions>4</divisions></attributes>",
        );
        let mut events = extra;
        let mut source = Vec::new();
        let mut bindings = Vec::new();
        let mut at = 0;
        for (i, &(voice, staff, start, len, key)) in signs.iter().enumerate() {
            let id = i as Id + 1;
            let chord = i > 0
                && key.is_some()
                && matches!(signs[i - 1], (v, _, s, _, Some(_)) if v == voice && s == start);
            if !chord && start != at {
                let tag = if start < at { "backup" } else { "forward" };
                xml += &format!("<{tag}><duration>{}</duration></{tag}>", (start - at).abs());
            }
            at = start + len;
            let kind = ["", "16th", "eighth", "", "quarter"][len as usize];
            let body = match key {
                Some(k) => format!(
                    "<pitch><step>C</step><octave>{}</octave></pitch>",
                    k / 12 - 1
                ),
                None => "<rest/>".into(),
            };
            let mark = if chord { "<chord/>" } else { "" };
            xml += &format!(
                "<note>{mark}{body}<duration>{len}</duration><voice>{voice}</voice><type>{kind}</type><staff>{staff}</staff></note>"
            );
            events.push(Event {
                id,
                heads: key.map(|_| id).into_iter().collect(),
                bar: 1,
                staff,
                voice: voice.into(),
                at: time(start),
                end: time(start + len),
                kind: key.map_or(EventKind::Rest, |midi| EventKind::Head {
                    midi,
                    written: format!("C{}", midi / 12 - 1),
                }),
                print_note: Some(i),
                visible: true,
                grace: None,
                chord: chord.then_some(id - 1),
            });
            if let Some(midi) = key {
                source.push(Source {
                    id,
                    onset: time(start),
                    end: time(start + len),
                    midi,
                    inactive: None,
                });
                bindings.push(Binding {
                    source: id,
                    master_notes: vec![i],
                    print_notes: vec![i],
                });
            }
        }
        xml += "</measure></part></score-partwise>";
        Plan {
            shared_stems: Default::default(),
            source,
            bindings,
            measures: vec![Bar {
                id: 1,
                start: time(0),
                end: time(16),
            }],
            events,
            links: tie
                .map(|id| Link {
                    id: 90,
                    kind: LinkKind::Tie,
                    events: vec![id],
                })
                .into_iter()
                .collect(),
            warnings: vec![],
            master_xml: xml.clone(),
            print_xml: xml,
        }
    }
    fn found(signs: &[Sign], extra: Vec<Event>, tie: Option<Id>) -> Vec<Id> {
        places(&plan(signs, extra, tie))
            .unwrap()
            .iter()
            .map(|x| x.rest)
            .collect()
    }
    fn sign(staff: u8, at: i64, kind: EventKind) -> Event {
        Event {
            id: 80,
            heads: vec![],
            bar: 1,
            staff,
            voice: String::new(),
            at: time(at),
            end: time(at),
            kind,
            print_note: None,
            visible: true,
            grace: None,
            chord: None,
        }
    }
    #[test]
    fn copies_and_transposition_keep_every_local_result() {
        for key in [36, 60, 84] {
            let one = [("1", 1, 0, 1, Some(key)), ("1", 1, 1, 1, None)];
            let two = [
                one[0],
                one[1],
                ("1", 1, 2, 1, Some(key)),
                ("1", 1, 3, 1, None),
            ];
            assert_eq!(found(&one, vec![], None), [2]);
            assert_eq!(found(&two, vec![], None), [2, 4]);
        }
    }
    #[test]
    fn only_equal_values_on_an_eighth_position() {
        let off = [
            ("1", 1, 0, 1, None),
            ("1", 1, 1, 1, Some(60)),
            ("1", 1, 2, 1, None),
        ];
        assert!(found(&off, vec![], None).is_empty());
        for (note, rest) in [(1, 2), (2, 1), (2, 2)] {
            let row = [("1", 1, 0, note, Some(60)), ("1", 1, note, rest, None)];
            assert!(found(&row, vec![], None).is_empty());
        }
    }
    #[test]
    fn tie_and_common_key_and_staff_signs_protect_the_rest() {
        let row = [("1", 1, 0, 1, Some(60)), ("1", 1, 1, 1, None)];
        assert!(found(&row, vec![], Some(1)).is_empty());
        for (staff, key, start, free) in [
            (2, 60, 1, false),
            (2, 60, 2, true),
            (2, 72, 1, true),
            (1, 72, 1, false),
            (1, 72, 2, true),
        ] {
            let two = [row[0], row[1], ("2", staff, start, 1, Some(key))];
            assert_eq!(found(&two, vec![], None).len(), usize::from(free));
        }
        for kind in [
            EventKind::Clef("F4".into()),
            EventKind::Other("octave:stop".into()),
        ] {
            assert!(found(&row, vec![sign(1, 1, kind.clone())], None).is_empty());
            assert_eq!(found(&row, vec![sign(2, 1, kind.clone())], None), [2]);
            assert_eq!(found(&row, vec![sign(1, 2, kind)], None), [2]);
        }
    }
    #[test]
    fn a_common_attack_is_decided_once_for_the_staff() {
        for (note, rest, count) in [(1, 1, 2), (1, 2, 0), (2, 1, 0)] {
            let row = [
                ("1", 1, 0, 1, Some(72)),
                ("1", 1, 1, 1, None),
                ("2", 1, 0, note, Some(60)),
                ("2", 1, note, rest, None),
            ];
            assert_eq!(found(&row, vec![], None).len(), count);
        }
    }
    #[test]
    fn chord_is_written_once_and_never_again() {
        let row = [
            ("1", 1, 0, 1, Some(60)),
            ("1", 1, 0, 1, Some(72)),
            ("1", 1, 1, 1, None),
        ];
        let mut p = plan(&row, vec![], None);
        let rests = apply(&mut p).unwrap();
        assert_eq!(rests, Set::from([3]));
        assert_eq!(p.events[0].end, time(2));
        assert_eq!(p.events[1].end, time(2));
        assert_eq!(p.print_xml.matches("<staccato/>").count(), 2);
        assert_eq!(p.print_xml.matches("<type>eighth</type>").count(), 2);
        assert_eq!(p.print_xml.matches("<backup>").count(), 1);
        assert_eq!(
            lanes(
                &mut p,
                &Choice {
                    drop: rests,
                    ..Choice::default()
                }
            )
            .unwrap(),
            0
        );
        let ends =
            crate::z1::kurzwert::printed_ends(&p.master_xml, &p.print_xml, &p.source, &p.bindings)
                .unwrap();
        assert_eq!(
            ends.values().copied().collect::<Vec<_>>(),
            [time(2), time(2)]
        );
        let done = p.print_xml.clone();
        assert!(apply(&mut p).unwrap().is_empty());
        assert_eq!(p.print_xml, done);
    }
}
