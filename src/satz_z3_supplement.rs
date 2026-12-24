use super::*;
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum ExtraKind {
    Courtesy,
    Title,
    Instrument,
    PageNumber,
    BarNumber,
}
pub struct Addition {
    pub system: usize,
    pub event: Id,
    pub point: Point,
    pub metric: Metric,
    pub kind: ExtraKind,
}
type Cover = (Bounds, Vec<Bounds>);
pub fn supplement(
    plan: &Plan,
    scene: &Scene,
    style: &Style,
    items: &[Addition],
) -> Outcome<(Scene, Vec<Record>)> {
    let mut out = scene.clone();
    let mut records = vec![];
    let mut seen = Set::new();
    let mut roles = Set::new();
    let mut order = None;
    // Paths are only appended, so each cover is computed once per page.
    let mut covers: Map<usize, Vec<Option<Cover>>> = Map::new();
    let [left, top, r, b] = style.margins_sp;
    let paper = Bounds {
        left,
        top,
        right: style.paper_mm[0] / style.sp_mm - r,
        bottom: style.paper_mm[1] / style.sp_mm - b,
    };
    for item in items {
        let sys = scene
            .layout
            .systems
            .get(item.system)
            .ok_or_else(|| bad("Zusatzsystem"))?;
        let page = out
            .pages
            .get_mut(sys.page)
            .ok_or_else(|| bad("Zusatzseite"))?;
        let id = item.event;
        let role = item.kind;
        let original = plan.events.iter().find(|e| e.id == id);
        require(
            seen.insert(id)
                && valid(item.point)
                && item.metric.event == id
                && !item.metric.ink.is_empty(),
            "Zusatzbindung",
        )?;
        if role == ExtraKind::Courtesy {
            let next = scene
                .layout
                .systems
                .get(sys.id + 1)
                .ok_or_else(|| bad("Ankündigung ohne Folgesystem"))?;
            let e = original.ok_or_else(|| bad("Ankündigungs-ID"))?;
            require(
                matches!(
                    e.kind,
                    EventKind::Meter(_) | EventKind::Key(_) | EventKind::Clef(_)
                ) && next.bars.first() == Some(&e.bar)
                    && plan
                        .measures
                        .iter()
                        .any(|b| b.id == e.bar && b.start == e.at)
                    && scene
                        .layout
                        .anchors
                        .iter()
                        .any(|a| a.event == id && a.system == next.id),
                "Ankündigung ohne Wechselanker",
            )?;
            let mut prior:Option<&Event> = None;
            for bar in plan.measures.iter().take_while(|b| b.id != e.bar) {
                for f in plan.events.iter().filter(|x| {
                    x.bar == bar.id
                        && x.staff == e.staff
                        && std::mem::discriminant(&x.kind) == std::mem::discriminant(&e.kind)
                }) {
                    // Voice order may run backwards after an XML backup.
                    if prior.is_none_or(|v|i128::from(v.at.num)*i128::from(f.at.den)<i128::from(f.at.num)*i128::from(v.at.den)){
                        prior = Some(f)
                    }
                }
            }
            require(
                prior.is_some_and(|old| old.kind != e.kind) && roles.insert((sys.id, role, id)),
                "kein Wechsel",
            )?;
        } else {
            let key = (sys.page, sys.id, role);
            require(
                order.replace(key).is_none_or(|old| old < key),
                "Reihenfolge freier Beschriftungen",
            )?;
            let scope = if role == ExtraKind::PageNumber {
                sys.page
            } else {
                sys.id
            };
            require(
                id > 0
                    && !plan.measures.iter().any(|bar| bar.id == id)
                    && original.is_none()
                    && !plan.source.iter().any(|x| x.id == id)
                    && !plan.links.iter().any(|x| x.id == id)
                    && roles.insert((scope, role, 0))
                    && match role {
                        ExtraKind::Title | ExtraKind::Instrument => sys.id == 0,
                        ExtraKind::PageNumber => {
                            sys.page > 0
                                && scene
                                    .layout
                                    .systems
                                    .iter()
                                    .find(|t| t.page == sys.page)
                                    .is_some_and(|t| t.id == sys.id)
                        }
                        ExtraKind::BarNumber => sys.id > 0,
                        _ => false,
                    },
                "Beschriftungsrolle",
            )?;
        }
        let first = page.paths.len();
        let known = covers.entry(sys.page).or_default();
        known.resize(first, None);
        for (index, src) in item.metric.ink.iter().enumerate() {
            require(src.owners == [id] && src.link.is_none(), "Zusatzpfad")?;
            let mut path = src.clone();
            translate(&mut path, item.point)?;
            let (bbox, parts) = cover(&path)?;
            require(inside(paper, bbox), "Zusatz außerhalb Rand")?;
            for (i, p) in page.paths.iter().enumerate() {
                // Only the five background lines of the bound staff may
                // traverse a courtesy glyph. Check verticals and all other ink.
                if role == ExtraKind::Courtesy && p.stroke_sp == Some(0.1) && p.link.is_none() {
                    let lane = original
                        .and_then(|e| e.staff.checked_sub(1))
                        .ok_or_else(|| bad("Ankündigungszeile"))?;
                    let mid = *sys
                        .staff_mid_y
                        .get(usize::from(lane))
                        .ok_or_else(|| bad("Ankündigungszeile"))?;
                    if (-2..=2).any(|k| {
                        let y = mid + f64::from(k);
                        p.commands
                            == [
                                Command::Move(point(sys.bounds.left + 0.05, y)),
                                Command::Line(point(sys.bounds.right - 0.05, y)),
                            ]
                    }) {
                        continue;
                    }
                }
                if known[i].is_none() {
                    known[i] = Some(cover(p)?);
                }
                let (area, other) = known[i].as_ref().ok_or_else(|| bad("Umriss"))?;
                let min = if i < first { style.gap_sp } else { 0. };
                if gap(*area, bbox) > min {
                    continue;
                }
                require(
                    !other.iter().any(|a| {
                        parts.iter().any(|b| {
                            let d = gap(*a, *b);
                            d == 0. || d < min
                        })
                    }),
                    format!("{role:?} {id} gegen Pfad {i}"),
                )?;
            }
            records.push(Record {
                page: sys.page,
                index: page.paths.len(),
                system: sys.id,
                owners: vec![id],
                origin: Origin::Supplement {
                    kind: role,
                    anchor: Anchor {
                        event: id,
                        system: sys.id,
                        point: item.point,
                    },
                    index,
                },
            });
            page.paths.push(path);
            known.push(Some((bbox, parts)));
        }
    }
    Ok((out, records))
}
