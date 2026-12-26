//! Slope of each complete beam after the horizontal positions are final.
//! A beam turns about the tip above its extreme outer note and only towards
//! its own heads. Everything it covers lies inside the band already reserved
//! for the level beam, so rows, breaks and pages cannot change. Each group
//! is solved in one step against the level position of all others.
use super::*;

const HALF: f64 = 0.25;
const LEVEL: f64 = 0.75;
/// The band of an opening value runs into the stroke of the next stem.
const LAP: f64 = 0.05;
/// Steps of a quarter space, from the outer interval and from the span.
fn wanted(steps: f64, span: f64, remote: bool) -> f64 {
    let wide = [3., 5., 7.5, 10., 15., 20.]
        .iter()
        .filter(|w| span >= **w)
        .count() as f64
        + 1.;
    let most = if remote { steps.min(2.) } else { steps.min(7.) };
    most.min(wide) / 4.
}

struct Group {
    /// The first one may be a held head which opens the figure.
    ids: Vec<Id>,
    opening: Option<crate::z1::Opening>,
    system: usize,
    staff: u8,
    out: f64,
    /// horizontal tips and the common outward height
    x: Vec<f64>,
    axis: f64,
    depth: f64,
    /// outermost and innermost head on each stem, as outward heights
    near: Vec<f64>,
    far: f64,
}
impl Group {
    fn inner(&self) -> f64 {
        self.axis - HALF - LEVEL * (self.depth - 1.)
    }
}
/// Box in page coordinates.
fn cover(p: &Path, a: Point) -> Option<Bounds> {
    let mut b: Option<Bounds> = None;
    for c in &p.commands {
        let points = match c {
            Command::Move(q) | Command::Line(q) => vec![*q],
            Command::Cubic(q, r, s) => vec![*q, *r, *s],
            Command::Close => vec![],
        };
        for q in points {
            let (x, y) = (q.x + a.x, q.y + a.y);
            b = Some(b.map_or(Bounds { left: x, right: x, top: y, bottom: y }, |b| Bounds {
                left: b.left.min(x),
                right: b.right.max(x),
                top: b.top.min(y),
                bottom: b.bottom.max(y),
            }));
        }
    }
    let r = p.stroke_sp.unwrap_or(0.) / 2.;
    b.map(|b| Bounds { left: b.left - r, right: b.right + r, top: b.top - r, bottom: b.bottom + r })
}

/// Largest drop at the far end which keeps the line through (0, 0) above
/// all points (distance from the pivot, permitted drop at that distance).
fn drop_limit(span: f64, points: &[(f64, f64)]) -> f64 {
    points
        .iter()
        .filter(|p| p.0 > 0.)
        .map(|p| p.1.max(0.) * span / p.0)
        .fold(f64::INFINITY, f64::min)
}

