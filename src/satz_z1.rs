//! Receipt-driven comparison. Never infer identity from pitch/time or a marker count.
pub use crate::vertrag;
use crate::vertrag::*;
use roxmltree::{Document, Node};
use std::collections::{BTreeMap as Map, BTreeSet as Set};
#[path = "satz_z1_custody.rs"]
mod custody;
pub use custody::*;
#[path = "satz_z1_groups.rs"]
mod groups;
pub(crate) use groups::beam_rests;
pub use groups::{BeamGroup, beam_owners};
#[path = "satz_z1_doppelhals.rs"]
mod doppelhals;
pub(crate) use doppelhals::{Opening, opening};
#[path = "satz_z1_marks.rs"]
mod marks;
#[path = "structural_write_authority/satz_z1_origin.rs"]
mod origin;
#[path = "satz_z1_read.rs"]
mod read;
pub use origin::*;
pub use read::{inventory,inventory_with_stems,inventory_with_voices,inventory_with_sources};

fn bad(s: impl Into<String>) -> Stop {
    Stop::Unresolved(s.into())
}
fn require(ok: bool, why: &str) -> Outcome<()> {
    if ok { Ok(()) } else { Err(bad(why)) }
}
fn one<'a>(n: Node<'a, 'a>, name: &str) -> Outcome<Option<Node<'a, 'a>>> {
    let mut it = n.children().filter(|x| x.has_tag_name(name));
    let val = it.next();
    if it.next().is_some() {
        return Err(bad(format!("duplicate {name}")));
    }
    Ok(val)
}
fn leaf<'a>(n: Node<'a, 'a>) -> Outcome<&'a str> {
    require(
        n.children().count() == 1 && n.first_child().is_some_and(|x| x.is_text()),
        "split scalar",
    )?;
    n.text()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| bad("empty scalar"))
}
fn val<'a>(n: Node<'a, 'a>, name: &str) -> Outcome<&'a str> {
    leaf(one(n, name)?.ok_or_else(|| bad(format!("missing {name}")))?)
}
fn num<T: std::str::FromStr>(s: &str) -> Outcome<T> {
    s.parse().map_err(|_| bad(format!("number {s}")))
}
fn fields(n: Node<'_, '_>, allowed: &str) -> Outcome<()> {
    for c in n.children().filter(Node::is_element) {
        if !allowed.split_whitespace().any(|w| c.has_tag_name(w)) {
            return Err(bad(format!(
                "unsupported {} at byte {}",
                c.tag_name().name(),
                c.range().start
            )));
        }
    }
    Ok(())
}
fn positive(s: &str) -> Outcome<i64> {
    let v = num(s)?;
    require(v > 0, "nonpositive time")?;
    Ok(v)
}
fn overflow() -> Stop {
    bad("time overflow")
}
fn checked(t: Time) -> Outcome<()> {
    require(t.num >= 0 && Time::new(t.num, t.den)? == t, "invalid time")
}
fn visible(n: Node<'_, '_>) -> Outcome<bool> {
    require(
        !n.attributes()
            .any(|a| matches!(a.name(), "color" | "opacity")),
        "unverified ink",
    )?;
    match n.attribute("print-object") {
        None | Some("yes") => Ok(true),
        Some("no") => Ok(false),
        _ => Err(bad("visibility")),
    }
}
#[derive(Default)]
struct Score {
    // A transit record requires an independent replay before admission.
    transit: Option<projection::course::Transit>,
    // Beam links contain heads only. Bind each bridge to both heads and its level.
    beam_rests: Vec<(u8, Id, Id, Id)>,
    bars: Vec<Bar>,
    events: Vec<Event>,
    links: Vec<Link>,
    shapes: Vec<String>,
}
fn notation_difference(a: &Event, b: &Event, shape_changed: bool) -> String {
    let kind = match a.kind {
        EventKind::Head { .. } => "head",
        EventKind::Rest => "rest",
        _ => "mark",
    };
    let mut fields = Vec::new();
    for (changed, name) in [
        (a.heads != b.heads, "source"),
        (a.bar != b.bar, "bar"),
        (a.staff != b.staff, "staff"),
        (a.voice != b.voice, "voice"),
        (a.at != b.at, "start"),
        (a.end != b.end, "end"),
        (a.kind != b.kind, "kind"),
        (a.visible != b.visible, "visibility"),
        (a.grace != b.grace, "grace"),
        (a.chord != b.chord, "chord"),
        (shape_changed, "shape"),
    ] {
        if changed {
            fields.push(name);
        }
    }
    format!("{kind} {}", fields.join(","))
}

