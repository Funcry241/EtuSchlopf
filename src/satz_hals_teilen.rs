//! Rule T lets simultaneous notes of the same length share one stem.
//! It acts on the print reading only, after all directions are fixed.
//! Pitch, attack, end, staff, tie and source of every note stay as they are.
use super::*;

type Chord<'a> = Vec<&'a Event>;

/// (guest root, host root). The guest carries no beam.
fn pairs(p: &Plan) -> Result<Vec<(Id, Id)>> {
    let doc = document(&p.print_xml)?;
    let notes = doc
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .collect::<Vec<_>>();
    let mut chords = Map::<Id, Chord<'_>>::new();
    for e in p.events.iter().filter(|e| pitched(e) && e.visible) {
        chords.entry(e.chord.unwrap_or(e.id)).or_default().push(e);
    }
    let beamed = p
        .links
        .iter()
        .filter(|l| l.kind == LinkKind::Beam(1))
        .flat_map(|l| l.events.iter().copied())
        .collect::<Set<_>>();
    // Equal length alone is not enough. The written value must agree, and
    // nothing but pitch, value, tie and beam may hang on either chord.
    let written = |c: &Chord<'_>, root: Id| -> Result<Option<(String, usize, String)>> {
        let mut out = None;
        for e in c {
            let n = notes[e.print_note.context("ordinal")?];
            let plain = n.children().filter(|x| x.is_element()).all(|x| {
                matches!(
                    x.tag_name().name(),
                    "pitch"
                        | "chord"
                        | "duration"
                        | "voice"
                        | "type"
                        | "accidental"
                        | "stem"
                        | "staff"
                        | "beam"
                        | "dot"
                        | "tie"
                ) || x.has_tag_name("notations")
                    && x.children()
                        .filter(|y| y.is_element())
                        .all(|y| y.has_tag_name("tied"))
            });
            if !plain || e.grace.is_some() {
                return Ok(None);
            }
            if e.id == root {
                out = Some((
                    field(n, "type")?.to_owned(),
                    n.children().filter(|x| x.has_tag_name("dot")).count(),
                    field(n, "stem").unwrap_or("-").to_owned(),
                ));
            }
        }
        Ok(out.filter(|v| v.2 == "up" || v.2 == "down"))
    };
    let mut out = Vec::new();
    let mut used = Set::new();
    for (&g, guest) in &chords {
        if beamed.contains(&g) || used.contains(&g) {
            continue;
        }
        let e = event(p, g);
        // A voice that goes on at once keeps its own stem. Sharing would
        // hide where its line comes from.
        let goes_on = p.events.iter().any(|x| {
            pitched(x)
                && x.voice == e.voice
                && x.staff == e.staff
                && x.bar == e.bar
                && x.at == e.end
        });
        if goes_on {
            continue;
        }
        let Some(value) = written(guest, g)? else {
            continue;
        };
        let mut hosts = Vec::new();
        for (&h, host) in &chords {
            let f = event(p, h);
            if h == g
                || used.contains(&h)
                || (f.bar, f.staff, f.at, f.end) != (e.bar, e.staff, e.at, e.end)
                || f.voice == e.voice
                || written(host, h)?.as_ref() != Some(&value)
                || !beamed.contains(&h) && h > g
            {
                continue;
            }
            let rows = |c: &Chord<'_>| {
                c.iter()
                    .filter_map(|x| match &x.kind {
                        EventKind::Head { written, .. } => step(written),
                        _ => None,
                    })
                    .collect::<Set<_>>()
            };
            // One stem cannot carry the same row twice.
            if rows(guest).is_disjoint(&rows(host)) {
                hosts.push(h);
            }
        }
        if let [h] = hosts[..] {
            used.extend([g, h]);
            out.push((g, h));
        }
    }
    Ok(out)
}

