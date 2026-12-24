//! Optional admission for the separate Z3 records. No synthetic musical anchors.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelRole {
    Title,
    Instrument,
    PageNumber,
    BarNumber,
}
#[derive(Clone, Debug)]
pub struct LabelBinding {
    pub event: Id,
    pub system: usize,
    pub page: usize,
    pub role: LabelRole,
    pub text: String,
    pub point: Point,
    pub paths: Vec<usize>,
}
#[derive(Clone, Copy, Debug)]
pub enum Axis {
    X,
    Y,
}
#[derive(Clone, Copy, Debug)]
pub struct Gap {
    pub page: usize,
    pub first: usize,
    pub second: usize,
    pub axis: Axis,
    pub minimum_sp: f64,
}
// The decimal writer is monotone. Select extrema once before formatting.
fn span(p: &Path, axis: Axis) -> (f64, f64) {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    let mut visit = |a: &Point| {
        let v = match axis {
            Axis::X => a.x,
            Axis::Y => a.y,
        };
        lo = lo.min(v);
        hi = hi.max(v);
    };
    for cmd in &p.commands {
        match cmd {
            Command::Move(a) | Command::Line(a) => visit(a),
            Command::Cubic(a, b, c) => {
                visit(a);
                visit(b);
                visit(c);
            }
            Command::Close => (),
        }
    }
    (lo, hi)
}

// Grow a nonoverlapping expansion using TwoSum. Coordinates and widths
// are bounded by validate::check. The minimum is subtracted last.
// Doubling the coordinates avoids rounding a half-width.
fn binary_ok([lo, hi, a, b]: [f64; 4], minimum: f64) -> bool {
    let mut parts = [0.; 5];
    for (i, mut q) in [2. * lo, -2. * hi, -a, -b, -2. * minimum]
        .into_iter()
        .enumerate()
    {
        for x in &mut parts[..i] {
            let sum = q + *x;
            let v = sum - q;
            *x = (q - (sum - v)) + (*x - v);
            q = sum;
        }
        parts[i] = q;
    }
    parts
        .into_iter()
        .rev()
        .find(|x| *x != 0.)
        .map_or(minimum > 0., |x| x > 0.)
}

/// Fixed-point units shared by the independent checks and PDF writer.
pub fn carrier_units(v: f64) -> Outcome<i128> {
    if !(-500_000.0..=500_000.0).contains(&v) {
        return Err(invalid("Trägermaß"));
    }
    format!("{v:.10}")
        .replace('.', "")
        .parse::<i128>()
        .map_err(|why| Stop::Unresolved(format!("Druckraster: {why}")))
}
/// Ceiling of the exact binary requirement in half carrier units.
pub fn carrier_minimum_twice(minimum: f64) -> Outcome<i128> {
    if !(0.0..=500_000.0).contains(&minimum) {
        return Err(invalid("Mindestmaß"));
    }
    if minimum == 0. {
        return Ok(0);
    }
    if minimum < 1e-11 {
        return Ok(1);
    }
    // 1e-11 .. 500000 sp are normal with negative mantissa exponent.
    let bits = minimum.to_bits();
    let shift = 1075 - (bits >> 52);
    let m = i128::from((bits & ((1 << 52) - 1)) | (1 << 52)) * 20_000_000_000;
    Ok(((m - 1) >> shift) + 1)
}
fn decimal_ok([lo, hi, a, b]: [f64; 4], minimum: f64) -> Outcome<bool> {
    let n = 2 * (carrier_units(lo)? - carrier_units(hi)?) - carrier_units(a)? - carrier_units(b)?;
    Ok(n > 0 && n >= carrier_minimum_twice(minimum)?)
}
fn labels_on(scene: &Scene, labels: &[LabelBinding]) -> Outcome<BTreeSet<Id>> {
    let mut ids = BTreeSet::new();
    let mut index = BTreeMap::new();
    for l in labels {
        if l.event == 0
            || !ids.insert(l.event)
            || l.text.trim().is_empty()
            || l.text.chars().any(char::is_control)
            || l.paths.is_empty()
            || scene.layout.systems.get(l.system).map(|s| s.page) != Some(l.page)
            || scene.layout.anchors.iter().any(|a| a.event == l.event)
            || scene
                .layout
                .systems
                .iter()
                .any(|s| s.bars.contains(&l.event))
            || !l.point.x.is_finite()
            || !l.point.y.is_finite()
        {
            return Err(invalid(format!("Beschriftung {} {:?}", l.event, l.role)));
        }
        for &i in &l.paths {
            if index.insert((l.page, i), l.event).is_some() {
                return Err(invalid("Doppelte Beschriftung"));
            }
        }
    }
    for (page, sheet) in scene.pages.iter().enumerate() {
        for (i, p) in sheet.paths.iter().enumerate() {
            let expected = index.remove(&(page, i));
            if p.link.is_some_and(|id| ids.contains(&id))
                || match expected {
                    Some(id) => p.owners != [id] || p.link.is_some(),
                    None => p.owners.iter().any(|id| ids.contains(id)),
                }
            {
                return Err(invalid(format!("Beschriftung Blatt {page} Pfad {i}")));
            }
        }
    }
    if !index.is_empty() {
        return Err(invalid("Fehlender Textpfad"));
    }
    Ok(ids)
}
/// Must be paired with independent post-print checks. A colliding control
/// hull can reject a safe curve. Never infer clearance from that rejection.
pub fn validate_native(
    scene: &Scene,
    style: &Style,
    labels: &[LabelBinding],
    gaps: &[Gap],
) -> Outcome<()> {
    checked(scene, style, labels, gaps, true)?;
    checked(scene, style, labels, gaps, false)
}
fn checked(
    scene: &Scene,
    style: &Style,
    labels: &[LabelBinding],
    gaps: &[Gap],
    binary: bool,
) -> Outcome<()> {
    let ids = labels_on(scene, labels)?;
    validate::check(scene, style, ids)?;
    let [w, h] = style.paper_mm.map(|v| v / style.sp_mm);
    for l in labels {
        if !(0.0..=w).contains(&l.point.x) || !(0.0..=h).contains(&l.point.y) {
            return Err(invalid(format!("Textanker {}", l.event)));
        }
    }
    for g in gaps {
        let get = |idx| {
            scene
                .pages
                .get(g.page)
                .and_then(|p| p.paths.get(idx))
                .ok_or_else(|| invalid(format!("Abstand {g:?}")))
        };
        if !g.minimum_sp.is_finite() || g.minimum_sp < 0. || g.first == g.second {
            return Err(invalid(format!("Abstand {g:?}")));
        }
        let first = get(g.first)?;
        let second = get(g.second)?;
        let bounds = [
            span(second, g.axis).0,
            span(first, g.axis).1,
            first.stroke_sp.unwrap_or_default(),
            second.stroke_sp.unwrap_or_default(),
        ];
        if g.minimum_sp > 500_000. || (binary && !binary_ok(bounds, g.minimum_sp)) {
            return Err(Stop::Unresolved(format!(
                "Abstand {g:?} Dezimal=false Grenzen={bounds:?}"
            )));
        }
        if !decimal_ok(bounds, g.minimum_sp)? {
            return Err(Stop::Unresolved(format!(
                "Abstand {g:?} Dezimal=true Grenzen={bounds:?}"
            )));
        }
    }
    Ok(())
}
