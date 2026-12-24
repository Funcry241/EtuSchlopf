//! Horizontal bounds for the actual stored filled outlines, before PDF conversion.
use super::*;
// Error-free TwoSum for finite bounded coordinates, IEEE binary64, nearest-even.
pub(super) fn up(a: f64, b: f64) -> f64 {
    let s = a + b;
    let v = s - a;
    let residual = (a - (s - v)) + (b - v);
    if residual > 0. { s.next_up() } else { s }
}
fn mid(a: f64, b: f64) -> f64 {
    let s = up(a, b);
    let m = s * 0.5;
    if m + m < s { m.next_up() } else { m }
}
// Nonnegative Bernstein weights preserve the componentwise upper bound.
// A split budget limits work only. On exhaustion use the full control hull.
fn high([a, b, c, d]: [f64; 4], budget: &mut u32) -> f64 {
    let end = a.max(d);
    let hull = end.max(b).max(c);
    if hull == end || *budget == 0 {
        return hull;
    }
    *budget -= 1;
    let (ab, bc, cd) = (mid(a, b), mid(b, c), mid(c, d));
    let (l, r) = (mid(ab, bc), mid(bc, cd));
    let m = mid(l, r);
    high([a, ab, l, m], budget).max(high([m, r, cd, d], budget))
}
pub fn horizontal(p: &Path) -> Outcome<(f64, f64)> {
    project(p, |a| a.x)
}
fn project(p: &Path, f: fn(Point) -> f64) -> Outcome<(f64, f64)> {
    require(p.stroke_sp.is_none() && p.fill, "Füllpfad erwartet")?;
    let mut left = f64::INFINITY;
    let mut right = f64::NEG_INFINITY;
    let mut prev = None;
    for c in &p.commands {
        let end = match *c {
            Command::Move(a) => a,
            Command::Line(a) => {
                require(prev.is_some(), "Linienstart")?;
                a
            }
            Command::Close => {
                require(prev.is_some(), "Pfadschluss")?;
                prev = None;
                continue;
            }
            Command::Cubic(b, c, d) => {
                let a: Point = prev.ok_or_else(|| bad("Kurvenstart"))?;
                require(valid(b) && valid(c) && valid(d), "Kontrollpunkte")?;
                let xs = [f(a), f(b), f(c), f(d)];
                let mut budget = f64::MANTISSA_DIGITS;
                right = right.max(high(xs, &mut budget));
                budget = f64::MANTISSA_DIGITS;
                left = left.min(-high(xs.map(|x| -x), &mut budget));
                d
            }
        };
        require(valid(end), "Pfadende")?;
        left = left.min(f(end));
        right = right.max(f(end));
        prev = Some(end);
    }
    require(left.is_finite() && right.is_finite(), "leerer Umriss")?;
    Ok((left, right))
}
