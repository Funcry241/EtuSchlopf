//! Internal piano layout. Units are staff spaces, paper dimensions are mm.
//! No I/O. Only a fresh joint inspection can accept a layout.
use super::vertrag::*;
use std::collections::{BTreeMap as Map, BTreeSet as Set};
#[path = "satz_z5_clearance.rs"]
mod clearance;
#[path = "satz_z5_continuations.rs"]
mod continuations;
#[path = "satz_z5_extras.rs"]
mod extras;
pub use clearance::{CriticalPair, output_needs};
#[path = "satz_z5_frame.rs"]
mod frame;
pub use extras::{Addition, ExtraKind, LabelMeasure, Labels};
#[path = "satz_z5_input.rs"]
mod input;
use frame::Stroke;
pub use frame::{Framed, Reservations};
#[path = "satz_z5_partition.rs"]
mod partition;
#[path = "satz_z5_sheet.rs"]
mod sheet;
pub use continuations::Segment;
use input::Model;
use partition::Row;
#[path="satz_z5_optik.rs"] mod optik;
#[path="satz_z5_neigung.rs"] pub(crate) mod neigung;
pub use sheet::{Media, OrderSheet, Sheet};

// Half of the simple vertical stroke. Keep the ink of both adjacent
// columns outside its footprint, independently of column-to-column needs.
const HALF_BARLINE: f64 = 0.05;
// Even zero style gap does not license a foreign contact with a barline.
fn stroke_gap(s: &Style) -> f64 {
    // Use the current sheet, in sp, as coordinate scale. Cover four
    // rounding steps (origin, offset, outline and the final difference).
    let max = s.paper_mm[0].max(s.paper_mm[1]) / s.sp_mm;
    s.gap_sp + 4. * (max.next_up() - max)
}
fn separate(x: f64, prev: f64, gap: f64) -> f64 {
    let y = x.max(prev + gap);
    if y - prev < gap { y.next_up() } else { y }
}
fn bad(msg: impl Into<String>) -> Stop {
    Stop::Invalid(msg.into())
}
fn blocked(msg: impl Into<String>) -> Stop {
    Stop::Unresolved(msg.into())
}
fn lengths(a: &[f64]) -> Outcome<()> {
    if a.iter().all(|x| x.is_finite() && *x >= 0.) {
        Ok(())
    } else {
        Err(bad(format!("invalid lengths {a:?}")))
    }
}
fn order(a: Time, b: Time) -> std::cmp::Ordering {
    (i128::from(a.num) * i128::from(b.den)).cmp(&(i128::from(b.num) * i128::from(a.den)))
}
fn time(t: Time) -> Outcome<()> {
    if Time::new(t.num, t.den)? != t {
        return Err(bad("unreduced time"));
    }
    Ok(())
}
#[derive(Clone, Copy, Default)]
struct Extent {
    above: f64,
    below: f64,
    down: f64,
    up: f64,
    staff: f64,
}
impl Extent {
    fn add(&mut self, other: Self) {
        self.above = self.above.max(other.above);
        self.below = self.below.max(other.below);
        self.down = self.down.max(other.down);
        self.up = self.up.max(other.up);
        self.staff = self.staff.max(other.staff);
    }
    fn ink(&mut self, staff: u8, m: &Metric) {
        // Ink at an outer edge must survive conversion to the nearest
        // carrier unit and subsequent addition in page coordinates.
        let top = m.bounds.top + m.offset.y;
        let bottom = m.bounds.bottom + m.offset.y;
        if staff == 1 {
            self.above = self.above.max(-2. - top + 1. / sheet::D as f64);
            self.down = self.down.max(bottom - 2.);
        } else {
            self.below = self.below.max(bottom - 2. + 1. / sheet::D as f64);
            self.up = self.up.max(-2. - top);
        }
    }
    fn gap(self, s: &Style) -> f64 {
        s.staff_gap_sp
            .max(self.staff)
            .max(self.down + self.up + s.gap_sp)
    }
    fn height(self, s: &Style) -> f64 {
        self.above + self.below + 8. + self.gap(s)
    }
}

