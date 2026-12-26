use super::*;
fn before_bodies(b: Bounds, occupied: &[Bounds], gap: f64) -> Option<f64> {
    let shift = occupied
        .iter()
        .filter(|p| b.top < p.bottom + gap && p.top < b.bottom + gap)
        .map(|p| p.left - gap - b.right)
        .reduce(f64::min)?;
    (shift.is_finite() && shift < 0.).then_some(shift)
}
/// Number of levels in one beam group, hooks included.
fn depth(plan: &Plan, beam: &Link) -> u8 {
    let mut depth = 1;
    for l in &plan.links {
        if !l.events.first().is_some_and(|id| beam.events.contains(id)) {
            continue;
        }
        if let LinkKind::Beam(n) = l.kind {
            depth = depth.max(n);
        }
        if let LinkKind::Other(k) = &l.kind
            && let Some(n) = k.strip_prefix("hook:").and_then(|v| v.split(':').next()?.parse().ok())
        {
            depth = depth.max(n);
        }
    }
    depth
}
/// Ink of a finished beam over one column. An end column is covered on one
/// side of its own stem only, an interior column entirely.
#[derive(Clone, Copy)]
pub(super) struct Band {
    pub staff: u8,
    pub first: Id,
    pub up: bool,
    pub end: Option<(Id, bool)>,
    pub top: f64,
    pub bottom: f64,
}
pub(super) struct Bands<'a>(Vec<(&'a Event, &'a Event, Band)>);
impl<'a> Bands<'a> {
    pub(super) fn new(plan: &'a Plan, es: &Events<'a>, ms: &Signs) -> Self {
        let mut out = vec![];
        for beam in plan.links.iter().filter(|l| l.kind == LinkKind::Beam(1)) {
            let (Some(a), Some(b)) = (beam.events.first(), beam.events.last()) else { continue };
            let m = &ms[a];
            let tip = m.ink.iter().find_map(|p| match p.commands.as_slice() {
                [Command::Move(u), Command::Line(v)] if p.link == Some(beam.id) => {
                    Some((m.offset.y + v.y, (v.y - u.y).signum()))
                }
                _ => None,
            });
            let Some((y, side)) = tip.filter(|_| es[a].grace.is_none()) else { continue };
            let (u, v) = (y + side * 0.25, y - side * (0.25 + 0.75 * f64::from(depth(plan, beam) - 1)));
            out.push((es[a], es[b], Band { staff: es[a].staff, first: *a, up: side < 0., end: None, top: u.min(v), bottom: u.max(v) }));
        }
        Self(out)
    }
    fn over(&self, c: &Column) -> Vec<Band> {
        self.0
            .iter()
            .filter(|(a, b, _)| a.bar == c.bar && !cmp(c.at, a.at).is_lt() && !cmp(c.at, b.at).is_gt())
            .map(|(a, b, band)| Band {
                end: if a.at == c.at { Some((a.id, true)) } else if b.at == c.at { Some((b.id, false)) } else { None },
                ..*band
            })
            .collect()
    }
}
/// Rests are the only movable ink of an attack. The first pass reads them
/// against their own column only. The last one places them once against
/// every finished beam. Both begin with rests inside their own group.
pub(super) fn place_attacks(c:&Column,es:&Events<'_>,ms:&mut Signs,gap:f64,bands:&Bands<'_>,last:bool) {
    let bands=bands.over(c);
    for staff in 1..=2 {
        let bands=bands.iter().copied().filter(|b|b.staff==staff).collect::<Vec<_>>();
        let mut ids:Vec<_>=c.events.iter().copied().filter(|id|es[id].staff==staff).collect();
        ids.sort_by_key(|i|ms[i].rank);
        attack::place(&ids,es,ms,gap,&bands,last);
    }
}
// Complete horizontal envelopes. A narrow or empty intervening column cannot absorb an overhang.
fn arrange(c: &mut Column, es: &Events<'_>, ms: &mut Signs, gap: f64) -> Outcome<()> {
    for staff in 1..=2 {
        let mut ids: Vec<_> = c
            .events
            .iter()
            .copied()
            .filter(|id| es[id].staff == staff)
            .collect();
        let mut prefixes = vec![];
        let mut left = 0.0_f64;
        ids.sort_by_key(|i| ms[i].rank);
        let mut occupied:Vec<_>=ids.iter()
            .filter(|id|es[id].grace.is_none() && matches!(es[id].kind,EventKind::Head{..}|EventKind::Rest))
            .flat_map(|id|attack::parts(&ms[id])).map(|p|p.0).collect();
        for b in &occupied {left=left.min(b.left);}
        for &id in &ids {
            let e = es[&id];
            let m = &ms[&id];
            if m.ink.is_empty() {
                continue;
            }
            if order(e).0 < 4 {
                prefixes.push(id);
                continue;
            }
            if matches!(e.kind,EventKind::Head{..}|EventKind::Rest){continue}
            let mut b=m.bounds;
            b.left+=m.offset.x;
            b.right+=m.offset.x;
            b.top+=m.offset.y;
            b.bottom+=m.offset.y;
            let contact = occupied.iter().any(|p|
                b.top < p.bottom + gap && p.top < b.bottom + gap
                && b.left < p.right + gap && p.left - gap - b.right < 0.);
            // The start label precedes the line. Keep its staff, height
            // and onset. Reserve the full label to the left of the music
            // when a head, ledger line or stem occupies its usual position.
            let repeated = matches!(&e.kind,EventKind::Text(s) if matches!(s.as_str(),"8va"|"8vb"|"15ma"|"15mb"))
                && ids.iter().any(|i| {
                    es[i].voice == e.voice
                        && es[i].at == e.at
                        && matches!(&es[i].kind,EventKind::Other(k) if k=="octave:continue")
                });
            if contact && (repeated || matches!(&e.kind, EventKind::Other(k) if k=="octave:start"))
            {
                let left_shift =
                    before_bodies(b, &occupied, gap).ok_or_else(|| bad(id, "Oktavtext"))?;
                ms.get_mut(&id)
                    .ok_or_else(|| bad(id, "Oktavanker"))?
                    .offset
                    .x += left_shift;
                b.left += left_shift;
                b.right += left_shift;
            } else if contact {
                return Err(bad(id, "Textkontakt"));
            }
            left = left.min(b.left);
            occupied.push(b);
        }
        for i in prefixes.into_iter().rev() {
            let m = ms.get_mut(&i).ok_or_else(|| bad(i, "Vorsatz"))?;
            m.offset.x = left - gap - m.bounds.right;
            left = m.offset.x + m.bounds.left;
        }
    }
    for i in &c.events {
        let m = &ms[i];
        c.left = c.left.max(-m.offset.x - m.bounds.left);
        c.right = c.right.max(m.offset.x + m.bounds.right);
    }
    Ok(())
}
/// A tempo mark stands above the staff. It needs height over the columns
/// below it, but no width of its own between them. Every later column stands
/// at least as far to the right as the envelopes before it require. This
/// lower bound names all columns the mark can reach, and it proves that the
/// mark ends inside its bar. The first column of the piece always opens a
/// line. Any later bar either follows on that line, or the line ends there
/// and spans the full page width. A mark on this column may therefore pass
/// barlines, as long as it stays within half a line. Any other sign above
/// the staff keeps the reserve.
fn overhang(plan: &Plan, es: &Events<'_>, ms: &mut Signs, columns: &mut [Column], gap: f64, width: f64) {
    let arcs = plan
        .links
        .iter()
        .filter(|l| matches!(l.kind, LinkKind::Tie | LinkKind::Slur))
        .flat_map(|l| l.events.iter().copied())
        .collect::<BTreeSet<_>>();
    let lines = plan
        .links
        .iter()
        .filter(|l| matches!(l.kind, LinkKind::Octave(_)))
        .filter_map(|l| Some((es.get(l.events.first()?)?.at, es.get(l.events.last()?)?.at)))
        .collect::<Vec<_>>();
    let mut from = 0;
    while from < columns.len() {
        let bar = columns[from].bar;
        let size = columns[from..].iter().take_while(|c| c.bar == bar).count();
        for i in from..from + size {
            let marks = columns[i]
                .events
                .iter()
                .copied()
                .filter(|id| matches!(es[id].kind, EventKind::Tempo(_)) && !ms[id].ink.is_empty())
                .collect::<Vec<_>>();
            let [mark] = marks[..] else { continue };
            let reach = |id: &Id| ms[id].offset.x + ms[id].bounds.right;
            let end = reach(&mark);
            let base = columns[i].events.iter().filter(|id| **id != mark).map(reach).fold(0., f64::max);
            if es[&mark].staff != 1 || end <= base {
                continue;
            }
            // Only the opening column of the piece surely begins a line.
            let open = i == 0 && columns[0].left + end <= width / 2.;
            let cs = if open { &mut *columns } else { &mut columns[..from + size] };
            let mut last = i;
            let mut edge = base;
            for (j, c) in cs.iter().enumerate().skip(i + 1) {
                if edge >= end {
                    break;
                }
                edge += gap.max(0.1) + c.left + c.right;
                last = j;
            }
            let plain = cs[i..=last].iter().flat_map(|c| &c.events).all(|id| {
                *id == mark
                    || !matches!(es[id].kind, EventKind::Text(_) | EventKind::Other(_) | EventKind::Tempo(_))
            });
            let below = lines
                .iter()
                .any(|(a, b)| !cmp(*a, cs[last].at).is_gt() && !cmp(*b, cs[i].at).is_lt());
            if !plain || below {
                continue;
            }
            let bottom = ms[&mark].bounds.bottom;
            let mut y = ms[&mark].offset.y;
            for id in cs[i..=last].iter().flat_map(|c| &c.events) {
                if *id == mark || es[id].staff != 1 || ms[id].ink.is_empty() {
                    continue;
                }
                let arc = if arcs.contains(id) { 2. } else { 0. };
                y = super::tempo_y(y, bottom, ms[id].offset.y + ms[id].bounds.top - arc, gap);
            }
            if let Some(m) = ms.get_mut(&mark) {
                m.offset.y = y;
                cs[i].right = base + (end - edge).max(0.);
            }
        }
        from += size;
    }
}
pub(super) fn finish(
    plan: &Plan,
    es: &Events<'_>,
    mut signs: Signs,
    mut columns: Vec<Column>,
    repeats: &BTreeMap<(usize, Id), f64>,
    page: (f64, bool, f64),
) -> Outcome<Metrics> {
    let (gap, projected, width) = page;

    let mut bars = vec![];
    let mut distances = vec![];
    let mut keys = BTreeMap::new();
    let starts: BTreeMap<_, _> = plan.measures.iter().map(|b| (b.id, b.start)).collect();
    for c in &mut columns {
        arrange(c, es, &mut signs, gap)?;
        if projected {
            for id in &c.events {
                let e = es[id];
                match &e.kind {
                    EventKind::Key(k) => {
                        keys.insert(e.staff, (e.id, k != "0"));
                    }
                    EventKind::Clef(_)
                        if e.at == starts[&c.bar]
                            && let Some(&(key, true)) = keys.get(&e.staff)
                            && !c.events.iter().any(|other| {
                                es[other].staff == e.staff
                                    && matches!(es[other].kind, EventKind::Key(_))
                            }) =>
                    {
                        // This column can begin a system. Reserve the real
                        // width under the new clef, keeping its single anchor.
                        let (metric, _) = repeat_key(plan, key, *id)?;
                        let m = signs.get_mut(id).ok_or_else(|| bad(*id, "Schlüssel"))?;
                        m.offset.x -= metric.bounds.right - metric.bounds.left + gap;
                        c.left = c.left.max(-m.offset.x - m.bounds.left);
                    }
                    _ => (),
                }
            }
        }
    }
    overhang(plan, es, &mut signs, &mut columns, gap, width);
    if projected {
        // Leave an attachment corridor between successive chord attacks.
        // The arc starts beyond the first head plus stroke and clearance.
        let mut tied = BTreeSet::new();
        for l in &plan.links {
            if l.kind == LinkKind::Tie
                && let [first, last] = l.events.as_slice()
                && es[first].staff == es[last].staff
            {
                tied.insert(*first);
            }
        }
        for cs in columns.chunk_by_mut(|a, b| a.bar == b.bar) {
            let ideal = |c: &Column| {
                let mut right = c.right;
                for id in &c.events {
                    let m = &signs[id];
                    let lane = m.offset.x + m.bounds.right;
                    if tied.contains(id) {
                        right = right.max(lane + 1.2 + gap + 0.2);
                    }
                    if matches!(&es[id].kind,EventKind::Other(k) if k=="octave:start") {
                        right = right.max(lane + 1.5);
                    }
                }
                right
            };
            let wanted = cs.iter().map(|c| c.left + ideal(c)).sum::<f64>()
                + gap.max(0.1) * (cs.len() - 1) as f64
                + repeats[&(2, cs[0].bar)];
            let rhythm = cs
                .windows(2)
                .map(|pair| {
                    let (a, b) = (pair[0].at, pair[1].at);
                    let ticks = (i128::from(b.num) * i128::from(a.den))
                        .abs_diff(i128::from(a.num) * i128::from(b.den));
                    let dt = ticks as f64 / (a.den as f64 * b.den as f64);
                    0.8 * dt.sqrt().min(3.)
                })
                .sum::<f64>();
            if wanted + rhythm <= width {
                for c in cs {
                    c.right = ideal(c);
                }
            } else {
                for c in cs {
                    for id in &c.events {
                        if matches!(&es[id].kind,EventKind::Other(k) if k=="octave:start") {
                            let m = &signs[id];
                            c.right = c.right.max(m.offset.x + m.bounds.right + 1.5);
                        }
                    }
                }
            }
        }
    }
    for cs in columns.chunk_by(|a, b| a.bar == b.bar) {
        let bar = cs[0].bar;
        let mut min = cs[0].left + cs[cs.len() - 1].right;
        let mut preferred = min;
        let mut above = 0.0_f64;
        let mut below = 0.0_f64;
        for c in cs {
            for id in &c.events {
                let m = &signs[id];
                // Z5 measures the two inward faces at the staff gap. Do not
                // reserve them a second time outside the piano system.
                if !projected || es[id].staff == 1 {
                    above = above.max(-2. - m.offset.y - m.bounds.top);
                }
                if !projected || es[id].staff == 2 {
                    below = below.max(m.offset.y + m.bounds.bottom - 2.);
                }
            }
        }
        if projected && below > 1. {
            below += 1.75;
        }
        for pair in cs.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            let hard = a.right + b.left + gap.max(0.1);
            let ticks = (i128::from(b.at.num) * i128::from(a.at.den))
                .abs_diff(i128::from(a.at.num) * i128::from(b.at.den));
            let dt = ticks as f64 / (a.at.den as f64 * b.at.den as f64);
            let wish = hard + 0.8 * dt.sqrt().min(3.);
            distances.push(Distance {
                from: a.id,
                to: b.id,
                min: hard,
                preferred: wish,
            });
            min += hard;
            preferred += wish;
        }
        if min <= 0. || !preferred.is_finite() {
            return Err(bad(bar, "Taktbreite"));
        }
        bars.push(BarSize {
            bar,
            min,
            preferred,
            initial_extra: repeats[&(2, bar)],
            above,
            below,
        });
    }
    if signs.len() != plan.events.len() {
        return Err(bad(0, "Zeichenverlust"));
    }
    Ok(Metrics {
        signs: signs
            .into_values()
            .map(|m| Metric {
                event: m.event,
                offset: m.offset,
                bounds: m.bounds,
                ink: m.ink,
            })
            .collect(),
        columns,
        distances,
        bars,
    })
}