pub(in super::super) fn apply(p: &mut Plan) -> Result<usize> {
    let pairs = pairs(p)?;
    if pairs.is_empty() {
        return Ok(0);
    }
    let doc = document(&p.print_xml)?;
    let notes = doc
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .collect::<Vec<_>>();
    let mut moved = Map::<usize, Id>::new();
    let mut tail = Map::<usize, Vec<usize>>::new();
    let mut joined = Map::<Id, (Id, String)>::new();
    for &(g, h) in &pairs {
        let all = |r: Id| -> Result<Vec<(usize, Id)>> {
            let mut v = p
                .events
                .iter()
                .filter(|e| e.chord.unwrap_or(e.id) == r)
                .map(|e| Ok((e.print_note.context("ordinal")?, e.id)))
                .collect::<Result<Vec<_>>>()?;
            v.sort_unstable();
            Ok(v)
        };
        let guest = all(g)?;
        let last = all(h)?.last().context("Wirt")?.0;
        for (i, id) in &guest {
            moved.insert(*i, *id);
            joined.insert(*id, (h, event(p, h).voice.clone()));
        }
        tail.insert(last, guest.iter().map(|x| x.0).collect());
    }
    let mut order = Vec::new();
    let mut text = String::with_capacity(p.print_xml.len());
    let mut pos = 0;
    for (i, n) in notes.iter().enumerate() {
        let r = n.range();
        text.push_str(&p.print_xml[pos..r.start]);
        pos = r.end;
        if let Some(id) = moved.get(&i) {
            if event(p, *id).chord.is_none() {
                text.push_str(&format!(
                    "<forward><duration>{}</duration></forward>",
                    field(*n, "duration")?
                ));
            }
            continue;
        }
        text.push_str(&p.print_xml[r]);
        order.push(i);
        for &k in tail.get(&i).into_iter().flatten() {
            let n = notes[k];
            let pitch = n
                .children()
                .find(|x| x.has_tag_name("pitch"))
                .context("Ton")?;
            let voice = n
                .children()
                .find(|x| x.has_tag_name("voice"))
                .context("Stimme")?;
            let r = n.range();
            text.push_str("<note><chord/>");
            text.push_str(&p.print_xml[pitch.range().start..voice.range().start]);
            text.push_str(&format!("<voice>{}</voice>", joined[&moved[&k]].1));
            text.push_str(&p.print_xml[voice.range().end..r.end]);
            order.push(k);
        }
    }
    text.push_str(&p.print_xml[pos..]);
    ensure!(order.len() == notes.len(), "Regel T: Druckbestand");
    let place = order
        .iter()
        .enumerate()
        .map(|(new, old)| (*old, new))
        .collect::<Map<_, _>>();
    p.print_xml = text;
    for e in &mut p.events {
        if let Some(i) = e.print_note {
            e.print_note = Some(place[&i]);
        }
        if let Some((root, voice)) = joined.get(&e.id) {
            p.shared_stems.0.insert(e.id, (*root, e.voice.clone(), voice.clone()));
            e.chord = Some(*root);
            e.voice.clone_from(voice);
        }
    }
    p.events.sort_by_key(|e| e.print_note.unwrap_or(usize::MAX));
    for b in &mut p.bindings {
        for i in &mut b.print_notes {
            *i = place[i];
        }
    }
    Ok(pairs.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    /// voice, start and length in sixteenths, letter, stem
    type Sign = (&'static str, i64, i64, char, &'static str);

    fn plan(signs: &[Sign], beam: &[Id]) -> Plan {
        let time = |n| Time::new(n, 4).unwrap();
        let mut xml = String::from("<score-partwise><part><measure>");
        let mut p = Plan {
            shared_stems: Default::default(),
            source: vec![],
            bindings: vec![],
            measures: vec![],
            events: vec![],
            links: vec![],
            warnings: vec![],
            master_xml: String::new(),
            print_xml: String::new(),
        };
        let mut at = 0;
        for (i, &(voice, start, len, letter, stem)) in signs.iter().enumerate() {
            let id = i as Id + 1;
            if start != at {
                let tag = if start < at { "backup" } else { "forward" };
                xml += &format!("<{tag}><duration>{}</duration></{tag}>", (start - at).abs());
            }
            at = start + len;
            let kind = ["", "16th", "eighth"][len as usize];
            xml += &format!(
                "<note><pitch><step>{letter}</step><octave>4</octave></pitch><duration>{len}</duration><voice>{voice}</voice><type>{kind}</type><stem>{stem}</stem><staff>1</staff></note>"
            );
            p.events.push(Event {
                id,
                heads: vec![id],
                bar: 1,
                staff: 1,
                voice: voice.into(),
                at: time(start),
                end: time(start + len),
                kind: EventKind::Head {
                    midi: 60,
                    written: format!("{letter}4"),
                },
                print_note: Some(i),
                visible: true,
                grace: None,
                chord: None,
            });
            p.bindings.push(Binding {
                source: id,
                master_notes: vec![i],
                print_notes: vec![i],
            });
        }
        if !beam.is_empty() {
            p.links.push(Link {
                id: 90,
                kind: LinkKind::Beam(1),
                events: beam.to_vec(),
            });
        }
        xml += "</measure></part></score-partwise>";
        p.master_xml.clone_from(&xml);
        p.print_xml = xml;
        p
    }
    const BEAM: [Sign; 2] = [("1", 0, 1, 'G', "up"), ("1", 1, 1, 'A', "up")];
    fn with(guest: Sign) -> Plan {
        plan(&[BEAM[0], BEAM[1], guest], &[1, 2])
    }
    #[test]
    fn guest_joins_the_stem_and_keeps_time_pitch_and_source() {
        let mut p = with(("3", 0, 1, 'E', "up"));
        let before = p.events.clone();
        assert_eq!(apply(&mut p).unwrap(), 1);
        for old in before {
            let e = event(&p, old.id);
            assert_eq!(
                (e.at, e.end, &e.kind, &e.heads, e.staff),
                (old.at, old.end, &old.kind, &old.heads, old.staff)
            );
        }
        assert_eq!(
            (event(&p, 3).chord, event(&p, 3).print_note),
            (Some(1), Some(1))
        );
        assert_eq!(event(&p, 3).voice, "1");
        let notes = p
            .bindings
            .iter()
            .map(|b| b.print_notes[0])
            .collect::<Vec<_>>();
        assert_eq!(notes, [0, 2, 1]);
        assert_eq!(p.print_xml.matches("<chord/>").count(), 1);
        // The old place keeps its length, so the cursor does not move.
        assert!(
            p.print_xml
                .contains("<forward><duration>1</duration></forward></measure>")
        );
        assert!(!p.master_xml.contains("<chord/>"));
        assert_eq!(apply(&mut p).unwrap(), 0);
    }
    #[test]
    fn other_length_direction_or_row_keeps_its_own_stem() {
        for guest in [
            ("3", 0, 2, 'E', "up"),
            ("3", 0, 1, 'E', "down"),
            ("3", 0, 1, 'G', "up"),
        ] {
            assert_eq!(apply(&mut with(guest)).unwrap(), 0);
        }
    }
    #[test]
    fn a_voice_that_goes_on_keeps_its_own_stem() {
        let mut p = plan(
            &[
                BEAM[0],
                BEAM[1],
                ("3", 0, 1, 'E', "up"),
                ("3", 1, 2, 'D', "up"),
            ],
            &[1, 2],
        );
        assert_eq!(apply(&mut p).unwrap(), 0);
    }

    #[test]
    fn tie_requires_original_voice_and_exact_host() {
        let mut p = with(("3", 0, 1, 'E', "up"));
        let original = event(&p, 3).clone();
        let mut next = original.clone();
        next.id = 40;
        let mut ordinary = original.clone();
        ordinary.chord = Some(1);
        ordinary.voice = "1".into();
        assert!(!p.tie_voices_match(&ordinary, &next));
        assert_eq!(apply(&mut p).unwrap(), 1);
        let mut guest = event(&p, 3).clone();
        assert!(p.tie_voices_match(&guest, &next));
        assert!(p.tie_voices_match(&next, &guest));
        next.voice = guest.voice.clone();
        assert!(!p.tie_voices_match(&guest, &next));
        next.voice = original.voice;
        guest.chord = Some(2);
        assert!(!p.tie_voices_match(&guest, &next));
        guest.chord = Some(1);
        guest.voice = "4".into();
        assert!(!p.tie_voices_match(&guest, &next));
    }

    #[test]
    fn independent_candidate_duplication_preserves_both_pairs() {
        let mut p = plan(&[
            BEAM[0], BEAM[1], ("3", 0, 1, 'E', "up"),
            ("1", 4, 1, 'G', "up"), ("1", 5, 1, 'A', "up"),
            ("3", 4, 1, 'E', "up"),
        ], &[1, 2]);
        p.links.push(Link { id: 91, kind: LinkKind::Beam(1), events: vec![4, 5] });
        assert_eq!(pairs(&p).unwrap(), [(3, 1), (6, 4)]);
        assert_eq!(apply(&mut p).unwrap(), 2);
        assert_eq!(p.shared_stems.0.len(), 2);
    }

    #[test]
    fn competing_host_candidates_leave_the_guest_separate() {
        let mut p = plan(&[
            BEAM[0], BEAM[1], ("3", 0, 1, 'E', "up"),
            ("2", 0, 1, 'C', "up"), ("2", 1, 1, 'D', "up"),
        ], &[1, 2]);
        p.links.push(Link { id: 91, kind: LinkKind::Beam(1), events: vec![4, 5] });
        let before = p.print_xml.clone();
        assert_eq!(apply(&mut p).unwrap(), 0);
        assert_eq!(before, p.print_xml);
        assert!(p.shared_stems.0.is_empty());
    }
}
