use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub link: Id,
    pub system: usize,
    pub left: f64,
    pub right: f64,
    pub incoming: bool,
    pub outgoing: bool,
}
fn slot(e: &Event) -> Option<usize> {
    let role = match e.kind {
        EventKind::Clef(_) => 0,
        EventKind::Key(_) => 1,
        _ => return None,
    };
    Some(2 * usize::from(e.staff - 1) + role)
}
impl Model<'_> {
    pub(super) fn make_headers(&mut self, provider: Option<frame::KeyMeasure>) -> Outcome<()> {
        self.headers.clear();
        self.variant.clear();
        self.unsafe_start.clear();
        let mut changed = Set::new();
        let mut cache: Map<(Id, Id), Metric> = Map::new();
        let mut active = [None; 4];
        for (i, b) in self.p.measures.iter().enumerate() {
            let mut replace = [false; 4];
            let mut prefix = [None; 4];
            let mut following = active;
            let mut changes = Set::new();
            for c in &self.cols[self.ranges[i].clone()] {
                for id in &c.events {
                    let e = self.events[id];
                    let Some(k) = slot(e) else { continue };
                    if !changes.insert((k, e.at.num, e.at.den)) {
                        return Err(blocked(format!("ambiguous header change {id}")));
                    }
                    if e.at == b.start {
                        prefix[k] = Some(*id);
                        replace[k] = true
                    }
                    if !e.visible {
                        return Err(blocked(format!("invisible change {id}")));
                    }
                    if k % 2 == 1 && following[k].is_some() {
                        changed.insert(*id);
                    }
                    if k % 2 == 0
                        && let Some(key) = following[k + 1]
                    {
                        changed.insert(key);
                    }
                    following[k] = if matches!(&e.kind,EventKind::Key(k) if k=="0") {
                        if following[k].is_some() && self.signs[id].ink.is_empty() {
                            return Err(blocked(format!("key cancellation missing {id}")));
                        }
                        None
                    } else {
                        Some(*id)
                    };
                }
            }
            let mut x = stroke_gap(self.s) + 2. * HALF_BARLINE;
            let mut vertical = Extent::default();
            let mut copies = vec![];
            for role in 0..2 {
                let mut next = x;
                for k in [role, role + 2] {
                    if let Some(id) = active[k]
                        && !replace[k]
                    {
                        if role == 1 {
                            if replace[k - 1] && provider.is_none() {
                                self.unsafe_start.insert(
                                    i,
                                    format!(
                                        "new clef before retained key {id} needs an inline prefix"
                                    ),
                                );
                            } else if let Some(clef) = prefix[k - 1].or(active[k - 1]) {
                                if let Some(measure) = provider {
                                    if let std::collections::btree_map::Entry::Vacant(slot) =
                                        cache.entry((id, clef))
                                    {
                                        let v = measure(self.p, id, clef)?;
                                        input::check_metric(&v)?;
                                        if v.event != id || v.ink.is_empty() {
                                            return Err(blocked(format!(
                                                "invalid key variant {id}/{clef}"
                                            )));
                                        }
                                        slot.insert(v);
                                    }
                                    self.variant
                                        .insert((i, id), (clef, cache[&(id, clef)].clone()));
                                } else if changed.contains(&id) {
                                    self.unsafe_start.insert(
                                        i,
                                        format!("missing remeasured key {id} for clef {clef}"),
                                    );
                                }
                            } else {
                                self.unsafe_start
                                    .insert(i, format!("no active clef for key {id}"));
                            }
                        }
                        let m = self.variant.get(&(i, id)).map_or(self.signs[&id], |v| &v.1);
                        if role == 1
                            && let Some(clef) = prefix[k - 1]
                            && provider.is_some()
                        {
                            let col = &self.cols[self.ranges[i].start];
                            let cm = self.signs[&clef];
                            let after = cm.offset.x + cm.bounds.right + stroke_gap(self.s);
                            let right = after + m.bounds.right - m.bounds.left;
                            // Both the clef and the following music must
                            // testify to the slot in this very column.
                            if !col.events.contains(&clef)
                                || right > 0.
                                || col.events.iter().any(|other| {
                                    *other != clef
                                        && self.events[other].staff == self.events[&id].staff
                                        && !self.signs[other].ink.is_empty()
                                        && self.signs[other].offset.x
                                            + self.signs[other].bounds.left
                                            < right + stroke_gap(self.s)
                                })
                            {
                                self.unsafe_start
                                    .insert(i, format!("unproved key slot {id}/{clef}"));
                            }
                            vertical.ink(self.events[&id].staff, m);
                            copies.push((id, after - m.bounds.left));
                            continue;
                        }
                        let a = x - m.bounds.left;
                        copies.push((id, a));
                        next = next.max(a + m.bounds.right + stroke_gap(self.s));
                        vertical.ink(self.events[&id].staff, m);
                    }
                }
                x = next;
            }
            lengths(&[x])?;
            self.headers.push((
                if copies.is_empty() {
                    self.sizes[i].initial_extra
                } else {
                    x.max(self.sizes[i].initial_extra)
                },
                vertical,
                copies,
            ));
            active = following;
        }
        Ok(())
    }
    fn check(&self, l: &Layout) -> Outcome<Vec<usize>> {
        let mut at = vec![];
        let mut ids = Set::new();
        for (i, sys) in l.systems.iter().enumerate() {
            let b = sys.bounds;
            if sys.id != i
                || sys.bars.is_empty()
                || sys.staff_mid_y.len() != 2
                || ![
                    b.left,
                    b.right,
                    b.top,
                    b.bottom,
                    sys.staff_mid_y[0],
                    sys.staff_mid_y[1],
                ]
                .iter()
                .all(|v| v.is_finite())
                || b.left >= b.right
                || b.top >= b.bottom
                || sys.staff_mid_y[0] >= sys.staff_mid_y[1]
                || (i == 0 && sys.page != 0)
                || (i > 0
                    && !(l.systems[i - 1].page..=l.systems[i - 1].page.saturating_add(1))
                        .contains(&sys.page))
            {
                return Err(bad(format!("invalid system {i}")));
            }
            for &id in &sys.bars {
                if self.bars.get(&id) != Some(&at.len()) {
                    return Err(bad("layout bar sequence"));
                }
                at.push(i);
            }
        }
        if at.len() != self.sizes.len() {
            return Err(bad("incomplete layout"));
        }
        for a in &l.anchors {
            let e = self
                .events
                .get(&a.event)
                .ok_or_else(|| bad("foreign anchor"))?;
            if !ids.insert(a.event)
                || !self.signs.contains_key(&a.event)
                || a.system != at[self.bars[&e.bar]]
                || !a.point.x.is_finite()
                || !a.point.y.is_finite()
            {
                return Err(bad(format!("invalid anchor {}", a.event)));
            }
        }
        if ids.len() != self.signs.len() {
            return Err(bad("missing anchor"));
        }
        Ok(at)
    }
}
pub(super) fn copy_anchors(m: &Model<'_>, layout: &Layout) -> Outcome<Vec<Anchor>> {
    m.check(layout)?;
    let mut result = vec![];
    for sys in &layout.systems {
        let i = m.bars[&sys.bars[0]];
        if let Some(why) = m.unsafe_start.get(&i) {
            return Err(blocked(why.clone()));
        }
        let header = &m.headers[i];
        for &(event, x) in &header.2 {
            let sign = m.variant.get(&(i, event)).map_or(m.signs[&event], |v| &v.1);
            let origin = if let Some((clef, _)) = m.variant.get(&(i, event))
                && m.events[clef].bar == sys.bars[0]
                && m.events[clef].at == m.p.measures[i].start
            {
                let anchor = layout
                    .anchors
                    .iter()
                    .find(|a| a.system == sys.id && a.event == *clef)
                    .ok_or_else(|| blocked("missing inline clef"))?;
                anchor.point.x - m.signs[clef].offset.x
            } else {
                sys.bounds.left
            };
            let point = Point {
                x: origin + x,
                y: sys.staff_mid_y[usize::from(m.events[&event].staff - 1)] + sign.offset.y,
            };
            if !point.x.is_finite()
                || !point.y.is_finite()
                || point.x + sign.bounds.right > sys.bounds.right
                || point.y + sign.bounds.top < sys.bounds.top
                || point.y + sign.bounds.bottom > sys.bounds.bottom
            {
                return Err(blocked(format!("repeat {event} outside system {}", sys.id)));
            }
            result.push(Anchor {
                event,
                system: sys.id,
                point,
            });
        }
    }
    Ok(result)
}
fn corridors(m: &Model<'_>, layout: &Layout) -> Outcome<Vec<Segment>> {
    let at = m.check(layout)?;
    let mut result = vec![];
    for l in &m.p.links {
        if !matches!(l.kind, LinkKind::Tie | LinkKind::Slur | LinkKind::Octave(_)) {
            continue;
        }
        let sys = |id: &Id| at[m.bars[&m.events[id].bar]];
        let first = sys(&l.events[0]);
        let last = sys(&l.events[l.events.len() - 1]);
        for system in first..=last {
            let s = &layout.systems[system];
            let left = s.bounds.left + m.headers[m.bars[&s.bars[0]]].0;
            let right = s.bounds.right;
            if left >= right {
                return Err(blocked(format!(
                    "no link corridor {} in system {system}",
                    l.id
                )));
            }
            result.push(Segment {
                link: l.id,
                system,
                left,
                right,
                incoming: system > first,
                outgoing: system < last,
            });
        }
    }
    Ok(result)
}

