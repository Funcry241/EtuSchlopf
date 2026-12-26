//! Terminal engraving adjustment. Only a private downward flag, its stem and
//! head can move. The opposite chord, the columns and all links stay fixed.
use super::*;

const LIMIT: f64 = 5.;
const STEP: f64 = 0.125;
const MIN_GAIN: f64 = 0.25;
const AIR: f64 = crate::z2::AIR + 0.01;

struct Shape {
    bounds: Bounds,
    strips: Vec<Bounds>,
}
fn shape(path: &Path) -> Outcome<Shape> {
    let (bounds, strips) = cover(path)?;
    Ok(Shape { bounds, strips })
}

// First contact on a continuous rightward sweep. Each pair of horizontal
// slices gives one open forbidden interval. Never jump across an obstacle.
fn travel(a: &Shape, b: &Shape, pad: f64, mut dx: f64) -> f64 {
    if a.bounds.right + dx + pad < b.bounds.left
        || a.bounds.left > b.bounds.right + pad
        || a.bounds.top > b.bounds.bottom + pad
        || a.bounds.bottom + pad < b.bounds.top
    {
        return dx;
    }
    for l in &a.strips {
        for r in &b.strips {
            let dy = (l.top - r.bottom).max(r.top - l.bottom).max(0.);
            if dy >= pad {
                continue;
            }
            let air = (pad * pad - dy * dy).sqrt();
            if r.right + air > l.left {
                dx = dx.min(r.left - l.right - air);
            }
        }
    }
    dx.max(0.)
}
fn stem(p: &Path) -> Option<(Point, Point)> {
    match p.commands.as_slice() {
        [Command::Move(a), Command::Line(b)] if a.x == b.x && p.stroke_sp == Some(0.12) => {
            Some((*a, *b))
        }
        _ => None,
    }
}
fn background(p: &Path, sys: &System, mid: f64) -> bool {
    (-2..=2).any(|line| {
        let y = mid + f64::from(line);
        crate::z6::staff_line(
            p,
            point(sys.bounds.left + 0.05, y),
            point(sys.bounds.right - 0.05, y),
        )
    })
}

struct Target {
    index: [usize; 3],
    paths: [Path; 3],
    dx: f64,
}

