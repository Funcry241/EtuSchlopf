//! Final page geometry. Never reads a renderer file or launches a process.
use crate::vertrag::*;
use std::collections::{BTreeMap as Map, BTreeSet as Set};
#[path = "satz_z3_brace.rs"]
mod brace;
#[path = "satz_z3_guard.rs"]
mod guard;
pub use brace::with_braces;
pub use guard::*;
#[path = "satz_z3_carrier.rs"]
mod carrier;
pub use carrier::*;
#[path = "satz_z3_frame.rs"]
mod frame;
#[path = "satz_z3_ink.rs"]
mod ink;
#[path="satz_z3_kopfversatz.rs"]
mod kopfversatz;
pub(crate) use kopfversatz::compact_attacks;
#[path="satz_z3_rests.rs"]
mod rests;
#[path = "satz_z3_doppelhals.rs"]
mod doppelhals;
#[path = "satz_z3_haltebogen.rs"]
mod haltebogen;
#[path = "satz_z3_links.rs"]
mod links;
#[path="satz_z3_oktavtext.rs"] mod oktavtext;
pub(crate) use oktavtext::octave_prefix;
#[path = "satz_z3_supplement.rs"]
mod supplement;
#[path = "satz_z3_trace.rs"]
mod trace;
use ink::*;
pub(crate) use ink::translate;
pub use supplement::{Addition, ExtraKind, supplement};
pub use trace::{Origin, Record, trace_variants};
fn bad(s: impl Into<String>) -> Stop {
    Stop::Unresolved(s.into())
}
// Z2 emits half-space head offsets and integral ledger rows. Recover the
// local row before translation. Reconstruct the local ordinate as well:
// adding a shifted ordinate to the offset can round back to an integer.
fn ledger_row(local: &Path, offset: f64, mid: f64, anchor: f64, drawn: f64) -> bool {
    let [Command::Move(a), Command::Line(b)] = local.commands.as_slice() else {
        return false;
    };
    let row = offset + a.y;
    a.y == b.y
        && (2. * offset).fract() == 0.
        && row.fract() == 0.
        && row.abs() >= 3.
        && row.abs() <= offset.abs()
        && row.signum() == offset.signum()
        && a.y == row - offset
        && anchor == mid + offset
        && drawn == a.y + anchor
}

fn fail<T>(s: impl Into<String>) -> Outcome<T> {
    Err(bad(s))
}
fn require(ok: bool, s: impl Into<String>) -> Outcome<()> {
    if ok { Ok(()) } else { fail(s) }
}
#[derive(Clone, Copy, Debug)]
pub struct Segment {
    pub link: Id,
    pub system: usize,
    pub left: f64,
    pub right: f64,
    pub incoming: bool,
    pub outgoing: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Role {
    Body,
    Extra,
    Flag,
    GraceStroke,
    Ledger,
    Staccato,
    Stem,
    /// Second stem of a held head and its part of the beam (rule D).
    Opening,
    Beam(u8),
    Arc,
}
struct Mark {
    path: Path,
    sys: usize,
    b: Bounds,
    parts: Vec<Bounds>,
    role: Role,
}
impl Mark {
    fn new(path: Path, sys: usize, role: Role) -> Outcome<Self> {
        let (b, parts) = cover(&path)?;
        Ok(Self {
            path,
            sys,
            b,
            parts,
            role,
        })
    }
    fn id(&self) -> Id {
        self.path.owners[0]
    }
}
struct World<'a> {
    bar_starts: Map<Id, Time>,
    layout: &'a Layout,
    style: &'a Style,
    events: Map<Id, &'a Event>,
    anchors: Map<Id, Anchor>,
    cols: Map<Id, (Id, f64)>,
    marks: Vec<Mark>,
    bodies: Map<Id, Bounds>,
    heavy: Set<Id>,
    whole_chords: Set<Id>,
    stems: Map<Id, (Point, Point)>,
    /// Held head -> its figure, proved from the plan.
    openings: Map<Id, crate::z1::Opening>,
    ties: Set<Id>,
}
fn grace_crossing(slash: &Path, stem: &Path) -> bool {
    let [Command::Move(foot), Command::Line(tip)] = stem.commands.as_slice() else {
        return false;
    };
    let [Command::Move(a), Command::Line(b)] = slash.commands.as_slice() else {
        return false;
    };
    let up = tip.y < foot.y;
    !slash.fill
        && slash.stroke_sp == Some(0.12)
        && slash.link.is_none()
        && !stem.fill
        && stem.link.is_none()
        && stem.stroke_sp.is_some()
        && slash.owners == stem.owners
        && foot.x == tip.x
        && a.x == tip.x - 0.6
        && b.x == tip.x + 0.6
        && a.y == tip.y + if up { 1.7 } else { -0.7 }
        && b.y == tip.y + if up { 0.7 } else { -1.7 }
        && foot.y.min(tip.y) < b.y
        && a.y < foot.y.max(tip.y)
}

