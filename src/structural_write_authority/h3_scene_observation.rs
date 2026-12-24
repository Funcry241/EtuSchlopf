//! Local stem evidence only. No renderer route or publication permission.
use super::{H3PrintDirection, H3PrintGroup, H3ScorePlan, group_binding};
use etuschlopf::{
    satz_druck::Prepared,
    vertrag::{Command, Id, LinkKind, Plan, Scene},
    z1::{Snapshot, WrittenAdvance, projection::course::Printed},
};
use std::collections::BTreeMap;

fn unique<T>(mut values: impl Iterator<Item = T>) -> Option<T> {
    let first = values.next()?;
    values.next().is_none().then_some(first)
}

// Correspondence of XML element ranges after the full non-stem byte comparison.
// Only exact element boundaries travel across this read-only comparison.
fn spans(before: &str, after: &str) -> Option<BTreeMap<(usize, usize), std::ops::Range<usize>>> {
    let old = roxmltree::Document::parse(before).ok()?;
    let new = roxmltree::Document::parse(after).ok()?;
    let nodes = |n: &roxmltree::Node<'_, '_>| n.has_tag_name("note") || n.has_tag_name("forward");
    let mut left = old.descendants().filter(nodes);
    let mut index = BTreeMap::new();
    for b in new.descendants().filter(nodes) {
        let a = left.next()?;
        if a.tag_name() != b.tag_name() {
            return None;
        }
        let r = b.range();
        if b.has_tag_name("forward") && before.get(a.range())? != after.get(r.clone())? {
            return None;
        }
        index.insert((r.start, r.end), a.range());
    }
    left.next().is_none().then_some(index)
}

fn roots(plan: &Plan) -> Option<BTreeMap<(usize, usize), Id>> {
    let doc = roxmltree::Document::parse(&plan.print_xml).ok()?;
    let part = unique(
        doc.root_element()
            .children()
            .filter(|n| n.has_tag_name("part")),
    )?;
    let mut events = BTreeMap::new();
    for e in plan
        .events
        .iter()
        .filter(|e| e.visible && !e.heads.is_empty() && e.chord.is_none())
    {
        if events.insert(e.print_note?, e.id).is_some() {
            return None;
        }
    }
    let mut result = BTreeMap::new();
    let mut note = 0;
    for (bar, m) in part
        .children()
        .filter(|n| n.has_tag_name("measure"))
        .enumerate()
    {
        let mut ordinal = 0;
        for n in m.children().filter(|n| n.has_tag_name("note")) {
            if n.children().any(|c| c.has_tag_name("pitch")) {
                if let Some(&id) = events.get(&note) {
                    result.insert((bar + 1, ordinal), id);
                }
                ordinal += 1;
            }
            note += 1;
        }
    }
    Some(result)
}

fn up(path: &etuschlopf::vertrag::Path) -> Option<bool> {
    let [Command::Move(base), Command::Line(tip)] = path.commands.as_slice() else {
        return None;
    };
    let width = path.stroke_sp?;
    (base.x.is_finite()
        && base.x == tip.x
        && base.y.is_finite()
        && tip.y.is_finite()
        && base.y != tip.y
        && width > 0.
        && width <= 0.25
        && !path.fill)
        .then_some(tip.y < base.y)
}

fn geometry(
    p: &Plan,
    s: &Scene,
    index: &BTreeMap<(usize, usize), Id>,
    g: &H3PrintGroup,
) -> Option<Vec<(Id, bool)>> {
    let ids = g
        .pitched_ordinals
        .iter()
        .map(|&n| index.get(&(g.measure, n)).copied())
        .collect::<Option<Vec<_>>>()?;
    let mut sys = None;
    let mut result = Vec::new();
    let mut links = p
        .links
        .iter()
        .filter(|l| l.kind == LinkKind::Beam(1) && l.events.iter().any(|x| ids.contains(x)));
    let beam = links.next();
    if links.next().is_some() || g.beamed != beam.is_some() || beam.is_some_and(|l| l.events != ids)
    {
        return None;
    }
    let link = beam.map(|l| l.id);
    for &id in &ids {
        let event = unique(p.events.iter().filter(|e| e.id == id))?;
        let anchor = unique(s.layout.anchors.iter().filter(|a| a.event == id))?;
        let system = s.layout.systems.get(anchor.system)?;
        if event.staff != g.staff
            || p.measures.get(g.measure.checked_sub(1)?)?.id != event.bar
            || !system.bars.contains(&event.bar)
            || sys.replace(system.id).is_some_and(|v| v != system.id)
        {
            return None;
        }
        let page = s.pages.get(system.page)?;
        let direction = unique(
            page.paths
                .iter()
                .filter(|path| path.owners == [id] && path.link == link)
                .filter_map(up),
        )?;
        result.push((id, direction));
    }
    if let Some(b) = beam {
        unique(
            s.pages
                .iter()
                .flat_map(|page| page.paths.iter())
                .filter(|path| path.link == Some(b.id) && path.owners == ids),
        )?;
    }
    Some(result)
}

