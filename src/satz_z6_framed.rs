//! Optional, read-only extension. Keep verify() strict for unaccompanied scenes.
use super::*;
use crate::{z1, z2, z3, z4};
pub struct Receipts<'a> {
    pub copies: &'a [Anchor],
    pub records: &'a [z3::Record],
    pub labels: &'a [z4::LabelBinding],
    /// Title, instrument, page number, bar number. Supply from the approved style.
    pub em: [f64; 4],
}
#[derive(Default)]
pub(super) struct Scope {
    pub repeats: Set<(usize, Id)>,
    pub free: Map<(usize, usize), Id>,
    pub lines: Map<(usize, usize), Set<Id>>,
}
fn need(ok: bool, msg: &'static str) -> Outcome<()> {
    if ok {
        Ok(())
    } else {
        Err(Stop::Unresolved(format!("Z6 Rahmen: {msg}")))
    }
}
fn placed(mut path: Path, at: Point) -> Path {
    let shift = |p: &mut Point| {
        p.x += at.x;
        p.y += at.y;
    };
    for c in &mut path.commands {
        match c {
            Command::Move(a) | Command::Line(a) => shift(a),
            Command::Cubic(a, b, c) => {
                shift(a);
                shift(b);
                shift(c);
            }
            Command::Close => {}
        }
    }
    path
}
type Key = (usize, usize, bool);
fn active(p: &Plan, s: &Scene, sys: &System) -> Outcome<Map<Key, Id>> {
    let first = sys
        .bars
        .first()
        .and_then(|id| p.measures.iter().find(|m| m.id == *id))
        .ok_or(Stop::Missing("Systembeginn"))?;
    let mut found = Map::new();
    for staff in 1..=sys.staff_mid_y.len() {
        for clef in [true, false] {
            let mut last: Option<&Event> = None;
            for e in p.events.iter().filter(|e| {
                usize::from(e.staff) == staff
                    && if clef {
                        matches!(e.kind, EventKind::Clef(_))
                    } else {
                        matches!(e.kind, EventKind::Key(_))
                    }
            }) {
                need(valid(e.at), "Kontextzeit")?;
                if before(first.start, e.at) {
                    continue;
                }
                if let Some(old) = last {
                    need(old.at != e.at, "mehrdeutiger Wechsel")?;
                    if before(e.at, old.at) {
                        continue;
                    }
                }
                last = Some(e);
            }
            if let Some(e) = last {
                need(e.visible, "unsichtbarer Wechsel")?;
                if e.at != first.start {
                    need(
                        s.layout
                            .anchors
                            .iter()
                            .any(|a| a.event == e.id && a.system < sys.id),
                        "fehlendes Original",
                    )?;
                }
                found.insert((sys.id, staff, clef), e.id);
            }
        }
    }
    Ok(found)
}
fn texts(p: &Plan, s: &Scene, y: &Style, rs: &Receipts<'_>, scope: &mut Scope) -> Outcome<()> {
    use z4::LabelRole::*;
    let mut expected = Map::new();
    let (title, instrument) = z1::labels(p)?;
    if let Some(t) = title {
        expected.insert((0, 0), t);
    }
    if let Some(t) = instrument {
        expected.insert((0, 1), t);
    }
    let numbers = z1::bar_numbers(p)?;
    for u in s.layout.systems.iter().skip(1) {
        if u.page > 0 && s.layout.systems.iter().find(|v| v.page == u.page) == Some(u) {
            expected.insert(
                (u.id, 2),
                u.page
                    .checked_add(1)
                    .ok_or(Stop::Missing("Seitenzahl"))?
                    .to_string(),
            );
        }
        let num = numbers
            .iter()
            .find(|n| Some(&n.bar) == u.bars.first())
            .ok_or(Stop::Missing("Taktnummer"))?;
        need(!num.implicit, "implizite Taktnummer offen")?;
        if let Some(t) = &num.number {
            expected.insert((u.id, 3), t.clone());
        }
    }
    let mut ids = Set::new();
    for b in rs.labels {
        let (slot, kind, face) = match b.role {
            Title => (0, z3::ExtraKind::Title, z2::Face::Regular),
            Instrument => (1, z3::ExtraKind::Instrument, z2::Face::Regular),
            PageNumber => (2, z3::ExtraKind::PageNumber, z2::Face::Bold),
            BarNumber => (3, z3::ExtraKind::BarNumber, z2::Face::Italic),
        };
        need(
            expected.remove(&(b.system, slot)).as_ref() == Some(&b.text),
            "Text oder Rolle",
        )?;
        let id = b.event;
        need(
            id != 0
                && ids.insert(id)
                && !p.events.iter().any(|e| e.id == id)
                && !p.links.iter().any(|e| e.id == id)
                && !p.source.iter().any(|e| e.id == id)
                && !p.measures.iter().any(|e| e.id == id),
            "Text-ID",
        )?;
        let (m, _) = if slot == 0 {
            let width = y.paper_mm[0] / y.sp_mm - y.margins_sp[0] - y.margins_sp[2];
            z2::title_face(id, &b.text, rs.em[slot], width)?
        } else {
            z2::label_face(id, &b.text, rs.em[slot], face)?
        };
        need(
            !m.ink.is_empty() && m.ink.len() == b.paths.len(),
            "Textumfang",
        )?;
        for (index, (path, &j)) in m.ink.into_iter().zip(&b.paths).enumerate() {
            let anchor = Anchor {
                event: id,
                system: b.system,
                point: b.point,
            };
            need(
                rs.records.iter().any(|r| {
                    r.page == b.page
                        && r.index == j
                        && r.system == b.system
                        && r.origin
                            == z3::Origin::Supplement {
                                kind,
                                anchor,
                                index,
                            }
                }),
                "Textbeleg",
            )?;
            need(
                s.pages.get(b.page).and_then(|pg| pg.paths.get(j)) == Some(&placed(path, b.point))
                    && scope.free.insert((b.page, j), id).is_none(),
                "Textpfad",
            )?;
        }
    }
    need(expected.is_empty(), "fehlender Text")
}
fn certify(p: &Plan, s: &Scene, y: &Style, rs: &Receipts<'_>,groups:&Map<Id,Vec<Id>>,
    binding:Option<&crate::z1::projection::course::Reading<'_>>) -> Outcome<Scope> {
    let mut scope = Scope::default();
    let mut context = Map::new();
    for (i, u) in s.layout.systems.iter().enumerate() {
        need(u.id == i && u.page < s.pages.len(), "System")?;
        context.extend(active(p, s, u)?);
    }
    texts(p, s, y, rs, &mut scope)?;
    // Remeasure independently with the same input lineage. Never trust a
    // path or a metric supplied by the page under inspection.
    let mut m = z2::measure_inner(p, y,groups,binding)?.0;
    let mut cues=Map::new();
    if binding.is_some_and(|b|b.projected){
        let changes=z1::changes(p)?.into_iter().map(|x|(x.bar,x.previous,x.current)).collect::<Vec<_>>();
        let frame=crate::z5::Framed::new(p,&m,y,&z1::bar_styles(p)?,z2::LIGHT_HEAVY)?
            .with_keys(|p,k,c|Ok(z2::repeat_key(p,k,c)?.0))
            .with_changes(&changes,|bar,pairs|z2::announcement(p,&m,y,bar,pairs))?;
        for cue in frame.cues(&s.layout)? {
            for (i,ink) in cue.metric.ink.into_iter().enumerate() {
                need(cues.insert((cue.system,cue.event,i),(cue.point,placed(ink,cue.point))).is_none(),
                    "doppelte Ankündigung")?;
            }
        }
    }
    // The slope is a pure function of the final anchors. Derive it afresh.
    crate::z5::neigung::apply(p,y,&s.layout,&mut m)?;
    let mut expected = Map::new();
    for a in &s.layout.anchors {
        let e = p
            .events
            .iter()
            .find(|e| e.id == a.event)
            .ok_or(Stop::Missing("Ereignis"))?;
        let u = s
            .layout
            .systems
            .get(a.system)
            .ok_or(Stop::Missing("System"))?;
        need(u.bars.contains(&e.bar), "Originaltakt")?;
        let metric = m
            .signs
            .iter()
            .find(|q| q.event == e.id)
            .ok_or(Stop::Missing("Metrik"))?;
        if !metric.ink.is_empty() {
            need(
                expected
                    .insert((a.system, e.id), (Some(*a), None, metric.ink.clone()))
                    .is_none(),
                "Doppelanker",
            )?;
        }
    }
    for e in p.events.iter().filter(|e| e.visible) {
        need(
            s.layout.anchors.iter().filter(|a| a.event == e.id).count() == 1,
            "Originalanker",
        )?;
    }
    for (&(sys, staff, clef), &id) in &context {
        if s.layout
            .anchors
            .iter()
            .any(|a| a.event == id && a.system == sys)
        {
            continue;
        }
        let (cid, ink) = if clef {
            (
                None,
                m.signs
                    .iter()
                    .find(|q| q.event == id)
                    .ok_or(Stop::Missing("Schlüssel"))?
                    .ink
                    .clone(),
            )
        } else {
            let c = *context
                .get(&(sys, staff, true))
                .ok_or(Stop::Missing("aktiver Schlüssel"))?;
            (Some(c), z2::repeat_key(p, id, c)?.0.ink)
        };
        if !ink.is_empty() {
            scope.repeats.insert((sys, id));
            need(
                expected.insert((sys, id), (None, cid, ink)).is_none(),
                "Doppelwiederholung",
            )?;
        }
    }
    let mut copies = Map::new();
    for a in rs.copies {
        need(
            scope.repeats.contains(&(a.system, a.event))
                && copies.insert((a.system, a.event), *a).is_none(),
            "fremde oder doppelte Wiederholung",
        )?;
    }
    need(
        copies.len() == scope.repeats.len(),
        "fehlender Wiederholungsanker",
    )?;
    let mut seen = Set::new();
    let mut next = Map::new();

    for r in rs.records {
        let u = s
            .layout
            .systems
            .get(r.system)
            .ok_or(Stop::Missing("Systembeleg"))?;
        let path = s
            .pages
            .get(r.page)
            .and_then(|v| v.paths.get(r.index))
            .ok_or(Stop::Missing("Seitenpfad"))?;
        need(
            u.page == r.page && r.owners == path.owners && seen.insert((r.page, r.index)),
            "Seitenpfadbindung",
        )?;
        match r.origin {
            z3::Origin::Local {
                anchor,
                index,
                repeat,
                clef,
            } => {
                let key = (r.system, anchor.event);
                let (orig, cid, ink) = expected.get(&key).ok_or(Stop::Missing("Vorkommen"))?;
                need(
                    anchor.system == r.system
                        && orig.is_none() == repeat
                        && orig.as_ref().or_else(|| copies.get(&key)) == Some(&anchor)
                        && clef == *cid,
                    "Vorkommensbindung",
                )?;
                let count = next.entry(key).or_insert((0, None));
                need(
                    index == count.0 && count.1.is_none_or(|last| last < r.index),
                    "Teilpfadfolge",
                )?;
                *count = (index + 1, Some(r.index));
                let local = ink.get(index).ok_or(Stop::Missing("Teilpfad"))?;
                let mut expected_path=local.clone();
                if let [Command::Move(pin), Command::Move(_), ..]=local.commands.as_slice() {
                    let prior=index.checked_sub(1).and_then(|i| ink.get(i)).ok_or(Stop::Missing("Fahnenhals"))?;
                    need(local.fill && !prior.fill && prior.link.is_none()
                        && matches!(prior.commands.as_slice(),[Command::Move(_),Command::Line(end)] if end==pin),
                        "Fahnenansatz")?;
                    expected_path.commands.remove(0);
                }
                if path.owners.len()>1 {
                    let e=p.events.iter().find(|e|e.id==anchor.event).ok_or(Stop::Missing("Pause"))?;
                    need(!repeat && e.kind==EventKind::Rest && path.owners[0]==anchor.event
                        && crate::z2::silent_group(p.events.iter(),&path.owners,e),"Pausengruppe")?;
                    for &id in &path.owners[1..] {
                        let key=(r.system,id);
                        let (Some(a),None,parts)=expected.get(&key).ok_or(Stop::Missing("Pausenanker"))? else {
                            return Err(Stop::Invalid("Pausenbindung".into()));
                        };
                        let count=next.entry(key).or_insert((0,None));
                        need(index==count.0 && count.1.is_none_or(|last|last<r.index)
                            && a.point==anchor.point && parts.get(index).is_some_and(|local|
                                path.reproduces(&placed(local.clone(),a.point))),"Pausenpfad")?;
                        *count=(index+1,Some(r.index));
                        scope.lines.entry((r.system,usize::from(e.staff))).or_default().insert(id);
                    }
                    expected_path.owners.clone_from(&path.owners);
                }
                need(
                    path == &placed(expected_path, anchor.point),
                    "Teilpfadgeometrie",
                )?;
                let staff = p
                    .events
                    .iter()
                    .find(|e| e.id == anchor.event)
                    .ok_or(Stop::Missing("Ereignis"))?
                    .staff;
                scope
                    .lines
                    .entry((r.system, usize::from(staff)))
                    .or_default()
                    .insert(anchor.event);
            }
            z3::Origin::Supplement {kind:z3::ExtraKind::Courtesy,anchor,index} => {
                let (point,expected)=cues.remove(&(r.system,anchor.event,index))
                    .ok_or(Stop::Missing("Ankündigungsbeleg"))?;
                need(anchor.system==r.system && anchor.point==point && path==&expected
                    && !scope.free.contains_key(&(r.page,r.index)), "fremde Ankündigung")?;
            }
            z3::Origin::Supplement { .. } => need(
                scope.free.contains_key(&(r.page, r.index)),
                "nicht belegter Zusatz",
            )?,
            _ => need(
                !scope.free.contains_key(&(r.page, r.index)),
                "fremde Textrolle",
            )?,
        }
    }
    need(cues.is_empty(),"fehlender Ankündigungspfad")?;
    need(
        seen.len() == s.pages.iter().map(|p| p.paths.len()).sum::<usize>(),
        "unbelegter Pfad",
    )?;
    for (key, (_, _, v)) in expected {
        need(
            next.get(&key).is_some_and(|c| c.0 == v.len()),
            "fehlender Teilpfad",
        )?;
    }
    Ok(scope)
}
pub(crate) fn verify_reading(i:&Input,p:&Plan,s:&Scene,y:&Style,e:&Evidence,rs:&Receipts<'_>,
    reading:(&Map<Id,Vec<Id>>,Option<&crate::z1::projection::course::Reading<'_>>)) -> Outcome<Audit>{
    let (groups,binding)=reading;
    need(binding.is_none_or(|b|std::ptr::eq(p,b.plan)), "fremde Satzzuordnung")?;
    let scope = certify(p, s, y, rs,groups,binding)?;
    let mut a = verify_inner(i, p, s, y, e, Some(&scope))?;
    a.open("Wiederholungsposition, Schriftquelle, Kollisionen und Druck getrennt prüfen");
    Ok(a)
}
/// The expected geometry is never accepted from the consumer.
pub struct Guard {
    core: Scene,
    records: Vec<z3::Record>,
    style: Style,
}
pub enum Bound {
    Revise(Vec<Need>),
    Complete(Scene, Box<Guard>),
}
pub fn inspect_bound(
    p: &Plan,
    m: &Metrics,
    l: &Layout,
    s: &Style,
    repeats: &[Anchor],
    segments: &[z3::Segment],
    frame: z3::CarrierInputs<'_>,
) -> Outcome<Bound> {
    if frame.2.is_none() {
        return Err(Stop::Missing("ArcTop"));
    }
    match z3::inspect_carrier(p, m, l, s, repeats, segments, frame)? {
        Inspection::Revise(v) => Ok(Bound::Revise(v)),
        Inspection::Complete(core) => {
            let records = z3::trace_variants(p, m, &core, repeats, frame.1)?;
            Ok(Bound::Complete(
                core.clone(),
                Box::new(Guard {
                    core,
                    records,
                    style: *s,
                }),
            ))
        }
    }
}
impl Guard {
    /// Match the exact checked prefix on every page, including every linked path.
    /// Only Z3 braces and non-linked additions may follow. Validate those separately.
    pub fn check(&self, s: &Scene, y: &Style, rows: &[z3::Record]) -> Outcome<()> {
        need(
            *y == self.style
                && s.layout == self.core.layout
                && s.pages.len() == self.core.pages.len(),
            "geänderter Rahmen",
        )?;
        let mut idx = Map::new();
        for r in rows {
            let q = s
                .pages
                .get(r.page)
                .and_then(|v| v.paths.get(r.index))
                .ok_or(Stop::Missing("Pfadposition"))?;
            need(
                idx.insert((r.page, r.index), r).is_none()
                    && r.owners == q.owners
                    && s.layout
                        .systems
                        .get(r.system)
                        .is_some_and(|v| v.page == r.page),
                "Pfadidentität",
            )?;
        }
        for r in &self.records {
            need(
                idx.get(&(r.page, r.index)) == Some(&r),
                "Herkunft nach Prüfung geändert",
            )?;
        }
        for (n, (base, end)) in self.core.pages.iter().zip(&s.pages).enumerate() {
            need(
                end.paths.starts_with(&base.paths),
                "geprüfte Geometrie geändert",
            )?;
            for (j, q) in end.paths.iter().enumerate().skip(base.paths.len()) {
                need(
                    q.link.is_none()
                        && idx.get(&(n, j)).is_some_and(|r| {
                            matches!(r.origin, z3::Origin::Brace | z3::Origin::Supplement { .. })
                        }),
                    "unbelegter Anhang",
                )?;
            }
        }
        Ok(())
    }
}