fn source_check(p: &Plan, whole_chords: &mut Set<Id>) -> Outcome<(Map<Id, bool>, Set<Id>)> {
    let mut slashed=Set::new();
    let mut chord_directions = Map::new();
    let xml = roxmltree::Document::parse(&p.print_xml).map_err(|_| bad("Druck-XML"))?;
    let notes: Vec<_> = xml
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .collect();
    let mut seen = Set::new();
    for e in &p.events {
        let head = matches!(e.kind, EventKind::Head { .. });
        require(
            e.visible || (!head && e.heads.is_empty()),
            format!("verdeckter Kopf {}", e.id),
        )?;
        if head || e.kind == EventKind::Rest {
            let i = e
                .print_note
                .ok_or_else(|| bad(format!("Druckordinal {}", e.id)))?;
            let n = notes.get(i).ok_or_else(|| bad("fehlende Drucknote"))?;
            require(
                seen.insert(i)
                    && n.children()
                        .any(|c| c.has_tag_name(if head { "pitch" } else { "rest" }))
                    && (!e.visible || n.attribute("print-object") != Some("no")),
                format!("Druckbindung {}", e.id),
            )?;
            if head {
                for g in n.children().filter(|c|c.has_tag_name("grace")&&c.attribute("slash")==Some("yes")){
                    require(e.grace.is_some() && g.attributes().len()==1 && slashed.insert(e.id),"Vorschlagsstrich")?;
                }
                for beam in n.children().filter(|c| c.has_tag_name("beam")) {
                    let level = beam
                        .attribute("number")
                        .unwrap_or("1")
                        .parse::<u8>()
                        .map_err(|_| bad("Balkennummer"))?;
                    let target = e.chord.unwrap_or(e.id);
                    let mut groups = p
                        .links
                        .iter()
                        .filter(|g| g.kind == LinkKind::Beam(level) && g.events.contains(&target));
                    let link = groups.next();
                    let hook = |dir: &str| {
                        p.links
                            .iter()
                            .filter(|g| {
                                g.kind == LinkKind::Other(format!("hook:{level}:{dir}"))
                                    && g.events == [target]
                            })
                            .count()
                            == 1
                    };
                    require(
                        groups.next().is_none()
                            && match beam.text() {
                                Some("begin") => {
                                    link.is_some_and(|g| g.events.first() == Some(&target))
                                }
                                Some("end") => {
                                    link.is_some_and(|g| g.events.last() == Some(&target))
                                }
                                Some("continue") => link.is_some_and(|g| {
                                    g.events.first() != Some(&target)
                                        && g.events.last() != Some(&target)
                                }),
                                Some("forward hook") => hook("forward"),
                                Some("backward hook") => hook("backward"),
                                _ => false,
                            },
                        format!("Balkenbindung {target}/{level}"),
                    )?;
                }

                for (start, tag) in [(true, "start"), (false, "stop")] {
                    let sound = n
                        .children()
                        .filter(|x| x.has_tag_name("tie") && x.attribute("type") == Some(tag))
                        .count();
                    let engraved = n
                        .descendants()
                        .filter(|x| x.has_tag_name("tied") && x.attribute("type") == Some(tag))
                        .count();
                    let bound = p
                        .links
                        .iter()
                        .filter(|g| {
                            g.kind == LinkKind::Tie
                                && g.events.get(usize::from(!start)) == Some(&e.id)
                        })
                        .count();
                    require(
                        sound <= 1 && sound == bound && engraved <= sound,
                        format!("Halteart {tag} bei {}", e.id),
                    )?;
                    let slurs = n
                        .descendants()
                        .filter(|x| x.has_tag_name("slur") && x.attribute("type") == Some(tag))
                        .count();
                    let drawn = p
                        .links
                        .iter()
                        .filter(|g| {
                            g.kind == LinkKind::Slur
                                && g.events.get(usize::from(!start)) == Some(&e.id)
                        })
                        .count();
                    require(slurs == drawn, format!("Phrasierung {tag} bei {}", e.id))?;
                }
                require(
                    n.descendants()
                        .filter(|x| {
                            x.has_tag_name("tie")
                                || x.has_tag_name("tied")
                                || x.has_tag_name("slur")
                        })
                        .all(|x| matches!(x.attribute("type"), Some("start" | "stop"))),
                    "nicht gebundene Bogenart",
                )?;

                require(
                    e.heads.len() == 1,
                    format!("Kopfteilung ungeklärt {}", e.id),
                )?;
            }
        }
        require(head != e.heads.is_empty(), "Quelltyp")?;
    }
    require(seen.len() == notes.len(), "fehlendes Druckereignis")?;
    for e in p.events.iter().filter(|e| e.chord.is_some()) {
        let root = p
            .events
            .iter()
            .find(|f| Some(f.id) == e.chord)
            .ok_or_else(|| bad("Akkordanker"))?;
        require(
            root.chord.is_none()
                && root.at == e.at
                && root.end == e.end
                && root.staff == e.staff
                && root.voice == e.voice
                && root.bar == e.bar
                && !e.heads.is_empty()
                && !root.heads.is_empty(),
            "Akkorddauer oder Stimme",
        )?;
        let note = |a: &Event| {
            a.print_note
                .and_then(|i| notes.get(i))
                .ok_or_else(|| bad("Akkordordinal"))
        };
        let shape = |a: &Event| -> Outcome<_> {
            let n = note(a)?;
            let field = |tag: &str| {
                n.children()
                    .find(|v| v.has_tag_name(tag))
                    .and_then(|v| v.text())
                    .map(str::to_owned)
                    .ok_or_else(|| bad("Akkordwert oder Halsrichtung"))
            };
            Ok((
                field("type")?,
                field("stem")?,
                n.children().filter(|v| v.has_tag_name("dot")).count(),
            ))
        };
        let root_shape = shape(root)?;
        require(
            note(e)?.children().any(|v| v.has_tag_name("chord")) && root_shape == shape(e)?,
            "Akkordbild",
        )?;
        if root_shape.0 == "whole" { whole_chords.insert(root.id); }
        if matches!(root_shape.1.as_str(), "up" | "down") {
            chord_directions.insert(root.id, root_shape.1 == "up");
        }
    }
    let ends = crate::z1::kurzwert::printed_ends(&p.master_xml, &p.print_xml, &p.source, &p.bindings)?;
    let mut ids = Set::new();
    for s in &p.source {
        require(ids.insert(s.id), "doppelte Quelle")?;
        let mut es: Vec<_> = p
            .events
            .iter()
            .filter(|e| e.heads.contains(&s.id))
            .collect();
        if s.inactive.is_some() {
            require(es.is_empty(), "inaktive Quelle sichtbar")?;
            continue;
        }
        let mut bindings = p.bindings.iter().filter(|b| b.source == s.id);
        let b = bindings.next().ok_or_else(|| bad("Quellbindung"))?;
        // Fragments of one tied tone follow in time. A shared stem may
        // place the later one earlier in the text of the bar.
        es.sort_by(|a, b| {
            (i128::from(a.at.num) * i128::from(b.at.den))
                .cmp(&(i128::from(b.at.num) * i128::from(a.at.den)))
        });
        require(
            !es.is_empty()
                && bindings.next().is_none()
                && !b.master_notes.is_empty()
                && es
                    .iter()
                    .map(|e| e.print_note)
                    .eq(b.print_notes.iter().copied().map(Some))
                && es
                    .iter()
                    .all(|e| matches!(e.kind,EventKind::Head{midi,..} if midi==s.midi))
                && es[0].at == s.onset
                && es.last().is_some_and(|e| e.end == *ends.get(&s.id).unwrap_or(&s.end)),
            format!("Quelle {} Zeit oder Ordinal", s.id),
        )?;
        for pair in es.windows(2) {
            require(
                pair[0].end == pair[1].at
                    && p.links
                        .iter()
                        .filter(|l| {
                            l.kind == LinkKind::Tie
                                && l.events.windows(2).any(|w| w == [pair[0].id, pair[1].id])
                        })
                        .count()
                        == 1,
                "fehlende Haltebindung",
            )?;
        }
    }
    require(
        p.events
            .iter()
            .flat_map(|e| &e.heads)
            .chain(p.bindings.iter().map(|b| &b.source))
            .all(|id| ids.contains(id)),
        "Fremdquelle",
    )?;
    Ok((chord_directions,slashed))
}

