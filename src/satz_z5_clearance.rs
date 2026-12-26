use super::*;

/// A projected pair of facing ink edges, after the stroke radii have
/// already been applied. None is not a zero error guarantee.
#[derive(Clone, Copy, Debug)]
pub struct CriticalPair {
    pub page: usize,
    pub first: Id,
    pub second: Id,
    pub first_end: f64,
    pub second_start: f64,
    pub required: f64,
    pub certified_loss: Option<f64>,
    pub columns: Option<(Id, Id, f64)>,
}
/// Run in the inspector callback *before* Complete. The evidence provider
/// must bind the bound to this pair and this particular output profile.
/// No output capability is inferred from sample points.
pub fn output_needs(pairs: &[CriticalPair]) -> Outcome<Vec<Need>> {
    let mut needs = vec![];
    for p in pairs {
        let why = || {
            blocked(format!(
                "unresolved output clearance page {} pair {} / {}",
                p.page, p.first, p.second
            ))
        };
        let loss = p.certified_loss.ok_or_else(why)?;
        lengths(&[p.first_end, p.second_start, p.required, loss])?;
        let gap = p.second_start - p.first_end;
        let mut target = loss + p.required;
        if target - loss < p.required || target <= loss {
            target = target.next_up()
        }
        if gap >= target && gap - loss >= p.required && gap > loss {
            continue;
        }
        let (from, to, current) = p.columns.ok_or_else(why)?;
        lengths(&[current])?;
        if from == to {
            return Err(why());
        }
        let mut min = current + (target - gap);
        if min <= current || gap + (min - current) < target {
            min = min.next_up()
        }
        if !min.is_finite() || min <= current || gap + (min - current) < target {
            return Err(why());
        }
        needs.push(Need::ColumnGap { from, to, min });
    }
    Ok(needs)
}
/// The simple and compound marks are centred by Z3. Reconstruct their
/// facing edges with precisely that order of operations.
pub(super) fn check(m: &Model<'_>, l: &Layout, ends: &[(Id, usize, f64)]) -> Outcome<()> {
    for a in &l.anchors {
        let e = m.events[&a.event];
        let ink = m.signs[&a.event];
        if ink.ink.is_empty() {
            continue;
        }
        let i = m.bars[&e.bar];
        let sys = &l.systems[a.system];
        let left = if sys.bars.first() == Some(&e.bar) {
            (sys.bounds.left + HALF_BARLINE) + HALF_BARLINE
        } else {
            ends[i - 1].2 + m.strokes[i - 1].after()
        };
        let end = ends[i].2;
        let right = match m.strokes[i] {
            Stroke::Regular => {
                end - m.strokes[i].inset(sys.bars.last() == Some(&e.bar)) - HALF_BARLINE
            }
            Stroke::Final { .. } => (end - 0.98) - 0.08,
        };
        // The time anchor of a clef lies behind the stroke, its print before
        // it. The previous bar reserves that room, see `clef_space`, and the
        // optical anchors receive it before the scene is checked.
        let printed_before = sys.bars.first() != Some(&e.bar)
            && matches!(e.kind, EventKind::Clef(_))
            && e.at == m.p.measures[i].start;
        if printed_before {
            continue;
        }
        // Z2 lets the tempo mark of the opening bar pass above the next
        // barlines. It ends inside its system, whose first bar it opens.
        let right = if i == 0 && matches!(e.kind, EventKind::Tempo(_)) {
            right.max(sys.bounds.right)
        } else {
            right
        };
        let start = a.point.x + ink.bounds.left;
        let stop = a.point.x + ink.bounds.right;
        if start <= left || stop >= right || start - left < m.s.gap_sp || right - stop < m.s.gap_sp
        {
            return Err(blocked(format!(
                "projected barline gap at event {}: {} / {} sp",
                a.event,
                start - left,
                right - stop
            )));
        }
    }
    Ok(())
}
