//! Move a complete row of short rests one space inward on the finished page.
//! The staff lines alone are transparent. All other ink, including strokes
//! from adjacent systems, is measured after beaming, ties and pagination.
use super::*;

const CLEARANCE: f64 = 0.5;
fn clear(a: Bounds, b: Bounds, sustained: bool) -> bool {
    // At exactly the minimum clearance only a tied continuation has no
    // competing attack. Do not let floating-point noise decide a boundary.
    let gap = (a.left - b.right)
        .max(b.left - a.right)
        .max(a.top - b.bottom)
        .max(b.top - a.bottom);
    gap > CLEARANCE + 1e-8 || (sustained && gap >= CLEARANCE - 1e-8)
}
fn shifted(mut b: Bounds, dy: f64) -> Bounds {
    b.top += dy;
    b.bottom += dy;
    b
}
fn inside(b: Bounds, mid: f64) -> bool {
    // Include the outer edge of the two 0.1-space staff strokes.
    b.top >= mid - 2.05 && b.bottom <= mid + 2.05
}
fn background(path: &Path, sys: &System, mid: f64) -> bool {
    (-2..=2).any(|line| {
        let y = mid + f64::from(line);
        z6::staff_line(
            path,
            Point {
                x: sys.bounds.left + 0.05,
                y,
            },
            Point {
                x: sys.bounds.right - 0.05,
                y,
            },
        )
    })
}

fn musical(ev: &Evidence<'_>, row: &[&Event], r: &Event, side: f64) -> bool {
    let xml = |e: &Event, tag: &str| {
        e.print_note
            .and_then(|i| ev.notes.get(i))
            .and_then(|n| n.children().find(|x| x.has_tag_name(tag)))
            .and_then(|n| n.text())
    };
    if !ev.plain(r)
        || ev.blocked.contains(&r.id)
        || !matches!(xml(r, "type"), Some("eighth" | "16th"))
    {
        return false;
    }
    let stem = |e: &Event, sign: f64| {
        e.chord.is_some() || xml(e, "stem") == Some(if sign > 0. { "down" } else { "up" })
    };
    let height = |e: &Event| ev.anchors[&e.id].point.y * side;
    let mut near = f64::INFINITY;
    let mut far = f64::NEG_INFINITY;
    let mut voice = None;
    let mut spans = vec![];
    for &e in row {
        if e.voice == r.voice {
            if e.kind != EventKind::Rest && (e.at == r.end || e.end == r.at) {
                if !stem(e, side) {
                    return false;
                }
                near = near.min(height(e));
            }
        } else if before(e.at, r.end) && before(r.at, e.end) {
            if e.kind == EventKind::Rest || !stem(e, -side) || voice.is_some_and(|v| v != &e.voice)
            {
                return false;
            }
            voice = Some(&e.voice);
            far = far.max(height(e));
            spans.push((e.at, e.end));
        }
    }
    if !near.is_finite() || far >= near || height(r) - far < 2. - 1e-8 {
        return false;
    }
    spans.sort_by(|a, b| {
        (i128::from(a.0.num) * i128::from(b.0.den))
            .cmp(&(i128::from(b.0.num) * i128::from(a.0.den)))
    });
    let mut end = r.at;
    for (a, b) in spans {
        if before(end, a) {
            return false;
        }
        if before(end, b) {
            end = b;
        }
    }
    !before(end, r.end)
}