// A complete primary beam with opposing stem hints must be checked
// against the group extremum, independently of its drawn stem lines.
fn beam_directions(plan:&Plan,metrics:&Metrics,directions:&mut Map<Id,bool>)->Outcome<()>{
    let doc=roxmltree::Document::parse(&plan.print_xml).map_err(|_|bad("Halsquelle"))?;
    let notes=doc.descendants().filter(|n|n.has_tag_name("note")).collect::<Vec<_>>();
    let offsets=metrics.signs.iter().map(|m|(m.event,m.offset.y)).collect::<Map<_,_>>();
    let mut families=Map::<Id,Vec<&Event>>::new();
    for e in &plan.events{
        if !e.heads.is_empty(){families.entry(e.chord.unwrap_or(e.id)).or_default().push(e);}
    }
    for g in plan.links.iter().filter(|g|g.kind==LinkKind::Beam(1)){
        if !g.events.iter().any(|id|directions.contains_key(id)){continue}
        let mut hints=Set::new();
        let mut votes=0i64;
        let mut far=0.0_f64;
        for id in &g.events{
            for e in families.get(id).ok_or_else(||bad("Balkenträger"))?{
                let n=e.print_note.and_then(|i|notes.get(i)).ok_or_else(||bad("Halsordinal"))?;
                if let Some(hint)=n.children().find(|x|x.has_tag_name("stem")).and_then(|x|x.text()){
                    if e.id==*id {votes+=match hint{"up"=>1,"down"=>-1,_=>0};}
                    hints.insert(hint);
                }
                let y=*offsets.get(&e.id).ok_or_else(||bad("Halslage"))?;
                if y.abs()>far.abs() || y.abs()==far.abs() && y<far{far=y}
            }
        }
        if hints.contains("up") && hints.contains("down"){
            for id in &g.events{
                if let Some(d)=directions.get_mut(id){*d=if votes==0 {far>0.}else{votes>0};}
            }
        }
    }
    Ok(())
}

/// The source root owns the stem. Its physical foot belongs to the extreme
/// head opposite the tip. Check only after all heads have been placed.
fn verify_stem_feet(w: &World<'_>, directions: &Map<Id, bool>) -> Outcome<()> {
    let mut members = Map::<Id, Vec<Id>>::new();
    for e in w.events.values() {
        if let Some(root) = e.chord {
            members.entry(root).or_default().push(e.id);
        }
    }
    for (&root, &(base, tip)) in &w.stems {
        let owner = w.events[&root];
        require(
            owner.chord.is_none() && !owner.heads.is_empty(),
            "Halsbesitzer",
        )?;
        let body = |id: &Id| {
            w.bodies
                .get(id)
                .copied()
                .ok_or_else(|| bad("Halskopf fehlt"))
        };
        let Some(others) = members.get(&root) else {
            let b = body(&root)?;
            require(contains(b, base) && !contains(b, tip), "Halsanker")?;
            continue;
        };
        let up = *directions
            .get(&root)
            .ok_or_else(|| bad("Akkordhalsrichtung"))?;
        let mut foot = root;
        for head in std::iter::once(&root).chain(others) {
            let a = w.anchors[head];
            let b = body(head)?;
            require(
                a.system == w.anchors[&root].system
                    && b.left <= base.x
                    && base.x <= b.right
                    && if up { tip.y < b.top } else { tip.y > b.bottom },
                "Akkordhalsverlauf",
            )?;
            let y = w.anchors[&foot].point.y;
            let farther = if up { a.point.y > y } else { a.point.y < y };
            if farther {
                foot = *head;
            }
        }
        require(contains(body(&foot)?, base), "Halsanker")?;
    }
    Ok(())
}

