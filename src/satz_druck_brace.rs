use crate::{vertrag::*, z2, z3::horizontal};
pub fn draw(
    b: z2::FixedBrace,
    s: &Style,
    l: &Layout,
    mut right: f64,
    top: f64,
    h: f64,
    ids: Vec<Id>,
) -> Outcome<Path> {
    let edge = l
        .systems
        .iter()
        .filter(|sys| sys.bounds.left - s.gap_sp == right)
        .map(|sys| sys.bounds.left)
        .min_by(f64::total_cmp)
        .ok_or_else(|| Stop::Invalid("missing brace frame".into()))?;
    let line = ((edge + 0.05) - 0.05).min(edge);
    for _ in 0..4 {
        let path = b.draw(right, top, h, ids.clone())?;
        let (lo, hi) = horizontal(&path)?;
        let gap = line - hi;
        if lo < s.margins_sp[0] {
            return Err(Stop::Unresolved("brace outside margin".into()));
        }
        if gap >= s.gap_sp && gap > 0. {
            return Ok(path);
        }
        let next = (right - (s.gap_sp - gap)).next_down();
        if !next.is_finite() || next >= right {
            break;
        }
        right = next;
    }
    Err(Stop::Unresolved(
        "projected brace cannot clear connector".into(),
    ))
}