impl Score {
    fn connect(&mut self, kind: LinkKind, events: Vec<Id>) {
        self.links.push(Link {
            id: self.links.len() as Id + 1,
            kind,
            events,
        })
    }
    fn event(&self, id: Id) -> &Event {
        &self.events[id as usize - 1]
    }
    fn check(&self, other: &Self) -> Outcome<()> {
        require(self.transit.is_none() && other.transit.is_none(), "partial beam evidence")?;
        require(
            self.bars
                .iter()
                .map(|b| (b.start, b.end))
                .eq(other.bars.iter().map(|b| (b.start, b.end))),
            "bar boundaries",
        )?;
        if self.events.len() != other.events.len() {
            let census = |score: &Score| {
                let mut heads = 0;
                let mut rests = 0;
                let mut hidden = 0;
                for e in &score.events {
                    match e.kind {
                        EventKind::Head { .. } => heads += 1,
                        EventKind::Rest if e.visible => rests += 1,
                        EventKind::Rest => hidden += 1,
                        _ => (),
                    }
                }
                (
                    heads,
                    rests,
                    hidden,
                    score.events.len() - heads - rests - hidden,
                )
            };
            return Err(bad(format!(
                "event count (heads,rests,hidden,marks) {:?} -> {:?}",
                census(self),
                census(other)
            )));
        }
        // Match by source and fragment time, including unison multiplicity.
        let mut ids = Map::new();
        let mut order = Map::new();
        for e in &self.events {
            if !e.heads.is_empty() {
                require(
                    order
                        .insert((e.heads.clone(), e.at.num, e.at.den), e.id)
                        .is_none(),
                    "ambiguous identity",
                )?;
            }
        }
        let mut extras = self.events.iter().filter(|e| e.heads.is_empty());
        for e in &other.events {
            let id = if e.heads.is_empty() {
                extras.next().map(|e| e.id)
            } else {
                order.remove(&(e.heads.clone(), e.at.num, e.at.den))
            }
            .ok_or_else(|| bad(format!("unbound event {}", e.id)))?;
            ids.insert(e.id, id);
        }
        for e in &other.events {
            let mut mapped = e.clone();
            mapped.id = ids[&e.id];
            let expected = self.event(mapped.id);
            mapped.print_note = expected.print_note;
            mapped.grace = e.grace.map(|(g, r)| (ids[&g], r));
            mapped.chord = e.chord.map(|c| ids[&c]);
            let shape_changed =
                self.shapes[mapped.id as usize - 1] != other.shapes[e.id as usize - 1];
            if &mapped != expected || shape_changed {
                return Err(bad(format!(
                    "event {} sources {:?}: differing notation ({})",
                    e.id,
                    e.heads,
                    notation_difference(expected, &mapped, shape_changed)
                )));
            }
        }
        let mut links = self
            .links
            .iter()
            .map(|l| (&l.kind, l.events.clone()))
            .collect::<Vec<_>>();
        for l in &other.links {
            let mapped = l.events.iter().map(|x| ids[x]).collect::<Vec<_>>();
            let i = links
                .iter()
                .position(|(k, ev)| **k == l.kind && *ev == mapped)
                .ok_or_else(|| bad(format!("link {:?}", l.kind)))?;
            links.swap_remove(i);
        }
        let mut expected = self.beam_rests.clone();
        let mut actual = other
            .beam_rests
            .iter()
            .map(|&(k, a, r, b)| (k, ids[&a], ids[&r], ids[&b]))
            .collect::<Vec<_>>();
        expected.sort_unstable();
        actual.sort_unstable();
        require(expected == actual, "changed rest inside beam")?;
        require(links.is_empty(), "lost link")
    }
}
fn read_bound(xml: &str, input: &Input, print: bool, groups: &[BeamGroup]) -> Outcome<Score> {
    read_bound_with_advances(xml, input, print, groups, &[])
}
fn read_bound_with_advances(xml: &str, input:&Input, print:bool, groups:&[BeamGroup], advances:&[WrittenAdvance]) -> Outcome<Score> {
    let score = read::read_advances(xml, groups::edges(input, print, groups)?,advances)?;
    bind_source(score,input,print)
}
fn bind_source(mut score:Score,input:&Input,print:bool)->Outcome<Score>{
    let mut bound = Map::new();
    for b in &input.bindings {
        let ord = if print {
            &b.print_notes
        } else {
            &b.master_notes
        };
        require(
            !ord.is_empty() && bound.insert(b.source, ord).is_none(),
            "duplicate/empty binding",
        )?;
    }
    let mut seen = Set::new();
    let mut ties = Set::new();
    for s in &input.source {
        checked(s.onset)?;
        checked(s.end)?;
        require(
            seen.insert(s.id) && s.midi <= 127,
            "duplicate source or bad pitch",
        )?;
        if let Some(reason) = &s.inactive {
            require(
                !reason.trim().is_empty() && !bound.contains_key(&s.id),
                "inactive binding",
            )?;
            continue;
        }
        let ord = bound
            .remove(&s.id)
            .ok_or_else(|| bad(format!("missing source {}", s.id)))?;
        let mut at = s.onset;
        let mut prev = None;
        for &idx in ord {
            let e = score
                .events
                .get_mut(idx)
                .ok_or_else(|| bad("ordinal outside plan"))?;
            if !e.heads.is_empty()
                || !matches!(e.kind,EventKind::Head{midi,..} if midi==s.midi)
                || e.at != at
                || !e.visible
                || e.grace.is_some() && ord.len() != 1
            {
                return Err(bad(format!(
                    "source {} at ordinal {idx}: pitch/time/identity/visibility",
                    s.id
                )));
            }
            e.heads.push(s.id);
            if let Some(p) = prev {
                ties.insert(vec![p, e.id]);
            }
            prev = Some(e.id);
            at = e.end;
        }
        if at != s.end {
            return Err(bad(format!(
                "source {} end {:?} expected {:?}",
                s.id, at, s.end
            )));
        }
    }
    require(
        bound.is_empty()
            && score
                .events
                .iter()
                .all(|e| !matches!(e.kind, EventKind::Head { .. }) || !e.heads.is_empty()),
        "orphan binding/head",
    )?;
    for l in &score.links {
        if l.kind == LinkKind::Tie {
            require(ties.remove(&l.events), "wrong tie source")?;
        }
    }
    require(ties.is_empty(), "missing tie")?;
    Ok(score)
}
pub fn plan(input: &Input) -> Outcome<Plan> {
    plan_with_groups(input, &[])
}
pub fn plan_with_groups(input: &Input, groups: &[BeamGroup]) -> Outcome<Plan> {
    plan_from_bound_scores(input, groups, [&[], &[]])
}

