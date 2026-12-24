//! Conservative covers. A Bézier lies inside its control hull at every split.
use super::*;
pub(super) fn point(x: f64, y: f64) -> Point {
    Point { x, y }
}
fn half(a: Point, b: Point) -> Point {
    point(a.x.midpoint(b.x), a.y.midpoint(b.y))
}
pub(super) fn rect(ps: &[Point], r: f64) -> Bounds {
    let mut b = Bounds {
        left: f64::INFINITY,
        top: f64::INFINITY,
        right: f64::NEG_INFINITY,
        bottom: f64::NEG_INFINITY,
    };
    for p in ps {
        b.left = b.left.min(p.x - r);
        b.top = b.top.min(p.y - r);
        b.right = b.right.max(p.x + r);
        b.bottom = b.bottom.max(p.y + r)
    }
    b
}
pub(super) fn valid(p: Point) -> bool {
    p.x.abs() < 1e7 && p.y.abs() < 1e7
}
pub(super) fn contains(b: Bounds, p: Point) -> bool {
    b.left <= p.x && p.x <= b.right && b.top <= p.y && p.y <= b.bottom
}
pub(super) fn inside(b: Bounds, c: Bounds) -> bool {
    contains(b, point(c.left, c.top)) && contains(b, point(c.right, c.bottom))
}
pub(super) fn gap(a: Bounds, b: Bounds) -> f64 {
    (a.left - b.right)
        .max(b.left - a.right)
        .max(0.)
        .hypot((a.top - b.bottom).max(b.top - a.bottom).max(0.))
}
fn cubic(ps: [Point; 4], r: f64, depth: u8, out: &mut Vec<Bounds>) {
    let [a, b, c, d] = ps;
    if depth == 0 {
        out.push(rect(&ps, r));
        return;
    }
    let (u, v, w) = (half(a, b), half(b, c), half(c, d));
    let (s, t) = (half(u, v), half(v, w));
    let mid = half(s, t);
    cubic([a, u, s, mid], r, depth - 1, out);
    cubic([mid, t, w, d], r, depth - 1, out);
}
pub(super) fn translate(path: &mut Path, anchor: Point) -> Outcome<()> {
    let shift = |p: &mut Point| -> Outcome<()> {
        p.x += anchor.x;
        p.y += anchor.y;
        require(valid(*p), "Koordinate")
    };
    for cmd in &mut path.commands {
        match cmd {
            Command::Move(p) | Command::Line(p) => shift(p)?,
            Command::Cubic(p, q, r) => {
                shift(p)?;
                shift(q)?;
                shift(r)?
            }
            Command::Close => (),
        }
    }
    Ok(())
}
/// Sixty-four horizontal slices of the box. Both edges grow with the index,
/// so the slices touched by a part form one range, found by bisection.
fn slices(b: Bounds, parts: &[Bounds]) -> Vec<Bounds> {
    let edge = |i: u32| b.top + (b.bottom - b.top) * f64::from(i) / 64.;
    let mut rows: [Bounds; 64] = std::array::from_fn(|i| Bounds {
        left: f64::INFINITY,
        right: f64::NEG_INFINITY,
        top: edge(i as u32),
        bottom: edge(i as u32 + 1),
    });
    for q in parts {
        let first = rows.partition_point(|row| row.bottom < q.top);
        let end = rows.partition_point(|row| row.top <= q.bottom);
        for row in rows.iter_mut().take(end).skip(first) {
            row.left = row.left.min(q.left);
            row.right = row.right.max(q.right);
        }
    }
    rows.into_iter().filter(|row| row.left <= row.right).collect()
}
pub(super) fn cover(path: &Path) -> Outcome<(Bounds, Vec<Bounds>)> {
    let r = match path.stroke_sp {
        Some(w) if w > 0. && w.is_finite() => w / 2.,
        None if path.fill => 0.,
        _ => return fail("Strichbreite"),
    };
    require(path.rgb != [255; 3], "weiße Tinte")?;
    let mut points = vec![];
    let mut parts = vec![];
    let mut pen = None;
    let mut start = None;
    let mut drawn = false;
    for cmd in &path.commands {
        match *cmd {
            Command::Move(a) => {
                require(
                    pen.is_none()
                        || (!path.fill && drawn)
                        || (!drawn && points.len() == 1 && path.fill),
                    "unfertiger Teilpfad",
                )?;
                start = Some(a);
                pen = start;
                points.push(a);
                drawn = false
            }
            Command::Line(b) => {
                let a = pen.ok_or_else(|| bad("Linie ohne Start"))?;
                if a != b {
                    parts.push(rect(&[a, b], r));
                    drawn = true
                }
                points.push(b);
                pen = Some(b)
            }
            Command::Cubic(b, c, d) => {
                let a = pen.ok_or_else(|| bad("Kurve ohne Start"))?;
                require(a != b || a != c || a != d, "leere Kurve")?;
                cubic([a, b, c, d], r, 6, &mut parts);
                points.extend([b, c, d]);
                pen = Some(d);
                drawn = true
            }
            Command::Close => {
                require(drawn, "leerer Teilpfad")?;
                let a = pen.take().ok_or_else(|| bad("Close"))?;
                let b = start.take().ok_or_else(|| bad("Start"))?;
                parts.push(rect(&[a, b], r))
            }
        }
    }
    require(
        drawn && (!path.fill || pen.is_none()) && points.iter().all(|p| valid(*p)),
        "offene/leere Kontur",
    )?;
    let b = rect(&points, r);
    if path.fill {
        require(b.left < b.right && b.top < b.bottom, "Fläche")?;
        // A non-zero signed integral is a sufficient witness for non-zero winding.
        let mut sum = 0.;
        let mut prev = points[0];
        let mut first = prev;
        let cross =
            |a: Point, q: Point| (a.x - b.left) * (q.y - b.top) - (a.y - b.top) * (q.x - b.left);
        for cmd in &path.commands {
            match *cmd {
                Command::Move(a) => {
                    prev = a;
                    first = a
                }
                Command::Line(a) => {
                    sum += cross(prev, a);
                    prev = a
                }
                Command::Close => sum += cross(prev, first),
                Command::Cubic(q, u, v) => {
                    sum += (6. * cross(prev, q)
                        + 3. * cross(prev, u)
                        + cross(prev, v)
                        + 3. * cross(q, u)
                        + 3. * cross(q, v)
                        + 6. * cross(u, v))
                        / 10.;
                    prev = v
                }
            }
        }
        require(sum.abs() > 1e-10, "Füllung ohne Flächennachweis")?;
        // Every interior horizontal slice lies between the extreme boundary
        // crossings. Keep all subpaths and holes in that envelope.
        let strips = slices(b, &parts);
        require(!strips.is_empty(), "leere Streifen")?;
        parts = strips;
    }
    Ok((b, parts))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bisected_slices_equal_the_complete_scan() {
        let mut seed = 11u32;
        let mut roll = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            f64::from(seed >> 12) / 65_536. - 5.
        };
        for case in 0..400 {
            let parts = (0..=case % 9)
                .map(|_| {
                    let (x, y, u, v) = (roll(), roll(), roll(), roll());
                    // Also touch slice edges exactly.
                    let y = if case % 2 == 0 { y.round() } else { y };
                    Bounds { left: x.min(u), right: x.max(u), top: y.min(v), bottom: y.max(v) }
                })
                .collect::<Vec<_>>();
            let b = Bounds { left: -5., top: -4., right: 11., bottom: 4. + roll().abs() };
            let mut full = vec![];
            for i in 0..64 {
                let top = b.top + (b.bottom - b.top) * f64::from(i) / 64.;
                let bottom = b.top + (b.bottom - b.top) * f64::from(i + 1) / 64.;
                let mut left = f64::INFINITY;
                let mut right = f64::NEG_INFINITY;
                for q in &parts {
                    if q.top <= bottom && q.bottom >= top {
                        left = left.min(q.left);
                        right = right.max(q.right)
                    }
                }
                if left <= right {
                    full.push(Bounds { left, right, top, bottom })
                }
            }
            assert_eq!(slices(b, &parts), full);
        }
    }
}
