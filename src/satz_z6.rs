//! Independent audit. An empty failure list alone never grants release.
use crate::vertrag::*;
use std::collections::{BTreeMap as Map, BTreeSet as Set};
#[path = "satz_z6_framed.rs"]
mod framed;
pub(crate) use framed::verify_reading;
#[path = "satz_z6_scene.rs"]
mod scene;
pub(crate) use scene::{bounds as path_bounds, line as staff_line};
pub use framed::{Bound, Guard, Receipts, inspect_bound};
#[path = "satz_z6_xml.rs"]
mod xml;

fn unique<T: Ord>(it: impl IntoIterator<Item = T>) -> bool {
    let mut seen = Set::new();
    it.into_iter().all(|v| seen.insert(v))
}
fn before(a: Time, b: Time) -> bool {
    i128::from(a.num) * i128::from(b.den) < i128::from(b.num) * i128::from(a.den)
}
fn valid(t: Time) -> bool {
    Time::new(t.num, t.den) == Ok(t)
}
impl Audit {
    fn require(&mut self, ok: bool, msg: impl Into<String>) {
        if !ok {
            self.failures.push(msg.into());
        }
    }
    fn open(&mut self, msg: impl Into<String>) {
        self.unverified.push(msg.into());
    }
}
/// Same binary only. Debug is deliberately not a cross-version storage format.
pub fn snapshot(plan: &Plan, scene: &Scene, style: &Style) -> Vec<u8> {
    format!("Z6/1 {plan:?} {scene:?} {style:?}").into_bytes()
}
fn sources(a: &mut Audit, i: &Input, p: &Plan) {
    a.require(
        i.source == p.source && i.bindings == p.bindings,
        "Quellbestand oder Bindungen verändert",
    );
    a.require(
        !i.source.is_empty()
            && unique(i.source.iter().map(|s| s.id))
            && unique(i.bindings.iter().map(|b| b.source)),
        "Quellschlüssel",
    );
    a.require(
        i.master_xml == p.master_xml && i.print_xml == p.print_xml,
        "XML verändert",
    );
    a.require(
        unique(p.events.iter().map(|e| e.id))
            && unique(p.links.iter().map(|l| l.id))
            && unique(p.measures.iter().map(|b| b.id)),
        "ID mehrdeutig",
    );
    a.require(
        !p.measures.is_empty()
            && p.measures.windows(2).all(|w| w[0].end == w[1].start)
            && p.measures
                .iter()
                .all(|b| valid(b.start) && valid(b.end) && before(b.start, b.end)),
        "Taktfolge",
    );
    let notes: Map<_, _> = p
        .events
        .iter()
        .filter_map(|e| Some((e.print_note?, e)))
        .collect();
    a.require(
        notes.len() == p.events.iter().filter(|e| e.print_note.is_some()).count(),
        "Druckordinal doppelt",
    );
    let ends = crate::z1::kurzwert::printed_ends(&i.master_xml, &i.print_xml, &i.source, &i.bindings)
        .unwrap_or_else(|e| {
            a.failures.push(format!("Kurzwert {e:?}"));
            Map::new()
        });
    let mut wanted = Map::<usize, Set<Id>>::new();
    for b in &i.bindings {
        a.require(
            i.source.iter().any(|s| s.id == b.source),
            format!("Fremdbindung {}", b.source),
        );
    }
    for s in &i.source {
        let msg = format!("Quelle {}", s.id);
        let binding = i.bindings.iter().find(|b| b.source == s.id);
        let explicit_zero = s.onset == s.end
            && match s.inactive.as_deref() {
                Some("v2 playback") => s.onset.num == 0 && binding.is_none(),
                None => binding.is_some_and(|b| {
                    b.master_notes.len() == 1
                        && b.print_notes.len() == 1
                        && notes.get(&b.print_notes[0]).is_some_and(|e| {
                            e.grace.is_some() && e.at == e.end && e.heads == [s.id]
                        })
                }),
                Some(_) => false,
            };
        a.require(
            valid(s.onset)
                && valid(s.end)
                && (before(s.onset, s.end) || explicit_zero)
                && s.midi <= 127,
            &msg,
        );
        if let Some(reason) = &s.inactive {
            a.require(
                !reason.trim().is_empty()
                    && binding
                        .is_none_or(|b| b.master_notes.is_empty() && b.print_notes.is_empty()),
                format!("{msg} inaktiv"),
            );
            a.open(format!("{msg} inaktiv: {reason}, Vorbestand prüfen"));
            continue;
        }
        let Some(b) = binding else {
            a.failures.push(msg);
            continue;
        };
        a.require(
            !b.print_notes.is_empty()
                && !b.master_notes.is_empty()
                && unique(&b.print_notes)
                && unique(&b.master_notes),
            &msg,
        );
        let mut t = s.onset;
        let mut prev = None;
        for n in &b.print_notes {
            wanted.entry(*n).or_default().insert(s.id);
            let Some(e) = notes.get(n) else {
                a.failures.push(format!("{msg} fehlt {n}"));
                continue;
            };
            a.require(
                e.visible && e.at == t && matches!(e.kind,EventKind::Head{midi,..} if midi==s.midi),
                format!("{msg} Anschlag {n}"),
            );
            if let Some(last) = prev {
                a.require(
                    p.links.iter().any(|l| {
                        l.kind == LinkKind::Tie && l.events.windows(2).any(|w| w == [last, e.id])
                    }),
                    format!("{msg} Haltekette"),
                );
            }
            prev = Some(e.id);
            t = e.end;
        }
        a.require(t == *ends.get(&s.id).unwrap_or(&s.end), format!("{msg} Tonende"));
    }
    for e in &p.events {
        let ids = e
            .print_note
            .and_then(|n| wanted.get(&n))
            .cloned()
            .unwrap_or_default();
        a.require(
            unique(&e.heads)
                && ids == e.heads.iter().copied().collect()
                && matches!(e.kind, EventKind::Head { .. }) != ids.is_empty(),
            format!("Ereignis {} Quellmenge", e.id),
        );
        a.require(
            valid(e.at)
                && valid(e.end)
                && !before(e.end, e.at)
                && p.measures
                    .iter()
                    .any(|b| b.id == e.bar && !before(e.at, b.start) && !before(b.end, e.end)),
            format!("Zeit {}", e.id),
        );
        if e.grace.is_some() || e.chord.is_some() {
            a.open(format!("Vorschlag/Akkord {} Herkunft", e.id));
        }
    }
    for l in &p.links {
        a.require(
            !l.events.is_empty()
                && unique(&l.events)
                && l.events
                    .iter()
                    .all(|id| p.events.iter().any(|e| e.id == *id)),
            format!("Beziehung {}", l.id),
        );
    }
    for (name, data, print) in [
        ("Master", &i.master_xml, false),
        ("Druck", &i.print_xml, true),
    ] {
        if let Err(err) = xml::read(i, p, data, print, a) {
            a.failures.push(format!("{name}: {err}"));
        }
    }
}
pub fn verify(i: &Input, p: &Plan, s: &Scene, y: &Style, e: &Evidence) -> Outcome<Audit> {
    verify_inner(i, p, s, y, e, None)
}
fn verify_inner(
    i: &Input,
    p: &Plan,
    s: &Scene,
    y: &Style,
    e: &Evidence,
    scope: Option<&framed::Scope>,
) -> Outcome<Audit> {
    let mut a = Audit {
        failures: vec![],
        unverified: vec![],
    };
    sources(&mut a, i, p);
    scene::check(&mut a, p, s, y, scope);
    let mut remaining = p.warnings.clone();
    for warning in &i.warnings {
        if let Some(j) = remaining.iter().position(|v| v == warning) {
            remaining.remove(j);
        } else {
            a.failures.push(format!("Warnung fehlt {warning}"));
        }
    }
    a.require(p.warnings == e.warnings, "Warnungsausgabe verändert");
    let expected = snapshot(p, s, y);
    for (label, data) in [("mit", &e.plan_with_pdf), ("ohne", &e.plan_without_pdf)] {
        match data {
            None => a.open(format!("Plan {label} PDF fehlt")),
            Some(d) => a.require(*d == expected, format!("Plan {label} PDF weicht ab")),
        }
    }
    match &e.launches {
        None => a.open("Prozessspur fehlt"),
        Some(v) => a.require(v == &[Launch::FinalPdf], format!("PDF-Starts {v:?}")),
    }
    match &e.pdf {
        None => a.open("PDF fehlt"),
        Some(d) => {
            a.require(
                d.starts_with(b"%PDF-") && d.trim_ascii_end().ends_with(b"%%EOF"),
                "PDF-Hülle",
            );
            a.open("PDF-Vektoren extern gegen Szene lesen, Frische und Prozessbindung nachweisen");
        }
    }
    a.open("Zweite Prozessspur, Altbestand, vollständige Zeichen- und Herkunftsprüfung separat erforderlich");
    Ok(a)
}
/// Separate execution without printing. Missing evidence is never an empty trace.
pub fn pair(a: &mut Audit, without: Option<&[Launch]>, pdf_without: Option<&[u8]>) {
    match without {
        None => a.open("Ohne PDF unbeobachtet"),
        Some(v) => a.require(v.is_empty(), format!("Ohne PDF {v:?}")),
    }
    a.require(pdf_without.is_none(), "PDF im Lauf ohne Druck");
}
// Independent filesystem captures belong to the external verification
// harness. Only immutable source and geometry evidence is processed here.
/// Frozen independently of the scene. The caller supplies verified glyph outlines.
pub struct Glyph<'a> {
    pub event: Id,
    pub kind: &'a EventKind,
    pub local: &'a Path,
    pub page: usize,
    pub index: usize,
}
pub fn glyphs(a: &mut Audit, p: &Plan, s: &Scene, refs: &[Glyph<'_>]) {
    let mut seen = Set::new();
    for r in refs {
        let Some(v) = s.layout.anchors.iter().find(|v| v.event == r.event) else {
            a.failures.push(format!("Glyphenanker {}", r.event));
            continue;
        };
        let mut q = r.local.clone();
        let move_point = |x: &mut Point| {
            x.x += v.point.x;
            x.y += v.point.y;
        };
        for c in &mut q.commands {
            match c {
                Command::Move(x) | Command::Line(x) => move_point(x),
                Command::Cubic(x, y, z) => {
                    move_point(x);
                    move_point(y);
                    move_point(z);
                }
                Command::Close => (),
            }
        }
        a.require(
            seen.insert((r.page, r.index,r.event))
                && p.events
                    .iter()
                    .any(|e| e.id == r.event && &e.kind == r.kind)
                && q.owners == [r.event]
                && s.layout
                    .systems
                    .get(v.system)
                    .is_some_and(|u| u.page == r.page)
                && s.pages.get(r.page).and_then(|pg| pg.paths.get(r.index)).is_some_and(|path|
                    path==&q || path.reproduces(&q) && p.events.iter().find(|e|e.id==r.event).is_some_and(|e|
                        e.kind==EventKind::Rest && crate::z2::silent_group(p.events.iter(),&path.owners,e))),
            format!("Glyphe {}", r.event),
        );
    }
    for e in p.events.iter().filter(|e| e.visible) {
        if !refs.iter().any(|g| g.event == e.id) {
            a.open(format!("Zeichenherkunft {}", e.id));
        }
    }
}
/// Explicit bar ends, not inferred from the drawn lines. Values in spaces.
pub fn light_heavy(a: &mut Audit, s: &Scene, system: usize, right: f64, widths: [f64; 3]) {
    let [thin, gap, thick] = widths;
    let Some(u) = s.layout.systems.get(system) else {
        a.failures.push("System fehlt".into());
        return;
    };
    let Some(pg) = s.pages.get(u.page) else {
        a.failures.push("Seite fehlt".into());
        return;
    };
    let (Some(top), Some(bottom)) = (u.staff_mid_y.first(), u.staff_mid_y.last()) else {
        a.failures.push("Zeilen fehlen".into());
        return;
    };
    let close = |x: f64, y: f64| (x - y).abs() < 1e-8;
    let mut hits = vec![];
    for q in &pg.paths {
        if let [Command::Move(x), Command::Line(y)] = q.commands.as_slice()
            && close(x.x, y.x)
            && close(x.y, *top - 2.)
            && close(y.y, *bottom + 2.)
            && x.x >= right - thick - gap - thin - 1e-8
            && x.x <= right + 1e-8
        {
            hits.push((x.x, q));
        }
    }
    let ok = |q: &Path, w: f64| {
        q.stroke_sp.is_some_and(|v| close(v, w)) && q.link.is_none() && !q.fill && q.rgb == [0; 3]
    };
    a.require(thin>0.&&thick>thin&&gap>0.&&right<=u.bounds.right&&right-thick-gap-thin>=u.bounds.left&&matches!(hits.as_slice(),[(x,q),(y,r)] if close(*x,right-thick-gap-thin/2.)&&close(*y,right-thick/2.)&&ok(q,thin)&&ok(r,thick)&&q.owners==r.owners),"light-heavy");
}
/// Strict vector profile for tools/z6/pdf.py. No PDF-controlled data.
pub fn reference(s: &Scene, y: &Style) -> Outcome<String> {
    let mut pages = Vec::new();
    for pg in &s.pages {
        let mut paths = Vec::new();
        for q in &pg.paths {
            if q.fill == q.stroke_sp.is_some() {
                return Err(Stop::Unresolved("combined paint".into()));
            }
            let mut here = None;
            let mut start = None;
            let mut segments = Vec::new();
            for c in &q.commands {
                if let Command::Move(x) = *c {
                    here = Some(x);
                    start = here;
                    continue;
                }
                let u: Point = here.ok_or(Stop::Missing("Move"))?;
                match *c {
                    Command::Cubic(x, v, z) => {
                        segments.push(format!(
                            r#"["c",{},{},{},{},{},{},{},{}]"#,
                            u.x, u.y, x.x, x.y, v.x, v.y, z.x, z.y
                        ));
                        here = Some(z);
                    }
                    _ => {
                        let v = if let Command::Line(v) = *c {
                            v
                        } else {
                            start.ok_or(Stop::Missing("Close"))?
                        };
                        if v != u {
                            segments.push(format!(r#"["l",{},{},{},{}]"#, u.x, u.y, v.x, v.y));
                        }
                        here = Some(v);
                    }
                }
            }
            if segments.is_empty() {
                return Err(Stop::Missing("ink"));
            }
            paths.push(format!(
                "[{},{:?},[{}]]",
                q.stroke_sp.unwrap_or_default(),
                q.rgb,
                segments.join(",")
            ));
        }
        pages.push(format!("[{}]", paths.join(",")));
    }
    Ok(format!(
        r#"{{"mm":[{},{},{}],"pages":[{}]}}"#,
        y.paper_mm[0],
        y.paper_mm[1],
        y.sp_mm,
        pages.join(",")
    ))
}
/// Independent original-member evidence, using source IDs, not event IDs.
pub fn beams(a: &mut Audit, p: &Plan, original: &[(u8, Vec<Vec<Id>>)]) {
    let mut actual = vec![];
    for link in &p.links {
        if let LinkKind::Beam(k) = link.kind {
            let mut members = vec![];
            for id in &link.events {
                let Some(e) = p.events.iter().find(|e| e.id == *id) else {
                    a.failures.push(format!("Balkenmitglied {id}"));
                    continue;
                };
                a.require(!e.heads.is_empty(), format!("fehlender Quellbeleg {id}"));
                members.push(e.heads.clone());
            }
            actual.push((k, members));
        }
    }
    let mut expected = original.to_vec();
    expected.sort();
    actual.sort();
    a.require(expected == actual, "Quellgruppe");
}
#[path = "satz_z6_context.rs"]
pub mod context;