struct Line {
    indent: f64,
    width: f64,
    x: Vec<f64>,
    ext: Extent,
}
impl Model<'_> {
    // A clef at the next bar's onset is printed before the separating
    // stroke. Both staves share the same strip. At a break the next
    // system's header owns the clef instead.
    fn clef_space(&self, next: usize, end: usize) -> f64 {
        if next >= end {
            return 0.;
        }
        let start = self.p.measures[next].start;
        self.cols[self.ranges[next].clone()].iter()
            .take_while(|c| c.at == start)
            .flat_map(|c| &c.events)
            .filter(|id| matches!(self.events[id].kind, EventKind::Clef(_)))
            .map(|id| {
                let b = self.signs[id].bounds;
                b.right - b.left + stroke_gap(self.s)
            })
            .fold(0., f64::max)
    }

    // The music of a first column clears the repeated header. A clef printed
    // at this very onset replaces the header of its own staff, so it stands
    // under the other staff's signs instead of behind them. The key which
    // follows it belongs to the same strip. A new key or meter keeps the
    // complete reserve, because the retained clef precedes it.
    fn music_left(&self, k: usize) -> f64 {
        let col = &self.cols[k];
        let mut signs = 0.0_f64;
        let mut music = 0.0_f64;
        for id in &col.events {
            let m = self.signs[id];
            let left = -m.offset.x - m.bounds.left;
            match self.events[id].kind {
                EventKind::Key(_) | EventKind::Meter(_) => return col.left,
                EventKind::Clef(_) => signs = signs.max(left),
                _ => music = music.max(left),
            }
        }
        if signs > music && signs >= col.left { music } else { col.left }
    }

    /// Reach of a column to the left behind the opening stroke of its bar.
    /// The clef of a bar inside a system stands before that stroke, where the
    /// previous bar has reserved it already.
    fn reach(&self, bar: usize, k: usize) -> f64 {
        if k == self.ranges[bar].start {
            self.music_left(k)
        } else {
            self.cols[k].left
        }
    }

    /// Width which a bar no longer needs behind its opening stroke, because
    /// its clef stands in the header strip or before the stroke.
    fn shared_strip(&self, start: usize) -> f64 {
        let k = self.ranges[start].start;
        (self.cols[k].left - self.music_left(k)).max(0.)
    }

    /// Room between a line leaving the system and the announced sign.
    fn before_notice(&self, end: usize) -> f64 {
        if self.ending[end].0 > 0. {
            self.strokes[end - 1].before(true) + stroke_gap(self.s)
        } else {
            0.
        }
    }

    // Forward difference constraints on ordered columns. Include skipped
    // columns and inter-bar edges only when both endpoints share this system.
    fn line(&self, start: usize, end: usize, want: bool) -> Outcome<Line> {
        let mut ext = self.headers[start].1;
        let mut width = self.headers[start].0;
        if self.cross.contains(&start) {
            // A continuation is above/below the staff. Extra horizontal
            // room is needed only if its end occupies the first column.
            width += self.s.gap_sp.max(1.50).max(self.octave_in.get(&start).copied().unwrap_or_default());
        }
        let first = self.ranges[start].start;
        let mut x = Vec::new();
        let mut trailing = 0.;
        for b in start..end {
            ext.add(self.vertical[b]);
            let begin = width;
            let size = self.sizes[b];
            let mut last = begin;
            let end_time=self.p.measures[b].end;
            let t=self.cols[self.ranges[b].end-1].at;
            let dt=(end_time.num as f64/end_time.den as f64-t.num as f64/t.den as f64).max(0.);
            let tail=stroke_gap(self.s).max(0.805)+self.clef_space(b+1,end)+if want {0.35*dt.sqrt().min(3.)}else{0.};
            for k in self.ranges[b].clone() {
                let col = &self.cols[k];
                let mut pos = if k == first {
                    // Both strips start at the same system edge.
                    (begin + self.music_left(k)).max(col.left)
                        + stroke_gap(self.s)
                        + 2. * HALF_BARLINE
                } else {
                    begin
                        + stroke_gap(self.s)
                        + self.reach(b, k)
                        + if b == start {
                            2. * HALF_BARLINE
                        } else {
                            self.strokes[b - 1].after()
                        }
                };
                if k > first {
                    pos = pos.max(
                        trailing
                            + if self.s.gap_sp > 0. {
                                stroke_gap(self.s)
                            } else {
                                0.
                            }
                            + self.reach(b, k),
                    )
                }
                for &(j, min, pref) in &self.edges[k] {
                    if j >= first {
                        pos = pos.max(x[j - first] + if want { pref } else { min })
                    }
                }
                trailing = pos + col.right;
                last = trailing + tail + self.strokes[b].before(b + 1 == end);
                x.push(pos);
            }
            let target = if want { size.preferred } else { size.min } - self.shared_strip(b);
            width = last.max(begin + target);
            // Distribute a bar's spare width without moving its first
            // column. Earlier columns never lose clearance against later ones.
            let r = self.ranges[b].clone();
            if want && r.len() > 1 {
                let spare = width - last;
                for (i, k) in r.clone().enumerate() {
                    x[k - first] += spare * (i as f64 / (r.len() - 1) as f64);
                }
                trailing = width - tail - self.strokes[b].before(b + 1 == end);
            }
        }
        if self.cross.contains(&end) {
            width += self.s.gap_sp + self.before_notice(end);
        }
        let (notice, vertical) = self.ending[end];
        ext.add(vertical);
        ext.above += self.band[start].0;
        width = (width + notice).max(self.band[start].1);
        lengths(&[width, ext.height(self.s)])?;
        let indent = self.reserved.indent(start == 0, self.s)?;
        lengths(&[width + indent])?;
        Ok(Line {
            width: width + indent,
            x,
            ext,
            indent,
        })
    }
}
/// The first bar is shorter than the meter printed in it.
fn opens_with_upbeat(p: &Plan) -> bool {
    let Some(bar) = p.measures.first() else {
        return false;
    };
    let meter = p.events.iter().filter(|e| e.bar == bar.id).find_map(|e| {
        let EventKind::Meter(ref value) = e.kind else {
            return None;
        };
        let (beats, unit) = value.split_once('/')?;
        Some((beats.parse::<i128>().ok()?, unit.parse::<i128>().ok()?))
    });
    // Times count quarters: bar < 4 * beats / unit.
    meter.is_some_and(|(beats, unit)| {
        let length = |t: Time, other: Time| i128::from(t.num) * i128::from(other.den);
        let quarters = length(bar.end, bar.start) - length(bar.start, bar.end);
        quarters * unit < 4 * beats * i128::from(bar.start.den) * i128::from(bar.end.den)
    })
}