pub fn inspect(p: &Plan, m: &Metrics, l: &Layout, s: &Style) -> Outcome<Inspection> {
    if l.systems.len() > 1
        && p.events
            .iter()
            .any(|e| matches!(e.kind, EventKind::Clef(_) | EventKind::Key(_)))
    {
        return fail("Z5-Wiederholungen über inspect_with erforderlich");
    }
    inspect_with(p, m, l, s, &[], &[])
}
pub fn inspect_with(
    p: &Plan,
    m: &Metrics,
    l: &Layout,
    s: &Style,
    repeats: &[Anchor],
    segments: &[Segment],
) -> Outcome<Inspection> {
    inspect_framed(p, m, l, s, repeats, segments, &[])
}
pub fn inspect_framed(
    p: &Plan,
    m: &Metrics,
    l: &Layout,
    s: &Style,
    repeats: &[Anchor],
    segments: &[Segment],
    ends: &[(Id, usize, f64)],
) -> Outcome<Inspection> {
    inspect_variants(p, m, l, s, repeats, segments, (ends, &Map::new()))
}
pub type Variants = Map<(usize, Id), Metric>;
pub type FrameInputs<'a> = (&'a [(Id, usize, f64)], &'a Variants);
pub fn inspect_variants(
    p: &Plan,
    m: &Metrics,
    l: &Layout,
    s: &Style,
    repeats: &[Anchor],
    segments: &[Segment],
    (ends, variants): FrameInputs<'_>,
) -> Outcome<Inspection> {
    inspect_carrier(p, m, l, s, repeats, segments, (ends, variants, None))
}
pub type CarrierInputs<'a> = (&'a [(Id, usize, f64)], &'a Variants, Option<ArcTop>);
pub fn inspect_carrier(
    p: &Plan,
    m: &Metrics,
    l: &Layout,
    s: &Style,
    repeats: &[Anchor],
    segments: &[Segment],
    (ends, variants, edge): CarrierInputs<'_>,
) -> Outcome<Inspection> {
    if let Some(check) = edge {
        require(
            check.minimum_twice >= (check.minimum)(s.margins_sp[1])?,
            "Bogenrand unter Blattrand",
        )?;
    }
    let mut whole_chords = Set::new();
    let (mut chord_directions,mut slashed) = source_check(p, &mut whole_chords)?;
    beam_directions(p,m,&mut chord_directions)?;
    let short = crate::z1::kurzwert::printed_ends(&p.master_xml, &p.print_xml, &p.source, &p.bindings)?;
    let mut dotted = Set::new();
    for (&(sys, id), v) in variants {
        require(
            v.event == id
                && valid(v.offset)
                && repeats.iter().any(|a| a.system == sys && a.event == id)
                && p.events
                    .iter()
                    .any(|e| e.id == id && matches!(e.kind, EventKind::Key(_))),
            "fremde Ersatzsignatur",
        )?;
    }
    for e in &p.events {
        require(
            Time::new(e.at.num, e.at.den)? == e.at
                && Time::new(e.end.num, e.end.den)? == e.end
                && i128::from(e.at.num) * i128::from(e.end.den)
                    <= i128::from(e.end.num) * i128::from(e.at.den),
            "ungültige Ereigniszeit",
        )?;
    }
    let [left, top, right, bottom] = s.margins_sp;
    require(
        s.sp_mm.is_finite()
            && s.sp_mm > 0.
            && s.paper_mm.iter().all(|x| x.is_finite() && *x > 0.)
            && s.margins_sp
                .iter()
                .chain([&s.gap_sp, &s.staff_gap_sp, &s.system_gap_sp])
                .all(|x| x.is_finite() && *x >= 0.),
        "Stil",
    )?;
    let paper = Bounds {
        left,
        top,
        right: s.paper_mm[0] / s.sp_mm - right,
        bottom: s.paper_mm[1] / s.sp_mm - bottom,
    };
    require(
        !l.systems.is_empty()
            && !p.events.is_empty()
            && l.systems
                .iter()
                .flat_map(|sys| &sys.bars)
                .copied()
                .eq(p.measures.iter().map(|b| b.id))
            && p.measures.iter().map(|b| b.id).collect::<Set<_>>().len() == p.measures.len(),
        "Systemfolge",
    )?;
    let mut page = 0;
    for (i, t) in l.systems.iter().enumerate() {
        let b = t.bounds;
        require(
            t.id == i
                && t.page >= page
                && t.page <= page + usize::from(i > 0)
                && !t.bars.is_empty()
                && inside(paper, b)
                && b.left < b.right
                && b.top < b.bottom
                && !t.staff_mid_y.is_empty()
                && t.staff_mid_y
                    .iter()
                    .all(|y| *y >= b.top + 2. && *y <= b.bottom - 2.)
                && t.staff_mid_y.windows(2).all(|a| a[0] + 4. <= a[1])
                && (i == 0 || page != t.page || l.systems[i - 1].bounds.bottom <= b.top),
            format!("System {i}"),
        )?;
        page = t.page;
    }
    let mut w = World {
        bar_starts: p.measures.iter().map(|b| (b.id, b.start)).collect(),
        layout: l,
        style: s,
        events: Map::new(),
        anchors: Map::new(),
        cols: Map::new(),
        marks: vec![],
        bodies: Map::new(),
        heavy: frame::styles(p, l)?,
        whole_chords,
        stems: Map::new(),
        openings: doppelhals::proved(p)?,
        ties: p.links.iter().filter(|l| l.kind == LinkKind::Tie).map(|l| l.id).collect(),
    };
    for e in &p.events {
        require(
            w.events.insert(e.id, e).is_none() && e.staff > 0,
            "Ereignis-ID oder Zeile",
        )?
    }
    let mut metrics = Map::new();
    for x in &m.signs {
        require(
            metrics.insert(x.event, x).is_none()
                && valid(x.offset)
                && valid(point(x.bounds.left, x.bounds.top))
                && valid(point(x.bounds.right, x.bounds.bottom))
                && x.bounds.left <= x.bounds.right
                && x.bounds.top <= x.bounds.bottom
                && w.events.contains_key(&x.event),
            "Metrik",
        )?
    }
    let mut columns = Set::new();
    for c in &m.columns {
        require(columns.insert(c.id), "Spalten-ID")?;
        for id in &c.events {
            let e = w
                .events
                .get(id)
                .ok_or_else(|| bad("Spalte ohne Ereignis"))?;
            require(
                e.at == c.at && e.bar == c.bar && w.cols.insert(*id, (c.id, 0.)).is_none(),
                "Spaltenbindung",
            )?;
        }
    }
    let mut placed = Set::new();
    let mut voice_columns = Map::new();
    for (a, repeat) in l
        .anchors
        .iter()
        .map(|a| (a, false))
        .chain(repeats.iter().map(|a| (a, true)))
    {
        let id = a.event;
        let e = w.events.get(&id).ok_or_else(|| bad("fremder Anker"))?;
        let sys = l.systems.get(a.system).ok_or_else(|| bad("Ankersystem"))?;
        require(
            placed.insert((a.system, id))
                && valid(a.point)
                && usize::from(e.staff) <= sys.staff_mid_y.len(),
            "Anker",
        )?;
        if repeat {
            require(
                matches!(e.kind, EventKind::Clef(_) | EventKind::Key(_))
                    && w.anchors.get(&id).is_some_and(|x| x.system < a.system),
                "Wiederholung",
            )?
        } else {
            require(
                sys.bars.contains(&e.bar) && w.anchors.insert(id, *a).is_none(),
                "Ankerbindung",
            )?;
        }
        let x = metrics
            .get(&id)
            .ok_or_else(|| bad(format!("Metrik {id}")))?;
        let x = if repeat && matches!(e.kind, EventKind::Key(_)) {
            active_clef(p, l, *a)?;
            if let Some(v) = variants.get(&(a.system, id)) {
                v
            } else {
                require(
                    !p.events.iter().any(|f| {
                        f.staff == e.staff
                            && f.id != id
                            && (matches!(f.kind, EventKind::Key(_))
                                || matches!(f.kind, EventKind::Clef(_))
                                    && i128::from(f.at.num) * i128::from(e.at.den)
                                        > i128::from(e.at.num) * i128::from(f.at.den))
                    }),
                    "frische Vorzeichnung erforderlich",
                )?;
                *x
            }
        } else {
            *x
        };
        if !repeat {
            let col = w.cols.get_mut(&id).ok_or_else(|| bad("fehlende Spalte"))?;
            col.1 = a.point.x - x.offset.x;
            if e.kind != EventKind::Barline {
                require(
                    voice_columns
                        .insert(col.0, col.1)
                        .is_none_or(|old| (old - col.1).abs() <= 1e-7),
                    "inkonsistente Spalte",
                )?;
            }
        }
        if e.kind == EventKind::Barline {
            require(
                p.measures
                    .iter()
                    .any(|bar| bar.id == e.bar && bar.end == e.at)
                    && x.ink.is_empty(),
                "Taktstrichanker",
            )?;
        }
        let empty_allowed = e.kind == EventKind::Barline
            || matches!(&e.kind,EventKind::Key(v) if v=="0"&& !p.events.iter().any(|other|other.staff==e.staff&&matches!(&other.kind,EventKind::Key(k) if k!="0") && other.at.num as i128*i128::from(e.at.den)<e.at.num as i128*i128::from(other.at.den)))
            || matches!(&e.kind,EventKind::Other(v) if matches!(v.as_str(),"octave:continue"|"octave:stop")&&p.links.iter().any(|g|matches!(g.kind,LinkKind::Octave(_))&&g.events.contains(&id)));
        if empty_allowed
            && x.ink.is_empty()
            && x.bounds
                == (Bounds {
                    left: 0.,
                    top: 0.,
                    right: 0.,
                    bottom: 0.,
                })
        {
            continue;
        }
        require(e.visible != x.ink.is_empty(), format!("Sichtbarkeit {id}"))?;
        for (index, local) in x.ink.iter().enumerate() {
            require(local.owners == [id], format!("Pfadbindung {id}"))?;
            require(
                index != 0 || e.heads.is_empty() || local.fill || local.commands.len() > 2,
                "Kopf ohne Körper",
            )?;
            let mut path = local.clone();
            translate(&mut path, a.point)?;
            let mut role = if index == 0 { Role::Body } else { Role::Extra };
            if index>0 && e.kind==EventKind::Rest && path.stroke_sp==Some(0.14)
                && let [Command::Move(u),Command::Line(v)]=path.commands.as_slice()
                && u.y==v.y && (u.y-sys.staff_mid_y[usize::from(e.staff-1)]).abs()>2. {
                let b=w.bodies[&id];
                require(u.x<b.left && v.x>b.right && ((u.y-b.top).abs()<0.08 || (u.y-b.bottom).abs()<0.08),"Pausenhilfslinie")?;
                role=Role::Ledger;
            }
            if index > 0 && w.openings.contains_key(&id) && w.stems.contains_key(&id)
                && doppelhals::candidate(&path, w.marks.last().is_some_and(|m| m.role == Role::Opening && m.id() == id)) {
                // The form is checked as a whole once the figure is known.
                role = Role::Opening;
            } else if index > 0 && path.link.is_none() && !e.heads.is_empty() {
                if let [Command::Move(u), Command::Line(v)] = path.commands.as_slice() {
                    if u.x == v.x {
                        role = Role::Stem
                    } else if u.y == v.y && path.stroke_sp.is_some_and(|d| d <= 0.25) {
                        let b = w.bodies[&id];
                        let mid = sys.staff_mid_y[usize::from(e.staff - 1)];
                        require(
                            ledger_row(local, x.offset.y, mid, a.point.y, u.y)
                                && u.x.min(v.x) <= b.left
                                && u.x.max(v.x) >= b.right
                                && (u.x - v.x).abs() <= b.right - b.left + 1.5,
                            "Hilfslinie",
                        )?;
                        role = Role::Ledger
                    } else if slashed.contains(&id) && w.stems.contains_key(&id)
                        && x.ink[..index].iter().any(|stem|grace_crossing(local,stem)) {
                        slashed.remove(&id);
                        role=Role::GraceStroke;
                    }
                } else if path.fill
                    && w.marks.last().is_some_and(|m| {
                        m.role == Role::Stem && m.id() == id && m.path.link.is_none()
                    })
                    && matches!(path.commands.first(),Some(Command::Move(p)) if *p==w.stems[&id].1)
                {
                    role = Role::Flag
                }
            }
            // Only a source with a receipt for its longer printed end may
            // carry the dot, on the axis of its head and clear of its ink.
            if role == Role::Extra && e.heads.iter().any(|s| short.contains_key(s)) {
                let (dot, _) = cover(&path)?;
                let head = w.bodies[&id];
                if path.fill
                    && (dot.left + dot.right - head.left - head.right).abs() < 1e-7
                    && (dot.top > head.bottom || dot.bottom < head.top)
                {
                    require(dotted.insert(e.chord.unwrap_or(id)), "doppelter Staccato-Punkt")?;
                    role = Role::Staccato;
                }
            }
            if let Some(link) = path.link {
                require(
                    index > 0
                        && p.links.iter().any(|g| {
                            g.id == link && g.kind == LinkKind::Beam(1) && g.events.contains(&id)
                        }),
                    format!("Halsgruppe {id}"),
                )?;
                role = Role::Stem;
            }
            let mut mark = Mark::new(path, a.system, role)?;
            if role == Role::Flag {
                let mut actual = mark.path.clone();
                if matches!(actual.commands.get(1), Some(Command::Move(_))) {
                    actual.commands.remove(0);
                }
                let (bb, parts) = cover(&actual)?;
                let end = w.stems[&id].1;
                require(gap(bb, rect(&[end], 0.06)) == 0., "ungebundene Fahne")?;
                // The leading move binds the flag to the stem. It has no
                // ink. Consume it once, after checking the real contour.
                mark.path = actual;
                mark.b = bb;
                mark.parts = parts;
            }
            if role == Role::Body && !e.heads.is_empty() {
                require(
                    mark.b.right - mark.b.left > 0.25
                        && mark.b.bottom - mark.b.top > 0.25
                        && contains(mark.b, a.point),
                    "Kopfanker",
                )?;
            }
            if role == Role::Flag {
                require(!inside(mark.b, w.bodies[&id]), "Fahne verdeckt Kopf")?
            }
            if !repeat && index == 0 {
                w.bodies.insert(id, mark.b);
            }
            if role == Role::Stem {
                let [Command::Move(base), Command::Line(tip)] = mark.path.commands.as_slice()
                else {
                    return fail("Halsform");
                };
                require(
                    base.x == tip.x
                        && mark.path.stroke_sp.is_some_and(|d| d <= 0.25)
                        && w.stems.insert(id, (*base, *tip)).is_none(),
                    "Halsanker",
                )?;
            }
            w.marks.push(mark);
        }
    }
    for e in p.events.iter().filter(|e| e.visible) {
        require(
            w.anchors.contains_key(&e.id),
            format!("fehlender Körper {}", e.id),
        )?
    }
    require(slashed.is_empty(),"fehlender Vorschlagsstrich")?;
    require(
        p.events
            .iter()
            .filter(|e| e.heads.iter().any(|s| short.contains_key(s)))
            .all(|e| dotted.contains(&e.chord.unwrap_or(e.id))),
        "fehlender Staccato-Punkt",
    )?;
    verify_stem_feet(&w, &chord_directions)?;
    doppelhals::verify(&w, p)?;
    for g in p.links.iter().filter(|l| l.kind == LinkKind::Beam(1)) {
        for id in &g.events {
            require(
                w.marks
                    .iter()
                    .any(|m| m.role == Role::Stem && m.id() == *id && m.path.link == Some(g.id)),
                "Hals ohne Hauptbindung",
            )?;
        }
    }
    let mut allowed = Set::new();
    for sys in l.systems.iter().skip(1) {
        for staff in 1..=sys.staff_mid_y.len() {
            for clef in [true, false] {
                let mut active = None;
                for earlier in &l.systems[..sys.id] {
                    for bar in &earlier.bars {
                        for e in p.events.iter().filter(|e| {
                            e.bar == *bar
                                && e.visible
                                && usize::from(e.staff) == staff
                                && if clef {
                                    matches!(e.kind, EventKind::Clef(_))
                                } else {
                                    matches!(e.kind, EventKind::Key(_))
                                }
                        }) {
                            // A backup may serialize an earlier change after a
                            // later one. Repeat the last change in musical time.
                            if active.is_none_or(|old: &Event| {
                                i128::from(old.at.num)*i128::from(e.at.den)
                                    < i128::from(e.at.num)*i128::from(old.at.den)
                            }) {
                                active = Some(e);
                            }
                        }
                    }
                }
                if let Some(e) = active {
                    let replaced = p.events.iter().any(|f| {
                        f.bar == sys.bars[0]
                            && f.staff == e.staff
                            && std::mem::discriminant(&f.kind) == std::mem::discriminant(&e.kind)
                            && p.measures
                                .iter()
                                .any(|bar| bar.id == f.bar && bar.start == f.at)
                    });
                    if !replaced
                        && w.bodies.contains_key(&e.id)
                        && !matches!(&e.kind,EventKind::Key(v) if v=="0")
                    {
                        allowed.insert((sys.id, e.id));
                        require(
                            placed.contains(&(sys.id, e.id)),
                            "fehlender Wiederholungsanker",
                        )?;
                    }
                }
            }
        }
    }
    require(
        repeats
            .iter()
            .all(|a| allowed.contains(&(a.system, a.event))),
        "überholte Wiederholung",
    )?;
    w.links(p, segments)?;
    rests::share(&mut w)?;
    w.finish(paper, page + 1, ends, edge)
}

