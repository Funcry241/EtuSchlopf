//! Rule X keeps a held tone on the line it belongs to. Two beamed figures of
//! one staff may start with exchanged heads: the tone held over from before
//! lies above, but hangs on the lower beam. If the figures are clearly apart
//! from then on, and the exchange brings the heads of each beam closer
//! together, their first chords trade places. The held tone has no new
//! attack here, so no attack changes its figure. Pitch, attack, end, tie and
//! source of every note stay as they are, and so does the master.
use super::*;

type Chord<'a> = Vec<&'a Event>;

fn rows(c: &Chord<'_>) -> Option<(i32, i32)> {
    let steps = c
        .iter()
        .map(|e| match &e.kind {
            EventKind::Head { written, .. } => step(written),
            _ => None,
        })
        .collect::<Option<Vec<i32>>>()?;
    Some((*steps.iter().min()?, *steps.iter().max()?))
}

/// (type, dots) of a chord on which only pitch, value, tie and beam hang.
fn written(notes: &[roxmltree::Node<'_, '_>], c: &Chord<'_>) -> Option<(String, usize)> {
    let mut out = None;
    for e in c {
        let n = notes.get(e.print_note?)?;
        let plain = n.children().filter(|x| x.is_element()).all(|x| {
            matches!(
                x.tag_name().name(),
                "pitch" | "chord" | "duration" | "voice" | "type" | "accidental" | "stem" | "staff" | "beam" | "dot" | "tie"
            ) || x.has_tag_name("notations")
                && x.children()
                    .filter(|y| y.is_element())
                    .all(|y| y.has_tag_name("tied"))
        });
        if !plain || e.grace.is_some() || !e.visible {
            return None;
        }
        out = Some((
            field(*n, "type").ok()?.to_owned(),
            n.children().filter(|x| x.has_tag_name("dot")).count(),
        ));
    }
    out
}

/// First chords (of the higher figure, of the lower figure) to be exchanged.
fn pairs(p: &Plan) -> Result<Vec<(Id, Id)>> {
    let doc = document(&p.print_xml)?;
    let notes = doc
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .collect::<Vec<_>>();
    let mut chords = Map::<Id, Chord<'_>>::new();
    for e in p.events.iter().filter(|e| pitched(e)) {
        chords.entry(e.chord.unwrap_or(e.id)).or_default().push(e);
    }
    let held = p
        .links
        .iter()
        .filter(|l| l.kind == LinkKind::Tie)
        .flat_map(|l| l.events.iter().skip(1).copied())
        .collect::<Set<_>>();
    let figures = p
        .links
        .iter()
        .filter(|l| l.kind == LinkKind::Beam(1))
        .map(|l| &l.events)
        .collect::<Vec<_>>();
    let mut out = Vec::new();
    for high in &figures {
        let mut partners = Vec::new();
        for low in &figures {
            let ([h, high_rest @ ..], [l, low_rest @ ..]) = (&high[..], &low[..]) else {
                continue;
            };
            let (a, b) = (event(p, *h), event(p, *l));
            // A beam over silence rests on a proof for its own two heads.
            // Only neighbours in time can be exchanged without it.
            let adjoins = |rest: &[Id]| rest.first().is_some_and(|id| event(p, *id).at == a.end);
            if h == l
                || !adjoins(high_rest)
                || !adjoins(low_rest)
                || a.voice == b.voice
                || (a.bar, a.staff, a.at, a.end) != (b.bar, b.staff, b.at, b.end)
                || !chords[l].iter().all(|e| held.contains(&e.id))
            {
                continue;
            }
            let (Some(x), Some(y)) = (rows(&chords[h]), rows(&chords[l])) else {
                continue;
            };
            let value = written(&notes, &chords[h]);
            if y.0 <= x.1 || value.is_none() || value != written(&notes, &chords[l]) {
                continue;
            }
            let mut apart = 0;
            let mut crossed = false;
            for u in high_rest {
                for v in low_rest {
                    let (e, f) = (event(p, *u), event(p, *v));
                    if !before(e.at, f.end) || !before(f.at, e.end) {
                        continue;
                    }
                    match (rows(&chords[u]), rows(&chords[v])) {
                        (Some(u), Some(v)) if u.0 > v.1 => apart += 1,
                        _ => crossed = true,
                    }
                }
            }
            // The exchange must bring the heads of the two beams together.
            // Otherwise one long stem would only be traded for another.
            let spread = |first: (i32, i32), rest: &[Id]| {
                let all = rest.iter().filter_map(|id| rows(&chords[id])).chain([first]);
                let (lo, hi) = all.fold(first, |s, r| (s.0.min(r.0), s.1.max(r.1)));
                hi - lo
            };
            let closer = spread(y, high_rest) + spread(x, low_rest) < spread(x, high_rest) + spread(y, low_rest);
            if apart > 0 && !crossed && closer {
                partners.push((*h, *l));
            }
        }
        if let [pair] = partners[..] {
            out.push(pair);
        }
    }
    // A figure takes part once. Anything else is not a plain exchange.
    let mut count = Map::<Id, usize>::new();
    for id in out.iter().flat_map(|x| [x.0, x.1]) {
        *count.entry(id).or_default() += 1;
    }
    out.retain(|x| count[&x.0] == 1 && count[&x.1] == 1);
    Ok(out)
}