fn plan_from_bound_scores(
    input: &Input,
    groups: &[BeamGroup],
    advances: [&[WrittenAdvance]; 2],
) -> Outcome<Plan> {
    let master = read_bound_with_advances(&input.master_xml, input, false, groups, advances[0])?;
    let print = read_bound_with_advances(&input.print_xml, input, true, groups, advances[1])?;
    finish_bound_scores(input,master,print)
}

fn finish_bound_scores(input:&Input,master:Score,print:Score)->Outcome<Plan>{
    master.check(&print)?;
    let plan = Plan {
        shared_stems: Default::default(),
        source: input.source.clone(),
        bindings: input.bindings.clone(),
        measures: print.bars,
        events: print.events,
        links: print.links,
        warnings: input.warnings.clone(),
        master_xml: input.master_xml.clone(),
        print_xml: input.print_xml.clone(),
    };
    bar_styles(&plan)?;
    labels(&plan)?;
    bar_numbers(&plan)?;
    meter_proof(&input.master_xml, &plan)?;
    changes(&plan)?;
    Ok(plan)
}

/// Parser diagnostic only. This never returns a Plan or constructs a Source.
pub fn inspect_surface(xml: &str) -> Outcome<(usize, usize, usize)> {
    let s = read::read(xml, Map::new())?;
    Ok((s.bars.len(), s.events.len(), s.links.len()))
}
fn bar_style<'a>(n: Node<'a, 'a>) -> Outcome<&'a str> {
    Ok(one(n, "bar-style")?
        .map(leaf)
        .transpose()?
        .unwrap_or("regular"))
}
/// Merge one explicit right boundary with the implicit end, once per staff.
/// Requires the actual stroke type to be supported by the layout/drawing owner.
pub fn bar_styles(plan: &Plan) -> Outcome<Vec<(Id, u8, String)>> {
    let doc = Document::parse(&plan.print_xml).map_err(|e| bad(e.to_string()))?;
    let count = doc
        .descendants()
        .find(|n| n.has_tag_name("staves"))
        .map(leaf)
        .transpose()?
        .map(num::<u8>)
        .transpose()?
        .unwrap_or(1);
    require(matches!(count, 1 | 2), "staves")?;
    let bars = doc
        .descendants()
        .filter(|n| n.has_tag_name("measure"))
        .collect::<Vec<_>>();
    require(bars.len() == plan.measures.len(), "bar count")?;
    let mut result = vec![];
    let mut matched = 0;
    for (m, bar) in bars.iter().zip(&plan.measures) {
        let explicit = one(*m, "barline")?;
        let style = explicit.map(bar_style).transpose()?.unwrap_or("regular");
        require(matches!(style, "regular" | "light-heavy"), "bar style")?;
        for staff in 1..=count {
            let mut candidates = plan
                .events
                .iter()
                .filter(|e| e.kind == EventKind::Barline && e.bar == bar.id && e.staff == staff);
            if explicit.is_some() {
                let e = candidates.next().ok_or_else(|| bad("barline missing"))?;
                require(
                    e.visible && e.at == bar.end && e.end == bar.end,
                    "barline anchor",
                )?;
                matched += 1;
            }
            require(candidates.next().is_none(), "extra barline")?;
            result.push((bar.id, staff, style.into()));
        }
    }
    require(
        matched
            == plan
                .events
                .iter()
                .filter(|e| e.kind == EventKind::Barline)
                .count(),
        "barline coverage",
    )?;
    Ok(result)
}

