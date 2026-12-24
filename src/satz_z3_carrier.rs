//! Carrier geometry. Input converter is Z4's exact decimal serializer.
//! All output distances are in half units of 10^-10 sp.
use super::*;
const SCALE: i128 = 1i128 << 64;
const CAP: i128 = 100_000_000_000_000_000; // 10^7 sp
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarrierBounds {
    pub left: i128,
    pub right: i128,
    pub top: i128,
    pub bottom: i128,
}
fn checked(n: i128) -> Outcome<i128> {
    require((-CAP..=CAP).contains(&n), "Trägerbereich")?;
    Ok(n)
}
// Every internal value has magnitude <= CAP * 2^64. Even twice this
// fits in i128. Integer ceil midpoint preserves an upper enclosure.
fn ceil_half(a: i128, b: i128) -> i128 {
    -(-(a + b)).div_euclid(2)
}
fn upper([a, b, c, d]: [i128; 4], budget: &mut u32) -> i128 {
    let e = a.max(d);
    let hull = e.max(b).max(c);
    if hull == e || *budget == 0 {
        return hull;
    }
    *budget -= 1;
    let (ab, bc, cd) = (ceil_half(a, b), ceil_half(b, c), ceil_half(c, d));
    let (l, r) = (ceil_half(ab, bc), ceil_half(bc, cd));
    let m = ceil_half(l, r);
    upper([a, ab, l, m], budget).max(upper([m, r, cd, d], budget))
}
fn bound(values: [i128; 4]) -> i128 {
    let mut budget = u64::BITS;
    let hi = upper(values.map(|v| v * SCALE), &mut budget);
    -(-hi).div_euclid(SCALE / 2)
}
/// Fill geometry or stroke centreline. Stroke radius must be added by caller.
/// Implicit closing lines are contained in the hull of their endpoints.
pub fn carrier_bounds(p: &Path, units: impl Fn(f64) -> Outcome<i128>) -> Outcome<CarrierBounds> {
    let read = |a: Point| -> Outcome<[i128; 2]> {
        require(valid(a), "Trägerpunkt")?;
        Ok([checked(units(a.x)?)?, checked(units(a.y)?)?])
    };
    let mut lo = [i128::MAX; 2];
    let mut hi = [i128::MIN; 2];
    let mut prev: Option<[i128; 2]> = None;
    let mut drawn = false;
    for cmd in &p.commands {
        let end = match *cmd {
            Command::Move(a) => read(a)?,
            Command::Line(a) => {
                require(prev.is_some(), "Linienstart")?;
                drawn = true;
                read(a)?
            }
            Command::Close => {
                require(prev.is_some(), "Pfadschluss")?;
                prev = None;
                continue;
            }
            Command::Cubic(b, c, d) => {
                let a = prev.ok_or_else(|| bad("Kurvenstart"))?;
                let (b, c, d) = (read(b)?, read(c)?, read(d)?);
                for k in 0..2 {
                    let t = [a[k], b[k], c[k], d[k]];
                    lo[k] = lo[k].min(-bound(t.map(|x| -x)));
                    hi[k] = hi[k].max(bound(t));
                }
                drawn = true;
                d
            }
        };
        for k in 0..2 {
            lo[k] = lo[k].min(2 * end[k]);
            hi[k] = hi[k].max(2 * end[k]);
        }
        prev = Some(end);
    }
    require(drawn, "leerer Trägerpfad")?;
    Ok(CarrierBounds {
        left: lo[0],
        right: hi[0],
        top: lo[1],
        bottom: hi[1],
    })
}
/// left and both gaps already in half units. Axis and FULL stroke width
/// in whole units, directly from the actual connector path.
pub fn verify_carrier_brace(
    p: &Path,
    units: impl Fn(f64) -> Outcome<i128>,
    left: i128,
    left_gap: i128,
    axis: i128,
    width: i128,
    gap: i128,
) -> Outcome<CarrierBounds> {
    require(
        p.fill && p.stroke_sp.is_none() && left_gap >= 0 && width > 0 && gap > 0,
        "Trägerparameter",
    )?;
    let b = carrier_bounds(p, units)?;
    let line = 2 * checked(axis)? - checked(width)?;
    require(
        left.checked_add(left_gap).is_some_and(|v| b.left >= v)
            && b.right.checked_add(gap).is_some_and(|v| line >= v),
        "Trägerabstand nicht belegt",
    )?;
    Ok(b)
}

