use super::*;
use std::ops::Range;

type Header = (f64, Extent, Vec<(Id, f64)>);
pub(super) struct Model<'a> {
    pub p: &'a Plan,
    pub s: &'a Style,
    pub width: f64,
    pub height: f64,
    pub grid: Option<sheet::Grid>,
    pub heads: Vec<f64>,
    pub events: Map<Id, &'a Event>,
    pub signs: Map<Id, &'a Metric>,
    pub sizes: Vec<&'a BarSize>,
    pub cols: Vec<Column>,
    pub ranges: Vec<Range<usize>>,
    pub vertical: Vec<Extent>,
    pub edges: Vec<Vec<(usize, f64, f64)>>,
    pub headers: Vec<Header>,
    pub ending: Vec<(f64, Extent)>,
    pub band: Vec<(f64, f64)>,
    pub variant: Map<(usize, Id), (Id, Metric)>,
    pub unsafe_start: Map<usize, String>,
    pub cross: Set<usize>,
    pub octave_in: Map<usize,f64>,
    pub strokes: Vec<Stroke>,
    pub reserved: Reservations,
    pub forced: Set<usize>,
    pub pages: Set<usize>,
    pub joined: Set<usize>,
    pub banned: Set<(usize, usize)>,
    pub bars: Map<Id, usize>,
}
fn index<'a, T>(items: &'a [T], id: impl Fn(&T) -> Id, label: &str) -> Outcome<Map<Id, &'a T>> {
    let mut m = Map::new();
    for x in items {
        if m.insert(id(x), x).is_some() {
            return Err(bad(format!("duplicate {label} {}", id(x))));
        }
    }
    Ok(m)
}
fn lookup(map: &Map<Id, usize>, id: Id, label: &str) -> Outcome<usize> {
    map.get(&id)
        .copied()
        .ok_or_else(|| bad(format!("unknown {label} {id}")))
}
pub(super) fn check_metric(m: &Metric) -> Outcome<()> {
    let b = m.bounds;
    if ![
        m.offset.x,
        m.offset.y,
        b.top,
        b.bottom,
        b.left,
        b.right,
        b.left + m.offset.x,
        b.right + m.offset.x,
        b.top + m.offset.y,
        b.bottom + m.offset.y,
    ]
    .iter()
    .all(|v| v.is_finite())
        || b.right < b.left
        || b.bottom < b.top
    {
        return Err(bad(format!("invalid bounds {}", m.event)));
    }
    let finite = |p: &Point| p.x.is_finite() && p.y.is_finite();
    for path in &m.ink {
        if path.owners != [m.event]
            || path.commands.is_empty()
            || (!path.fill && path.stroke_sp.is_none())
            || path.stroke_sp.is_some_and(|w| !w.is_finite() || w <= 0.)
            || !path.commands.iter().all(|c| match c {
                Command::Move(a) | Command::Line(a) => finite(a),
                Command::Cubic(a, b, c) => finite(a) && finite(b) && finite(c),
                Command::Close => true,
            })
        {
            return Err(bad(format!("invalid local path {}", m.event)));
        }
    }
    Ok(())
}
impl<'a> Model<'a> {
    pub fn new(p: &'a Plan, m: &'a Metrics, s: &'a Style, needs: &[Need]) -> Outcome<Self> {
        lengths(&s.margins_sp)?;
        lengths(&s.paper_mm)?;
        lengths(&[s.sp_mm, s.gap_sp, s.staff_gap_sp, s.system_gap_sp])?;
        if s.sp_mm == 0. {
            return Err(bad("zero staff space"));
        }
        let [l, t, r, b] = s.margins_sp;
        let width = s.paper_mm[0] / s.sp_mm - l - r;
        let height = s.paper_mm[1] / s.sp_mm - t - b;
        if !(width.is_finite() && height.is_finite() && width > 0. && height > 0.) {
            return Err(bad("empty or nonfinite printable area"));
        }
        let n = p.measures.len();
        if n == 0 || m.bars.len() != n {
            return Err(bad("bar count"));
        }
        let mut bars = Map::new();
        let size_map = index(&m.bars, |b| b.bar, "bar size")?;
        let mut sizes = Vec::new();
        let mut vertical = Vec::new();
        for (i, b) in p.measures.iter().enumerate() {
            time(b.start)?;
            time(b.end)?;
            if bars.insert(b.id, i).is_some()
                || !order(b.start, b.end).is_lt()
                || i > 0 && p.measures[i - 1].end != b.start
            {
                return Err(bad(format!("bar order or identity {}", b.id)));
            }
            let size = *size_map
                .get(&b.id)
                .ok_or_else(|| bad(format!("missing size {}", b.id)))?;
            lengths(&[
                size.min,
                size.preferred,
                size.initial_extra,
                size.above,
                size.below,
            ])?;
            if size.min == 0. || size.min > size.preferred {
                return Err(bad(format!("bar widths {}", b.id)));
            }
            sizes.push(size);
            vertical.push(Extent {
                above: size.above.max(HALF_BARLINE),
                below: size.below.max(HALF_BARLINE),
                ..Extent::default()
            });
        }
        let events = index(&p.events, |e| e.id, "event")?;
        let signs = index(&m.signs, |x| x.event, "metric")?;
        for e in events.values() {
            let i = lookup(&bars, e.bar, "bar")?;
            time(e.at)?;
            time(e.end)?;
            if !(1..=2).contains(&e.staff)
                || order(e.at, e.end).is_gt()
                || order(e.at, p.measures[i].start).is_lt()
                || order(e.at, p.measures[i].end).is_gt()
            {
                return Err(bad(format!("staff or time {}", e.id)));
            }
            if !e.visible
                && matches!(
                    e.kind,
                    EventKind::Head { .. }
                        | EventKind::Rest
                        | EventKind::Key(_)
                        | EventKind::Clef(_)
                )
            {
                return Err(blocked(format!("hidden source or header {}", e.id)));
            }
            if e.visible && !signs.contains_key(&e.id) {
                return Err(blocked(format!("missing metric {}", e.id)));
            }
        }
        for (&id, metric) in &signs {
            let e = events
                .get(&id)
                .ok_or_else(|| bad(format!("foreign metric {id}")))?;
            check_metric(metric)?;
            if e.kind == EventKind::Barline
                && (e.at != p.measures[bars[&e.bar]].end
                    || !metric.ink.is_empty()
                    || metric.offset != (Point { x: 0., y: 0. }))
            {
                return Err(blocked(format!("unsupported barline {id}")));
            }
            if metric.ink.is_empty()
                && metric.bounds
                    != (Bounds {
                        left: 0.,
                        right: 0.,
                        top: 0.,
                        bottom: 0.,
                    })
            {
                return Err(blocked(format!("empty sign with nonempty bounds {id}")));
            }
            if e.visible
                && metric.ink.is_empty()
                && e.kind != EventKind::Barline
                && !matches!(&e.kind,EventKind::Key(v) if v=="0")
                && !matches!(&e.kind,EventKind::Other(v) if v=="octave:continue"||v=="octave:stop")
            {
                return Err(blocked(format!("missing ink {id}")));
            }
        }
        let mut cols = m.columns.clone();
        let mut col_ids = Map::new();
        let mut seen = Set::new();
        let mut ranges = vec![0..0; n];
        let mut cursor = 0;
        for (i, bar) in p.measures.iter().enumerate() {
            let begin = cursor;
            while let Some(c) = cols.get_mut(cursor).filter(|c| c.bar == bar.id) {
                time(c.at)?;
                lengths(&[c.left, c.right])?;
                if col_ids.insert(c.id, cursor).is_some() || c.events.is_empty() {
                    return Err(bad(format!("duplicate or empty column {}", c.id)));
                }
                for &id in &c.events {
                    let e = events
                        .get(&id)
                        .ok_or_else(|| bad(format!("unknown event {id}")))?;
                    if !seen.insert(id) || e.bar != bar.id || e.at != c.at {
                        return Err(bad(format!("column binding {id}")));
                    }
                    let sign = signs
                        .get(&id)
                        .ok_or_else(|| blocked(format!("no offset for {id}")))?;
                    c.left = c.left.max(-sign.bounds.left - sign.offset.x);
                    // A tempo mark may hang over later columns of its bar.
                    // Z2 has cleared them and keeps only the remainder here.
                    if !matches!(e.kind, EventKind::Tempo(_)) {
                        c.right = c.right.max(sign.bounds.right + sign.offset.x);
                    }
                    vertical[i].ink(e.staff, sign);
                }
                cursor += 1;
            }
            if begin == cursor {
                return Err(blocked(format!("no columns in bar {}", bar.id)));
            }
            ranges[i] = begin..cursor;
        }
        if cursor != cols.len() || cols.windows(2).any(|w| order(w[0].at, w[1].at).is_gt()) {
            return Err(bad("foreign or unordered column"));
        }
        for e in events.values() {
            if (e.visible || signs.contains_key(&e.id)) && !seen.contains(&e.id) {
                return Err(blocked(format!("missing column {}", e.id)));
            }
        }
        let mut out = Self {
            p,
            s,
            width,
            height,
            grid: None,
            heads: Vec::new(),
            events,
            signs,
            sizes,
            cols,
            ranges,
            vertical,
            edges: vec![vec![]; cursor],
            headers: vec![],
            ending: vec![(0., Extent::default()); n + 1],
            band: vec![(0., 0.); n],
            variant: Map::new(),
            unsafe_start: Map::new(),
            bars,
            forced: Set::new(),
            pages: Set::new(),
            joined: Set::new(),
            cross: Set::new(),
            octave_in:Map::new(),
            strokes: vec![Stroke::Regular; n],
            reserved: Reservations::default(),
            banned: Set::new(),
        };
        for d in &m.distances {
            out.edge(&col_ids, d.from, d.to, d.min, d.preferred)?;
        }
        out.relations()?;
        out.requirements(needs, &col_ids)?;
        out.make_headers(None)?;
        Ok(out)
    }
    fn edge(&mut self, ids: &Map<Id, usize>, a: Id, b: Id, min: f64, pref: f64) -> Outcome<()> {
        lengths(&[min, pref])?;
        let i = lookup(ids, a, "column")?;
        let j = lookup(ids, b, "column")?;
        if self.cols[i]
            .events
            .iter()
            .all(|id| self.events[id].kind == EventKind::Barline)
        {
            return Err(blocked(format!("outgoing edge from barline column {a}")));
        }
        if i >= j || pref < min {
            return Err(bad(format!("invalid distance {a}->{b}")));
        }
        self.edges[j].push((i, min, pref));
        Ok(())
    }
    fn requirements(&mut self, needs: &[Need], ids: &Map<Id, usize>) -> Outcome<()> {
        for q in needs {
            let bar_id = |id| lookup(&self.bars, id, "bar");
            match *q {
                Need::OctaveInset{bar,link}=>{
                    let index=bar_id(bar)?;
                    let mark=self.p.links.iter().find(|l|l.id==link).ok_or_else(||bad("unknown continuation"))?;
                    let LinkKind::Octave(delta)=mark.kind else{return Err(bad("foreign inset"));};
                    let start=self.events[&mark.events[0]].bar;
                    let end=self.events[mark.events.last().ok_or_else(||bad("empty continuation"))?].bar;
                    if index<=bar_id(start)? || index>bar_id(end)? {return Err(bad("inset outside continuation"));}
                    let (_,after)=crate::z3::octave_prefix(delta,0.,0.);
                    let w=self.octave_in.entry(index).or_default();
                    *w=w.max(after+self.s.gap_sp+0.12);
                }
                Need::ColumnGap { from, to, min } => self.edge(ids, from, to, min, min)?,
                Need::BreakBefore(id) => {
                    self.forced.insert(bar_id(id)?);
                }
                Need::PageBefore(id) => {
                    let i = bar_id(id)?;
                    self.pages.insert(i);
                    self.forced.insert(i);
                }
                Need::NoBreakAfter(id) => {
                    self.joined.insert(bar_id(id)? + 1);
                }
                Need::ExcludeSystem(ref v) => {
                    let first = bar_id(*v.first().ok_or_else(|| bad("empty exclusion"))?)?;
                    for (j, &id) in v.iter().enumerate() {
                        if bar_id(id)? != first + j {
                            return Err(bad("non-contiguous exclusion"));
                        }
                    }
                    self.banned.insert((first, first + v.len()));
                }
                Need::StaffGap { bar, min }
                | Need::Above { bar, min }
                | Need::Below { bar, min } => {
                    lengths(&[min])?;
                    let e = &mut self.vertical[bar_id(bar)?];
                    let field = match q {
                        Need::StaffGap { .. } => &mut e.staff,
                        Need::Above { .. } => &mut e.above,
                        _ => &mut e.below,
                    };
                    *field = field.max(min);
                }
            }
        }
        if let Some(i) = self.joined.intersection(&self.forced).next() {
            return Err(blocked(format!(
                "forced and forbidden break before bar {}",
                self.p.measures[*i].id
            )));
        }
        Ok(())
    }
    fn relations(&mut self) -> Outcome<()> {
        let at = |id: &Id| {
            self.events
                .get(id)
                .map(|e| self.bars[&e.bar])
                .ok_or_else(|| bad(format!("unknown link member {id}")))
        };
        for e in self.events.values() {
            for id in e.chord.into_iter().chain(e.grace.map(|g| g.0)) {
                let (i, j) = (at(&e.id)?, at(&id)?);
                self.joined.extend(i.min(j) + 1..=i.max(j));
            }
        }
        index(&self.p.links, |l| l.id, "link")?;
        let mut octave_events = Set::new();
        for link in &self.p.links {
            let mut members = Set::new();
            let mut span = vec![];
            for id in &link.events {
                if !members.insert(*id) {
                    return Err(bad(format!("duplicate member {id}")));
                }
                span.push(at(id)?);
                if matches!(link.kind, LinkKind::Octave(_)) && !octave_events.insert(*id) {
                    return Err(bad(format!("ambiguous octave event {id}")));
                }
            }
            if span.is_empty() || span.windows(2).any(|w| w[0] > w[1]) {
                return Err(bad(format!("invalid link {}", link.id)));
            }
            let end = span[span.len() - 1];
            if matches!(link.kind, LinkKind::Beam(1)) {
                for id in &link.events {
                    let Some(m) = self.signs.get(id) else {
                        return Err(blocked("beam lacks metric"));
                    };
                    let e = self.events[id];
                    for path in &m.ink {
                        if path.link == Some(link.id)
                            && let [Command::Move(_), Command::Line(tip)] = path.commands.as_slice()
                        {
                            let y = m.offset.y + tip.y;
                            let mut v = Extent::default();
                            if e.staff == 1 {
                                v.above = (-y + 0.25 - 2.).max(0.);
                                v.down = (y + 0.25 - 2.).max(0.)
                            } else {
                                v.up = (-y + 0.25 - 2.).max(0.);
                                v.below = (y + 0.25 - 2.).max(0.)
                            }
                            self.vertical[at(id)?].add(v);
                        }
                    }
                }
            }
            match &link.kind {
                LinkKind::Tie | LinkKind::Slur | LinkKind::Octave(_) => {
                    self.cross.extend(span[0] + 1..=end);
                    if span.len() < 2 || link.events.iter().any(|id| !self.signs.contains_key(id)) {
                        return Err(blocked(format!("missing endpoints {}", link.id)));
                    }
                    if matches!(link.kind, LinkKind::Tie | LinkKind::Slur) {
                        // Bound the cubic by the actual Z3 control hull. The top
                        // of a complete local glyph is never below its body.
                        let a = link.events[0];
                        let z = link.events[link.events.len() - 1];
                        let staff = self.events[&a].staff;
                        if staff != self.events[&z].staff {
                            return Err(blocked(format!("cross-staff arc {}", link.id)));
                        }
                        let top = |id: Id| self.signs[&id].bounds.top + self.signs[&id].offset.y;
                        let rise = if link.kind == LinkKind::Tie { 1. } else { 2. };
                        let extra =
                            (-top(a).min(top(z)) + self.s.gap_sp + 0.1 + rise + 0.06 - 2.).max(0.);
                        for ext in &mut self.vertical[span[0]..=end] {
                            if staff == 1 {
                                ext.above = ext.above.max(extra)
                            } else {
                                ext.up = ext.up.max(extra)
                            }
                        }
                    }
                    if let LinkKind::Octave(value) = link.kind {
                        if span[0]<end && self.events[link.events.last().unwrap()].at==self.p.measures[end].start {
                            let (_,after)=crate::z3::octave_prefix(value,0.,0.);
                            let w=self.octave_in.entry(end).or_default();
                            *w=w.max(after+self.s.gap_sp+0.12);
                        }
                        let first = link.events[0];
                        let staff = self.events[&first].staff;
                        if value == 0 || value % 12 != 0 {
                            return Err(blocked("invalid octave shift"));
                        }
                        for (i, id) in link.events.iter().enumerate() {
                            let want = if i == 0 {
                                "octave:start"
                            } else if i + 1 == span.len() {
                                "octave:stop"
                            } else {
                                "octave:continue"
                            };
                            let e = self.events[id];
                            if e.staff != staff || !matches!(&e.kind,EventKind::Other(v) if v==want)
                            {
                                return Err(blocked(format!("ambiguous octave {id}")));
                            }
                        }
                        for ext in &mut self.vertical[span[0]..=end] {
                            ext.ink(staff, self.signs[&first])
                        }
                    }
                }
                LinkKind::Other(v) if v.starts_with("hook:") && span.len() == 1 => {}
                LinkKind::Other(_) if span[0] != end => {
                    return Err(blocked(format!("unknown cross-bar relation {}", link.id)));
                }
                _ => self.joined.extend(span[0] + 1..=end),
            }
        }
        for e in self.events.values() {
            if matches!(&e.kind,EventKind::Other(v) if v.starts_with("octave:"))
                && !octave_events.contains(&e.id)
            {
                return Err(blocked(format!("unbound octave {}", e.id)));
            }
        }
        Ok(())
    }
}
