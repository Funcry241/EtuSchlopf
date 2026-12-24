// Final optical anchors. Column centres stay unchanged in the metric projection.
use super::*;
pub(super) fn position(
    f: &Framed<'_>,
    raw: &Layout,
    copies: &mut [Anchor],
    ends: &[(Id, usize, f64)],
) -> Outcome<(Layout, Metrics)> {
    let events: Map<_, _> = f.plan.events.iter().map(|e| (e.id, e)).collect();
    let mut l = raw.clone();
    let mut metrics = f.metrics.clone();
    let mut signs: Map<_, _> = metrics.signs.iter_mut().map(|m| (m.event, m)).collect();
    let mut lanes: Map<_, Vec<_>> = Map::new();
    for (j, a) in l.anchors.iter().enumerate() {
        let e = events[&a.event];
        if e.visible {
            lanes.entry((e.bar, e.staff)).or_default().push(j);
        }
    }
    let mut meter = [None; 2];
    let mut left = 0.;
    let gap = stroke_gap(f.style);
    for (i, &(bar, sys, right)) in ends.iter().enumerate() {
        let system = &raw.systems[sys];
        let first = system.bars.first() == Some(&bar);
        if first {
            left = system.bounds.left + 0.1;
        }
        let measure = &f.plan.measures[i];
        let mut start = left;
        for staff in 1..=2 {
            let mut dx = 0.;
            for &j in lanes.get(&(bar, staff)).into_iter().flatten() {
                let a = &mut l.anchors[j];
                let e = events[&a.event];
                if e.at != measure.start
                    || !matches!(
                        e.kind,
                        EventKind::Clef(_) | EventKind::Key(_) | EventKind::Meter(_)
                    )
                {
                    continue;
                }
                if let EventKind::Meter(ref value) = e.kind {
                    meter[usize::from(staff - 1)] = Some(value.as_str());
                }
                let m = signs.get_mut(&e.id).ok_or_else(|| bad("prefix metric"))?;
                if first && i > 0 && matches!(e.kind, EventKind::Clef(_)) {
                    dx = (left + gap - m.bounds.left - a.point.x).min(0.);
                    m.offset.x += dx;
                    a.point.x += dx;
                }
                if !first && matches!(e.kind, EventKind::Clef(_)) {
                    // Keep the original time column and source identity. The
                    // previous bar has already reserved the complete outline.
                    let stroke = ends[i - 1].2 - f.strokes[i - 1].before(false);
                    let x = clef_origin(stroke, gap, m.bounds.right);
                    m.offset.x += x - a.point.x;
                    a.point.x = x;
                    continue;
                }
                start = start.max(a.point.x + m.bounds.right);
            }
            if first {
                for a in copies
                    .iter_mut()
                    .filter(|a| a.system == sys && events[&a.event].staff == staff)
                {
                    if matches!(events[&a.event].kind, EventKind::Key(_)) {
                        a.point.x += dx;
                    }
                    start = start.max(a.point.x + signs[&a.event].bounds.right);
                }
            }
        }
        let edge = right - f.strokes[i].before(system.bars.last() == Some(&bar));
        for staff in 1..=2 {
            let Some(ids) = lanes.get(&(bar, staff)) else {
                continue;
            };
            let mut music = ids.iter().copied().filter(|&j| {
                matches!(
                    events[&l.anchors[j].event].kind,
                    EventKind::Head { .. } | EventKind::Rest
                )
            });
            let Some(j) = music.next() else { continue };
            if music.next().is_some() {
                continue;
            }
            let a = &mut l.anchors[j];
            let e = events[&a.event];
            if e.kind != EventKind::Rest || e.at != measure.start || e.end != measure.end {
                continue;
            }
            let m = signs.get_mut(&e.id).ok_or_else(|| bad("rest metric"))?;
            if !full_bar(measure, meter[usize::from(staff - 1)]) {
                continue;
            }
            let x = start.midpoint(edge) - m.bounds.left.midpoint(m.bounds.right);
            if x + m.bounds.left >= start + gap && x + m.bounds.right <= edge - gap {
                m.offset.x += x - a.point.x;
                a.point.x = x;
            }
        }
        left = right + f.strokes[i].after();
    }
    Ok((l, metrics))
}