pub(super) fn resolve(
    m: &Model<'_>,
    layout: &Layout,
    verify: bool,
) -> Outcome<Vec<(Id, usize, f64)>> {
    m.check(layout)?;
    let a: Map<_, _> = layout
        .anchors
        .iter()
        .map(|x| (x.event, x.point.x - m.signs[&x.event].offset.x))
        .collect();
    let mut result = vec![];
    let pad = m.s.gap_sp;
    for sys in &layout.systems {
        let first = m.bars[&sys.bars[0]];
        let mut spans = vec![];
        for &bar in &sys.bars {
            let i = m.bars[&bar];
            let prefix = m.clef_space(i + 1, first + sys.bars.len());
            let mut l = f64::INFINITY;
            let mut r = f64::NEG_INFINITY;
            for k in m.ranges[i].clone() {
                let c = &m.cols[k];
                let mut ids = c
                    .events
                    .iter()
                    .filter(|id| m.events[id].kind != EventKind::Barline);
                let Some(id) = ids.next() else {
                    if k + 1 != m.ranges[i].end {
                        return Err(blocked("barline-only column before bar end"));
                    }
                    if !verify {
                        r = r.max(a[&c.events[0]])
                    }
                    continue;
                };
                let x = a[id];
                if !x.is_finite()
                    || ids.any(|id| {
                        (a[id] - x).abs() > 2. * (sys.bounds.right.next_up() - sys.bounds.right)
                    })
                {
                    return Err(bad(format!("split column {}", c.id)));
                }
                let own = if k == m.ranges[first].start {
                    // The replaced clef may use the header strip, never
                    // the space before the system.
                    if x - c.left - pad - 2. * HALF_BARLINE < sys.bounds.left {
                        return Err(blocked("prefix before system"));
                    }
                    m.music_left(k)
                } else {
                    m.reach(i, k)
                };
                l = l.min(
                    x - own
                        - pad
                        - if i == first {
                            2. * HALF_BARLINE
                        } else {
                            m.strokes[i - 1].after()
                        },
                );
                r = r.max(x + c.right + pad.max(0.801) + prefix + m.strokes[i].before(sys.bars.last() == Some(&bar)));
            }
            if !l.is_finite() || !r.is_finite() {
                return Err(blocked(format!("no time anchor in bar {bar}")));
            }
            spans.push((l, r, m.sizes[i].min - m.shared_strip(i)));
        }
        let mut ceiling = vec![sys.bounds.right; spans.len()];
        for j in (1..spans.len()).rev() {
            ceiling[j - 1] = spans[j].0.min(ceiling[j] - spans[j].2);
        }
        let mut begin = sys.bounds.left + m.headers[first].0;
        for (j, &(l, r, w)) in spans.iter().enumerate() {
            let lower = r.max(begin + w);
            if l < begin || lower > ceiling[j] {
                return Err(blocked(format!(
                    "no barline clearance for bar {}",
                    sys.bars[j]
                )));
            }
            let mut right = if let Some(next) = spans.get(j + 1) {
                r.midpoint(next.0).max(lower).min(ceiling[j])
            } else {
                sys.bounds.right
            };
            if verify {
                let b = m.bars[&sys.bars[j]];
                let mut fixed = None;
                for k in m.ranges[b].clone() {
                    for id in &m.cols[k].events {
                        if m.events[id].kind != EventKind::Barline {
                            continue;
                        }
                        let x = a[id];
                        if !x.is_finite() || fixed.is_some_and(|v| v != x) {
                            return Err(bad("ambiguous explicit barline"));
                        }
                        fixed = Some(x);
                    }
                }
                if let Some(anchor_x) = fixed {
                    let x = anchor_x + m.strokes[b].inset(false);
                    if j + 1 == spans.len() {
                        if anchor_x != right - m.strokes[b].inset(true) {
                            return Err(bad("barline off system end"));
                        }
                    } else if x < lower || x > ceiling[j] {
                        return Err(bad("barline outside gap"));
                    } else {
                        right = x
                    }
                }
            }
            result.push((sys.bars[j], sys.id, right));
            begin = right;
        }
    }
    clearance::check(m, layout, &result)?;
    Ok(result)
}

impl Framed<'_> {
    pub fn segments(&self, l: &Layout) -> Outcome<Vec<Segment>> {
        let m = self.model(&[])?;
        let mut v = corridors(&m, l)?;
        for seg in &mut v {
            let sys = &l.systems[seg.system];
            let end = m.bars[&sys.bars[0]] + sys.bars.len();
            // The announcement starts before the closing stroke. A line which
            // leaves the system ends with a clear distance before it.
            seg.right -= m.ending[end].0 + if seg.outgoing { m.before_notice(end) } else { 0. };
            if seg.left >= seg.right {
                return Err(blocked("announcement closes segment corridor"));
            }
        }
        Ok(v)
    }
}