pub(crate) fn apply(plan: &Plan, style: &Style, l: &Layout, metrics: &mut Metrics) -> Outcome<()> {
    let events: Map<_, _> = plan.events.iter().map(|e| (e.id, e)).collect();
    let anchors: Map<_, _> = l.anchors.iter().map(|a| (a.event, a)).collect();
    let anchor = |id: &Id| anchors.get(id).copied().ok_or_else(|| bad("beam anchor"));
    let mut chords: Map<Id, Vec<Id>> = Map::new();
    for e in &plan.events {
        chords.entry(e.chord.unwrap_or(e.id)).or_default().push(e.id);
    }
    let mut boxes: Map<usize, Vec<(Option<Id>, Id, Bounds)>> = Map::new();
    for m in &metrics.signs {
        if let Some(a) = anchors.get(&m.event) {
            let row = boxes.entry(a.system).or_default();
            row.extend(m.ink.iter().filter_map(|p| Some((p.link, m.event, cover(p, a.point)?))));
        }
    }
    let mut openings = Map::new();
    for &id in &plan.shared_stems.2 {
        let o = crate::z1::opening(plan, id, None).ok_or_else(|| bad("double stem without proof"))?;
        if openings.insert(o.beam, (id, o)).is_some() {
            return Err(bad("two openings of one beam"));
        }
    }
    let mut groups = Vec::new();
    {
        let signs: Map<_, _> = metrics.signs.iter().map(|m| (m.event, m)).collect();
        for beam in plan.links.iter().filter(|k| k.kind == LinkKind::Beam(1)) {
            let mut g = Group {
                ids: beam.events.clone(),
                opening: None,
                system: anchor(&beam.events[0])?.system,
                staff: events[&beam.events[0]].staff,
                out: 0.,
                x: vec![],
                axis: f64::NAN,
                depth: 1.,
                near: vec![],
                far: f64::INFINITY,
            };
            let mid = l.systems[g.system].staff_mid_y[usize::from(g.staff - 1)];
            let mut level = true;
            for id in &beam.events {
                let a = anchor(id)?;
                let tip = signs.get(id).ok_or_else(|| bad("beam sign"))?.ink.iter().find_map(|p| match p.commands.as_slice() {
                    [Command::Move(b), Command::Line(t)] if p.link == Some(beam.id) => Some((*b, *t)),
                    _ => None,
                });
                let (base, tip) = tip.ok_or_else(|| bad("beam stem"))?;
                g.out = (tip.y - base.y).signum();
                let h = g.out * (a.point.y + tip.y - mid);
                if g.x.is_empty() {
                    g.axis = h;
                }
                level &= a.system == g.system
                    && events[id].grace.is_none()
                    && events[id].staff == g.staff
                    && (h - g.axis).abs() < 1e-9;
                g.x.push(a.point.x + tip.x);
                let mut near = f64::NEG_INFINITY;
                for e in &chords[id] {
                    let h = g.out * (anchor(e)?.point.y - mid);
                    near = near.max(h);
                    g.far = g.far.min(h);
                }
                g.near.push(near);
            }
            if let Some((id, o)) = openings.remove(&beam.id) {
                let a = anchor(&id)?;
                let tip = signs.get(&id).and_then(|m| second(m)).ok_or_else(|| bad("second stem"))?;
                let h = g.out * (a.point.y - mid);
                level &= a.system == g.system && (g.out * (a.point.y + tip.y - mid) - g.axis).abs() < 1e-9;
                if !level {
                    return Err(bad("second stem off the beam"));
                }
                g.ids.insert(0, id);
                g.x.insert(0, a.point.x + tip.x);
                g.near.insert(0, h);
                g.far = g.far.min(h);
                g.depth = g.depth.max(f64::from(o.levels));
                g.opening = Some(o);
            }
            for k in &plan.links {
                if !k.events.first().is_some_and(|id| beam.events.contains(id)) {
                    continue;
                }
                let n = match &k.kind {
                    LinkKind::Beam(n) => Some(*n),
                    LinkKind::Other(s) => s.strip_prefix("hook:").and_then(|s| s.split(':').next()?.parse().ok()),
                    _ => None,
                };
                g.depth = g.depth.max(f64::from(n.unwrap_or(1)));
            }
            groups.push((beam.id, level, g));
        }
    }
    if !openings.is_empty() {
        return Err(bad("double stem without beam"));
    }
    let mut edits = Vec::new();
    let mut drops = Map::new();
    for (link, level, g) in &groups {
        let n = g.x.len() - 1;
        let (first, last) = (g.near[0], g.near[n]);
        if !level || first == last {
            continue;
        }
        let pivot = if last > first { n } else { 0 };
        let span = g.x[n] - g.x[0];
        let remote = g.near.iter().all(|h| *h < -3.);
        let want = wanted((last - first).abs() * 2., span, remote);
        let gap = style.gap_sp;
        let mid = l.systems[g.system].staff_mid_y[usize::from(g.staff - 1)];
        // Every stem keeps the length which its own chord would demand.
        let peak = g.near.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let length = (3.25 + LEVEL * (g.depth - 2.).max(0.)).min(g.axis - peak);
        let mut points = g
            .x
            .iter()
            .zip(&g.near)
            .map(|(x, h)| ((x - g.x[pivot]).abs(), g.axis - h - length))
            .collect::<Vec<_>>();
        let mut place = |b: Bounds| {
            let (lo, hi) = if g.out < 0. {
                (mid - b.bottom, mid - b.top)
            } else {
                (b.top - mid, b.bottom - mid)
            };
            let (x0, x1) = ((b.left - gap).max(g.x[0]), (b.right + gap).min(g.x[n]));
            if x0 > x1 || lo >= g.axis + HALF {
                return;
            }
            let free = if hi <= g.inner() { g.inner() - hi - gap } else { 0. };
            for x in [x0, x1] {
                points.push(((x - g.x[pivot]).abs(), free));
            }
        };
        // The beam has no ink beyond its outer stems. A foreign head of the
        // same attack already stands beside them and cannot hold it level.
        let beside = |id: &Id, b: &Bounds| {
            let f = events[id];
            [(g.ids[0], g.x[0] - b.right), (g.ids[n], b.left - g.x[n])].iter().any(|(end, air)| {
                let e = events[end];
                *air >= crate::z2::AIR - 1e-6
                    && matches!(f.kind, EventKind::Head { .. })
                    && f.staff == e.staff
                    && f.bar == e.bar
                    && f.at == e.at
                    && f.voice != e.voice
                    && f.grace.is_none()
            })
        };
        // The held head which opens this group is one of its members.
        let opens = |id: &Id| g.opening.is_some() && *id == g.ids[0];
        for (_, id, b) in boxes[&g.system].iter().filter(|b| b.0 != Some(*link) && !opens(&b.1)) {
            if !beside(id, b) {
                place(*b);
            }
        }
        for (_, _, h) in groups.iter().filter(|h| h.0 != *link && h.2.system == g.system) {
            let mid = l.systems[h.system].staff_mid_y[usize::from(h.staff - 1)];
            // A beam facing the same way retreats before this one. One facing
            // the other way may sweep everything down to its own heads.
            let inner = if h.out == g.out && h.staff == g.staff { h.inner() } else { h.far };
            let (u, v) = (mid + h.out * inner, mid + h.out * (h.axis + HALF));
            place(Bounds { left: h.x[0], right: h.x[h.x.len() - 1], top: u.min(v), bottom: u.max(v) });
        }
        let limit = drop_limit(span, &points);
        let drop = want.min((limit * 4. + 1e-9).floor() / 4.);
        if drop <= 0. {
            continue;
        }
        drops.insert(*link, (pivot, drop));
        for (x, id) in g.x.iter().zip(&g.ids) {
            let h = g.axis - drop * (x - g.x[pivot]).abs() / span;
            edits.push((*id, *link, mid + g.out * h - anchor(id)?.point.y));
        }
    }
    let mut signs: Map<_, _> = metrics.signs.iter_mut().map(|m| (m.event, m)).collect();
    for (id, link, y) in edits {
        let m = signs.get_mut(&id).ok_or_else(|| bad("beam sign"))?;
        for p in &mut m.ink {
            if p.link == Some(link)
                && let [Command::Move(_), Command::Line(tip)] = p.commands.as_mut_slice()
            {
                tip.y = y;
            }
        }
    }
    for (link, _, g) in &groups {
        let Some(o) = g.opening else { continue };
        let (pivot, drop) = drops.get(link).copied().unwrap_or((0, 0.));
        let span = g.x[g.x.len() - 1] - g.x[0];
        let mid = l.systems[g.system].staff_mid_y[usize::from(g.staff - 1)];
        let a = anchor(&g.ids[0])?.point;
        // Heights relative to the held head, along the line of the beam.
        let line = |x: f64| mid + g.out * (g.axis - drop * (x - g.x[pivot]).abs() / span) - a.y;
        let m = signs.get_mut(&g.ids[0]).ok_or_else(|| bad("double stem"))?;
        let i = m.ink.iter().rposition(is_stem).ok_or_else(|| bad("second stem"))?;
        if let [Command::Move(_), Command::Line(tip)] = m.ink[i].commands.as_mut_slice() {
            tip.y = line(g.x[0]);
        }
        if g.x[1] - g.x[0] <= 1. + LAP {
            return Err(bad("opening narrower than a hook"));
        }
        for k in 1..=o.levels {
            let end = if k <= o.joined { g.x[1] + LAP } else { g.x[0] + 1. };
            let inward = g.out * LEVEL * f64::from(k - 1);
            let (p, q) = (
                Point { x: g.x[0] - a.x, y: line(g.x[0]) - inward },
                Point { x: end - a.x, y: line(end) - inward },
            );
            let at = |p: Point, dy: f64| Point { x: p.x, y: p.y + dy };
            m.ink.push(Path {
                owners: vec![m.event],
                link: None,
                commands: vec![
                    Command::Move(at(p, -HALF)),
                    Command::Line(at(q, -HALF)),
                    Command::Line(at(q, HALF)),
                    Command::Line(at(p, HALF)),
                    Command::Close,
                ],
                rgb: [0; 3],
                fill: true,
                stroke_sp: None,
            });
        }
    }
    Ok(())
}
fn is_stem(p: &Path) -> bool {
    matches!(p.commands.as_slice(), [Command::Move(a), Command::Line(b)] if a.x == b.x)
}
/// Tip of the second stem of one head.
fn second(m: &Metric) -> Option<Point> {
    let mut stems = m.ink.iter().filter(|p| is_stem(p));
    stems.next()?;
    match stems.next()?.commands.as_slice() {
        [_, Command::Line(tip)] if stems.next().is_none() => Some(*tip),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_limit_is_the_steepest_free_line() {
        let mut seed = 7u32;
        let mut roll = |n: u32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            f64::from((seed >> 16) % n)
        };
        for _ in 0..500 {
            let span = 4. + roll(20);
            let points = (0..6).map(|_| (roll(span as u32 + 1), roll(40) / 8.)).collect::<Vec<_>>();
            let free = |drop: f64| points.iter().all(|p| p.0 == 0. || drop * p.0 / span <= p.1 + 1e-9);
            let limit = drop_limit(span, &points);
            if limit.is_finite() {
                assert!(free(limit) && !free(limit + 0.01));
            } else {
                assert!(points.iter().all(|p| p.0 == 0.));
            }
        }
    }
    #[test]
    fn interval_span_and_ledger_rows_bound_the_slope() {
        assert_eq!(wanted(1., 30., false), 0.25);
        assert_eq!(wanted(12., 30., false), 1.75);
        assert_eq!(wanted(12., 2.9, false), 0.25);
        assert_eq!(wanted(12., 30., true), 0.5);
        assert_eq!(wanted(1., 30., true), 0.25);
    }
}
