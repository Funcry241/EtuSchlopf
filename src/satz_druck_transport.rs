//! Separate integration proposal for the fixed r2180 paper owner.
//! Z5 must authenticate both defaults blocks before admission. This module
//! binds the plan/style used there to staging, not the musical decisions.
use super::budget::planned_minimum;
use crate::{vertrag::*, z3, z4};

const GRID: u64 = 10_000_000_000;
const WIDTH: u64 = 120_033 * (GRID / 1000);
const HEIGHT: u64 = 169_672 * (GRID / 1000);
const MARGIN: u64 = 857_143 * (GRID / 100_000);
/// 1 sp = 630/127 pt. MediaBox and outer cm are mandatory postconditions.
const fn extent(points: u64) -> u64 {
    points * 127 * GRID / 630
}
pub const RIGHT: u64 = WIDTH.saturating_sub(extent(595));
pub const BOTTOM: u64 = HEIGHT.saturating_sub(extent(842));
pub const EDGE: u64 = 12_096;
fn refused(reason: &str) -> Stop {
    Stop::Unresolved(format!("Druckblatt: {reason}"))
}
/// A positive selection by the caller is mandatory. This is a declared
/// production target, never inferred from an earlier output file.
/// The raster is decimal 10^-10 of the respective operator unit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Profile {
    pub media_pt: [i64; 4],
    pub crop_pt: [i64; 4],
    pub outer_cm: [i64; 6],
    pub clip: [i64; 4],
    pub rotation: i32,
    pub user_unit: i64,
    pub edge: u64,
    pub errors: [u64; 4],
}
pub const PRODUCT: Profile = Profile {
    media_pt: [0, 0, 595, 842],
    crop_pt: [0, 0, 595, 842],
    outer_cm: [600_000_000, 0, 0, -600_000_000, 0, 8_420_000_000_000],
    clip: [0, 0, 99_239_881_800_000, 140_280_000_000_000],
    rotation: 0,
    user_unit: 1,
    edge: EDGE,
    errors: [1_000_000, 10_000, 10, 1_000],
};
/// Only pass measurements independently obtained for the current PDF.
/// The caller must separately authenticate content, matrices, and page order.
pub fn verify_pages(expected: usize, observed: &[Profile]) -> Outcome<()> {
    if expected == 0 || expected != observed.len() || observed.iter().any(|page| *page != PRODUCT) {
        return Err(refused("Medienprofil der Ausgabe"));
    }
    Ok(())
}
/// Must run before measure, in both modes. Keep originals separately.
/// Never substitute the physical sheet for the declared MusicXML sheet.
pub fn planned(original: &Style, profile: Option<Profile>) -> Outcome<Style> {
    if profile != Some(PRODUCT) {
        return Err(refused("unbekanntes Medienprofil"));
    }
    if original.sp_mm != 1.75
        || original.paper_mm != [210.05775, 296.926]
        || original.margins_sp != [8.57143; 4]
    {
        return Err(refused("Produktmaß"));
    }
    let mut s = *original;
    for (v, extra) in s.margins_sp.iter_mut().zip([0, 0, RIGHT, BOTTOM]) {
        *v = planned_minimum(*v, EDGE + extra)?;
        if z4::carrier_units(*v)? != i128::from(MARGIN + EDGE + extra) {
            return Err(refused("Rand nicht exakt darstellbar"));
        }
    }
    s.gap_sp = planned_minimum(original.gap_sp, 2 * EDGE)?;
    Ok(s)
}
/// Hold immutable references from before Z2 through the final byte check.
pub struct Transport<'a> {
    plan: &'a Plan,
    style: &'a Style,
}
impl<'a> Transport<'a> {
    pub fn bind(
        plan: &'a Plan,
        original: &Style,
        s: &'a Style,
        profile: Option<Profile>,
    ) -> Outcome<Self> {
        if *s != planned(original, profile)?
            || z4::carrier_units(s.paper_mm[0] / s.sp_mm)? != i128::from(WIDTH)
            || z4::carrier_units(s.paper_mm[1] / s.sp_mm)? != i128::from(HEIGHT)
        {
            return Err(refused("Profil oder viewBox"));
        }
        Ok(Self { plan, style: s })
    }
    pub fn check(&self, plan: &Plan, s: &Style, scene: &Scene) -> Outcome<()> {
        if !std::ptr::eq(plan, self.plan) || !std::ptr::eq(s, self.style) {
            return Err(refused("Plan oder Stil ausgetauscht"));
        }
        let l = i128::from(2 * (MARGIN + EDGE));
        let r = i128::from(2 * (WIDTH - MARGIN - EDGE - RIGHT));
        let b = i128::from(2 * (HEIGHT - MARGIN - EDGE - BOTTOM));
        for (page, sheet) in scene.pages.iter().enumerate() {
            for (index, path) in sheet.paths.iter().enumerate() {
                let c = z3::carrier_bounds(path, z4::carrier_units)?;
                let width = z4::carrier_units(path.stroke_sp.unwrap_or_default())?;
                if width < 0
                    || width >= i128::from(GRID)
                    || c.left - width < l
                    || c.right + width > r
                    || c.top - width < l
                    || c.bottom + width > b
                {
                    return Err(refused(&format!("Profilgrenze Seite {page} Pfad {index}")));
                }
            }
        }
        Ok(())
    }
    /// For an independently approved scene only. Keep the Z6 scene guard
    /// active before this point. No rendering, retry, or publication here.
    pub fn validate_native(
        &self,
        plan: &Plan,
        s: &Style,
        scene: &Scene,
        labels: &[z4::LabelBinding],
        gaps: &[z4::Gap],
    ) -> Outcome<()> {
        self.check(plan, s, scene)?;
        z4::validate_native(scene, s, labels, gaps)
    }
}
