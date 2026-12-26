//! Independent check of a held head which opens a figure (rule D). The roles
//! are proved again from the plan, the strokes from the finished positions.
use super::*;

pub(super) fn proved(p: &Plan) -> Outcome<Map<Id, crate::z1::Opening>> {
    let mut out = Map::new();
    let mut beams = Set::new();
    for &id in &p.shared_stems.2 {
        let o = crate::z1::opening(p, id, None).ok_or_else(|| bad(format!("Doppelhals ohne Beleg {id}")))?;
        require(beams.insert(o.beam), "Balken mit zwei Anfängen")?;
        out.insert(id, o);
    }
    Ok(out)
}
/// A second vertical stroke, and after it the bands of its beam.
pub(super) fn candidate(path: &Path, begun: bool) -> bool {
    path.link.is_none()
        && match path.commands.as_slice() {
            [Command::Move(a), Command::Line(b)] => !begun && a.x == b.x,
            [Command::Move(_), Command::Line(_), Command::Line(_), Command::Line(_), Command::Close] => {
                begun && path.fill
            }
            _ => false,
        }
}
pub(super) fn verify(w: &World<'_>, p: &Plan) -> Outcome<()> {
    let close = |a: f64, b: f64| (a - b).abs() < 1e-7;
    for (&id, o) in &w.openings {
        let signs = w
            .marks
            .iter()
            .filter(|m| m.role == Role::Opening && m.id() == id)
            .collect::<Vec<_>>();
        let (stem, bands) = signs.split_first().ok_or_else(|| bad(format!("zweiter Hals fehlt {id}")))?;
        let [Command::Move(foot), Command::Line(tip)] = stem.path.commands.as_slice() else {
            return fail("zweiter Hals");
        };
        let body = w.bodies[&id];
        let (own, end) = w.stems[&id];
        // Both feet stand in the same head, on its two sides, and the tips
        // point away from each other.
        require(
            stem.path.owners == [id]
                && foot.x == tip.x
                && contains(body, *foot)
                && contains(body, own)
                && !contains(body, *tip)
                && close(foot.x + own.x, body.left + body.right)
                && (tip.y - foot.y).signum() == -(end.y - own.y).signum()
                && stem.path.stroke_sp == w.marks.iter().find(|m| m.role == Role::Stem && m.id() == id).and_then(|m| m.path.stroke_sp),
            format!("Doppelhals {id}"),
        )?;
        let beam = p
            .links
            .iter()
            .find(|l| l.id == o.beam && l.kind == LinkKind::Beam(1) && l.events.first() == Some(&o.next))
            .ok_or_else(|| bad("Balken der Figur"))?;
        let member = |i: &Id| w.stems.get(i).copied().ok_or_else(|| bad("Hals der Figur"));
        let (a, z) = (member(&beam.events[0])?, member(beam.events.last().ok_or_else(|| bad("Balken"))?)?);
        let out = (tip.y - foot.y).signum();
        require(
            w.anchors[&id].system == w.anchors[&o.next].system
                && (a.1.y - a.0.y).signum() == out
                && tip.x + 1. < a.1.x
                && a.1.x < z.1.x,
            "Seite oder Folge der Hälse",
        )?;
        // One straight line carries all tips of the group.
        let line = |x: f64| a.1.y + (z.1.y - a.1.y) * (x - a.1.x) / (z.1.x - a.1.x);
        require(close(tip.y, line(tip.x)), "zweiter Hals nicht am Balken")?;
        require(bands.len() == usize::from(o.levels), "Balkenebenen des ersten Werts")?;
        for (k, band) in (0..o.levels).zip(bands) {
            let [Command::Move(p), Command::Line(q), Command::Line(r), Command::Line(s), Command::Close] =
                band.path.commands.as_slice()
            else {
                return fail("Balkenstück");
            };
            let far = if k < o.joined { a.1.x + 0.05 } else { tip.x + 1. };
            let y = |x: f64| line(x) - out * 0.75 * f64::from(k);
            require(
                band.path.owners == [id]
                    && [p.x, s.x].iter().all(|x| close(*x, tip.x))
                    && [q.x, r.x].iter().all(|x| close(*x, far))
                    && close(p.y, y(tip.x) - 0.25)
                    && close(s.y, y(tip.x) + 0.25)
                    && close(q.y, y(far) - 0.25)
                    && close(r.y, y(far) + 0.25),
                format!("Balkenstück {id}/{}", k + 1),
            )?;
        }
    }
    Ok(())
}
impl World<'_> {
    /// The second role touches its own head and the beam and first stem of
    /// its own figure. Everything else keeps the full distance.
    pub(super) fn opens(&self, a: &Mark, b: &Mark) -> bool {
        let Some(o) = self.openings.get(&a.id()) else {
            return false;
        };
        match b.role {
            Role::Opening | Role::Body | Role::Ledger | Role::Stem if b.id() == a.id() => true,
            Role::Stem => b.id() == o.next,
            Role::Beam(k) => k <= o.joined && b.path.owners.first() == Some(&o.next),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{beispiel, z1, z2, z5};

    /// One bar of 2/4. A quarter below, a hidden rest and three notes above.
    /// Each entry: step, octave, sounding pitch, sixteenths.
    fn plan(low: (&str, u8, u8), figure: &[(&str, u8, u8, i64)], shift: i64) -> Outcome<Plan> {
        let mut i = beispiel::input();
        // Create the source with hidden rests and the print fixture with
        // advances side by side. Neither document is edited after planning.
        struct Fixture { source: String, printed: String }
        impl Fixture {
            fn common(&mut self, fragment: &str) {
                self.source.push_str(fragment);
                self.printed.push_str(fragment);
            }
            fn gap(&mut self, d: i64, voice: u8) {
                let kind = if d == 1 { "16th" } else { "quarter" };
                self.source.push_str(&format!(r#"<note print-object="no"><rest/><duration>{d}</duration><voice>{voice}</voice><type>{kind}</type><staff>2</staff></note>"#));
                self.printed.push_str(&format!("<forward><duration>{d}</duration></forward>"));
            }
        }
        let header = i.master_xml.split_once("<note>").unwrap().0.replace("<divisions>2", "<divisions>4");
        let mut xml = Fixture { source: header.clone(), printed: header };
        i.source.clear();
        i.bindings.clear();
        let mut n = 0;
        let mut add = |xml: &mut Fixture, s: &str, o: u8, midi: u8, at: i64, d: i64, voice: u8, staff: u8, stem: &str, beam: &str| {
            let kind = match d { 1 => "16th", 2 => "eighth", 4 => "quarter", _ => "half" };
            xml.common(&format!("<note><pitch><step>{s}</step><octave>{o}</octave></pitch><duration>{d}</duration><voice>{voice}</voice><type>{kind}</type><stem>{stem}</stem><staff>{staff}</staff>{beam}</note>"));
            let id = 100 + n as Id;
            i.source.push(Source { id, onset: Time::new(at, 4).unwrap(), end: Time::new(at + d, 4).unwrap(), midi, inactive: None });
            i.bindings.push(Binding { source: id, master_notes: vec![n], print_notes: vec![n] });
            n += 1;
        };
        let back = "<backup><duration>8</duration></backup>";
        add(&mut xml, "C", 5, 72, 0, 8, 1, 1, "up", "");
        xml.common(back);
        // Voice 3 first. Its ordinals follow the text of the bar.
        if shift > 0 {
            xml.gap(4, 3);
        }
        let first = usize::from(shift > 0);
        let mut ordinals = vec![0, 1 + first];
        add(&mut xml, low.0, low.1, low.2, shift, 4, 3, 2, "down", "");
        if shift == 0 {
            xml.gap(4, 3);
        }
        xml.common(back);
        if shift > 0 {
            xml.gap(4, 2);
        }
        xml.gap(1, 2);
        let mut at = shift + 1;
        for (k, &(s, o, midi, d)) in figure.iter().enumerate() {
            let label = if k == 0 { "begin" } else if k + 1 == figure.len() { "end" } else { "continue" };
            let even = figure.iter().all(|x| x.3 == 1);
            let second = if d > 1 {
                String::new()
            } else if even {
                format!("<beam number=\"2\">{label}</beam>")
            } else {
                "<beam number=\"2\">backward hook</beam>".into()
            };
            add(&mut xml, s, o, midi, at, d, 2, 2, "up", &format!("<beam number=\"1\">{label}</beam>{second}"));
            ordinals.push(3 + 2 * first + usize::from(shift == 0) + k);
            at += d;
        }
        if shift == 0 {
            xml.gap(4, 2);
        }
        xml.common("</measure></part></score-partwise>");
        for (b, o) in i.bindings.iter_mut().zip(ordinals) {
            b.master_notes = vec![o];
            b.print_notes = vec![o];
        }
        i.master_xml = xml.source;
        i.print_xml = i.master_xml.clone();
        let mut p = z1::plan(&i)?;
        // The hidden rests become plain advances, as after the rules.
        let mut order = Map::new();
        for e in &p.events {
            if let Some(k) = e.print_note.filter(|_| e.visible) {
                order.insert(k, 0);
            }
        }
        for (new, slot) in order.values_mut().enumerate() {
            *slot = new;
        }
        p.events.retain(|e| e.print_note.is_none() || e.visible);
        for e in &mut p.events {
            e.print_note = e.print_note.map(|k| order[&k]);
        }
        for b in &mut p.bindings {
            for k in &mut b.print_notes {
                *k = order[k];
            }
        }
        p.print_xml = xml.printed;
        Ok(p)
    }
    const LONG: [(&str, u8, u8, i64); 2] = [("B", 2, 47, 2), ("B", 2, 47, 1)];
    const EVEN: [(&str, u8, u8, i64); 3] = [("B", 2, 47, 1), ("G", 3, 55, 1), ("B", 3, 59, 1)];
    const LOW: (&str, u8, u8) = ("B", 1, 35);

    fn head(p: &Plan) -> Id {
        p.events.iter().find(|e| e.heads == [101]).unwrap().id
    }
    fn draw(p: &Plan, edit: impl Fn(&mut Metric)) -> Outcome<Inspection> {
        let style = beispiel::style();
        let mut m = z2::measure(p, &style)?;
        let l = z5::arrange(p, &m, &style, &[])?;
        z5::neigung::apply(p, &style, &l, &mut m)?;
        edit(m.signs.iter_mut().find(|s| s.event == head(p)).unwrap());
        inspect(p, &m, &l, &style)
    }
    fn marked(figure: &[(&str, u8, u8, i64)], shift: i64) -> Outcome<Plan> {
        let mut p = plan(LOW, figure, shift)?;
        let id = head(&p);
        p.shared_stems.2.insert(id);
        Ok(p)
    }
    #[test]
    fn one_head_carries_both_values_on_either_beat() -> Outcome<()> {
        for shift in [0, 4] {
            for (figure, joined) in [(&LONG[..], 1), (&EVEN[..], 2)] {
                let p = marked(figure, shift)?;
                let o = z1::opening(&p, head(&p), None).unwrap();
                assert_eq!((o.levels, o.joined), (2, joined));
                let Inspection::Complete(s) = draw(&p, |_| ())? else { panic!("revision") };
                let own = s.pages[0].paths.iter().filter(|x| x.owners == [head(&p)]).collect::<Vec<_>>();
                let stems = own
                    .iter()
                    .filter_map(|x| match x.commands.as_slice() {
                        [Command::Move(a), Command::Line(b)] if a.x == b.x => Some((b.y - a.y).signum()),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                assert_eq!(stems, [1., -1.]);
                assert_eq!(own.iter().filter(|x| x.fill).count(), 3, "one head and two bands");
            }
        }
        Ok(())
    }
    #[test]
    fn every_forged_stroke_is_refused() -> Outcome<()> {
        fn stem(m: &mut Metric, k: usize) -> &mut Path {
            m.ink
                .iter_mut()
                .filter(|p| matches!(p.commands.as_slice(), [Command::Move(a), Command::Line(b)] if a.x == b.x))
                .nth(k)
                .unwrap()
        }
        fn slide(p: &mut Path, dx: f64, foot: f64, tip: f64) {
            if let [Command::Move(a), Command::Line(b)] = p.commands.as_mut_slice() {
                a.x += dx;
                b.x += dx;
                a.y += foot;
                b.y += tip;
            }
        }
        let p = marked(&LONG, 0)?;
        assert!(matches!(draw(&p, |_| ())?, Inspection::Complete(_)));
        let forged: [fn(&mut Metric); 9] = [
            // foot missing from the head, or at another place of it
            |m| slide(stem(m, 1), 0., 2., 0.),
            |m| slide(stem(m, 1), 3., 0., 0.),
            |m| slide(stem(m, 1), -0.3, 0., 0.),
            // tip beside the beam
            |m| slide(stem(m, 1), 0., 0., 0.5),
            // both stems on one side
            |m| slide(stem(m, 0), 0., 0., -9.),
            // a third stem
            |m| {
                let s = stem(m, 1).clone();
                m.ink.push(s);
            },
            // a level too few, one too many, no second stem at all
            |m| {
                m.ink.pop();
            },
            |m| {
                let s = m.ink.last().unwrap().clone();
                m.ink.push(s);
            },
            |m| {
                let k = m.ink.len() - 3;
                m.ink.truncate(k);
            },
        ];
        for (k, edit) in forged.into_iter().enumerate() {
            // A stroke elsewhere may first ask for more room, never pass.
            assert!(!matches!(draw(&p, edit), Ok(Inspection::Complete(_))), "forgery {k}");
        }
        // The hook at the wrong end of its stem.
        assert!(draw(&p, |m| {
            for c in &mut m.ink.last_mut().unwrap().commands {
                if let Command::Move(q) | Command::Line(q) = c {
                    q.x -= 1.;
                }
            }
        }).is_err());
        Ok(())
    }
    #[test]
    fn a_receipt_never_replaces_the_musical_proof() -> Outcome<()> {
        // Marked on a head of the figure, or on the melody.
        for source in [100, 102] {
            let mut p = plan(LOW, &LONG, 0)?;
            let id = p.events.iter().find(|e| e.heads == [source]).unwrap().id;
            p.shared_stems.2.insert(id);
            let style = beispiel::style();
            assert!(z2::measure(&p, &style).is_err());
        }
        let ok = |p: &Plan| z1::opening(p, head(p), None).is_some();
        let base = plan(LOW, &LONG, 0)?;
        assert!(ok(&base));
        let change = |f: &dyn Fn(&mut Plan)| {
            let mut p = base.clone();
            f(&mut p);
            ok(&p)
        };
        let at = |p: &Plan, source: Id| p.events.iter().position(|e| e.heads == [source]).unwrap();
        // The held value ends early or late, the figure leaves a hole.
        assert!(!change(&|p| { let i = at(p, 101); p.events[i].end = Time::new(3, 4).unwrap(); }));
        assert!(!change(&|p| { let i = at(p, 101); p.events[i].end = Time::new(2, 1).unwrap(); }));
        assert!(!change(&|p| { let i = at(p, 103); p.events[i].at = Time::new(7, 8).unwrap(); }));
        // Something sounds below the held head, so it is not the lowest.
        assert!(!change(&|p| { let i = at(p, 100); p.events[i].kind = EventKind::Head { midi: 30, written: "F#1".into() }; }));
        // A visible rest or a third voice takes part in the beat.
        assert!(!change(&|p| { let mut e = p.events[at(p, 101)].clone(); e.id = 99; e.voice = "2".into(); e.kind = EventKind::Rest; e.heads.clear(); p.events.push(e); }));
        assert!(!change(&|p| { let mut e = p.events[at(p, 102)].clone(); e.id = 99; e.voice = "9".into(); p.events.push(e); }));
        // A foreign, a longer or a broken beam.
        assert!(!change(&|p| p.links.clear()));
        assert!(!change(&|p| { let id = p.events[at(p, 100)].id; p.links.iter_mut().for_each(|l| if l.kind == LinkKind::Beam(1) { l.events.push(id) }); }));
        // The held head continues a tie or belongs to a chord.
        assert!(!change(&|p| { let id = head(p); p.links.push(Link { id: 77, kind: LinkKind::Tie, events: vec![id, 98] }); }));
        assert!(!change(&|p| { let id = head(p); let mut e = p.events[at(p, 101)].clone(); e.id = 97; e.chord = Some(id); p.events.push(e); }));
        // More than two octaves on one stem.
        assert!(!ok(&plan(("A", 1, 33), &EVEN, 0)?));
        assert!(ok(&plan(LOW, &EVEN, 0)?));
        Ok(())
    }
}