/// An upbeat belongs to the bar it leads into and is no system of its own.
/// Without this choice every remaining line keeps its cost and its order.
fn joined_upbeat(rows: &[Vec<Row>]) -> Vec<Vec<Row>> {
    let mut rows = rows.to_vec();
    if let Some(first) = rows.first_mut() {
        first.retain(|row| row.end > 1);
    }
    rows
}

impl Model<'_> {
    fn solve(&self) -> Outcome<Vec<partition::Cut>> {
        let n = self.sizes.len();
        let mut rows = vec![vec![]; n];
        let mut reasons = vec![String::new(); n];
        for (a, opts) in rows.iter_mut().enumerate() {
            if let Some(why) = self.unsafe_start.get(&a) {
                if self.forced.contains(&a) {
                    return Err(blocked(why.clone()));
                }
                reasons[a] = why.clone();
                continue;
            }
            if self.joined.contains(&a) {
                continue;
            }
            for end in a + 1..=n {
                if end > a + 1 && self.forced.contains(&(end - 1)) {
                    break;
                }
                let line = self.line(a, end, false)?;
                let h = line.ext.height(self.s) + if a == 0 { self.reserved.title } else { 0. };
                if line.width > self.width || (self.grid.is_none() && h > self.height) {
                    reasons[a] = format!(
                        "from bar {} through {} needs {} x {} sp, available {} x {} sp",
                        self.sizes[a].bar,
                        self.sizes[end - 1].bar,
                        line.width,
                        h,
                        self.width,
                        self.height
                    );
                    // A crossing reserve can disappear at the next boundary.
                    if self.ending[end].0 > 0. {
                        continue;
                    }
                    if self.cross.contains(&end)
                        && (self.grid.is_some() || h <= self.height)
                        && line.width - self.s.gap_sp - self.before_notice(end) <= self.width
                    {
                        continue;
                    }
                    break;
                }
                if end < n && self.joined.contains(&end) || self.banned.contains(&(a, end)) {
                    reasons[a] = format!(
                        "forbidden system {} through {}",
                        self.sizes[a].bar,
                        self.sizes[end - 1].bar
                    );
                    continue;
                }
                let preferred = self.line(a, end, true)?.width;
                let ratio = (self.width - preferred) / self.width;
                // Only charge for width adjustment the compositor makes.
                // The final system remains at natural width when it fits.
                // Compression still matters for every system.
                let adjustment = if end == n { ratio.min(0.) } else { ratio };
                let orphan=if end==n && a>0 && end-a==1 {3.} else {0.};
                let cost = 1.0 + adjustment * adjustment+orphan;
                opts.push(Row {
                    end,
                    height: h,
                    cost,
                    page_before: self.pages.contains(&a),
                });
            }
        }
        let choose = |rows: &[Vec<Row>]| -> Outcome<Result<Vec<partition::Cut>, String>> {
            Ok(if let Some(g) = self.grid {
                g.solve(self, rows)?
            } else if self.heads.is_empty() {
                partition::choose(rows, self.height, self.s.system_gap_sp)
            } else {
                partition::choose_numbered(rows, self.height, self.s.system_gap_sp, &self.heads)
            })
        };
        // Even a further page is better than an upbeat on a line of its own.
        // Only a break of the source or a sheet without room leaves it there.
        if n > 1 && opens_with_upbeat(self.p)
            && let Ok(cuts) = choose(&joined_upbeat(&rows))?
        {
            return Ok(cuts);
        }
        let result = choose(&rows)?;
        result.map_err(|why| {
            let mut reachable = vec![false; n + 1];
            reachable[0] = true;
            for (i, v) in rows.iter().enumerate() {
                if reachable[i] {
                    for r in v {
                        reachable[r.end] = true
                    }
                }
            }
            let i = reachable.iter().rposition(|&x| x).unwrap_or(0).min(n - 1);
            blocked(format!("{why}: {}", reasons[i]))
        })
    }

    fn emit(&self, cuts: &[partition::Cut]) -> Outcome<Layout> {
        let [left, top, _, _] = self.s.margins_sp;
        let mut out = Layout {
            systems: vec![],
            anchors: vec![],
        };
        let mut start = 0;
        for page in cuts.chunk_by(|x, y| x.page == y.page) {
            let positions = self
                .grid
                .map(|grid| grid.page(self, page, start))
                .transpose()?;
            let mut a = start;
            let title = if start == 0 { self.reserved.title } else { 0. };
            let mut used = title;
            for c in page {
                used += self.line(a, c.end, false)?.ext.height(self.s);
                a = c.end;
            }
            let extra = if self.heads.is_empty() {
                0.
            } else {
                *self
                    .heads
                    .get(page[0].page)
                    .ok_or_else(|| bad("unmeasured page"))?
            };
            let spaces = page.len() - 1;
            let gap = if spaces == 0 {
                0.
            } else {
                ((self.height - extra - used) / spaces as f64)
                    .max(self.s.system_gap_sp)
                    .min(self.s.system_gap_sp * if page[page.len()-1].end==self.sizes.len(){1.5}else{2.35})
            };
            let mut y = top + self.reserved.header + extra + title;
            for (index, c) in page.iter().enumerate() {
                let lo = self.line(start, c.end, false)?;
                let hi = self.line(start, c.end, true)?;
                let factor = if hi.width <= self.width {
                    1.
                } else {
                    (self.width - lo.width) / (hi.width - lo.width)
                };
                let id = out.systems.len();
                let ext = lo.ext;
                let h = ext.height(self.s);
                // A rounded staff origin must still reserve the full upper ink extent.
                let first_y = separate(y, y, ext.above + 2.);
                let (top_y, staff_mid_y, bottom) = if let Some(ref rows) = positions {
                    let [a, b, c, d] = rows[index];
                    (a, vec![b, c], d)
                } else {
                    (y, vec![first_y, first_y + 4. + ext.gap(self.s)], y + h)
                };
                y = top_y;
                let bounds = Bounds {
                    left: left + lo.indent,
                    top: y,
                    right: left
                        + if c.end == self.sizes.len() {
                            self.width.min(hi.width)
                        } else {
                            self.width
                        },
                    bottom,
                };
                if !bounds.bottom.is_finite()
                    || (self.grid.is_none()
                        && bounds.bottom > top + self.reserved.header + self.height)
                {
                    return Err(blocked(format!("page {} overflow", c.page)));
                }
                let left = bounds.left;
                let first = self.ranges[start].start;
                let spare = (self.width - hi.width).max(0.);
                // Justify non-final rows. A final row keeps its natural spacing.
                let stretch = if c.end < self.sizes.len() && lo.x.len() > 1 {
                    spare / (lo.x.len() - 1) as f64
                } else {
                    0.
                };
                let mut actual = vec![];
                for (j, &min) in lo.x.iter().enumerate() {
                    let col = &self.cols[first + j];
                    let bar = self.bars[&col.bar];
                    let mut x = left + min + (hi.x[j] - min) * factor + stretch * j as f64;
                    // Adding the page origin can round a previously exact distance
                    // downward. Enforce it in final coordinates, before all dependants.
                    for &(k, d, _) in &self.edges[first + j] {
                        if k >= first {
                            x = separate(x, actual[k - first], d)
                        }
                    }
                    if j > 0 {
                        x = separate(
                            x,
                            actual[j - 1],
                            self.cols[first + j - 1].right
                                + self.s.gap_sp
                                + self.reach(bar, first + j),
                        )
                    }
                    if !x.is_finite() || x - col.left < left || x + col.right > bounds.right {
                        return Err(blocked(format!("column {} outside system {id}", col.id)));
                    }
                    for &(k, d, _) in &self.edges[first + j] {
                        if k >= first && x - actual[k - first] < d {
                            return Err(blocked(format!("distance to column {} lost", col.id)));
                        }
                    }
                    actual.push(x);
                    for &event in &col.events {
                        let e = self.events[&event];
                        let sign = self.signs[&event];
                        let point = Point {
                            x: x + sign.offset.x,
                            y: staff_mid_y[usize::from(e.staff - 1)] + sign.offset.y,
                        };
                        if !point.x.is_finite()
                            || !point.y.is_finite()
                            || point.y + sign.bounds.top < y
                            || point.y + sign.bounds.bottom > bounds.bottom
                        {
                            return Err(blocked(format!("anchor {event} outside system {id}")));
                        }
                        out.anchors.push(Anchor {
                            event,
                            system: id,
                            point,
                        });
                    }
                }
                let bars = self.sizes[start..c.end].iter().map(|b| b.bar).collect();
                out.systems.push(System {
                    id,
                    page: c.page,
                    bars,
                    bounds,
                    staff_mid_y,
                });
                y += h + gap;
                start = c.end;
            }
        }
        Ok(out)
    }
}