// Resolve the common axis before breaking systems. Horizontal envelopes
// are measured in column coordinates. End columns only constrain on their
// inner side. Interior columns lie entirely inside the span.
pub(super) fn beam_clearance(
    plan: &Plan,
    es: &Events<'_>,
    signs: &mut Signs,
    columns: &[Column],
    gap: f64,
) -> Outcome<()> {
    let mut placed = signs.clone();
    let bands = Bands::new(plan, es, signs);
    for c in columns {
        place_attacks(c,es,&mut placed,gap,&bands,false);
    }
    let tip = |id: Id, link: Id| -> Outcome<(Point, f64)> {
        let m = &placed[&id];
        for p in &m.ink {
            if p.link == Some(link)
                && let [Command::Move(base), Command::Line(end)] = p.commands.as_slice()
            {
                return Ok((
                    Point {
                        x: m.offset.x + end.x,
                        y: m.offset.y + end.y,
                    },
                    (end.y - base.y).signum(),
                ));
            }
        }
        Err(bad(id, "fehlende Balkenachse"))
    };
    for beam in plan.links.iter().filter(|l| l.kind == LinkKind::Beam(1)) {
        let first = beam.events[0];
        let last = *beam
            .events
            .last()
            .ok_or_else(|| bad(beam.id, "leerer Balken"))?;
        let a = es[&first];
        let b = es[&last];
        let end = b.at;
        let (start, out) = tip(first, beam.id)?;
        let (stop, _) = tip(last, beam.id)?;
        let mut axis = out * start.y;
        let inner = 0.25 + 0.75 * f64::from(depth(plan, beam) - 1);
        let mut intervals = vec![];
        for e in &plan.events {
            if e.staff != a.staff
                || !e.visible
                || beam.events.contains(&e.chord.unwrap_or(e.id))
                || !matches!(
                    e.kind,
                    EventKind::Head { .. }
                        | EventKind::Rest
                        | EventKind::Key(_)
                        | EventKind::Clef(_)
                        | EventKind::Meter(_)
                )
                || cmp(e.at, a.at).is_lt()
                || cmp(e.at, b.at).is_gt()
                // A rest of another voice is placed after the beams and
                // must not bind them by a position it will never keep.
                || e.kind == EventKind::Rest && e.voice != a.voice
            {
                continue;
            }
            let m = &placed[&e.id];
            if let Some(first_id) = plan.links.iter().find(|l| {
                l.kind == LinkKind::Beam(1) && l.events.contains(&e.chord.unwrap_or(e.id))
            }) {
                let left = first_id.events[0];
                let right = *first_id.events.last().unwrap();
                let (o, t) = tip(left, first_id.id)?;
                if out == t
                    && !cmp(es[&left].at, a.at).is_gt()
                    && !cmp(es[&right].at, b.at).is_lt()
                    && out * o.y > out * start.y
                {
                    continue;
                }
            }

            // A beam has no ink beyond its outer stems. The attack has already
            // set a foreign head and its flag beside them. Every other sign,
            // such as a ledger line or an accidental, binds at its own height.
            let beside = e.voice != a.voice && e.grace.is_none() && matches!(e.kind, EventKind::Head { .. });
            let held = attack::parts(m)
                .into_iter()
                .enumerate()
                .filter(|(j, (b, _))| {
                    let near = beside && matches!(attack::kind(m, *j), attack::Part::Head | attack::Part::Flag);
                    let side = if near { gap.min(attack::AIR - 1e-9) } else { gap };
                    !(e.at == a.at && b.right + side <= start.x || e.at == end && b.left >= stop.x + side)
                })
                .map(|(_, (b, _))| if out < 0. { (-b.bottom, -b.top) } else { (b.top, b.bottom) })
                .reduce(|u, v| (u.0.min(v.0), u.1.max(v.1)));
            let Some((lo, hi)) = held else { continue };
            intervals.push((lo - 0.25 - gap, hi + inner + gap));
        }
        intervals.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (lo, hi) in intervals {
            if lo < axis && axis < hi {
                axis = hi;
            }
        }
        if axis > out * start.y {
            for id in &beam.events {
                let m = signs
                    .get_mut(id)
                    .ok_or_else(|| bad(*id, "fehlender Hals"))?;
                for p in &mut m.ink {
                    if p.link == Some(beam.id)
                        && let [Command::Move(_), Command::Line(end)] = p.commands.as_mut_slice()
                    {
                        end.y = out * axis - m.offset.y;
                    }
                }
                extent(m);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod clearance_tests {
    use super::*;
    #[test]
    fn anchored_octave_label_keeps_the_entire_chord_clear() {
        let bounds = |left, right, top, bottom| Bounds {
            left,
            right,
            top,
            bottom,
        };
        let label = bounds(0., 2., -6., -5.);
        let a = bounds(-0.25, 1.25, -5.375, -2.);
        let b = bounds(-2., -1., -7., -6.25);
        let c = bounds(-4., -3., -4.5, 2.);
        for prior in [[a, b, c], [c, b, a]] {
            assert_eq!(before_bodies(label, &prior, 0.5), Some(-4.5));
        }
        assert_eq!(before_bodies(label, &[c], 0.5), None);
    }
    #[test]
    fn beam_ignores_a_foreign_flag_beside_its_end_but_not_below_it() -> Outcome<()> {
        let mut p = crate::z1::plan(&crate::beispiel::input())?;
        let mut a = p.events.iter().find(|e| !e.heads.is_empty()).unwrap().clone();
        (a.id, a.voice, a.chord, a.grace) = (1, "a".into(), None, None);
        let mut b = a.clone();
        (b.id, b.at) = (2, a.end);
        let mut f = a.clone();
        (f.id, f.voice) = (3, "b".into());
        p.links = vec![Link { id: 90, kind: LinkKind::Beam(1), events: vec![1, 2] }];
        p.events = vec![a, b, f];
        // The flag ends at x = 0. The beam starts `air` to the right of it.
        for (guest, air, held) in [("b", 0.2, false), ("b", 0.1, true), ("a", 0.5, false), ("a", 0.2, true)] {
            p.events[2].voice = guest.into();
            let es = p.events.iter().map(|e| (e.id, e)).collect::<Events<'_>>();
            let mut ms = Signs::new();
            for id in [1, 2, 3] {
                let mut m = empty(id);
                let (x, link) = if id == 3 { (-0.06, None) } else { (air, Some(90)) };
                line(&mut m, Point { x, y: 0. }, Point { x, y: -3.5 }, 0.12, link);
                if id == 3 && !held {
                    // A ledger line below the beam binds at its own height.
                    line(&mut m, Point { x: -1., y: 0. }, Point { x: 0.3, y: 0. }, 0.16, None);
                }
                extent(&mut m);
                ms.insert(id, m);
            }
            let before = ms[&1].bounds.top;
            beam_clearance(&p, &es, &mut ms, &[], 0.5)?;
            assert_eq!(ms[&1].bounds.top < before - 0.1, held, "{guest} {air}");
        }
        Ok(())
    }
    #[test]
    fn a_tempo_mark_leaves_its_bar_only_on_an_opening_line() -> Outcome<()> {
        let mut p = crate::z1::plan(&crate::beispiel::input())?;
        let mut head = p.events.iter().find(|e| !e.heads.is_empty()).unwrap().clone();
        (head.staff, head.chord, head.grace) = (1, None, None);
        p.links.clear();
        let mut mark = head.clone();
        (mark.id, mark.kind) = (9, EventKind::Tempo("quarter=60".into()));
        let after = |id, kind: &EventKind| Event { id, at: head.end, kind: kind.clone(), ..head.clone() };
        let sign = EventKind::Other("octave:start".into());
        // The next head reaches up to y = -5. The mark is six wide.
        let next = |kind| after(2, kind);
        for (next, bar, line_width, width, y) in [
            (next(&head.kind), 1, 100., 3.1, -6.5),
            (next(&sign), 1, 100., 6., -3.),
            // The next bar follows on the line, or the line ends before it.
            (next(&head.kind), 2, 100., 3.1, -6.5),
            // The mark needs more than half a line and keeps its reserve.
            (next(&head.kind), 2, 10., 6., -3.),
        ] {
            p.events = vec![Event { id: 1, ..head.clone() }, next, mark.clone()];
            let es = p.events.iter().map(|e| (e.id, e)).collect::<Events<'_>>();
            let mut ms = Signs::new();
            for (id, right, top, bottom) in [(1, 1., -1., 1.), (2, 1., -5., 1.), (9, 6., -1., 1.)] {
                let mut m = empty(id);
                line(&mut m, Point { x: 0., y: 0. }, Point { x: 1., y: 0. }, 0.1, None);
                m.bounds = Bounds { left: 0., right, top, bottom };
                m.offset.y = if id == 9 { -3. } else { 0. };
                ms.insert(id, m);
            }
            let column = |id, bar, at, events, right| Column { id, bar, at, events, left: 1.4, right };
            let mut cs = vec![column(1, 1, head.at, vec![1, 9], 6.), column(2, bar, head.end, vec![2], 1.)];
            overhang(&p, &es, &mut ms, &mut cs, 0.5, line_width);
            assert!((cs[0].right - width).abs() < 1e-9 && (ms[&9].offset.y - y).abs() < 1e-9, "{cs:?} {}", ms[&9].offset.y);
        }
        Ok(())
    }
}