fn same_layout(a: &Scene, b: &Scene) -> bool {
    a.pages.len() == b.pages.len()
        && !a.pages.is_empty()
        && !a.layout.systems.is_empty()
        && a.layout.systems.iter().map(|s| (s.page, &s.bars)).eq(b
            .layout
            .systems
            .iter()
            .map(|s| (s.page, &s.bars)))
}

fn agrees(a: &[(Id, bool)], b: &[(Id, bool)], expected: bool) -> bool {
    a.iter().map(|x| x.0).eq(b.iter().map(|x| x.0))
        && a.iter().any(|x| x.1 != expected)
        && b.iter().all(|x| x.1 == expected)
}

// Single-use evidence for the existing sealed sheet only. Compare exact bytes,
// and the entire typed scene, because a musical signature can omit stem directions.
pub(in crate::pipeline) struct SceneMatch {
    score: H3ScorePlan,
    snapshot: Vec<u8>,
    scene: std::sync::Arc<etuschlopf::vertrag::Scene>,
}

impl SceneMatch {
    fn matches(
        &self,
        score: &H3ScorePlan,
        master: &str,
        snapshot: &[u8],
        scene: &etuschlopf::vertrag::Scene,
    ) -> bool {
        &self.score == score
            && score.after.as_ref() == master
            && self.snapshot == snapshot
            && self.scene.as_ref() == scene
    }

    pub(in crate::pipeline) fn consume(
        self,
        score: &H3ScorePlan,
        master: &str,
        sheet: &Prepared,
    ) -> bool {
        self.matches(score, master, sheet.snapshot(), sheet.scene())
    }
}

impl H3ScorePlan {
    pub(in crate::pipeline) fn compare_scenes(
        &self,
        master: &Snapshot<'_>,
        steps: &[WrittenAdvance],
        current: &Printed,
        now: &Prepared,
        prepare: impl FnOnce(&Snapshot<'_>, &[WrittenAdvance]) -> Option<(Printed, Prepared)>,
        replay: impl FnOnce(&Prepared) -> anyhow::Result<Scene>,
    ) -> (String, Option<SceneMatch>) {
        let n = self.groups.len();
        let observe = || -> Result<_, &'static str> {
            if n == 0 || master.xml != self.after.as_ref() {
                return Err("master");
            }
            group_binding::verified(&self.before, &self.after, &self.groups).ok_or("binding")?;
            let mapping = spans(&self.before, &self.after).ok_or("ranges")?;
            let mut heads = master.heads.clone();
            for head in &mut heads {
                head.bytes = mapping
                    .get(&(head.bytes.start, head.bytes.end))
                    .ok_or("head")?
                    .clone();
            }
            let mut earlier = steps.to_vec();
            for step in &mut earlier {
                step.bytes = mapping
                    .get(&(step.bytes.start, step.bytes.end))
                    .ok_or("advance")?
                    .clone();
            }
            let prior = Snapshot {
                xml: &self.before,
                heads,
            };
            let (old, then) = prepare(&prior, &earlier).ok_or("preparation")?;
            let (a, b) = (old.observation_plan(), current.observation_plan());
            if a.print_xml != prior.xml
                || b.print_xml != master.xml
                || a.events != b.events
                || a.links != b.links
            {
                return Err("events");
            }
            let stable = same_layout(then.scene(), now.scene());
            let breaks = if stable {
                "breaks=same".to_owned()
            } else {
                let left = &then.scene().layout.systems;
                let right = &now.scene().layout.systems;
                let pos = left
                    .iter()
                    .zip(right)
                    .take_while(|(l, r)| l.page == r.page && l.bars == r.bars)
                    .count();
                let describe = |s: &Scene| {
                    s.layout.systems.get(pos).map_or_else(
                        || "none".to_owned(),
                        |row| format!("{}:{:?}", row.page + 1, row.bars).replace(' ', ""),
                    )
                };
                format!(
                    "breaks=different system={} before={} after={} pages={}/{}",
                    pos + 1,
                    describe(then.scene()),
                    describe(now.scene()),
                    then.scene().pages.len(),
                    now.scene().pages.len()
                )
            };
            let (ia, ib) = (roots(a).ok_or("before")?, roots(b).ok_or("after")?);
            let mut open = 0;
            let mut divergent = 0;
            let mut first_issue = None;
            for g in &self.groups {
                let x = geometry(a, then.scene(), &ia, g);
                let y = geometry(b, now.scene(), &ib, g);
                match (x, y) {
                    (Some(x), Some(y)) => {
                        if !agrees(&x, &y, g.direction == H3PrintDirection::Up) {
                            first_issue.get_or_insert((g.measure, g.staff, "different"));
                            divergent += 1
                        }
                    }
                    _ => {
                        first_issue.get_or_insert((g.measure, g.staff, "open"));
                        open += 1
                    }
                }
            }
            let example = first_issue.map_or_else(String::new, |(bar, staff, kind)| {
                format!(" first={kind} measure={bar} staff={staff}")
            });
            let mut reason = String::new();
            let verdict: Result<&str, &str> = if open != 0 || divergent != 0 {
                Err("groups_open")
            } else if stable {
                Ok("natural")
            } else if then.scene().pages.len() != now.scene().pages.len() {
                Err("pages_changed")
            } else {
                match replay(&then) {
                    Err(why) => {
                        let text: String = format!("{why:#}")
                            .chars()
                            .take(144)
                            .map(|c| if c.is_control() { ' ' } else { c })
                            .collect();
                        reason = format!(" reason={text}");
                        Err("replay_unavailable")
                    }
                    Ok(control) if !same_layout(then.scene(), &control) => Err("replay_breaks"),
                    Ok(control) => {
                        // Transitivity only on ordered owners and directions. The original
                        // and the independent control share every system and page boundary.
                        let identical = self.groups.iter().all(|g| {
                            let live = geometry(b, now.scene(), &ib, g);
                            let fixed = geometry(b, &control, &ib, g);
                            live.is_some() && live == fixed
                        });
                        if identical {
                            Ok("verified_reflow")
                        } else {
                            Err("replay_geometry")
                        }
                    }
                }
            };
            let mode = match verdict {
                Ok(mode) => format!("comparison={mode}"),
                Err(why) => format!("unresolved={why}"),
            };
            let evidence = verdict.is_ok().then(|| SceneMatch {
                score: self.clone(),
                snapshot: now.snapshot().to_vec(),
                scene: now.shared_scene(),
            });
            Ok((
                format!(
                    "groups={n} matched={} open={open} divergent={divergent} {breaks}{example} {mode}{reason}",
                    n - open - divergent
                ),
                evidence,
            ))
        };
        observe().unwrap_or_else(|why| (format!("groups={n} unresolved={why}"), None))
    }
}