pub fn arrange(plan: &Plan, metrics: &Metrics, style: &Style, needs: &[Need]) -> Outcome<Layout> {
    Framed::implicit(plan, metrics, style)?.arrange(needs)
}

impl Framed<'_> {
    pub fn arrange(&self, needs: &[Need]) -> Outcome<Layout> {
        let m = self.model(needs)?;
        let mut layout = m.emit(&m.solve()?)?;
        let ends = continuations::resolve(&m, &layout, false)?;
        for a in &mut layout.anchors {
            let e = m.events[&a.event];
            if e.kind == EventKind::Barline {
                let sys = &layout.systems[a.system];
                let end = ends[m.bars[&e.bar]].2;
                a.point.x =
                    end - self.strokes[m.bars[&e.bar]].inset(sys.bars.last() == Some(&e.bar));
            }
        }
        clearance::check(&m, &layout, &ends)?;
        Ok(layout)
    }

    /// Reinspect the complete score including unchanged neighbours. Refuse a
    /// repeated physical layout even if the request list is syntactically new.
    pub fn checked(
        &self,
        limit: usize,
        mut inspect: impl FnMut(&Layout, &[Anchor], &[Segment]) -> Outcome<Inspection>,
    ) -> Outcome<Scene> {
        self.checked_optical(limit,false,|_,l,c,s,_|inspect(l,c,s))
    }
    pub(crate) fn checked_optical(&self,limit:usize,optical:bool,
        mut inspect:impl FnMut(&Layout,&Layout,&[Anchor],&[Segment],&Metrics)->Outcome<Inspection>)->Outcome<Scene>{
        let mut seen = Vec::new();
        let mut needs = Vec::new();
        for _ in 0..limit {
            let l = self.arrange(&needs)?;
            if seen.contains(&l) {
                return Err(blocked(format!(
                    "repeated rejected layout after {:?}",
                    needs.last()
                )));
            }
            let mut copies = self.repeats(&l)?;
            let links = self.segments(&l)?;
            let mut positioned=if optical {Some(optik::position(self,&l,&mut copies,&self.bar_ends(&l)?)?)}else{None};
            if let Some((placed,mm))=positioned.as_mut() {neigung::apply(self.plan,self.style,placed,mm)?;}
            let (placed,mm)=positioned.as_ref().map_or((&l,self.metrics),|(p,m)|(p,m));
            match inspect(&l, placed, &copies, &links,mm)? {
                Inspection::Complete(s) => {
                    if &s.layout != placed
                        || s.pages.len() != l.systems.last().map_or(0, |x| x.page + 1)
                        || s.pages.iter().any(|p| p.paths.is_empty())
                    {
                        return Err(bad("inspector changed layout or omitted page"));
                    }
                    verify_bodies(self.metrics, &s, &copies, &self.variants(&l)?)?;
                    return Ok(s);
                }
                Inspection::Revise(extra) => {
                    let old = needs.len();
                    for n in extra {
                        if !needs.contains(&n) {
                            needs.push(n)
                        }
                    }
                    if old == needs.len() {
                        return Err(blocked("no new constraint"));
                    }
                    seen.push(l);
                }
            }
        }
        Err(blocked(format!("inspection limit {limit} exhausted")))
    }
}

