use super::*;
fn line(a: Point, b: Point, owners: Vec<Id>) -> Path {
    Path {
        owners,
        link: None,
        commands: vec![Command::Move(a), Command::Line(b)],
        rgb: [0; 3],
        fill: false,
        stroke_sp: Some(0.1),
    }
}
impl World<'_> {
    pub(super) fn frame(&self, ends: &[(Id, usize, f64)], out: &mut [Page]) -> Outcome<()> {
        let mut used = 0;
        for sys in &self.layout.systems {
            let b = sys.bounds;
            require(b.right - b.left > 0.2, "Systembreite")?;
            let page = &mut out[sys.page];
            let marks = || {
                self.marks
                    .iter()
                    .filter(|m| m.sys == sys.id && m.role == Role::Body)
            };
            for (i, y) in sys.staff_mid_y.iter().enumerate() {
                let owners: Vec<_> = marks()
                    .filter(|m| usize::from(self.events[&m.id()].staff) == i + 1)
                    .flat_map(|m|m.path.owners.iter().copied())
                    .collect();
                for k in -2..=2 {
                    let y = y + f64::from(k);
                    page.paths.push(line(
                        point(b.left + 0.05, y),
                        point(b.right - 0.05, y),
                        owners.clone(),
                    ));
                }
            }
            let top = sys.staff_mid_y[0] - 2.;
            let bottom = sys.staff_mid_y.last().unwrap() + 2.;
            let mut left = b.left;
            let mut bars = vec![(left + 0.05, 0.1, marks().flat_map(|m|m.path.owners.iter().copied()).collect())];
            let mut prior = None;
            for &bar in &sys.bars {
                let right = if ends.is_empty() && sys.bars.len() == 1 {
                    b.right
                } else {
                    let mut rows = ends.iter().filter(|(id, i, _)| *id == bar && *i == sys.id);
                    let r = rows
                        .next()
                        .ok_or_else(|| bad(format!("fehlendes Taktende {bar}")))?;
                    require(rows.next().is_none(), "doppeltes Taktende")?;
                    used += 1;
                    r.2
                };
                require(right > left + 0.2 && right <= b.right, "Taktgrenze")?;
                let mut ids = vec![];
                for m in marks().filter(|m| self.events[&m.id()].bar == bar) {
                    // A change at an interior boundary belongs to the new
                    // measure in time, but its entire ink belongs to the
                    // immediately preceding bar. The stroke check below
                    // independently verifies the actual clearance.
                    let event = self.events[&m.id()];
                    let span = prior.filter(|_| matches!(event.kind, EventKind::Clef(_))
                        && self.bar_starts.get(&bar) == Some(&event.at))
                        .map_or((left, right), |previous| (previous, left));
                    require(
                        m.b.left >= span.0 && m.b.right <= span.1,
                        format!("Körper {} außerhalb Takt", m.id()),
                    )?;
                    ids.extend(m.path.owners.iter().copied())
                }
                let heavy = self.heavy.contains(&bar);
                let x = if heavy {
                    right - 0.25
                } else if sys.bars.last() == Some(&bar) {
                    right - 0.05
                } else {
                    right
                };
                for e in self
                    .events
                    .values()
                    .filter(|e| e.kind == EventKind::Barline && e.bar == bar)
                {
                    require(
                        self.anchors
                            .get(&e.id)
                            .is_some_and(|a| (a.point.x - x).abs() < 1e-6),
                        "Barline-Position",
                    )?;
                    ids.push(e.id);
                }
                if heavy {
                    require(right - left > 1.06, "Schlussbreite")?;
                    bars.push((right - 0.98, 0.16, ids.clone()));
                }
                bars.push((x, if heavy { 0.50 } else { 0.1 }, ids));
                prior = Some(left);
                left = right;
            }
            require((left - b.right).abs() < 1e-7, "offenes Systemende")?;
            for (x, width, owners) in bars {
                let a = point(x, top);
                let c = point(x, bottom);
                let area = rect(&[a, c], width / 2.);
                for m in self
                    .marks
                    .iter()
                    .filter(|m| self.layout.systems[m.sys].page == sys.page)
                {
                    if m.sys == sys.id && m.role == Role::Arc {
                        continue;
                    }
                    require(
                        !m.parts
                            .iter()
                            .any(|q| gap(*q, area) == 0. || gap(*q, area) < self.style.gap_sp),
                        format!("Taktstrich bei {x} schneidet {:?}", m.path.owners),
                    )?;
                }
                let mut path = line(a, c, owners);
                path.stroke_sp = Some(width);
                page.paths.push(path)
            }
        }
        require(used == ends.len(), "fremde Taktgrenze")
    }
}
pub(super) fn styles(p: &Plan, l: &Layout) -> Outcome<Set<Id>> {
    let xml = roxmltree::Document::parse(&p.print_xml).map_err(|_| bad("Taktquelle"))?;
    let measures: Vec<_> = xml
        .descendants()
        .filter(|n| n.has_tag_name("measure"))
        .collect();
    require(measures.len() == p.measures.len(), "Taktzahl")?;
    let mut heavy = Set::new();
    for (bar, node) in p.measures.iter().zip(measures) {
        let mut styles = vec![];
        for b in node.children().filter(|n| n.has_tag_name("barline")) {
            let children: Vec<_> = b.children().filter(|n| n.is_element()).collect();
            require(
                b.attribute("location").unwrap_or("right") == "right"
                    && children.len() <= 1
                    && children.iter().all(|n| n.has_tag_name("bar-style")),
                "Sondertaktstrich",
            )?;
            let name = children.first().map_or(Some("regular"), |n| n.text());
            require(
                matches!(name, Some("regular" | "light-heavy")),
                "unbekannter Taktstrich",
            )?;
            styles.push(name == Some("light-heavy"));
        }
        let sys = l
            .systems
            .iter()
            .find(|t| t.bars.contains(&bar.id))
            .ok_or_else(|| bad("Grenze ohne System"))?;
        let ids: Vec<_> = p
            .events
            .iter()
            .filter(|e| e.kind == EventKind::Barline && e.bar == bar.id)
            .map(|e| e.staff)
            .collect();
        require(
            styles.windows(2).all(|s| s[0] == s[1])
                && styles.len() <= 1
                && if styles.is_empty() {
                    ids.is_empty()
                } else {
                    ids.len() == sys.staff_mid_y.len()
                        && ids.iter().collect::<Set<_>>().len() == ids.len()
                },
            "widersprüchliche Taktgrenze",
        )?;
        if styles.first() == Some(&true) {
            heavy.insert(bar.id);
        }
    }
    Ok(heavy)
}