#[cfg(test)]
mod h3_scene_tests {
    use super::*;
    use etuschlopf::vertrag::{
        Anchor, Bar, Bounds, Event, EventKind, Layout, Link, Page, Path, Point, System, Time,
    };

    fn fixture() -> (Plan, Scene, H3PrintGroup) {
        let t = |num| Time { num, den: 1 };
        let event = |id, index| Event {
            id,
            heads: vec![id],
            bar: 41,
            staff: 1,
            voice: "v".into(),
            at: t(index as i64),
            end: t(index as i64 + 1),
            kind: EventKind::Head {
                midi: 60,
                written: "C".into(),
            },
            print_note: Some(index),
            visible: true,
            grace: None,
            chord: None,
        };
        let xml = "<score-partwise><part><measure><note><rest/></note><note><pitch/></note><note><chord/><pitch/></note><note><pitch/></note></measure></part></score-partwise>";
        let ids = vec![7, 9];
        let p = Plan {
            shared_stems: Default::default(),
            source: vec![],
            bindings: vec![],
            measures: vec![Bar {
                id: 41,
                start: t(0),
                end: t(4),
            }],
            events: vec![event(7, 1), event(9, 3)],
            links: vec![Link {
                id: 77,
                kind: LinkKind::Beam(1),
                events: ids.clone(),
            }],
            warnings: vec![],
            master_xml: xml.into(),
            print_xml: xml.into(),
        };
        let pt = |x, y| Point { x, y };
        let path = |owners, a, b| Path {
            owners,
            link: Some(77),
            commands: vec![Command::Move(a), Command::Line(b)],
            rgb: [0; 3],
            fill: false,
            stroke_sp: Some(0.12),
        };
        let page = Page {
            paths: vec![
                path(vec![7], pt(1., 4.), pt(1., 1.)),
                path(vec![9], pt(4., 4.), pt(4., 1.)),
                path(ids, pt(1., 1.), pt(4., 1.)),
            ],
        };
        let sys = System {
            id: 0,
            page: 0,
            bars: vec![41],
            bounds: Bounds {
                left: 0.,
                right: 6.,
                top: 0.,
                bottom: 8.,
            },
            staff_mid_y: vec![4.],
        };
        let s = Scene {
            pages: vec![page],
            layout: Layout {
                systems: vec![sys],
                anchors: vec![
                    Anchor {
                        event: 7,
                        system: 0,
                        point: pt(1., 4.),
                    },
                    Anchor {
                        event: 9,
                        system: 0,
                        point: pt(4., 4.),
                    },
                ],
            },
        };
        (
            p,
            s,
            H3PrintGroup {
                measure: 1,
                staff: 1,
                pitched_ordinals: vec![0, 2],
                direction: H3PrintDirection::Up,
                beamed: true,
            },
        )
    }