fn adjust(
    page: &Page,
    sys: &System,
    mid: f64,
    id: Id,
    other: &Set<Id>,
    gap_sp: f64,
    span: f64,
) -> Outcome<Option<Target>> {
    let mut own = vec![];
    let mut heads = Map::new();
    for (j, p) in page.paths.iter().enumerate() {
        if p.owners == [id] {
            own.push(j);
        }
        if let [h] = p.owners.as_slice()
            && other.contains(h)
            && p.fill
            && p.link.is_none()
        {
            heads.entry(*h).or_insert(j);
        }
    }
    let &[h, s, f] = own.as_slice() else {
        return Ok(None);
    };
    let paths = [h, s, f].map(|j| &page.paths[j]);
    if heads.len() != other.len()
        || paths.iter().any(|q| q.link.is_some())
        || !paths[0].fill
        || !paths[2].fill
        || paths[0].stroke_sp.is_some()
        || paths[2].stroke_sp.is_some()
    {
        return Ok(None);
    }
    let Some((base, tip)) = stem(paths[1]) else {
        return Ok(None);
    };
    let head = shape(paths[0])?;
    if tip.y <= base.y
        || span <= head.bounds.right - head.bounds.left
        || !contains(head.bounds, base)
    {
        return Ok(None);
    }
    let mut fixed = vec![];
    let mut up = false;
    for (j, path) in page.paths.iter().enumerate() {
        if own.contains(&j) || background(path, sys, mid) {
            continue;
        }
        let b = crate::z6::path_bounds(path).ok_or_else(|| bad("Kopfversatz: Kontur"))?;
        if b.right + gap_sp < head.bounds.left
            || b.left > head.bounds.right + span + gap_sp
            || b.bottom + gap_sp < head.bounds.top
            || b.top > base.y + LIMIT + 1. + gap_sp
        {
            continue;
        }
        let chord_head = heads.values().any(|i| *i == j);
        let chord_stem = matches!(path.owners.as_slice(),[n] if other.contains(n))
            && stem(path).is_some_and(|(a, b)| b.y < a.y);
        up |= chord_stem;
        fixed.push((shape(path)?, chord_head, chord_stem));
    }
    if !up {
        return Ok(None);
    }
    let mut best = None;
    let mut gain = 0.;
    let mut extra = 0.;
    while tip.y - base.y + 0.12 + extra <= LIMIT {
        let [mut body, mut shaft, mut flag] = paths.map(Clone::clone);
        let Command::Line(end) = &mut shaft.commands[1] else {
            unreachable!()
        };
        end.y += extra;
        translate(&mut flag, point(0., extra))?;
        let end = *end;
        let line = shape(&shaft)?;
        let tail = shape(&flag)?;
        if gap(tail.bounds, rect(&[end], 0.06)) > 0. {
            return Ok(None);
        }
        let mut dx = span;
        for (obstacle, is_head, is_stem) in &fixed {
            if *is_head {
                if !crate::z2::heads_clear(head.bounds, obstacle.bounds) {
                    dx = 0.;
                    break;
                }
                if head.bounds.top < obstacle.bounds.bottom - 1e-9
                    && head.bounds.bottom > obstacle.bounds.top + 1e-9
                {
                    dx = dx.min(obstacle.bounds.left - head.bounds.right);
                }
            } else {
                dx = travel(&head, obstacle, if *is_stem { AIR } else { gap_sp }, dx);
            }
            dx = travel(&line, obstacle, if *is_head { AIR } else { gap_sp }, dx);
            dx = travel(
                &tail,
                obstacle,
                if *is_head || *is_stem { AIR } else { gap_sp },
                dx,
            );
            if dx < MIN_GAIN {
                break;
            }
        }
        // Round the remaining displacement outwards, never into another mark.
        dx = span - ((span - dx) * 100. - 1e-8).ceil() / 100.;
        if dx >= MIN_GAIN && dx > gain + 1e-8 && (extra == 0. || dx > extra / 2.) {
            for path in [&mut body, &mut shaft, &mut flag] {
                translate(path, point(dx, 0.))?;
            }
            let moved = [body, shaft, flag];
            let after = [shape(&moved[0])?, shape(&moved[1])?, shape(&moved[2])?];
            let ok = fixed.iter().all(|(item, is_head, is_stem)| {
                after.iter().enumerate().all(|(i, a)| {
                    if i == 0 && *is_head {
                        return crate::z2::heads_clear(a.bounds, item.bounds);
                    }
                    let pad = if (*is_head && i != 0) || (*is_stem && i != 1) {
                        crate::z2::AIR
                    } else {
                        gap_sp
                    };
                    a.strips
                        .iter()
                        .all(|x| item.strips.iter().all(|y| gap(*x, *y) >= pad - 1e-7))
                })
            });
            if ok {
                best = Some(Target {
                    index: [h, s, f],
                    paths: moved,
                    dx,
                });
                gain = dx;
            }
        }
        extra += STEP;
    }
    Ok(best)
}