pub(in super::super) fn exchange(p: &mut Plan) -> Result<usize> {
    let pairs = pairs(p)?;
    if pairs.is_empty() {
        return Ok(0);
    }
    let doc = document(&p.print_xml)?;
    let notes = doc
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .collect::<Vec<_>>();
    let run = |root: Id| -> Result<Vec<usize>> {
        let mut v = p
            .events
            .iter()
            .filter(|e| e.chord.unwrap_or(e.id) == root)
            .map(|e| e.print_note.context("Regel X: Ordnung"))
            .collect::<Result<Vec<_>>>()?;
        v.sort_unstable();
        ensure!(
            v.windows(2).all(|w| w[0] + 1 == w[1]) && Some(v[0]) == event(p, root).print_note,
            "Regel X: Akkord"
        );
        Ok(v)
    };
    // The place keeps voice and beam. The notes bring everything else.
    let mut slots = Map::<usize, (Vec<usize>, Vec<usize>, String, String)>::new();
    let mut voices = Map::<Id, String>::new();
    for &(a, b) in &pairs {
        for (here, there) in [(a, b), (b, a)] {
            let old = run(here)?;
            let beams = notes[old[0]]
                .children()
                .filter(|x| x.has_tag_name("beam"))
                .map(|x| &p.print_xml[x.range()])
                .collect::<String>();
            let voice = event(p, here).voice.clone();
            for e in p.events.iter().filter(|e| e.chord.unwrap_or(e.id) == there) {
                voices.insert(e.id, voice.clone());
            }
            slots.insert(old[0], (old, run(there)?, voice, beams));
        }
    }
    let mut order = Vec::new();
    let mut text = String::with_capacity(p.print_xml.len());
    let mut pos = 0;
    let mut skip = Set::new();
    for (i, n) in notes.iter().enumerate() {
        text.push_str(&p.print_xml[pos..n.range().start]);
        pos = n.range().end;
        let Some((old, new, voice, beams)) = slots.get(&i) else {
            if !skip.contains(&i) {
                text.push_str(&p.print_xml[n.range()]);
                order.push(i);
            }
            continue;
        };
        skip.extend(old.iter().skip(1).copied());
        for (k, &j) in new.iter().enumerate() {
            let n = notes[j];
            let mut from = n.range().start;
            for x in n.children().filter(|x| x.is_element()) {
                let r = x.range();
                match x.tag_name().name() {
                    "voice" => {
                        text.push_str(&p.print_xml[from..r.start]);
                        text.push_str(&format!("<voice>{voice}</voice>"));
                    }
                    "beam" => text.push_str(&p.print_xml[from..r.start]),
                    "staff" => {
                        text.push_str(&p.print_xml[from..r.end]);
                        if k == 0 {
                            text.push_str(beams);
                        }
                    }
                    _ => continue,
                }
                from = r.end;
            }
            text.push_str(&p.print_xml[from..n.range().end]);
            order.push(j);
        }
    }
    text.push_str(&p.print_xml[pos..]);
    ensure!(order.len() == notes.len(), "Regel X: Druckbestand");
    let place = order
        .iter()
        .enumerate()
        .map(|(new, old)| (*old, new))
        .collect::<Map<_, _>>();
    ensure!(place.len() == notes.len(), "Regel X: Druckordnung");
    p.print_xml = text;
    let partner = pairs
        .iter()
        .flat_map(|&(a, b)| [(a, b), (b, a)])
        .collect::<Map<_, _>>();
    for l in &mut p.links {
        if matches!(l.kind, LinkKind::Beam(_))
            || matches!(&l.kind, LinkKind::Other(k) if k.starts_with("hook:"))
        {
            for id in &mut l.events {
                *id = *partner.get(id).unwrap_or(id);
            }
        }
    }
    for e in &mut p.events {
        if let Some(i) = e.print_note {
            e.print_note = Some(place[&i]);
        }
        if let Some(voice) = voices.remove(&e.id) {
            p.shared_stems.1.insert(e.id, (e.voice.clone(), voice.clone()));
            e.voice = voice;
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
    /// voice, start and length in sixteenths, letter, tied from before
    type Sign = (&'static str, i64, i64, char, bool);
    /// Voice 1 starts below on C and goes on above. Voice 5 starts with the
    /// held A and goes on below.
    const CROSSED: [Sign; 6] = [
        ("1", 0, 1, 'C', false),
        ("1", 1, 1, 'B', false),
        ("1", 2, 1, 'A', false),
        ("5", 0, 1, 'A', true),
        ("5", 1, 1, 'D', false),
        ("5", 2, 1, 'C', false),
    ];
    fn plan(signs: &[Sign]) -> Plan {
        let time = |n| Time::new(n, 4).unwrap();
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
        let mut xml = String::from("<score-partwise><part><measure>");
        let mut beams = Map::<&str, Vec<Id>>::new();
        let mut at = 0;
        for (i, &(voice, start, len, letter, held)) in signs.iter().enumerate() {
            let id = i as Id + 1;
            if start < at {
                xml += &format!("<backup><duration>{}</duration></backup>", at - start);
            }
            at = start + len;
            let label = ["begin", "continue", "end"][start.min(2) as usize];
            let kind = if len == 1 { "16th" } else { "eighth" };
            xml += &format!(
                "<note><pitch><step>{letter}</step><octave>4</octave></pitch><duration>{len}</duration><voice>{voice}</voice><type>{kind}</type><stem>up</stem><staff>1</staff><beam number=\"1\">{label}</beam></note>"
            );
            beams.entry(voice).or_default().push(id);
            p.events.push(Event {
                id,
                heads: vec![id],
                bar: 1,
                staff: 1,
                voice: voice.into(),
                at: time(start),
                end: time(start + len),
                kind: EventKind::Head { midi: 60, written: format!("{letter}4") },
                print_note: Some(i),
                visible: true,
                grace: None,
                chord: None,
            });
            p.bindings.push(Binding { source: id, master_notes: vec![i], print_notes: vec![i] });
            if held {
                p.links.push(Link { id: 80 + id, kind: LinkKind::Tie, events: vec![99, id] });
            }
        }
        for (k, (_, events)) in beams.into_iter().enumerate() {
            p.links.push(Link { id: 90 + k as Id, kind: LinkKind::Beam(1), events });
        }
        xml += "</measure></part></score-partwise>";
        p.master_xml.clone_from(&xml);
        p.print_xml = xml;
        p
    }
    #[test]
    fn the_held_tone_moves_to_the_upper_figure() {
        let mut p = plan(&CROSSED);
        let before = p.clone();
        assert_eq!(exchange(&mut p).unwrap(), 1);
        for old in &before.events {
            let e = event(&p, old.id);
            assert_eq!(
                (e.at, e.end, &e.kind, &e.heads, e.staff, e.chord),
                (old.at, old.end, &old.kind, &old.heads, old.staff, old.chord)
            );
        }
        let beams = p
            .links
            .iter()
            .filter(|l| l.kind == LinkKind::Beam(1))
            .map(|l| l.events.clone())
            .collect::<Vec<_>>();
        assert_eq!(beams, [vec![4, 2, 3], vec![1, 5, 6]]);
        assert_eq!((event(&p, 4).voice.as_str(), event(&p, 1).voice.as_str()), ("1", "5"));
        assert_eq!((event(&p, 4).print_note, event(&p, 1).print_note), (Some(0), Some(3)));
        assert_eq!(p.master_xml, before.master_xml);
        assert_eq!(p.print_xml.matches("<beam").count(), 6);
        // The tie still finds the voice it came from.
        let mut origin = event(&before, 4).clone();
        origin.id = 99;
        assert!(p.tie_voices_match(&origin, event(&p, 4)));
        origin.voice = "1".into();
        assert!(!p.tie_voices_match(&origin, event(&p, 4)));
        assert_eq!(exchange(&mut p).unwrap(), 0);
    }
    #[test]
    fn a_new_attack_another_value_or_a_real_crossing_stays() {
        let mut fresh = CROSSED;
        fresh[3].4 = false;
        let mut long = CROSSED;
        long[3].2 = 2;
        let mut crossing = CROSSED;
        crossing[5].3 = 'B';
        let mut gap = CROSSED;
        gap[4].1 = 2;
        for signs in [fresh, crossing, gap] {
            let mut p = plan(&signs);
            let xml = p.print_xml.clone();
            assert_eq!(exchange(&mut p).unwrap(), 0);
            assert_eq!(p.print_xml, xml);
        }
        assert_eq!(exchange(&mut plan(&long[..4])).unwrap(), 0);
    }
}