    #[test]
    fn visible_root_and_chord_index() {
        let (p, s, mut g) = fixture();
        let i = roots(&p).unwrap();
        assert_eq!(geometry(&p, &s, &i, &g), Some(vec![(7, true), (9, true)]));
        let mut old = s.clone();
        for path in &mut old.pages[0].paths[..2] {
            if let Command::Line(tip) = &mut path.commands[1] {
                tip.y = 7.;
            }
        }
        let a = geometry(&p, &old, &i, &g).unwrap();
        let b = geometry(&p, &s, &i, &g).unwrap();
        assert!(agrees(&a, &b, true));
        g.direction = H3PrintDirection::Down;
        assert!(agrees(&b, &a, g.direction == H3PrintDirection::Up));
        assert!(!agrees(&b, &b, true));
        assert!(!agrees(&a, &[(7, true), (9, false)], true));
        assert!(!agrees(&a, &[(9, true), (7, true)], true));
    }
    #[test]
    fn fragment_and_ambiguity() {
        for n in 0..8 {
            let (mut p, mut s, mut g) = fixture();
            let paths = &mut s.pages[0].paths;
            match n {
                0 => {
                    paths.pop();
                }
                1 => paths.push(paths[2].clone()),
                2 => paths.push(paths[0].clone()),
                3 => p.links[0].events.reverse(),
                4 => g.staff = 2,
                5 => g.pitched_ordinals[1] = 1,
                6 => paths[0].stroke_sp = Some(f64::NAN),
                _ => s.layout.anchors[0].system = 1,
            }
            assert!(geometry(&p, &s, &roots(&p).unwrap(), &g).is_none());
        }
    }
    #[test]
    fn single_and_layout() {
        let (mut p, mut s, mut g) = fixture();
        let old = s.clone();
        p.links.clear();
        g.pitched_ordinals.truncate(1);
        g.beamed = false;
        s.pages[0].paths[0].link = None;
        assert_eq!(
            geometry(&p, &s, &roots(&p).unwrap(), &g),
            Some(vec![(7, true)])
        );
        assert!(same_layout(&s, &old));
        s.layout.systems[0].bars.push(42);
        assert!(!same_layout(&s, &old));
        s.layout.systems[0].bars.pop();
        s.pages.push(Page { paths: vec![] });
        assert!(!same_layout(&s, &old));
    }
    #[test]
    fn shifted_ranges_preserve_original_forward() {
        let a = "<measure><note><stem>down</stem></note><forward><duration>2</duration></forward></measure>";
        let b = a.replace("down", "up");
        let shifts = spans(a, &b).unwrap();
        let k = (b.find("<forward>").unwrap(), b.find("</measure>").unwrap());
        assert_eq!(shifts[&k].start, k.0 + 2);
        assert!(spans(a, &b.replace(">2<", ">3<")).is_none());
    }

    #[test]
    fn exact_master_plan_snapshot_and_geometry() {
        let (_, _, g) = fixture();
        let score = H3ScorePlan {
            before: "a".into(),
            after: "b".into(),
            groups: vec![g],
        };
        use etuschlopf::vertrag::{Layout, Page, Scene};
        let scene = Scene {
            layout: Layout { systems: vec![], anchors: vec![] },
            pages: vec![Page {paths: vec![]}],
        };
        let receipt = SceneMatch {
            score: score.clone(),
            snapshot: vec![2],
            scene: scene.clone().into(),
        };
        for i in 0..2 {
            let mut other = score.clone();
            assert!(receipt.matches(&other, "b", &[2], &scene));
            if i == 0 {
                other.before = "c".into()
            } else {
                other.groups[0].staff = 2
            }
            assert!(!receipt.matches(&other, "b", &[2], &scene));
        }
        assert!(!receipt.matches(&score, "c", &[2], &scene));
        assert!(!receipt.matches(&score, "b", &[3], &scene));
        let mut other = scene;
        other.pages.clear();
        assert!(!receipt.matches(&score, "b", &[2], &other));
    }
}
