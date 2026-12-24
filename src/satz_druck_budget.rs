//! Optional arithmetic for a declared PDF profile, independent of the renderer.
//! No default profile. Admission requires postflight of EACH numeric premise.
//! Applies to fill coordinates and axis-aligned butt strokes only.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Ideal scale numerator and denominator, in outer PDF units per sp.
    pub scale: [u64; 2],
    /// Verified domain: absolute center coordinate plus half-width in sp.
    pub extent_sp: u64,
    /// All errors scaled by 10^10, in the operand's own units.
    pub fill: u64,
    pub center: u64,
    pub width: u64,
    pub factor: u64,
}
impl Limits {
    /// Upper bound rounded out to full 10^-10 sp, per projected support edge.
    /// Returns None for an invalid, overflowing or unbounded profile.
    pub fn edge(self) -> Option<u64> {
        const D: u128 = 10_000_000_000;
        let [a, b] = self.scale.map(u128::from);
        if a == 0 || b == 0 || self.extent_sp == 0 {
            return None;
        }
        let scaled = a.checked_mul(D)?;
        let change = b.checked_mul(self.factor.into())?;
        if change >= scaled {
            return None;
        }
        let fill = (u128::from(self.fill) * b).div_ceil(a);
        let twice = 2 * u128::from(self.center) + u128::from(self.width);
        let local = twice.checked_mul(scaled.checked_add(change)?)?;
        let transported = (2 * D)
            .checked_mul(u128::from(self.extent_sp))?
            .checked_mul(change)?;
        let line = local.checked_add(transported)?.div_ceil(2 * scaled);
        u64::try_from(fill.max(line)).ok()
    }
}
#[test]
fn rejects_bad_limits() {
    let p = Limits {
        scale: [1, 1],
        extent_sp: 1,
        fill: 1,
        center: 0,
        width: 1,
        factor: 0,
    };
    assert_eq!(p.edge(), Some(1));
    assert_eq!(Limits { scale: [1, 0], ..p }.edge(), None);
    assert_eq!(Limits { scale: [0, 1], ..p }.edge(), None);
    assert_eq!(
        Limits {
            factor: 10_000_000_000,
            ..p
        }
        .edge(),
        None
    );
    assert_eq!(
        Limits {
            center: u64::MAX,
            scale: [u64::MAX, 1],
            ..p
        }
        .edge(),
        None
    );
    assert_eq!(Limits { extent_sp: 0, ..p }.edge(), None);
    assert_eq!(Limits { center: 1, ..p }.edge(), Some(2));
}

use crate::vertrag::{Outcome, Stop};
use crate::z4::{carrier_minimum_twice, carrier_units};
/// Nonnegative requirement, plus an integer allowance in full carrier units.
/// Use one edge allowance for a margin and two (checked_add) for a pair.
/// Keep the original value for independent final validation.
pub fn planned_minimum(original: f64, allowance: u64) -> Outcome<f64> {
    let fail = || Stop::Unresolved("Druckreserve nicht darstellbar".into());
    let half = carrier_minimum_twice(original)?;
    let whole = (half + 1) / 2 + i128::from(allowance);
    const D: i128 = 10_000_000_000;
    if whole > 500_000 * D {
        return Err(fail());
    }
    // Below 2^53, hence the integer survives conversion exactly. The
    // residual must be computed with one fused rounding (no multiply first).
    let exact = whole.to_string().parse::<f64>().map_err(|_| fail())?;
    let mut v = exact / 10_000_000_000.;
    if v.mul_add(10_000_000_000., -exact) < 0. {
        v = v.next_up();
    }
    if v < original || v.mul_add(10_000_000_000., -exact) < 0. || carrier_units(v)? != whole {
        return Err(fail());
    }
    Ok(v)
}
#[test]
fn inward() {
    assert_eq!(planned_minimum(0., 0).unwrap(), 0.);
    assert_eq!(planned_minimum(0.5, 0).unwrap(), 0.5);
    assert_eq!(
        carrier_units(planned_minimum(8.000000000001, 12096).unwrap()).unwrap(),
        80_000_012_097
    );
    assert_eq!(
        carrier_units(planned_minimum(0.5, 24192).unwrap()).unwrap(),
        5_000_024_192
    );
    for v in [f64::NAN, f64::INFINITY, -1., 500_000.] {
        assert!(planned_minimum(v, 1).is_err());
    }
    assert!(planned_minimum(1., u64::MAX).is_err());
    for x in [8., 24., 32., 48.] {
        for y in [0., 1., 25., 49., 50., 51., 58., 75., 99.] {
            for reserve in [0, 12096, 24192] {
                let target = x + y * 1e-12;
                let planned = planned_minimum(target, reserve).unwrap();
                assert!(planned >= target);
                assert!(
                    2 * carrier_units(planned).unwrap()
                        >= carrier_minimum_twice(target).unwrap() + 2 * i128::from(reserve)
                );
            }
        }
    }
}
