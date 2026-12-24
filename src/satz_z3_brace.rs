use super::*;
pub(super) fn tight(path: &Path) -> Outcome<Bounds> {
    let mut pts = vec![];
    let mut prev = None;
    for c in &path.commands {
        match *c {
            Command::Move(p) | Command::Line(p) => {
                pts.push(p);
                prev = Some(p)
            }
            Command::Close => prev = None,
            Command::Cubic(b, c, d) => {
                let a = prev.ok_or_else(|| bad("Kurvenstart"))?;
                for (x, y, z, w) in [(a.x, b.x, c.x, d.x), (a.y, b.y, c.y, d.y)] {
                    let q = w - 3. * z + 3. * y - x;
                    let r = 2. * (x - 2. * y + z);
                    let s = y - x;
                    let det = r * r - 4. * q * s;
                    if det < 0. {
                        continue;
                    }
                    let u = -0.5 * (r + det.sqrt().copysign(r));
                    for t in [u / q, s / u] {
                        if t > 0. && t < 1. {
                            let v = 1. - t;
                            let at = |a, b, c, d| {
                                a * v * v * v
                                    + 3. * b * v * v * t
                                    + 3. * c * v * t * t
                                    + d * t * t * t
                            };
                            pts.push(point(at(a.x, b.x, c.x, d.x), at(a.y, b.y, c.y, d.y)));
                        }
                    }
                }
                pts.push(d);
                prev = Some(d);
            }
        }
    }
    Ok(rect(&pts, 0.))
}
pub fn with_braces(
    scene: &Scene,
    style: &Style,
    draw: impl Fn(f64, f64, f64, Vec<Id>) -> Outcome<Path>,
    width: impl Fn(f64) -> Outcome<f64>,
) -> Outcome<Scene> {
    let mut result = scene.clone();
    // Paths are only appended, so each cover is computed once per page.
    let mut covers: Map<usize, Vec<Bounds>> = Map::new();
    for sys in &scene.layout.systems {
        if sys.staff_mid_y.len() < 2 {
            continue;
        }
        let page = result
            .pages
            .get_mut(sys.page)
            .ok_or_else(|| bad("Akkoladenseite"))?;
        let top = sys.staff_mid_y[0] - 2.;
        let bottom = sys.staff_mid_y.last().unwrap() + 2.;
        let h = bottom - top;
        let w = width(h)?;
        let right = sys.bounds.left - style.gap_sp;
        let x = sys.bounds.left + 0.05;
        let mut joins = page.paths.iter().filter(|p| {
            p.commands
                == [
                    Command::Move(point(x, top)),
                    Command::Line(point(x, bottom)),
                ]
                && p.stroke_sp == Some(0.1)
        });
        let owners = joins
            .next()
            .ok_or_else(|| bad("Akkoladenverbindung"))?
            .owners
            .clone();
        require(joins.next().is_none() && w > 0. && h > 0., "Akkoladenmaße")?;
        let path = draw(right, top, h, owners.clone())?;
        require(
            path.owners == owners
                && path.link.is_none()
                && path.fill
                && path.stroke_sp.is_none()
                && path
                    .commands
                    .iter()
                    .any(|c| matches!(c, Command::Cubic(..))),
            "Akkoladenzuordnung",
        )?;
        cover(&path)?;
        let b = tight(&path)?;
        let close = |d: f64| d.abs() < 1e-7;
        require(
            close(b.left - right + w)
                && close(b.right - right)
                && close(b.top - top)
                && close(b.bottom - bottom)
                && b.left >= style.margins_sp[0],
            "Akkoladenausdehnung",
        )?;
        let known = covers.entry(sys.page).or_default();
        for other in &page.paths[known.len()..] {
            known.push(cover(other)?.0);
        }
        for area in known.iter() {
            let d = gap(b, *area);
            require(d > 0. && d >= style.gap_sp, "Akkoladenabstand")?;
        }
        page.paths.push(path);
    }
    Ok(result)
}