fn eighth(a: Time, b: Time) -> bool {
    let Some(n) =
        (i128::from(b.num) * i128::from(a.den)).checked_sub(i128::from(a.num) * i128::from(b.den))
    else {
        return false;
    };
    n > 0 && (n as u128) * 2 == u128::from(a.den) * u128::from(b.den)
}
pub(crate) fn compact_attacks(plan: &Plan, scene: &mut Scene, gap_sp: f64) -> Outcome<usize> {
    let mut groups = Map::<_, Vec<_>>::new();
    for e in plan
        .events
        .iter()
        .filter(|e| e.visible && e.grace.is_none() && matches!(e.kind, EventKind::Head { .. }))
    {
        groups
            .entry((e.bar, e.staff, e.at.num, e.at.den))
            .or_default()
            .push(e);
    }
    let anchored: Map<_, _> = scene
        .layout
        .anchors
        .iter()
        .enumerate()
        .map(|(i, a)| (a.event, i))
        .collect();
    let linked: Set<_> = plan
        .links
        .iter()
        .flat_map(|l| l.events.iter().copied())
        .collect();
    let beamed: Set<_> = plan
        .links
        .iter()
        .filter(|l| l.kind == LinkKind::Beam(1))
        .flat_map(|l| l.events.iter().copied())
        .collect();
    let mut count = 0;
    for g in groups.values().filter(|g| g.len() >= 3) {
        let roots: Vec<_> = g.iter().filter(|e| e.chord.is_none()).collect();
        if roots.len() != 2 {
            continue;
        }
        let (e, b) = if beamed.contains(&roots[0].id) {
            (roots[1], roots[0])
        } else {
            (roots[0], roots[1])
        };
        if linked.contains(&e.id)
            || !beamed.contains(&b.id)
            || e.voice == b.voice
            || g.iter()
                .any(|q| q.chord.is_some_and(|root| root != b.id) || !anchored.contains_key(&q.id))
            || !eighth(e.at, e.end)
        {
            continue;
        }
        let idx = anchored[&e.id];
        let a = scene.layout.anchors[idx];
        let at = |q: &Event| scene.layout.anchors[anchored[&q.id]];
        let x = at(b).point.x;
        if x <= a.point.x
            || !g.iter().any(|q| at(q).point.y < a.point.y)
            || !g.iter().any(|q| at(q).point.y > a.point.y)
            || g.iter()
                .any(|q| at(q).system != a.system || q.id != e.id && at(q).point.x != x)
        {
            continue;
        }
        let sys = &scene.layout.systems[a.system];
        let page = &mut scene.pages[sys.page];
        let other = g.iter().filter(|q| q.id != e.id).map(|q| q.id).collect();
        if let Some(t) = adjust(
            page,
            sys,
            sys.staff_mid_y[usize::from(e.staff) - 1],
            e.id,
            &other,
            gap_sp,
            x - a.point.x,
        )? {
            for (j, p) in t.index.into_iter().zip(t.paths) {
                page.paths[j] = p;
            }
            scene.layout.anchors[idx].point.x += t.dx;
            count += 1;
        }
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t(n: i64) -> Time {
        Time::new(n, 4).unwrap()
    }
    fn slab(id: Id, x: f64, y: f64, w: f64, h: f64) -> Path {
        Path {
            owners: vec![id],
            link: None,
            commands: vec![
                Command::Move(point(x, y)),
                Command::Line(point(x + w, y)),
                Command::Line(point(x + w, y + h)),
                Command::Line(point(x, y + h)),
                Command::Close,
            ],
            rgb: [0; 3],
            fill: true,
            stroke_sp: None,
        }
    }
    fn shaft(id: Id, x: f64, y: f64, z: f64) -> Path {
        Path {
            owners: vec![id],
            link: None,
            commands: vec![Command::Move(point(x, y)), Command::Line(point(x, z))],
            rgb: [0; 3],
            fill: false,
            stroke_sp: Some(0.12),
        }
    }
    fn sample() -> (Plan, Scene) {
        let mut events = vec![];
        let mut anchors = vec![];
        for (i, (x, y)) in [(10., 20.), (11.5, 17.5), (11.5, 21.)]
            .into_iter()
            .enumerate()
        {
            let id = i as Id + 1;
            events.push(Event {
                id,
                heads: vec![id],
                bar: 91,
                staff: 1,
                voice: if i == 0 { "solo" } else { "chord" }.into(),
                at: t(4),
                end: t(6),
                kind: EventKind::Head {
                    midi: 60,
                    written: "C4".into(),
                },
                print_note: Some(i),
                visible: true,
                grace: None,
                chord: (i == 2).then_some(2),
            });
            anchors.push(Anchor {
                event: id,
                system: 0,
                point: point(x, y),
            });
        }
        let plan = Plan {
            shared_stems: Default::default(),
            source: vec![],
            bindings: vec![],
            measures: vec![Bar {
                id: 91,
                start: t(0),
                end: t(8),
            }],
            events,
            links: vec![Link {
                id: 10,
                kind: LinkKind::Beam(1),
                events: vec![2, 4],
            }],
            warnings: vec![],
            master_xml: String::new(),
            print_xml: String::new(),
        };
        let paths = vec![
            slab(1, 10., 19.5, 1.18, 1.),
            shaft(1, 10.06, 20.15, 23.5),
            slab(1, 10., 20.4, 1.22, 3.2),
            slab(2, 11.5, 17., 1.18, 1.),
            shaft(2, 12.62, 20.85, 14.),
            slab(3, 11.5, 20.5, 1.18, 1.),
        ];
        let sys = System {
            id: 0,
            page: 0,
            bars: vec![91],
            bounds: Bounds {
                left: 1.,
                right: 100.,
                top: 5.,
                bottom: 40.,
            },
            staff_mid_y: vec![20.],
        };
        (
            plan,
            Scene {
                layout: Layout {
                    systems: vec![sys],
                    anchors,
                },
                pages: vec![Page { paths }],
            },
        )
    }
    fn stays(edit: impl FnOnce(&mut Plan, &mut Scene)) {
        let (mut p, mut s) = sample();
        edit(&mut p, &mut s);
        let old = s.clone();
        assert_eq!(compact_attacks(&p, &mut s, 0.5).unwrap(), 0);
        assert_eq!(s, old);
    }
    #[test]
    fn shorter_of_equally_good_stems_keeps_its_foot_and_flag() {
        let (p, mut s) = sample();
        let old = s.clone();
        assert_eq!(compact_attacks(&p, &mut s, 0.5).unwrap(), 1);
        assert_eq!(s.layout.anchors[1..], old.layout.anchors[1..]);
        assert_eq!(s.pages[0].paths[3..], old.pages[0].paths[3..]);
        let (start, end) = stem(&s.pages[0].paths[1]).unwrap();
        assert_eq!(start.y, 20.15);
        assert_eq!(end.y, 23.5 + 1.375);
        assert!(end.y - start.y + 0.12 <= LIMIT);
        assert!(contains(shape(&s.pages[0].paths[2]).unwrap().bounds, end));
        assert_eq!(s.layout.anchors[0].point.y, 20.);
        let once = s.clone();
        assert_eq!(compact_attacks(&p, &mut s, 0.5).unwrap(), 0);
        assert_eq!(s, once);
    }
    #[test]
    fn clear_flag_keeps_the_normal_length() {
        let (p, mut s) = sample();
        s.pages[0].paths[2] = slab(1, 10., 20.4, 0.12, 3.2);
        assert_eq!(compact_attacks(&p, &mut s, 0.5).unwrap(), 1);
        assert_eq!(stem(&s.pages[0].paths[1]).unwrap().1.y, 23.5);
    }
    #[test]
    fn ties_beams_extra_signs_and_wrong_duration_protect_the_note() {
        for kind in [LinkKind::Tie, LinkKind::Beam(1), LinkKind::Slur] {
            stays(|p, _| {
                p.links.push(Link {
                    id: 11,
                    kind,
                    events: vec![1, 4],
                })
            });
        }
        stays(|_, s| s.pages[0].paths.push(slab(1, 8., 19., 1., 2.)));
        stays(|p, _| p.events[0].end = t(5));
        stays(|p, _| p.links.clear());
        stays(|p, _| p.events[1].voice = "solo".into());
    }
    #[test]
    fn no_crossing_a_foreign_mark_or_exceeding_the_stem_budget() {
        stays(|_, s| s.pages[0].paths.push(slab(99, 10.8, 24.2, 2., 0.4)));
        stays(|_, s| s.pages[0].paths[1] = shaft(1, 10.06, 20.15, 24.99));
        stays(|_, s| s.pages[0].paths[2] = slab(1, 10., 20.4, 1.22, 2.1));
        stays(|_, s| s.pages[0].paths[5] = slab(3, 11.5, 20.3, 1.18, 1.));
    }
    #[test]
    fn exact_rational_duration_even_near_numeric_limits() {
        assert!(eighth(t(5), t(7)));
        assert!(!eighth(t(5), t(6)));
        assert!(!eighth(
            Time {
                num: i64::MIN,
                den: u64::MAX
            },
            Time {
                num: i64::MAX,
                den: u64::MAX
            }
        ));
    }
}