type Index = (usize, usize);
struct Move {
    id: Id,
    index: Index,
    dy: f64,
    target: Bounds,
}
fn select(p: &Plan, s: &Scene, hidden: &Set<Id>) -> Result<Vec<Move>> {
    let doc = document(&p.print_xml)?;
    let ev = Evidence {
        anchors: s.layout.anchors.iter().map(|a| (a.event, a)).collect(),
        notes: doc
            .descendants()
            .filter(|n| n.has_tag_name("note"))
            .collect(),
        blocked: p
            .links
            .iter()
            .flat_map(|l| l.events.iter().copied())
            .collect(),
        beams: vec![],
    };
    let mut rows: Map<_, Vec<_>> = Map::new();
    let mut rests = Set::new();
    for e in p.events.iter().filter(|e| {
        e.visible
            && e.grace.is_none()
            && before(e.at, e.end)
            && matches!(e.kind, EventKind::Rest | EventKind::Head { .. })
            && ev.anchors.contains_key(&e.id)
    }) {
        rows.entry((e.bar, e.staff)).or_default().push(e);
        if e.kind == EventKind::Rest && !hidden.contains(&e.id) {
            rests.insert(e.id);
        }
    }
    let tied: Set<_> = p
        .links
        .iter()
        .filter(|l| l.kind == LinkKind::Tie)
        .flat_map(|l| l.events.iter().skip(1).copied())
        .collect();
    let private = removable(s, &rests);
    let mut indices = Map::new();
    let mut boxes = vec![];
    for (page, q) in s.pages.iter().enumerate() {
        let mut ink = vec![];
        for (i, path) in q.paths.iter().enumerate() {
            if let [id] = path.owners.as_slice()
                && private.contains(id)
            {
                indices.insert(*id, (page, i));
            }
            ink.push(z6::path_bounds(path).context("Pausenlage: Kontur")?);
        }
        boxes.push(ink);
    }
    let mut selected = vec![];
    for row in rows.values() {
        let mut groups: Map<_, Vec<_>> = Map::new();
        for &r in row.iter().filter(|r| rests.contains(&r.id)) {
            let a = ev.anchors[&r.id];
            let sys = &s.layout.systems[a.system];
            let mid = sys.staff_mid_y[usize::from(r.staff) - 1];
            let y = a.point.y - mid;
            if (y.abs() - 2.).abs() < 1e-8 {
                groups
                    .entry((&r.voice, y > 0.))
                    .or_default()
                    .push((r, sys, mid));
            }
        }
        for ((_, lower), group) in groups {
            let side = if lower { 1. } else { -1. };
            let batch = group
                .into_iter()
                .map(|(r, sys, mid)| {
                    let &(page, i) = indices.get(&r.id)?;
                    let target = shifted(boxes[page][i], -side);
                    if page != sys.page || !inside(target, mid) || !musical(&ev, row, r, side) {
                        return None;
                    }
                    if boxes[page].iter().enumerate().any(|(j, &b)| {
                        j != i
                            && !clear(target, b, matches!(s.pages[page].paths[j].owners.as_slice(), [id] if tied.contains(id)))
                            && !background(&s.pages[page].paths[j], sys, mid)
                    }) {
                        return None;
                    }
                    Some(Move {
                        id: r.id,
                        index: (page, i),
                        dy: -side,
                        target,
                    })
                })
                .collect::<Option<Vec<_>>>();
            if let Some(batch) = batch {
                selected.extend(batch);
            }
        }
    }
    // A pair of independently clear destinations can still meet each other.
    if selected.iter().enumerate().any(|(i, a)| {
        selected[..i]
            .iter()
            .any(|b| a.index.0 == b.index.0 && !clear(a.target, b.target, false))
    }) {
        return Ok(vec![]);
    }
    Ok(selected)
}
pub(super) fn apply(p: &Plan, q: &mut Prepared, hidden: &Set<Id>) -> Result<usize> {
    let moves = select(p, q.scene(), hidden)?;
    if moves.is_empty() {
        return Ok(0);
    }
    let mut s = q.scene().clone();
    let mut delta = Map::new();
    for m in &moves {
        let (page, i) = m.index;
        let path = &mut s.pages[page].paths[i];
        ensure!(
            path.owners == [m.id] && delta.insert(m.id, m.dy).is_none(),
            "Pausenlage: Zuordnung"
        );
        crate::z3::translate(path, Point { x: 0., y: m.dy }).map_err(error)?;
        ensure!(z6::path_bounds(path) == Some(m.target), "Pausenlage: Ziel");
    }
    for a in &mut s.layout.anchors {
        if let Some(dy) = delta.remove(&a.event) {
            a.point.y += dy;
        }
    }
    ensure!(delta.is_empty(), "Pausenlage: fehlender Anker");
    q.snapshot = z6::snapshot(p, &s, q.style());
    q.scene = s.into();
    Ok(moves.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn time(n: i64) -> Time {
        Time::new(n, 4).unwrap()
    }
    fn glyph(id: Id, x: f64, y: f64) -> Path {
        Path {
            owners: vec![id],
            link: None,
            commands: vec![
                Command::Move(Point { x, y: y - 0.4 }),
                Command::Line(Point {
                    x: x + 0.6,
                    y: y + 0.4,
                }),
                Command::Line(Point { x, y: y + 0.4 }),
                Command::Close,
            ],
            rgb: [0; 3],
            fill: true,
            stroke_sp: None,
        }
    }
    fn sample(side: f64) -> (Plan, Scene) {
        let mut xml = String::from("<score>");
        let mut anchors = vec![];
        let mut events = vec![];
        let mut paths = vec![];
        // Two separate rests of the same voice alongside one sustained note.
        for (i, (voice, a, b, x, offset, rest)) in [
            ("counter", 0, 4, 5., -2., false),
            ("own", 0, 1, 6., 2., true),
            ("own", 1, 2, 9., 1., false),
            ("own", 2, 3, 12., 2., true),
            ("own", 3, 4, 15., 1., false),
        ]
        .into_iter()
        .enumerate()
        {
            let id = i as Id + 1;
            let y = 10. + side * offset;
            let kind = if rest {
                xml.push_str("<note><rest/><type>16th</type></note>");
                EventKind::Rest
            } else {
                let stem = if side * offset > 0. { "down" } else { "up" };
                xml.push_str(&format!("<note><pitch/><stem>{stem}</stem></note>"));
                EventKind::Head {
                    midi: 60,
                    written: "C4".into(),
                }
            };
            events.push(Event {
                id,
                heads: vec![],
                bar: 1,
                staff: 1,
                voice: voice.into(),
                at: time(a),
                end: time(b),
                kind,
                print_note: Some(i),
                visible: true,
                grace: None,
                chord: None,
            });
            anchors.push(Anchor {
                event: id,
                system: 0,
                point: Point { x, y },
            });
            paths.push(glyph(id, x, y));
        }
        xml.push_str("</score>");
        let plan = Plan {
            shared_stems: Default::default(),
            source: vec![],
            bindings: vec![],
            measures: vec![Bar {
                id: 1,
                start: time(0),
                end: time(4),
            }],
            events,
            links: vec![],
            warnings: vec![],
            master_xml: xml.clone(),
            print_xml: xml,
        };
        let system = System {
            id: 0,
            page: 0,
            bars: vec![1],
            bounds: Bounds {
                left: 0.,
                right: 20.,
                top: 0.,
                bottom: 20.,
            },
            staff_mid_y: vec![10.],
        };
        (
            plan,
            Scene {
                layout: Layout {
                    systems: vec![system],
                    anchors,
                },
                pages: vec![Page { paths }],
            },
        )
    }
    fn blocked(f: impl FnOnce(&mut Plan, &mut Scene)) {
        let (mut p, mut s) = sample(-1.);
        f(&mut p, &mut s);
        assert!(select(&p, &s, &Set::new()).unwrap().is_empty())
    }
    #[test]
    fn both_sides_keep_their_voice_and_move_as_one_row() {
        for sign in [1., -1.] {
            let (mut p, s) = sample(sign);
            p.print_xml = p.print_xml.replacen("16th", "eighth", 1);
            let moves = select(&p, &s, &Set::new()).unwrap();
            assert_eq!(
                moves.iter().map(|m| (m.id, m.dy)).collect::<Vec<_>>(),
                [(2, -sign), (4, -sign)]
            );
        }
    }
    #[test]
    fn one_blocked_destination_preserves_the_whole_row() {
        blocked(|_, s| s.pages[0].paths.push(glyph(3, 12., 9.)));
        blocked(|_, s| s.pages[0].paths[1].owners.push(3));
        blocked(|_, s| s.pages[0].paths.push(glyph(2, 7., 8.)));
    }
    #[test]
    fn keep_crossings_gaps_and_unproven_stems() {
        blocked(|_, s| s.layout.anchors[2].point.y = 13.);
        blocked(|p, _| p.events[0].end = time(2));
        blocked(|p, _| p.print_xml = p.print_xml.replace("down", "up"));
        blocked(|p, _| p.events[0].kind = EventKind::Rest);
        blocked(|p, _| {
            p.events[4].voice = "third".into();
            p.events[4].at = time(2);
        });
    }
    #[test]
    fn dotted_linked_and_long_rests_stay() {
        blocked(|p, _| p.print_xml = p.print_xml.replacen("<rest/>", "<rest/><dot/>", 1));
        blocked(|p, _| p.print_xml = p.print_xml.replacen("16th", "quarter", 1));
        blocked(|p, _| {
            p.links.push(Link {
                id: 12,
                events: vec![2, 3],
                kind: LinkKind::Tuplet(3, 2),
            })
        });
    }
    #[test]
    fn exact_half_space_requires_a_continuation() {
        let a = Bounds {
            left: 0.,
            right: 1.,
            top: 1.,
            bottom: 2.,
        };
        let b = shifted(a, 1.5);
        assert!(clear(a, b, true));
        assert!(!clear(a, b, false));
        assert!(!clear(a, shifted(b, -0.01), true));
        assert!(clear(a, shifted(b, 0.01), false));
    }
}
