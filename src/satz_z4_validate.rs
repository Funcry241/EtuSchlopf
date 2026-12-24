use super::*;
fn system_line(path: &Path, sys: &System) -> bool {
    let [Command::Move(a), Command::Line(b)] = path.commands.as_slice() else {
        return false;
    };
    if path.link.is_some() || path.fill || path.stroke_sp != Some(0.1) || path.rgb != [0; 3] {
        return false;
    }
    let r = sys.bounds;
    if a.x == r.left + 0.05 && b.x == r.right - 0.05 && a.y == b.y {
        return sys
            .staff_mid_y
            .iter()
            .any(|mid| (-2..=2).any(|k| a.y == mid + f64::from(k)));
    }
    a.x == b.x
        && (r.left + 0.05..=r.right - 0.05).contains(&a.x)
        && sys.staff_mid_y.first().is_some_and(|m| a.y == m - 2.)
        && sys.staff_mid_y.last().is_some_and(|m| b.y == m + 2.)
        && a.y < b.y
}
// Fail closed for a collinear fill, including a collapsed cubic.
fn turn(o: &Point, p: &Point, d: &mut Option<(f64, f64)>) -> bool {
    let v = (p.x - o.x, p.y - o.y);
    if let Some((x, y)) = *d {
        return (x * v.1 - y * v.0).abs() > 1e-14;
    }
    if v != (0., 0.) {
        *d = Some(v);
    }
    false
}
fn path_ok(path: &Path, w: f64, h: f64) -> bool {
    let width = path.stroke_sp.unwrap_or_default();
    if (!path.fill && path.stroke_sp.is_none())
        || path.rgb == [255; 3]
        || path
            .stroke_sp
            .is_some_and(|s| !s.is_finite() || s < 0.00001)
    {
        return false;
    }
    let half = width / 2.;
    let inside = |p: &Point| (half..=w - half).contains(&p.x) && (half..=h - half).contains(&p.y);
    let mut last = None;
    let mut start = None;
    let mut drawn = false;
    let mut direction = None;
    let mut area = false;
    for cmd in &path.commands {
        match cmd {
            Command::Move(p) if inside(p) && last.is_none_or(|_| drawn && !path.fill) => {
                last = Some(p);
                start = Some(p);
                drawn = false;
                direction = None;
                area = false;
            }
            Command::Line(p) if inside(p) && last.is_some() => {
                drawn |= Some(p) != last;
                last = Some(p);
                if let Some(origin) = start {
                    area |= turn(origin, p, &mut direction);
                }
            }
            Command::Cubic(a, b, c) if last.is_some() && [a, b, c].into_iter().all(inside) => {
                drawn |= Some(a) != last || a != b || b != c;
                last = Some(c);
                if let Some(origin) = start {
                    for point in [a, b, c] {
                        area |= turn(origin, point, &mut direction);
                    }
                }
            }
            Command::Close if drawn && start.is_some() && (!path.fill || area) => {
                last = None;
                start = None;
            }
            _ => return false,
        }
    }
    drawn && (!path.fill || last.is_none())
}
pub(super) fn check(scene: &Scene, style: &Style, mut owners: BTreeSet<Id>) -> Outcome<()> {
    if !style.paper_mm.iter().all(|n| (1.0..=5000.).contains(n))
        || !(0.01..=100.).contains(&style.sp_mm)
        || style
            .margins_sp
            .iter()
            .chain([&style.staff_gap_sp, &style.system_gap_sp, &style.gap_sp])
            .any(|v| !v.is_finite() || *v < 0.)
    {
        return Err(invalid("Ungültiges Druckmaß"));
    }
    let [w, h] = style.paper_mm.map(|v| v / style.sp_mm);
    let [l, t, r, b] = style.margins_sp;
    if w <= l + r || h <= t + b || h <= 1. || scene.pages.is_empty() || scene.pages.len() > 65532 {
        return Err(invalid("Druckfläche oder Seitenzahl"));
    }
    let systems = &scene.layout.systems;
    let mut active = vec![false; scene.pages.len()];
    let mut bars = BTreeSet::new();
    for (i, s) in systems.iter().enumerate() {
        let a = s.bounds;
        if s.id != i
            || s.page >= active.len()
            || (i > 0 && s.page < systems[i - 1].page)
            || s.bars.is_empty()
            || s.bars.iter().any(|id| !bars.insert(id))
            || !(0. <= a.left
                && a.left < a.right
                && a.right <= w
                && 0. <= a.top
                && a.top < a.bottom
                && a.bottom <= h)
            || s.staff_mid_y.is_empty()
            || s.staff_mid_y
                .iter()
                .any(|y| !(a.top..=a.bottom).contains(y))
            || s.staff_mid_y.windows(2).any(|p| p[0] >= p[1])
        {
            return Err(invalid(format!("System {i}")));
        }
        active[s.page] = true;
    }

    let mut anchors = BTreeSet::new();
    for a in &scene.layout.anchors {
        if a.system >= systems.len()
            || !anchors.insert((a.event, a.system))
            || !(0.0..=w).contains(&a.point.x)
            || !(0.0..=h).contains(&a.point.y)
        {
            return Err(invalid(format!("Anker {} System {}", a.event, a.system)));
        }
        owners.insert(a.event);
    }
    // Qt rounds the physical media box to whole PDF points, while the
    // drawing clip retains the requested size. Only the intersection prints.
    let safe = |sp: f64| {
        let scale = style.sp_mm * 72. / 25.4;
        sp.min((sp * scale).round() / scale)
    };
    for (i, page) in scene.pages.iter().enumerate() {
        if !active[i] || page.paths.is_empty() {
            return Err(invalid(format!("Leeres Blatt {i}")));
        }
        for (j, p) in page.paths.iter().enumerate() {
            let ids: BTreeSet<_> = p.owners.iter().copied().collect();
            if ids.len() != p.owners.len()
                || !ids.is_subset(&owners)
                || (ids.is_empty() && !systems.iter().any(|s| s.page == i && system_line(p, s)))
                || !path_ok(p, safe(w), safe(h))
            {
                return Err(invalid(format!(
                    "Blatt {i} Pfad {j} Owner {:?} Link {:?}",
                    p.owners, p.link
                )));
            }
        }
    }
    Ok(())
}