fn clef_origin(stroke_left: f64, gap: f64, ink_right: f64) -> f64 {
    (stroke_left - gap - ink_right).next_down()
}

fn full_bar(b: &Bar, meter: Option<&str>) -> bool {
    let (beats, unit) = match meter {
        Some("common" | "cut") => (4, 4),
        Some(m) => {
            let Some((a, z)) = m.split_once('/') else {
                return false;
            };
            let (Ok(a), Ok(z)) = (a.parse::<u32>(), z.parse::<u32>()) else {
                return false;
            };
            (a, z)
        }
        None => return false,
    };
    let (x, y) = (i128::from(b.start.den), i128::from(b.end.den));
    let actual = (i128::from(b.end.num) * x)
        .checked_sub(i128::from(b.start.num) * y)
        .and_then(|d| d.checked_mul(i128::from(unit)));
    let expected = x
        .checked_mul(y)
        .and_then(|d| d.checked_mul(4 * i128::from(beats)));
    unit > 0 && beats > 0 && actual.is_some() && actual == expected
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inline_clef_keeps_its_time_but_precedes_the_stroke() -> Outcome<()> {
        use crate::{beispiel, z1, z2};
        let base = beispiel::input();
        let change = r#"<attributes><clef number="2"><sign>G</sign><line>2</line></clef></attributes>"#;
        let (left, next) = base.master_xml.split_once("</measure>").unwrap();
        let (header, body) = next.split_once('>').unwrap();
        let fixture = format!("{left}</measure>{header}>{change}{body}");
        let input = Input { master_xml: fixture.clone(), print_xml: fixture, ..base };
        let plan = z1::plan(&input)?;
        let s = beispiel::style();
        let metrics = z2::measure(&plan, &s)?;
        let f = Framed::new(&plan, &metrics, &s, &z1::bar_styles(&plan)?, z2::LIGHT_HEAVY)?;
        let layout = f.arrange(&[])?;
        assert_eq!(layout.systems.len(), 1);
        let ends = f.bar_ends(&layout)?;
        let (placed, adjusted) = position(&f, &layout, &mut [], &ends)?;
        let bar = &plan.measures[1];
        let id = plan.events.iter().find(|e| e.bar == bar.id && e.at == bar.start
            && matches!(e.kind, EventKind::Clef(_))).unwrap().id;
        let x = |l: &Layout| l.anchors.iter().find(|a| a.event == id).unwrap().point.x;
        let m = adjusted.signs.iter().find(|m| m.event == id).unwrap();
        let old = metrics.signs.iter().find(|m| m.event == id).unwrap();
        assert!(x(&placed) + m.bounds.right + s.gap_sp <= ends[0].2 - HALF_BARLINE);
        assert!(((x(&layout) - old.offset.x) - (x(&placed) - m.offset.x)).abs() < 1e-8);
        Ok(())
    }

    #[test]
    fn clef_ink_ends_before_stroke_even_with_overhang() {
        for edge in [10., 49.2, 112.6] {
            for ink in [1.25, 2.67] {
                let x = clef_origin(edge, 0.25, ink);
                assert!(edge - (x + ink) >= 0.25);
            }
        }
    }

    #[test]
    fn exact_rest_span_distinguishes_pickups_and_compound_meter() -> Outcome<()> {
        let b = Bar {
            id: 1,
            start: Time::new(1, 3)?,
            end: Time::new(10, 3)?,
        };
        assert!(full_bar(&b, Some("6/8")));
        assert!(full_bar(&b, Some("3/4")));
        assert!(!full_bar(&b, Some("common")));
        assert!(!full_bar(&b, None));
        Ok(())
    }
}