impl World<'_> {
    fn related(&self, a: &Mark, b: &Mark) -> bool {
        if a.sys != b.sys {
            return false;
        }
        if a.role == Role::Opening {
            return self.opens(a, b);
        }
        let e = self.events[&a.id()];
        let f = self.events[&b.id()];
        if a.role==Role::Body && b.role==Role::Body && e.staff==f.staff && e.bar==f.bar && e.at==f.at
            && e.voice!=f.voice && e.grace.is_none() && f.grace.is_none() && !e.heads.is_empty() && !f.heads.is_empty()
            && crate::z2::heads_clear(a.b,b.b) {return true}
        // A ledger line belongs to the staff. Simultaneous heads of another
        // voice meet it exactly as the heads of one chord do. Rest supports
        // and flags are not covered.
        if a.role==Role::Ledger && matches!(b.role,Role::Body|Role::Stem|Role::Ledger)
            && !e.heads.is_empty() && !f.heads.is_empty() && e.staff==f.staff
            && e.bar==f.bar && e.at==f.at && e.voice!=f.voice
            && e.grace.is_none() && f.grace.is_none() {
            return true;
        }
        // Heads, stems and flags of one attack in two voices stand closer
        // than unrelated ink, but never without visible air.
        if matches!((a.role,b.role),(Role::Stem,Role::Body|Role::Flag)|(Role::Flag,Role::Body))
            && !e.heads.is_empty() && !f.heads.is_empty() && e.staff==f.staff
            && e.bar==f.bar && e.at==f.at && e.voice!=f.voice
            && e.grace.is_none() && f.grace.is_none()
            && a.parts.iter().all(|u|b.parts.iter().all(|v|gap(*u,*v)>=crate::z2::AIR-1e-6)) {
            return true;
        }
        // A beam ends at its outer stem. Beside this end the same air holds
        // for a head or flag of the same attack, never above or below it.
        if matches!((a.role,b.role),(Role::Beam(_),Role::Body|Role::Flag))
            && !f.heads.is_empty() && f.grace.is_none()
            && (b.b.right+crate::z2::AIR-1e-6<=a.b.left || a.b.right+crate::z2::AIR-1e-6<=b.b.left)
            && a.path.owners.iter().any(|id| {
                let e=self.events[id];
                e.staff==f.staff && e.bar==f.bar && e.at==f.at && e.voice!=f.voice && e.grace.is_none()
            }) {
            return true;
        }
        // The dot stands in a space between two lines of the staff or of
        // its ledger extension. It may stand near a line, never touch it.
        if a.role==Role::Ledger && b.role==Role::Staccato && e.staff==f.staff
            && e.bar==f.bar && e.at==f.at && !e.heads.is_empty()
            && (a.b.bottom+0.15<b.b.top || b.b.bottom+0.15<a.b.top) {
            return true;
        }
        // A real chord can share one stem and ledger lines. The two
        // contours may touch at a third. At a second the overlap must
        // fit entirely inside the actual ink of the shared stem.
        let root=e.chord.unwrap_or(e.id);
        let same_chord = e.id != f.id && root==f.chord.unwrap_or(f.id)
            && e.at==f.at && e.end==f.end && e.bar==f.bar && e.staff==f.staff
            && e.voice==f.voice && e.visible && f.visible && !e.heads.is_empty() && !f.heads.is_empty();
        // A whole-note chord has no stem to prove its common axis.
        // Use the verified XML chord and aligned heads instead. A line
        // may approach the adjacent head but must not touch its ink.
        if same_chord && a.role == Role::Ledger && b.role == Role::Body
                && self.whole_chords.contains(&root) && !self.stems.contains_key(&root)
                && e.grace.is_none() && f.grace.is_none()
                && self.anchors[&e.id].point.x == self.anchors[&f.id].point.x
                && a.b.left <= b.b.left && b.b.right <= a.b.right
                && (a.b.bottom < b.b.top || b.b.bottom < a.b.top)
        {
            return true;
        }
        if same_chord
            && let Some((foot,_))=self.stems.get(&root)
            && let (Some(left), Some(right))=(self.bodies.get(&e.id), self.bodies.get(&f.id))
            && [left,right].iter().all(|head|head.left<=foot.x && foot.x<=head.right)
        {
            let ea=self.anchors[&e.id].point;
            let eb=self.anchors[&f.id].point;
            // Recover only exact half-space rows. Translation can turn a
            // common boundary of two heads into a one-ulp overlap.
            let mid=self.layout.systems[a.sys].staff_mid_y[usize::from(e.staff-1)];
            let row=|y:f64| ((y-mid)*2.).round()*0.5;
            let grid=|y:f64| mid+row(y)==y;
            let dy=if grid(ea.y) && grid(eb.y) { (row(ea.y)-row(eb.y)).abs() }
                   else { (ea.y-eb.y).abs() };
            // A displaced second may belong to a larger chord. Its
            // intervening neighbour must actually meet this same stem.
            let split=ea.x!=eb.x && self.events.values().any(|g|{
                if g.chord.unwrap_or(g.id)!=root || g.id==e.id || g.id==f.id
                    || !g.visible || g.at!=e.at || g.end!=e.end || g.staff!=e.staff
                    || g.voice!=e.voice || g.bar!=e.bar || g.heads.is_empty() {return false;}
                let Some(c)=self.anchors.get(&g.id) else {return false;};
                c.system==a.sys && grid(c.point.y) && self.bodies.get(&g.id)
                    .is_some_and(|body|body.left<=foot.x && foot.x<=body.right)
                    && [ea,eb].iter().any(|p|grid(p.y) && c.point.x!=p.x
                        && (row(c.point.y)-row(p.y)).abs()==0.5)
            });
            let just_meet=grid(ea.y) && grid(eb.y) && dy==1.
                && left.top==ea.y-0.5 && left.bottom==ea.y+0.5
                && right.top==eb.y-0.5 && right.bottom==eb.y+0.5;
            let separated = dy>=1. && (ea.x==eb.x || split) &&
                (left.bottom<=right.top || right.bottom<=left.top || just_meet);
            let opposite = dy==0.5 && ea.x!=eb.x && self.marks.iter().any(|stem| {
                stem.sys==a.sys && stem.id()==root && stem.role==Role::Stem &&
                    stem.path.stroke_sp.is_some_and(|width|{
                        let x=foot.x;
                        // Coordinates have been translated once into page units.
                        left.left.max(right.left)>=(x-width/2.).next_down()
                            && left.right.min(right.right)<=(x+width/2.).next_up()
                    })
            });
            if separated || opposite {
                match (a.role,b.role) {
                    (Role::Body,Role::Body) => return true,
                    (Role::Ledger,Role::Body) if a.b.left<=b.b.left && b.b.right<=a.b.right
                        && (((a.b.top+a.b.bottom)/2.-eb.y).abs()>=0.5 ||
                            grid(eb.y) && matches!(a.path.commands.as_slice(),[Command::Move(u),Command::Line(v)]
                                if u.y==v.y && (row(u.y)-row(eb.y)).abs()>=0.5
                                && ea.y+(row(u.y)-row(ea.y))==u.y && grid(ea.y))) => return true,
                    (Role::Ledger,Role::Stem) if a.b.left<=foot.x && foot.x<=a.b.right => return true,
                    _=>()
                }
            }
        }
        match (a.role, b.role) {
            (Role::Stem, Role::Body) => {
                e.id == f.id
                    || f.chord == Some(e.id)
                        && e.staff == f.staff
                        && e.voice == f.voice
                        && e.at == f.at
                        && e.bar == f.bar
                        && self.stems[&e.id].0.x >= b.b.left
                        && self.stems[&e.id].0.x <= b.b.right
            }
            (Role::Stem, Role::Beam(_)) => b.path.owners.contains(&e.id),
            (Role::GraceStroke, Role::Stem|Role::Flag) => e.id==f.id && e.grace.is_some(),
            (Role::Stem, Role::Flag) => e.id == f.id,
            (Role::Ledger, Role::Body | Role::Stem) => e.id == f.id,

            _ => false,
        }
    }
    fn finish(
        self,
        paper: Bounds,
        pages: usize,
        ends: &[(Id, usize, f64)],
        edge: Option<ArcTop>,
    ) -> Outcome<Inspection> {
        let mut out = vec![Page { paths: vec![] }; pages];
        let mut needs = vec![];
        self.frame(ends, &mut out)?;
        let mut blocked = None;
        for (i, a) in self.marks.iter().enumerate() {
            let sys = &self.layout.systems[a.sys];
            if let Some(check) = edge
                && a.role == Role::Arc
                && matches!(
                    a.path.commands.as_slice(),
                    [Command::Move(_), Command::Cubic(..)]
                )
            {
                require(a.b.left >= paper.left && a.b.right <= paper.right, "seitlicher Bogenrand")?;
                if a.b.bottom > paper.bottom {
                    let need = check.below(a.b.bottom, sys)?;
                    if !needs.contains(&need) { needs.push(need); }
                }
                if let Some(need) = check.above(&a.path, sys)?
                    && !needs.contains(&need)
                {
                    needs.push(need);
                }
            } else {
                require(
                    inside(paper, a.b),
                    format!("außerhalb Druckfläche {:?}", a.path.owners),
                )?;
            }
            for b in &self.marks[..i] {
                let gap_sp = self.style.gap_sp;
                if sys.page != self.layout.systems[b.sys].page || gap(a.b, b.b) > gap_sp.max(0.25) {
                    continue;
                }
                let paired = matches!((a.role,b.role),(Role::Beam(n),Role::Beam(m)) if n!=m)
                    && a.path.owners.iter().any(|id| b.path.owners.contains(id));
                if paired && levels_clear(a, b) {
                    continue;
                }
                let min = if paired {
                    0.25
                } else if a.role == Role::Flag
                    && b.role == Role::Body
                    && a.id() == b.id()
                    && a.sys == b.sys
                {
                    0.
                } else if a.id() == b.id()
                    && a.sys == b.sys
                    && a.path.link.is_none()
                    && b.path.link.is_none()
                    && matches!(a.role, Role::Extra | Role::Staccato | Role::Flag | Role::GraceStroke)
                    && matches!(b.role, Role::Body | Role::Extra | Role::Stem | Role::Flag | Role::GraceStroke)
                {
                    gap_sp.min(0.15)
                } else {
                    self.tie_gap(a, b).unwrap_or(gap_sp)
                };
                if !a.parts.iter().any(|u| {
                    b.parts.iter().any(|v| {
                        let d = gap(*u, *v);
                        d == 0. || d < min
                    })
                }) {
                    continue;
                }
                if self.related(a, b) || self.related(b, a) {
                    continue;
                }
                let (ea, eb) = (self.events[&a.id()], self.events[&b.id()]);
                let context = format!(
                    "Seite {} {:?} {:?} gegen {:?} {:?} (Takt {} / {}, System {} / {}, Spalten {:?} / {:?}, {:?} / {:?}, Abstand {} bei {})",
                    sys.page, a.role, a.path.owners, b.role, b.path.owners,
                    ea.bar, eb.bar, ea.staff, eb.staff, self.cols.get(&a.id()), self.cols.get(&b.id()), a.b, b.b, gap(a.b,b.b), gap_sp
                );
                // Only actual ink contact with a continued octave sign
                // requests an inset. The next layout passes this same test.
                if a.sys == b.sys && a.role == Role::Arc && b.role != Role::Arc
                    && matches!(&ea.kind,EventKind::Other(k) if k=="octave:start")
                    && self.anchors[&ea.id].system<a.sys
                    && let Some(link)=a.path.link
                    && let Some(&bar)=sys.bars.first()
                    && eb.bar==bar {
                    let need=Need::OctaveInset{bar,link};
                    if !needs.contains(&need){needs.push(need);}
                    continue;
                }
                // A beam or shared rest belongs to one staff, despite having
                // multiple owners. Reserve vertical clearance across staves
                // without attributing the full shape to a single time column.
                if a.sys == b.sys && ea.staff.abs_diff(eb.staff)==1 && ea.bar==eb.bar
                    && (a.path.owners.len()>1 || b.path.owners.len()>1)
                    && [a,b].iter().all(|m| m.path.owners.iter().all(|id| {
                        let owner=self.events[id];
                        owner.bar==ea.bar && owner.staff==self.events[&m.id()].staff
                    })) {
                    let (up,down)=if ea.staff<eb.staff {(a,b)}else{(b,a)};
                    let j=usize::from(ea.staff.min(eb.staff)-1);
                    let need=Need::StaffGap{bar:ea.bar,min:sys.staff_mid_y[j+1]-sys.staff_mid_y[j]-4.
                        +up.b.bottom-down.b.top+gap_sp+1e-8};
                    if !needs.contains(&need){needs.push(need)}
                    continue
                }
                if a.sys != b.sys
                    || a.path.owners.len() != 1
                    || b.path.owners.len() != 1
                    || a.id() == b.id()
                    || self.anchors[&a.id()].system != a.sys
                    || self.anchors[&b.id()].system != b.sys
                {
                    blocked.get_or_insert(context);
                    continue;
                }
                let (ca, xa) = self.cols[&a.id()];
                let (cb, xb) = self.cols[&b.id()];
                let extent = paper.right.max(paper.bottom);
                let delta = gap_sp.max(extent.next_up() - extent);
                let need = if ca != cb && xa != xb {
                    let (from, to, x, y, left, right) = if xa < xb {
                        (ca, cb, xa, xb, a, b)
                    } else {
                        (cb, ca, xb, xa, b, a)
                    };
                    Need::ColumnGap {
                        from,
                        to,
                        min: (y - x) + (left.b.right - right.b.left) + delta,
                    }
                } else if ea.bar == eb.bar && ea.staff.abs_diff(eb.staff) == 1 {
                    let (up, down) = if ea.staff < eb.staff { (a, b) } else { (b, a) };
                    let j = usize::from(ea.staff.min(eb.staff) - 1);
                    Need::StaffGap {
                        bar: ea.bar,
                        min: sys.staff_mid_y[j + 1] - sys.staff_mid_y[j] - 4. + up.b.bottom
                            - down.b.top
                            + delta,
                    }
                } else {
                    blocked.get_or_insert(context);
                    continue;
                };
                if !needs.contains(&need) {
                    needs.push(need)
                }
            }
            out[sys.page].paths.push(a.path.clone());
        }
        require(out.iter().all(|p| !p.paths.is_empty()), "leere Seite")?;
        if needs.is_empty() {
            if let Some(reason) = blocked {
                return fail(reason);
            }
            Ok(Inspection::Complete(Scene {
                layout: self.layout.clone(),
                pages: out,
            }))
        } else {
            Ok(Inspection::Revise(needs))
        }
    }
}
// Levels of the same beam are gauged vertically at common x, not by
// the diagonal distance between axis-aligned covers of tilted strips.
fn levels_clear(a: &Mark, b: &Mark) -> bool {
    fn edge(m: &Mark) -> Option<(Point, Point)> {
        let [Command::Move(u), Command::Line(v), ..] = m.path.commands.as_slice() else {
            return None;
        };
        if u.x < v.x {
            Some((*u, *v))
        } else {
            Some((*v, *u))
        }
    }
    let (Some((p, q)), Some((r, s))) = (edge(a), edge(b)) else {
        return false;
    };
    let l = p.x.max(r.x);
    let h = q.x.min(s.x);
    if l > h {
        return false;
    }
    let at = |u: Point, v: Point, x: f64| u.y + (v.y - u.y) * (x - u.x) / (v.x - u.x);
    let d = |x| at(p, q, x) - at(r, s, x);
    [l, h].iter().all(|x| d(*x) >= 0.75) || [l, h].iter().all(|x| d(*x) <= -0.75)
}
fn active_clef(p: &Plan, layout: &Layout, a: Anchor) -> Outcome<Id> {
    let staff = p
        .events
        .iter()
        .find(|e| e.id == a.event)
        .ok_or_else(|| bad("Vorzeichnungsanker"))?
        .staff;
    let bar = layout
        .systems
        .get(a.system)
        .and_then(|s| s.bars.first())
        .ok_or_else(|| bad("Zielsystem"))?;
    let t = p
        .measures
        .iter()
        .find(|m| m.id == *bar)
        .ok_or_else(|| bad("Zieltakt"))?
        .start;
    let cmp = |a: Time, b: Time| {
        (i128::from(a.num) * i128::from(b.den)).cmp(&(i128::from(b.num) * i128::from(a.den)))
    };
    let mut found = None;
    for e in p.events.iter().filter(|e| {
        e.staff == staff && matches!(e.kind, EventKind::Clef(_)) && !cmp(e.at, t).is_gt()
    }) {
        if let Some((at, _)) = found {
            require(at != e.at, "mehrere Schlüssel am gleichen Zeitpunkt")?;
            if cmp(at, e.at).is_gt() {
                continue;
            }
        }
        found = Some((e.at, e.id));
    }
    found
        .map(|a| a.1)
        .ok_or_else(|| bad("Schlüssel für Vorzeichnung fehlt"))
}