/// Catch a missing local body even when background lines still name its
/// event. This is placement custody, not an optical visibility proof.
fn verify_bodies(
    metrics: &Metrics,
    scene: &Scene,
    copies: &[Anchor],
    variants: &Map<(usize, Id), Metric>,
) -> Outcome<()> {
    let signs: Map<_, _> = metrics.signs.iter().map(|m| (m.event, m)).collect();
    let mut by_owner: Map<_, Vec<&Path>> = Map::new();
    for (page, p) in scene.pages.iter().enumerate() {
        for path in &p.paths {
            for id in path.owners.iter().filter(|_| path.owners.len()==1 || path.fill && path.link.is_none()) {
                by_owner.entry((page, *id)).or_default().push(path)
            }
        }
    }
    for a in scene.layout.anchors.iter().chain(copies) {
        let metric = variants
            .get(&(a.system, a.event))
            .unwrap_or(signs[&a.event]);
        let Some(mut local) = metric.ink.first().cloned() else {
            continue;
        };
        let shift = |p: &mut Point| {
            p.x += a.point.x;
            p.y += a.point.y
        };
        for cmd in &mut local.commands {
            match cmd {
                Command::Move(p) | Command::Line(p) => shift(p),
                Command::Cubic(p, q, r) => {
                    shift(p);
                    shift(q);
                    shift(r)
                }
                Command::Close => {}
            }
        }
        let page = scene.layout.systems[a.system].page;
        let paths = by_owner.entry((page, a.event)).or_default();
        let Some(i) = paths.iter().position(|p| p.reproduces(&local)) else {
            return Err(blocked(format!(
                "missing translated body {} on system {}",
                a.event, a.system
            )));
        };
        paths.swap_remove(i);
    }
    Ok(())
}