/// Z4 decimal writer callback and the already established upper margin,
/// expressed in half-units. Profile reserves are explicit caller inputs.
#[derive(Clone, Copy)]
pub struct ArcTop {
    pub units: fn(f64) -> Outcome<i128>,
    pub minimum_twice: i128,
    pub minimum: fn(f64) -> Outcome<i128>,
}
impl ArcTop {
    // The full ink envelope, including the pen, must fit on the next pass.
    // Quantise outwards. A request cannot certify its own layout.
    pub(super) fn below(self, bottom: f64, sys: &System) -> Outcome<Need> {
        let mid = *sys.staff_mid_y.last().ok_or_else(|| bad("Bogenzeile"))?;
        let bar = *sys.bars.first().ok_or_else(|| bad("Systemtakt"))?;
        require(bottom.is_finite() && mid.is_finite() && bottom > sys.bounds.bottom
            && bottom.abs() < 1e7 && mid.abs() < 1e7, "unterer Bogenrand")?;
        let ticks = ((bottom-mid-2.) * 1e10).ceil() as i128 + 1;
        require(ticks > 0 && ticks < (1i128 << 53), "unteres Bogenmaß")?;
        let min = ticks as f64 / 1e10;
        require((self.units)(min)? == ticks && mid+2.+min >= bottom, "Bogenraster")?;
        Ok(Need::Below { bar, min })
    }

    /// A single cubic, circular pen. Return an absolute Z5 Above requirement
    /// only when both the centreline and its vertical support are certified.
    pub fn above(self, p: &Path, sys: &System) -> Outcome<Option<Need>> {
        let [Command::Move(a), Command::Cubic(b, c, d)] = p.commands.as_slice() else {
            return fail("keine Einzelkubik");
        };
        let u = self.units;
        require(
            !p.fill && (0..=2 * CAP).contains(&self.minimum_twice),
            "Bogenrand",
        )?;
        let width = checked(u(p.stroke_sp.ok_or_else(|| bad("Bogenbreite"))?)?)?;
        let h = carrier_bounds(p, u)?;
        let [xa, xb, xc, xd] = [u(a.x)?, u(b.x)?, u(c.x)?, u(d.x)?];
        require(
            width > 0 && xa < xb && xb < xc && xc < xd,
            "entarteter Trägerbogen",
        )?;
        let deficit = self.minimum_twice - (h.top - width);
        if deficit <= 0 {
            return Ok(None);
        }
        // For a symmetric y component the horizontal tangent at 1/2
        // attains the full upward radius. Test the exact ordinate times 8.
        let [ya, yb, yc, yd] = [u(a.y)?, u(b.y)?, u(c.y)?, u(d.y)?];
        require(
            ya == yd && yb == yc && yb < ya && ya + 3 * yb - 2 * width < 2 * self.minimum_twice,
            "Bogenrand nicht entscheidbar",
        )?;
        let mid = *sys.staff_mid_y.first().ok_or_else(|| bad("Bogenzeile"))?;
        let bar = *sys.bars.first().ok_or_else(|| bad("Systemtakt"))?;
        require(
            deficit <= 1i128 << 53 && mid.abs() < 1e7 && sys.bounds.top.abs() < 1e7,
            "Bogenüberstand",
        )?;
        let ticks =
            checked(u(mid)?)? - checked(u(sys.bounds.top)?)? - 20_000_000_000 + (deficit + 1) / 2;
        require(ticks > 0, "Bogenmaß")?;
        let min = format!("{}.{:010}", ticks / 10_000_000_000, ticks % 10_000_000_000)
            .parse::<f64>()
            .map_err(|_| bad("Bogenmaß"))?;
        require(u(min)? == ticks, "Raster")?;
        require(min.is_finite() && min > 0., "Bogenbedarf")?;
        Ok(Some(Need::Above { bar, min }))
    }
}

#[cfg(test)]
mod lower_margin_tests {
    use super::*;
    #[test]
    fn lower_ink_requires_outward_rounding_and_a_real_system() {
        let check=ArcTop{units:|v|Ok((v*1e10).round() as i128),minimum_twice:0,minimum:|_|Ok(0)};
        let mut sys=System{id:0,page:0,bars:vec![7],staff_mid_y:vec![8.,16.],
            bounds:Bounds{left:0.,right:20.,top:0.,bottom:20.}};
        let Need::Below{bar,min}=check.below(20.10000000001,&sys).unwrap() else {panic!()};
        assert_eq!(bar,7);
        assert!(min>2.1 && min<2.100001);
        assert!(check.below(20.,&sys).is_err());
        assert!(check.below(f64::NAN,&sys).is_err());
        sys.bars.clear();
        assert!(check.below(21.,&sys).is_err());
    }
}
