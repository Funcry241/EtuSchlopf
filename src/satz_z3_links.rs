use super::*;
pub(super) fn stroke(g: &Link, commands: Vec<Command>, width: f64) -> Path {
    Path {
        owners: g.events.clone(),
        link: Some(g.id),
        commands,
        rgb: [0; 3],
        fill: false,
        stroke_sp: Some(width),
    }
}
impl World<'_> {
    pub(super) fn links(&mut self, p: &Plan, segments: &[Segment]) -> Outcome<()> {
        let mut ids = Set::new();
        let mut levels = Set::new();
        let mut used = 0;
        // Fixed obstacles precede free curves in planning. Publication
        // retains the original link order and each segment's order.
        let first_mark = self.marks.len();
        let order: Map<_, _> = p.links.iter().enumerate().map(|(i, g)| (g.id, i)).collect();
        let flexible = |g: &Link| matches!(g.kind, LinkKind::Tie | LinkKind::Slur);
        for g in p
            .links
            .iter()
            .filter(|g| !flexible(g))
            .chain(p.links.iter().filter(|g| flexible(g)))
        {
            require(
                ids.insert(g.id)
                    && !g.events.is_empty()
                    && g.events.iter().collect::<Set<_>>().len() == g.events.len()
                    && g.events.iter().all(|id| {
                        self.anchors.contains_key(id)
                            && (self.bodies.contains_key(id)
                                || matches!(g.kind, LinkKind::Octave(_)))
                    }),
                format!("Link {} ohne eindeutige Körper", g.id),
            )?;
            let first = g.events[0];
            let last = *g.events.last().unwrap();
            let a = self.anchors[&first];
            let b = self.anchors[&last];
            let from = self.events[&first];
            let to = self.events[&last];
            match &g.kind {
                LinkKind::Octave(n) => {
                    used += self.octave(g, *n, segments)?;
                }
                LinkKind::Beam(n) => {
                    self.beam(p, g, *n, None, &mut levels)?;
                }
                LinkKind::Other(k) if k.starts_with("hook:") => {
                    let fields: Vec<_> = k.split(':').collect();
                    let ["hook", level, dir] = fields.as_slice() else {
                        return fail("Hakenkennung");
                    };
                    let n = level.parse::<u8>().map_err(|_| bad("Hakenebene"))?;
                    require(
                        n > 1 && matches!(*dir, "forward" | "backward"),
                        "Hakenrichtung",
                    )?;
                    self.beam(p, g, n, Some(*dir == "forward"), &mut levels)?;
                }
                LinkKind::Tie | LinkKind::Slur => {
                    require(
                        g.events.len() == 2
                            && a.system <= b.system
                            && from.staff == to.staff
                            && !from.heads.is_empty()
                            && !to.heads.is_empty(),
                        "Bogenendpunkte",
                    )?;
                    if g.kind == LinkKind::Tie {
                        require(
                            from.end == to.at
                                && p.tie_voices_match(from, to)
                                && from.heads == to.heads
                                && from.kind == to.kind,
                            "Haltebogen",
                        )?
                    }
                    let margin = self.style.gap_sp + 0.1;
                    let y1 = self.bodies[&first].top - margin;
                    let y2 = self.bodies[&last].top - margin;
                    let lane = usize::from(from.staff - 1);
                    let height = if g.kind == LinkKind::Tie { 1. } else { 2. };
                    for i in a.system..=b.system {
                        let t = &self.layout.systems[i];
                        let mid = *t.staff_mid_y.get(lane).ok_or_else(|| bad("Bogenzeile"))?;
                        let incoming = i > a.system;
                        let outgoing = i < b.system;
                        let (left, right) = if segments.is_empty() {
                            (t.bounds.left + 0.5, t.bounds.right - 0.5)
                        } else {
                            let mut ss =
                                segments.iter().filter(|s| s.link == g.id && s.system == i);
                            let s = ss.next().ok_or_else(|| bad("fehlendes Segment"))?;
                            require(
                                ss.next().is_none()
                                    && s.incoming == incoming
                                    && s.outgoing == outgoing
                                    && s.left >= t.bounds.left
                                    && s.right <= t.bounds.right
                                    && s.left < s.right,
                                "Segmentgrenzen",
                            )?;
                            used += 1;
                            (s.left + 0.06, s.right - 0.06)
                        };
                        let x = if incoming { left } else { a.point.x };
                        let z = if outgoing { right } else { b.point.x };
                        require(
                            x >= t.bounds.left && x < z && z <= t.bounds.right,
                            "Bogenlänge",
                        )?;
                        let y = if incoming {
                            mid + (y2 - self.layout.systems[b.system].staff_mid_y[lane])
                        } else {
                            y1
                        };
                        let v = if outgoing {
                            mid + (y1 - self.layout.systems[a.system].staff_mid_y[lane])
                        } else {
                            y2
                        };
                        // Seek the shortest clear attachment first. The same
                        // contour test is repeated with every later mark in
                        // the complete scene, including the other systems.
                        let opposite = |value: f64, id: Id| {
                            let body = self.bodies[&id];
                            value + (body.bottom - body.top) + 2. * margin
                        };
                        // Eine Unterstimme zieht ihren Haltebogen nach unten. Oben
                        // läge er bei der fremden Stimme und gälte als deren Bogen.
                        let sides: &[&[bool]] = if g.kind == LinkKind::Tie
                            && (self.under_other_voice(from) || self.under_other_voice(to))
                        {
                            &[&[true], &[false]]
                        } else {
                            &[&[false, true]]
                        };
                        if g.kind == LinkKind::Tie {
                            let span = haltebogen::Span {
                                sys: i,
                                // Der Anker steht am linken Kopfrand, nicht in der Mitte.
                                x: [
                                    if incoming { left } else { self.head_mid(first) },
                                    if outgoing { right } else { self.head_mid(last) },
                                ],
                                y: if incoming || outgoing {
                                    // Am Zeilenwechsel zählt nur der Kopf dieser Zeile.
                                    let (id, sys) = if incoming { (b, b.system) } else { (a, a.system) };
                                    [mid + (id.point.y - self.layout.systems[sys].staff_mid_y[lane]); 2]
                                } else {
                                    [a.point.y, b.point.y]
                                },
                                incoming,
                                outgoing,
                            };
                            let below = self.tie_below(from, to);
                            if let Some(arc) = self.close_tie(g, &span, below)? {
                                self.marks.push(arc);
                                continue;
                            }
                        }
                        let mut best = None;
                        let mut clean = false;
                        // Preserve the usual attachments on either side before
                        // offering a more distant edge around a stem. A new
                        // alternative must not displace a clear ordinary tie.
                        let past = self.bodies[&first].right - a.point.x + margin;
                        let before = b.point.x - self.bodies[&last].left + margin;
                        let ordinary = [
                            (0., 0.),
                            (0.6, 0.6),
                            (1., 1.),
                            (1.25, 1.25),
                            (1.5, 1.5),
                            (1.5, 0.6),
                            (0.6, 1.5),
                            (2., 1.),
                            (1., 2.),
                        ];
                        let lateral = [
                            (past, 0.),
                            (past, before),
                            (past, 1.),
                            (past, 1.5),
                            (past + margin, 0.),
                            (past + margin, before),
                            (past + margin, 1.),
                            (past + margin, 1.5),
                            (past + 2. * margin, before),
                            (past + 2. * margin, 1.),
                            (0., before), (0., before + margin), (0.6, before),
                            (0.6, before + margin), (1., before + margin),
                            (past, before + margin), (past + margin, before + margin),
                            (0., 1.5), (0., 2.), (0.6, 2.), (1.5, 2.), (2., 1.5),
                        ];
                        'choice: for (sides, offsets) in sides.iter().flat_map(|&sides| {
                            [(sides, ordinary.as_slice()), (sides, lateral.as_slice())]
                        }) {
                            for step in 0..=12 {
                                let lift = f64::from(step) / 4.;
                                for &below in sides {
                                    let (y, v, h) = if below {
                                        let y = opposite(y, first) + lift;
                                        let v = opposite(v, last) + lift;
                                        (y, v, y.max(v) + height)
                                    } else {
                                        (y - lift, v - lift, y.min(v) - lift - height)
                                    };
                                    for &(offset, end) in offsets {
                                        let begin = if incoming { x } else { x + offset };
                                        let finish = if outgoing { z } else { z - end };
                                        let d = (finish - begin) / 3.;
                                        if d <= 0. {
                                            continue;
                                        }
                                        if d < 0.4 && offset != 0. {
                                            continue;
                                        }
                                        let h=if incoming && g.kind==LinkKind::Tie && finish-begin<2.5 {
                                            let rise=((finish-begin)*0.4).clamp(0.35,1.);
                                            if below {y.max(v)+rise} else {y.min(v)-rise}
                                        }else{h};
                                        let commands = vec![
                                            Command::Move(point(begin, y)),
                                            Command::Cubic(
                                                point(begin + d, h),
                                                point(finish - d, h),
                                                point(finish, v),
                                            ),
                                        ];
                                        let arc =
                                            Mark::new(stroke(g, commands, 0.12), i, Role::Arc)?;
                                        let free =
                                            self.marks.iter().filter(|m| m.sys == i).all(|m| {
                                                gap(arc.b, m.b) >= self.style.gap_sp
                                                    || arc.parts.iter().all(|u| {
                                                        m.parts.iter().all(|v| {
                                                            gap(*u, *v) >= self.style.gap_sp
                                                        })
                                                    })
                                            });
                                        if free {
                                            best = Some(arc);
                                            clean = true;
                                            break 'choice;
                                        }
                                        if best.is_none() {
                                            best = Some(arc);
                                        }
                                    }
                                }
                            }
                        }
                        if !clean
                            && let Some(clear) = self.asymmetric_arc(
                                g,
                                i,
                                [x, z],
                                [incoming, outgoing],
                                [y, v],
                                [opposite(y, first), opposite(v, last)],
                            )?
                        {
                            best = Some(clear);
                        }
                        self.marks.push(best.ok_or_else(|| bad("Bogen"))?);
                    }
                }
                _ => return fail(format!("fehlende Zeichenvorschrift {} {:?}", g.id, g.kind)),
            }
        }
        self.marks[first_mark..]
            .sort_by_key(|m| m.path.link.and_then(|id| order.get(&id).copied()));
        require(used == segments.len(), "fremde Segmente")
    }
    /// Im selben System schlägt zur selben Zeit eine andere Stimme an, deren
    /// Köpfe alle höher liegen.
    pub(super) fn under_other_voice(&self, tied: &Event) -> bool {
        let top = self.bodies[&tied.id].top;
        let mut others = self
            .events
            .values()
            .filter(|e| {
                e.staff == tied.staff
                    && e.at == tied.at
                    && e.voice != tied.voice
                    && !e.heads.is_empty()
            })
            .filter_map(|e| self.bodies.get(&e.id))
            .peekable();
        others.peek().is_some() && others.all(|b| b.top < top)
    }
    // A stem, ledger or inner note may obstruct only one end. Keep the
    // endpoints at system breaks fixed. Test both independent offsets,
    // still using the full contour clearance before accepting the curve.
    fn asymmetric_arc(
        &self,
        g: &Link,
        i: usize,
        [x, z]: [f64; 2],
        [incoming, outgoing]: [bool; 2],
        high: [f64; 2],
        low: [f64; 2],
    ) -> Outcome<Option<Mark>> {
        let margin = self.style.gap_sp + 0.1;
        let height = if g.kind == LinkKind::Tie { 1. } else { 2. };

        let mut offsets = vec![];
        for j in 0..=14 {
            for k in 0..=14 {
                let start = if incoming { x } else { x + f64::from(j) * 0.25 };
                let finish = if outgoing { z } else { z - f64::from(k) * 0.25 };
                if finish - start >= 1.15 && (!incoming || j == 0) && (!outgoing || k == 0) {
                    offsets.push((j + k, start, finish));
                }
            }
        }
        offsets.sort_by_key(|x| x.0);
        let near = self
            .marks
            .iter()
            .filter(|m| m.sys == i && m.b.left <= z + margin && m.b.right >= x - margin)
            .collect::<Vec<_>>();
        for lift in 0..=19 {
            for below in [false, true] {
                let mul = if below { 1. } else { -1. };
                for rise in [0., 1., -0.5, 2., -1., 3., 4.] {
                    let yl = if below { low[0] } else { high[0] };
                    let yr = if below { low[1] } else { high[1] };
                    let yt = yl + mul * f64::from(lift) * 0.25;
                    let yu = yr + mul * (f64::from(lift) * 0.25 + rise);
                    let h = if below {
                        yt.max(yu) + height
                    } else {
                        yt.min(yu) - height
                    };
                    for &(_, begin, finish) in &offsets {
                        let d = (finish - begin) / 3.;
                        let p1 = point(begin, yt);
                        let p2 = point(finish, yu);
                        let tol = margin - 0.03;
                        if [p1, p2].iter().any(|q| {
                            near.iter().any(|m| {
                                gap(
                                    Bounds {
                                        left: q.x,
                                        right: q.x,
                                        top: q.y,
                                        bottom: q.y,
                                    },
                                    m.b,
                                ) < tol
                                    && m.parts.iter().any(|w| {
                                        gap(
                                            Bounds {
                                                left: q.x,
                                                right: q.x,
                                                top: q.y,
                                                bottom: q.y,
                                            },
                                            *w,
                                        ) < tol
                                    })
                            })
                        }) {
                            continue;
                        }
                        let arc = Mark::new(
                            stroke(
                                g,
                                vec![
                                    Command::Move(p1),
                                    Command::Cubic(point(begin + d, h), point(finish - d, h), p2),
                                ],
                                0.12,
                            ),
                            i,
                            Role::Arc,
                        )?;
                        if near.iter().all(|m| {
                            gap(arc.b, m.b) >= self.style.gap_sp
                                || arc.parts.iter().all(|u| {
                                    m.parts.iter().all(|v| gap(*u, *v) >= self.style.gap_sp)
                                })
                        }) {
                            return Ok(Some(arc));
                        }
                    }
                }
            }
        }
        Ok(None)
    }
    fn beam(
        &mut self,
        p: &Plan,
        g: &Link,
        n: u8,
        hook: Option<bool>,
        levels: &mut Set<(Id, u8)>,
    ) -> Outcome<()> {
        require(
            (1..=8).contains(&n)
                && if hook.is_some() {
                    g.events.len() == 1
                } else {
                    g.events.len() >= 2
                },
            "Balkenumfang",
        )?;
        let first = g.events[0];
        let sys = self.anchors[&first].system;
        let mut primary = p.links.iter().filter(|l| {
            l.kind == LinkKind::Beam(1) && l.events.windows(g.events.len()).any(|s| s == g.events)
        });
        let main = primary.next().ok_or_else(|| bad("kein Hauptbalken"))?;
        require(primary.next().is_none(), "mehrere Hauptbalken")?;
        let mut points = vec![];
        let mut direction = None;
        for &id in &g.events {
            require(
                levels.insert((id, n))
                    && self.anchors[&id].system == sys
                    && !self.events[&id].heads.is_empty(),
                format!("Balkenzuordnung {id}/{n}"),
            )?;
            let (base, tip) = *self
                .stems
                .get(&id)
                .ok_or_else(|| bad(format!("fehlender Hals {id}")))?;
            let sign = (base.y - tip.y).signum();
            require(
                direction.replace(sign).is_none_or(|old| old == sign),
                "gegenläufige Hälse",
            )?;
            // Independently translated tips on a horizontal beam may fall
            // on two neighbouring floats. Build secondary bands outward
            // from the outer bound, never subtract from the required gap.
            let mut reference = tip.y;
            if n > 1 {
                let (mut lo, mut hi) = (tip.y, tip.y);
                for carrier in &main.events {
                    let y = self
                        .stems
                        .get(carrier)
                        .ok_or_else(|| bad("Balkenträger"))?
                        .1
                        .y;
                    lo = lo.min(y);
                    hi = hi.max(y);
                }
                if (hi-lo) <= 8.*f64::EPSILON*lo.abs().max(hi.abs()).max(1.) {
                    reference = if sign > 0. { hi } else { lo };
                }
            }
            let mut y = reference + sign * f64::from(n - 1) * 0.75;
            if n>1 {
                // Outward rounding keeps the drawn band at the stipulated gap.
                for _ in 1..n {y=if sign>0.{y.next_up()}else{y.next_down()};}
            }
            require(
                (base.y - y) * sign >= 1. && points.last().is_none_or(|p: &Point| p.x < tip.x),
                "Balkenhöhe oder Reihenfolge",
            )?;
            if n > 1 {
                require(
                    p.links.iter().any(|l| {
                        l.kind == LinkKind::Beam(n - 1)
                            && l.events.windows(g.events.len()).any(|s| s == g.events)
                    }),
                    "fehlende Zwischenebene",
                )?
            }
            points.push(point(tip.x, y));
        }
        if let Some(forward) = hook {
            let index = main.events.iter().position(|id| *id == first).unwrap();
            let neighbor = index
                .checked_add_signed(if forward { 1 } else { -1 })
                .and_then(|i| main.events.get(i))
                .ok_or_else(|| bad("Haken ohne Nachbar"))?;
            let tip = self.stems.get(neighbor).ok_or_else(|| bad("Hakenhals"))?.1;
            let a = points[0];
            let dx = tip.x - a.x;
            require(dx.abs() > 1., "zu kurzer Haken")?;
            points.push(point(
                a.x + dx.signum(),
                a.y + (tip.y - self.stems[&first].1.y) / dx.abs(),
            ));
        }
        let a = points[0];
        let b = *points.last().unwrap();
        for t in &points {
            require(
                (t.y - a.y - (b.y - a.y) * (t.x - a.x) / (b.x - a.x)).abs() < 1e-7,
                "Hälse nicht auf Balken",
            )?
        }
        let mut path = stroke(
            g,
            vec![
                Command::Move(point(a.x, a.y - 0.25)),
                Command::Line(point(b.x, b.y - 0.25)),
                Command::Line(point(b.x, b.y + 0.25)),
                Command::Line(point(a.x, a.y + 0.25)),
                Command::Close,
            ],
            0.,
        );
        path.fill = true;
        path.stroke_sp = None;
        let mut beam = Mark::new(path, sys, Role::Beam(n))?;
        let lerp = |t: f64| point(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
        beam.parts = (0..64)
            .map(|i| {
                let mut b = rect(
                    &[lerp(f64::from(i) / 64.), lerp(f64::from(i + 1) / 64.)],
                    0.,
                );
                b.top -= 0.25;
                b.bottom += 0.25;
                b
            })
            .collect();
        self.marks.push(beam);
        Ok(())
    }
}
impl World<'_> {
    fn octave(&mut self, g: &Link, n: i8, segs: &[Segment]) -> Outcome<usize> {
        require(
            matches!(n.unsigned_abs(), 12 | 24 | 36) && g.events.len() >= 2,
            "Oktavierung",
        )?;
        let first = g.events[0];
        let last = *g.events.last().unwrap();
        let start = self.anchors[&first];
        let end = self.anchors[&last];
        let lane = usize::from(self.events[&first].staff - 1);
        let dy = start.point.y - self.layout.systems[start.system].staff_mid_y[lane];
        let mut prev = None;
        for id in &g.events {
            let a = self.anchors[id];
            let e = self.events[id];
            let tag = if *id == first {
                "octave:start"
            } else if *id == last {
                "octave:stop"
            } else {
                "octave:continue"
            };
            require(
                matches!(&e.kind,EventKind::Other(k) if k==tag)
                    && e.staff == self.events[&first].staff
                    && prev.is_none_or(|(s, x)| s < a.system || s == a.system && x < a.point.x)
                    && self.bodies.contains_key(id) == (*id == first),
                "Oktavanker",
            )?;
            require(
                (a.point.y - self.layout.systems[a.system].staff_mid_y[lane] - dy).abs() < 1e-6,
                "Oktavhöhe",
            )?;
            prev = Some((a.system, a.point.x));
        }
        let mut used = 0;
        let pad = self.style.gap_sp + 0.07;
        for i in start.system..=end.system {
            let t = &self.layout.systems[i];
            let y = *t.staff_mid_y.get(lane).ok_or_else(|| bad("Oktavzeile"))? + dy;
            let mut left = t.bounds.left;
            let mut right = t.bounds.right;
            if !segs.is_empty() {
                let mut it = segs.iter().filter(|s| s.link == g.id && s.system == i);
                let u = it.next().ok_or_else(|| bad("Oktavsegment"))?;
                require(
                    it.next().is_none()
                        && u.incoming == (i > start.system)
                        && u.outgoing == (i < end.system)
                        && u.left >= left
                        && u.right <= right
                        && u.left < u.right,
                    "Oktavgrenze",
                )?;
                used += 1;
                left = u.left;
                right = u.right;
            }
            let mut x = if i == start.system {
                self.marks
                    .iter()
                    .filter(|m| m.sys == i && m.path.owners == [first] && m.path.link.is_none())
                    .map(|m| m.b.right)
                    .reduce(f64::max)
                    .ok_or_else(|| bad("Oktavtext fehlt"))?
                    + pad
            } else {
                left + 0.06
            };
            let mut cmds=Vec::new();
            if i>start.system {
                let (prefix,after)=octave_prefix(n,x,y);
                cmds=prefix;x=after;
            }
            let z = if i == end.system {
                end.point.x
            } else {
                right - 0.06
            };
            require(x < z && z - x < 10000., "Oktavlänge")?;
            let mut holes = vec![];
            for id in &g.events[1..g.events.len() - 1] {
                let event = self.events[id];
                if self.anchors[id].system == i {
                    for (oid, e) in &self.events {
                        if e.at == event.at
                            && e.staff == event.staff
                            && e.bar == event.bar
                            && matches!(&e.kind, EventKind::Text(_))
                            && self.anchors.get(oid).is_some_and(|a| a.system == i)
                        {
                            for m in self.marks.iter().filter(|m| m.sys == i && m.id() == *oid) {
                                holes.push((m.b.left - pad, m.b.right + pad))
                            }
                        }
                    }
                }
            }
            holes.sort_by(|a, b| a.0.total_cmp(&b.0));
            let before=cmds.len();
            for (stop, next) in holes.into_iter().chain([(z, z)]) {
                let until = stop.min(z);
                while x < until {
                    cmds.extend([
                        Command::Move(point(x, y)),
                        Command::Line(point((x + 0.65).min(until), y)),
                    ]);
                    x += 1.;
                }
                x = x.max(next);
            }
            require(cmds.len()>before, "Oktavlinie verdeckt")?;
            if i == end.system {
                cmds.extend([
                    Command::Move(point(z, y)),
                    Command::Line(point(z, y + f64::from(n.signum()))),
                ])
            }
            self.marks
                .push(Mark::new(stroke(g, cmds, 0.1), i, Role::Arc)?);
        }
        Ok(used)
    }
}