#[cfg(test)]
mod ledger_tests {
    use super::*;
    fn line(y: f64) -> Path {
        Path {
            owners: vec![1],
            link: None,
            rgb: [0; 3],
            fill: false,
            stroke_sp: Some(0.16),
            commands: vec![
                Command::Move(Point { x: 0., y }),
                Command::Line(Point { x: 1., y }),
            ],
        }
    }

    #[test]
    fn exact_local_row_survives_both_rounding_directions() {
        for (mid, expected) in [
            (12.2314336288_f64, 2.9999999999999982),
            (12.231433628800003, 3.0000000000000018),
        ] {
            let anchor = mid + 4.;
            let drawn = anchor - 1.;
            assert_eq!(drawn - mid, expected);
            assert!(ledger_row(&line(-1.), 4., mid, anchor, drawn));
            for y in [(-1f64).next_up(), (-1f64).next_down()] {
                assert_eq!(anchor + y, drawn);
                assert_eq!(4. + y, 3.);
                assert!(!ledger_row(&line(y), 4., mid, anchor, drawn));
            }
            for bad in [drawn.next_up(), drawn.next_down()] {
                assert!(!ledger_row(&line(-1.), 4., mid, anchor, bad));
            }
            assert!(!ledger_row(
                &line(-1.),
                4.,
                mid,
                anchor.next_up(),
                anchor.next_up() - 1.
            ));
        }
    }