#[cfg(test)]
mod upbeat_tests {
    use super::*;
    use crate::{beispiel, z1};

    #[test]
    fn upbeat_is_shorter_than_its_printed_meter() -> Outcome<()> {
        let mut plan = z1::plan(&beispiel::input())?;
        assert!(!opens_with_upbeat(&plan));
        let end = plan.measures[0].end;
        plan.measures[0].end = Time::new(end.num, end.den * 2)?;
        assert!(opens_with_upbeat(&plan));
        Ok(())
    }

    #[test]
    fn upbeat_shares_its_line_even_for_one_more_page() {
        let row = |end| Row { end, height: 1., cost: 1., page_before: false };
        // The upbeat with one bar, otherwise two bars to a line.
        let rows = vec![vec![row(1), row(2)], vec![row(2), row(3)], vec![row(3)]];
        let ends = |rows: &[Vec<Row>]| {
            partition::choose(rows, 1., 0.).unwrap().iter().map(|c| c.end).collect::<Vec<_>>()
        };
        assert_eq!(ends(&rows), [1, 3]);
        assert_eq!(ends(&joined_upbeat(&rows)), [2, 3]);
        // A forced break after the upbeat leaves no joined choice.
        let forced = vec![vec![row(1)], vec![row(2), row(3)], vec![row(3)]];
        assert!(partition::choose(&joined_upbeat(&forced), 1., 0.).is_err());
    }
}
