use super::*;
pub(crate) fn line(q: &Path, u: Point, v: Point) -> bool {
    q.link.is_none()
        && !q.fill
        && q.stroke_sp == Some(0.1)
        && q.rgb == [0; 3]
        && q.commands == [Command::Move(u), Command::Line(v)]
}
pub(crate) fn bounds(q: &Path) -> Option<Bounds> {
    let mut b = Bounds {
        left: f64::INFINITY,
        top: f64::INFINITY,
        right: f64::NEG_INFINITY,
        bottom: f64::NEG_INFINITY,
    };
    if !matches!(q.commands.first(), Some(Command::Move(_)))
        || q.stroke_sp.is_some_and(|x| !x.is_finite() || x <= 0.)
        || (!q.fill && q.stroke_sp.is_none())
    {
        return None;
    }
    let pad = q.stroke_sp.unwrap_or_default() / 2.;
    for c in &q.commands {
        let points = match *c {
            Command::Move(v) | Command::Line(v) => vec![v],
            Command::Cubic(x, y, z) => vec![x, y, z],
            Command::Close => vec![],
        };
        for v in points {
            if !v.x.is_finite() || !v.y.is_finite() {
                return None;
            }
            b.left = b.left.min(v.x - pad);
            b.right = b.right.max(v.x + pad);
            b.top = b.top.min(v.y - pad);
            b.bottom = b.bottom.max(v.y + pad);
        }
    }
    (b.left < b.right && b.top < b.bottom).then_some(b)
}
pub(super) fn check(a: &mut Audit, p: &Plan, s: &Scene, y: &Style, scope: Option<&framed::Scope>) {
    let l = &s.layout;
    let pt = |x, y| Point { x, y };
    a.require(
        y.sp_mm.is_finite()
            && y.sp_mm > 0.
            && y.paper_mm.iter().all(|v| v.is_finite() && *v > 0.)
            && y.margins_sp
                .iter()
                .chain([&y.gap_sp, &y.staff_gap_sp, &y.system_gap_sp])
                .all(|v| v.is_finite() && *v >= 0.),
        "Stil",
    );
    a.require(
        !s.pages.is_empty()
            && l.systems
                .iter()
                .flat_map(|u| u.bars.iter().copied())
                .eq(p.measures.iter().map(|b| b.id)),
        "Systemfolge",
    );
    a.require(
        unique(l.anchors.iter().map(|v| v.event))
            && l.anchors.iter().all(|v| {
                v.point.x.is_finite()
                    && v.point.y.is_finite()
                    && p.events.iter().any(|e| e.id == v.event)
            }),
        "Anker",
    );
    let mut background = Set::new();
    for (idx, u) in l.systems.iter().enumerate() {
        let Some(page) = s.pages.get(u.page) else {
            a.failures.push(format!("System {idx} Seite"));
            continue;
        };
        let b = u.bounds;
        let left = b.left + 0.05;
        let right = b.right - 0.05;
        a.require(
            u.id == idx
                && left < right
                && b.top < b.bottom
                && b.left >= y.margins_sp[0]
                && b.top >= y.margins_sp[1]
                && b.right <= y.paper_mm[0] / y.sp_mm - y.margins_sp[2]
                && b.bottom <= y.paper_mm[1] / y.sp_mm - y.margins_sp[3]
                && !u.bars.is_empty()
                && !u.staff_mid_y.is_empty()
                && u.staff_mid_y
                    .windows(2)
                    .all(|v| v[1] - v[0] >= 4. + y.staff_gap_sp),
            format!("System {idx}"),
        );
        if idx > 0 {
            let prev = &l.systems[idx - 1];
            a.require(
                prev.page < u.page
                    || (prev.page == u.page && prev.bounds.bottom + y.system_gap_sp <= b.top),
                "Systemabstand",
            );
        }
        for (staff, mid) in u.staff_mid_y.iter().enumerate() {
            a.require(mid - 2. >= b.top && mid + 2. <= b.bottom, "Zeilenmitte");
            for k in -2..=2 {
                let h = mid + f64::from(k);
                let mut count = 0;
                for (j, q) in page.paths.iter().enumerate() {
                    if line(q, pt(left, h), pt(right, h)) {
                        count += 1;
                        background.insert((u.page, j));
                        let allowed = |e: &Event| {
                            e.visible
                                && usize::from(e.staff) == staff + 1
                                && (u.bars.contains(&e.bar)
                                    || scope.is_some_and(|v| v.repeats.contains(&(idx, e.id))))
                        };
                        a.require(
                            q.owners
                                .iter()
                                .all(|id| p.events.iter().any(|e| e.id == *id && allowed(e)))
                                && scope.is_none_or(|v| {
                                    v.lines.get(&(idx, staff + 1)).is_some_and(|ids| {
                                        ids.len() == q.owners.len()
                                            && q.owners.iter().all(|id| ids.contains(id))
                                    })
                                })
                                && p.events
                                    .iter()
                                    .filter(|e| allowed(e) && e.print_note.is_some())
                                    .all(|e| q.owners.contains(&e.id)),
                            "Linienbesitzer",
                        );
                    }
                }
                a.require(count == 1, format!("System {idx} Zeile {staff} Linie {k}"));
            }
        }
    }
    for (n, page) in s.pages.iter().enumerate() {
        a.require(
            !page.paths.is_empty() && l.systems.iter().any(|u| u.page == n),
            format!("Seite {n} leer"),
        );
        for (j, q) in page.paths.iter().enumerate() {
            a.require(
                unique(&q.owners)
                    && q.owners.iter().all(|id| {
                        p.events.iter().any(|e| e.id == *id)
                            || scope.is_some_and(|v| v.free.get(&(n, j)) == Some(id))
                    })
                    && q.link.is_none_or(|id| {
                        p.links
                            .iter()
                            .any(|r| r.id == id && q.owners.iter().all(|o| r.events.contains(o)))
                    }),
                format!("Pfad {n}/{j}"),
            );
            a.require(
                bounds(q).is_some_and(|b| {
                    b.left >= 0.
                        && b.top >= 0.
                        && b.right * y.sp_mm <= y.paper_mm[0]
                        && b.bottom * y.sp_mm <= y.paper_mm[1]
                }),
                format!("Kontur {n}/{j}"),
            );
        }
    }
    let mut bodies = Vec::new();
    for e in p.events.iter().filter(|e| e.print_note.is_some()) {
        let Some(v) = l.anchors.iter().find(|v| v.event == e.id) else {
            a.failures.push(format!("Anker fehlt {}", e.id));
            continue;
        };
        let Some(u) = l.systems.get(v.system) else {
            a.failures.push("System fehlt".into());
            continue;
        };
        a.require(
            u.bars.contains(&e.bar)
                && e.visible
                && e.staff != 0
                && usize::from(e.staff) <= u.staff_mid_y.len(),
            format!("Zuordnung {}", e.id),
        );
        let Some(page) = s.pages.get(u.page) else {
            continue;
        };
        let body = page
            .paths
            .iter()
            .enumerate()
            .find(|(j, q)| {
                !background.contains(&(u.page, *j))
                    && (q.owners == [e.id] || e.kind==EventKind::Rest && q.owners.contains(&e.id) && crate::z2::silent_group(p.events.iter(),&q.owners,e))
                    && q.link.is_none()
                    && q.fill
                    && q.rgb != [255; 3]
            })
            .and_then(|(i, q)| bounds(q).map(|b|(i,b)));
        let Some((index,b)) = body else {
            a.failures.push(format!("Körper fehlt {}", e.id));
            continue;
        };
        if e.kind == EventKind::Rest {
            // A whole rest hangs below a line. Its origin need not intersect its ink.
            a.open(format!("Pausenumriss am Anker separat belegen {}", e.id));
        } else {
            a.require(
                v.point.x >= b.left
                    && v.point.x <= b.right
                    && v.point.y >= b.top
                    && v.point.y <= b.bottom,
                format!("Körper versetzt {}", e.id),
            );
        }
        if page.paths[index].owners[0]==e.id {bodies.push((u.page, e, b));}
    }
    for (j, (n, e, b)) in bodies.iter().enumerate() {
        for (m, f, c) in &bodies[..j] {
            if n == m
                && b.left < c.right
                && c.left < b.right
                && b.top < c.bottom
                && c.top < b.bottom
            {
                // Recheck the same simultaneous heads in page coordinates.
                // Keep the strict overlap check for rests and unrelated ink.
                if e.staff == f.staff && e.bar == f.bar && e.at == f.at
                    && e.voice != f.voice && e.grace.is_none() && f.grace.is_none()
                    && matches!(e.kind, EventKind::Head { .. })
                    && matches!(f.kind, EventKind::Head { .. })
                    && crate::z2::heads_clear(*b, *c)
                {
                    continue;
                }
                let msg = format!("Überdeckung {} / {}", e.id, f.id);
                if b == c || e.kind == EventKind::Rest || f.kind == EventKind::Rest {
                    a.failures.push(msg)
                } else {
                    a.open(msg)
                }
            }
        }
    }
    for r in &p.links {
        if matches!(r.kind, LinkKind::Beam(_) | LinkKind::Tie | LinkKind::Slur) {
            for id in &r.events {
                let ok = l
                    .anchors
                    .iter()
                    .find(|v| v.event == *id)
                    .and_then(|v| l.systems.get(v.system))
                    .and_then(|u| s.pages.get(u.page))
                    .is_some_and(|pg| {
                        pg.paths.iter().any(|q| {
                            q.link == Some(r.id) && q.owners.contains(id) && q.owners.len() > 1
                        })
                    });
                a.require(ok, format!("Link {} bei {}", r.id, id));
            }
        }
    }
}