    #[test]
    fn both_sides_and_wrong_rows() {
        for sign in [-1., 1.] {
            let off = sign * 3.5;
            let anchor = 14. + off;
            for (row, ok) in [
                (3., true),
                (2., false),
                (3.5, false),
                (4., false),
                (-3., false),
            ] {
                let y = sign * row - off;
                assert_eq!(ledger_row(&line(y), off, 14., anchor, anchor + y), ok);
            }
            let mut tilted = line(-0.5 * sign);
            if let Command::Line(b) = &mut tilted.commands[1] {
                b.y = b.y.next_up();
            }
            assert!(!ledger_row(&tilted, off, 14., anchor, anchor - 0.5 * sign));
        }
    }
}

#[cfg(test)]
#[path = "satz_z3_chord_tests.rs"]
mod chord_tests;

#[cfg(test)]
mod grace_tests {
    use super::*;
    #[test]
    fn only_a_source_stroke_across_its_own_stem_can_cross() {
        let line = |start: Point, end: Point| Path {
            owners: vec![7],
            link: None,
            commands: vec![Command::Move(start), Command::Line(end)],
            rgb: [0; 3],
            fill: false,
            stroke_sp: Some(0.12),
        };
        for x in [0., 13.25] {
            for up in [false, true] {
                let stem = line(
                    Point {
                        x,
                        y: if up { 2.5 } else { -2.5 },
                    },
                    Point { x, y: 0. },
                );
                let slash = line(
                    Point {
                        x: x - 0.6,
                        y: if up { 1.7 } else { -0.7 },
                    },
                    Point {
                        x: x + 0.6,
                        y: if up { 0.7 } else { -1.7 },
                    },
                );
                assert!(grace_crossing(&slash, &stem));
                let mut other = slash.clone();
                other.owners[0] += 1;
                assert!(!grace_crossing(&other, &stem));
                let mut moved = slash.clone();
                if let Command::Line(a) = &mut moved.commands[1] {
                    a.x = a.x.next_up();
                }
                assert!(!grace_crossing(&moved, &stem));
                let mut thick = slash.clone();
                thick.stroke_sp = Some(0.16);
                assert!(!grace_crossing(&thick, &stem));
            }
        }
    }
}