#[cfg(test)]
#[path = "satz_z1_bridges_tests.rs"]
mod bridges_tests;

#[cfg(test)]
mod difference_tests {
    use super::*;

    fn example(rest: bool) -> Score {
        let kind = if rest {
            EventKind::Rest
        } else {
            EventKind::Head {
                midi: 60,
                written: "C4".into(),
            }
        };
        let event = Event {
            id: 1,
            heads: if rest { vec![] } else { vec![7] },
            bar: 1,
            staff: 1,
            voice: "1".into(),
            at: Time::new(0, 1).unwrap(),
            end: Time::new(1, 1).unwrap(),
            kind,
            print_note: Some(0),
            visible: true,
            grace: None,
            chord: None,
        };
        Score {
            events: vec![event],
            shapes: vec!["quarter".into()],
            ..Score::default()
        }
    }

    fn reason(old: &Score, new: &Score) -> String {
        match old.check(new).unwrap_err() {
            Stop::Unresolved(detail) => detail,
            other => panic!("unexpected failure {other:?}"),
        }
    }

    #[test]
    fn visibility_and_other_fields_are_separate_and_still_block() {
        let old = example(true);
        let mut new = example(true);
        old.check(&new).unwrap();
        new.events[0].visible = false;
        assert!(reason(&old, &new).ends_with("(rest visibility)"));
        new.events[0].voice = "2".into();
        assert!(reason(&old, &new).ends_with("(rest voice,visibility)"));
    }

    #[test]
    fn shape_or_voice_change_on_bound_head_is_not_a_hidden_rest() {
        let old = example(false);
        let mut new = example(false);
        new.events[0].print_note = Some(8);
        old.check(&new).unwrap();
        new.shapes[0].push_str("<stem>down</stem>");
        assert!(reason(&old, &new).ends_with("(head shape)"));
        new.events[0].voice = "2".into();
        assert!(reason(&old, &new).ends_with("(head voice,shape)"));
        new.events[0].heads[0] += 1;
        assert!(reason(&old, &new).contains("unbound event"));
    }
}

#[path = "satz_z1_kurzwert.rs"]
pub mod kurzwert;
#[path = "satz_z1_projection.rs"]
pub mod projection;
