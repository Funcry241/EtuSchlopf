//! Non-musical marks. A label never creates a note or an extra time column.
use super::*;
pub struct FreeIds {
    taken: Set<Id>,
    cursor: Option<Id>,
}
pub fn free_ids(p: &Plan, m: &Metrics) -> FreeIds {
    let taken = p
        .source
        .iter()
        .map(|x| x.id)
        .chain(p.measures.iter().map(|x| x.id))
        .chain(p.events.iter().map(|x| x.id))
        .chain(p.links.iter().map(|x| x.id))
        .chain(m.columns.iter().map(|x| x.id))
        .collect();
    FreeIds {
        taken,
        cursor: Some(1),
    }
}
impl FreeIds {
    pub fn next_id(&mut self) -> Outcome<Id> {
        while let Some(i) = self.cursor {
            self.cursor = i.checked_add(1);
            if self.taken.insert(i) {
                return Ok(i);
            }
        }
        Err(blocked("label ID space exhausted"))
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum ExtraKind {
    Title,
    Instrument,
    PageNumber,
    BarNumber,
    Courtesy,
}
#[derive(Clone, Debug)]
pub struct Addition {
    pub kind: ExtraKind,
    pub system: usize,
    pub event: Id,
    pub point: Point,
    pub metric: Metric,
    pub text: Option<String>,
}
pub struct Labels {
    pub title: Option<String>,
    pub instrument: Option<String>,
    /// Missing key = no receipt. None = positively proven continuation.
    pub numbers: Map<Id, Option<String>>,
    /// Title, instrument, page number and bar number in sp.
    pub em: [f64; 4],
}
pub type LabelMeasure = fn(Id, &str, f64, ExtraKind, f64) -> Outcome<Metric>;
struct Text {
    value: String,
    metric: Metric,
    em: f64,
}
impl Text {
    fn w(&self) -> f64 {
        self.metric.bounds.right - self.metric.bounds.left
    }
    fn h(&self) -> f64 {
        self.metric.bounds.bottom - self.metric.bounds.top
    }
}
#[derive(Default)]
pub(super) struct Extras {
    labels: Map<(ExtraKind, usize), Text>,
    measure: Option<LabelMeasure>,
    missing: Map<usize, String>,
    marks: Map<usize, Vec<Metric>>,
}
impl Extras {
    pub fn apply(&self, m: &mut Model<'_>) -> Outcome<()> {
        m.unsafe_start.extend(self.missing.clone());
        // The first page carries no number. A requested permanent header
        // remains in m.reserved.header and is charged exactly once per sheet.
        if self.measure.is_some() {
            m.heads.push(0.);
            for page in 1..m.sizes.len() {
                let number = self
                    .labels
                    .get(&(ExtraKind::PageNumber, page))
                    .ok_or_else(|| bad("missing page-number metric"))?;
                let extra = if number.w() > m.width {
                    m.height
                } else {
                    (number.h() + stroke_gap(m.s) - m.reserved.header).max(0.)
                };
                lengths(&[extra])?;
                m.heads.push(extra);
            }
        }
        for (&(kind, i), text) in &self.labels {
            if kind == ExtraKind::BarNumber {
                m.band[i] = (text.h() + stroke_gap(m.s), text.w());
            }
        }
        for (&i, items) in &self.marks {
            let mut size = 0f64;
            let mut ext = Extent::default();
            for item in items {
                size = size.max(item.offset.x + item.bounds.right);
                ext.ink(m.events[&item.event].staff, item);
            }
            m.ending[i] = (size + stroke_gap(m.s), ext);
        }
        Ok(())
    }
}
impl Framed<'_> {
    /// Only changes authorised for announcement by the source reader.
    /// A failed group measurement forbids that cut, not longer lines.
    pub fn with_changes(
        mut self,
        changes: &[(Id, Id, Id)],
        mut measure: impl FnMut(Id, &[(Id, Id)]) -> Outcome<Vec<Metric>>,
    ) -> Outcome<Self> {
        let m = self.model(&[])?;
        let mut groups = Map::<usize, Vec<(Id, Id)>>::new();
        let mut used = Set::new();
        for &(bar, previous, current) in changes {
            let old = m
                .events
                .get(&previous)
                .ok_or_else(|| bad("unknown previous attribute"))?;
            let new = m
                .events
                .get(&current)
                .ok_or_else(|| bad("unknown new attribute"))?;
            let i = *m.bars.get(&bar).ok_or_else(|| bad("unknown change bar"))?;
            let role = |e: &Event| match e.kind {
                EventKind::Clef(_) => 1,
                EventKind::Key(_) => 2,
                EventKind::Meter(_) => 3,
                _ => 0,
            };
            if i == 0
                || new.bar != bar
                || m.bars[&old.bar] >= i
                || new.at != self.plan.measures[i].start
                || old.staff != new.staff
                || role(old) == 0
                || role(old) != role(new)
                || new.kind == old.kind
                || !used.insert((i, new.staff, role(new)))
            {
                return Err(bad(format!("invalid change {previous} to {current}")));
            }
            let last = self
                .plan
                .events
                .iter()
                .filter(|e| m.bars[&e.bar] < i && e.staff == old.staff && role(e) == role(old))
                .max_by(|a, b| order(a.at, b.at).then(m.bars[&a.bar].cmp(&m.bars[&b.bar])));
            if last.map(|e| e.id) != Some(previous) {
                return Err(bad("stale previous attribute"));
            }
            groups.entry(i).or_default().push((previous, current));
        }
        for (i, pairs) in groups {
            let bar = self.plan.measures[i].id;
            let mut check = || -> Outcome<Vec<Metric>> {
                let signs = measure(bar, &pairs)?;
                let mut expected: Set<_> = pairs.iter().map(|p| p.1).collect();
                for s in &signs {
                    input::check_metric(s)?;
                    if !expected.remove(&s.event)
                        || s.ink.is_empty()
                        || s.offset.x + s.bounds.left < 0.
                    {
                        return Err(blocked("unbound announcement ink"));
                    }
                }
                if !expected.is_empty() {
                    return Err(blocked("incomplete announcement"));
                }
                Ok(signs)
            };

            match check() {
                Ok(v) => {
                    self.extras.marks.insert(i, v);
                }
                Err(e) => {
                    self.extras
                        .missing
                        .insert(i, format!("announcement for {bar}: {e:?}"));
                }
            }
        }
        Ok(self)
    }
    pub fn with_labels(mut self, source: Labels, measure: LabelMeasure) -> Outcome<Self> {
        let m = self.model(&[])?;
        let gap = stroke_gap(self.style);
        let sample = free_ids(self.plan, self.metrics).next_id()?;
        let mut put = |role: ExtraKind, i: usize, value: String, em: f64| -> Outcome<(f64, f64)> {
            if value.trim().is_empty() || !em.is_finite() || em <= 0. {
                return Err(blocked("invalid label"));
            }
            let metric = measure(sample, &value, em, role, m.width)?;
            input::check_metric(&metric)?;
            let t = Text { value, metric, em };
            let dims = (t.w(), t.h());
            if t.metric.event != sample
                || t.metric.ink.is_empty()
                || t.w() <= 0.
                || t.h() <= 0.
                || (role != ExtraKind::PageNumber && t.w() > m.width)
            {
                return Err(blocked("unplaceable label"));
            }
            self.extras.labels.insert((role, i), t);
            Ok(dims)
        };
        let [title, name, page, number] = source.em;
        if let Some(v) = source.title {
            self.reserved.title = put(ExtraKind::Title, 0, v, title)?.1 + gap;
        }
        if let Some(v) = source.instrument {
            let (w, h) = put(ExtraKind::Instrument, 0, v, name)?;
            if h > 8. + self.style.staff_gap_sp {
                return Err(blocked("instrument too tall"));
            }
            self.reserved.first_name = w;
        }
        self.extras.measure = Some(measure);
        for (i, b) in self.plan.measures.iter().enumerate().skip(1) {
            put(ExtraKind::PageNumber, i, (i + 1).to_string(), page)?;
            match source.numbers.get(&b.id) {
                Some(Some(t)) => {
                    put(ExtraKind::BarNumber, i, t.clone(), number)?;
                }
                Some(None) => {}
                None => {
                    self.extras
                        .missing
                        .insert(i, format!("missing bar number receipt {}", b.id));
                }
            }
        }
        Ok(self)
    }
    pub fn additions(&self, l: &Layout) -> Outcome<Vec<Addition>> {
        let m = self.model(&[])?;
        continuations::resolve(&m, l, true)?;
        let mut out = vec![];
        let mut ids = free_ids(self.plan, self.metrics);
        let [left, top, _, _] = self.style.margins_sp;
        for sys in &l.systems {
            let i = m.bars[&sys.bars[0]];
            if let Some(reason) = m.unsafe_start.get(&i) {
                return Err(blocked(reason.clone()));
            }
            let end = i + sys.bars.len();
            let b = sys.bounds;
            let page_start = sys.id == 0 || l.systems[sys.id - 1].page != sys.page;
            for (kind, k) in [
                (ExtraKind::Title, i),
                (ExtraKind::Instrument, i),
                (ExtraKind::PageNumber, sys.page),
                (ExtraKind::BarNumber, i),
            ] {
                if kind == ExtraKind::PageNumber && !page_start {
                    continue;
                }
                let Some(t) = self.extras.labels.get(&(kind, k)) else {
                    continue;
                };
                let id = ids.next_id()?;
                let metric = self.extras.measure.ok_or_else(|| bad("no label metrics"))?(
                    id, &t.value, t.em, kind, m.width,
                )?;
                input::check_metric(&metric)?;
                if metric.event != id || metric.bounds != t.metric.bounds || metric.ink.is_empty() {
                    return Err(blocked("changed label metric"));
                }
                let (x, y) = match kind {
                    ExtraKind::Title => (left + (m.width - t.w()) / 2., top + self.reserved.header),
                    ExtraKind::Instrument => (
                        left,
                        sys.staff_mid_y[0].midpoint(sys.staff_mid_y[1]) - t.h() / 2.,
                    ),
                    ExtraKind::PageNumber => (
                        if sys.page % 2 == 1 {
                            left
                        } else {
                            left + m.width - t.w()
                        },
                        top,
                    ),
                    ExtraKind::BarNumber => (b.left, b.top),
                    ExtraKind::Courtesy => return Err(bad("courtesy is not free text")),
                };
                let mut point = Point {
                    x: x - metric.bounds.left,
                    y: y - metric.bounds.top,
                };
                if kind == ExtraKind::PageNumber && sys.page % 2 == 0 {
                    let right =
                        self.style.paper_mm[0] / self.style.sp_mm - self.style.margins_sp[2];
                    if point.x + metric.bounds.right > right {
                        point.x = (right - metric.bounds.right).next_down();
                    }
                }
                out.push(Addition {
                    kind,
                    system: sys.id,
                    event: id,
                    point,
                    metric,
                    text: Some(t.value.clone()),
                });
            }
            self.append_cues(&m, sys, end, &mut out);
        }

        Ok(out)
    }
}

impl Framed<'_> {
    fn append_cues(&self, m: &Model<'_>, sys: &System, end: usize, out: &mut Vec<Addition>) {
        let b = sys.bounds;
        if let Some(marks) = self.extras.marks.get(&end) {
            let x = b.right - m.strokes[end - 1].before(true) - m.ending[end].0;
            for mark in marks {
                let staff = usize::from(m.events[&mark.event].staff - 1);
                let point = Point {
                    x: x + mark.offset.x,
                    y: sys.staff_mid_y[staff] + mark.offset.y,
                };
                out.push(Addition {
                    kind: ExtraKind::Courtesy,
                    system: sys.id,
                    event: mark.event,
                    point,
                    metric: mark.clone(),
                    text: None,
                });
            }
        }
    }
    // Read the authorized announcements for an independently supplied
    // partition. Nothing is taken from the supplementary paths themselves.
    pub(crate) fn cues(&self, layout: &Layout) -> Outcome<Vec<Addition>> {
        let m = self.model(&[])?;
        let mut out = Vec::new();
        for sys in &layout.systems {
            let last = sys.bars.last().ok_or_else(|| bad("empty system"))?;
            let end = m
                .bars
                .get(last)
                .copied()
                .ok_or_else(|| bad("unknown final bar"))?
                + 1;
            if end < self.plan.measures.len() {
                let next = layout.systems.get(sys.id + 1).and_then(|u| u.bars.first());
                if next != Some(&self.plan.measures[end].id) || m.unsafe_start.contains_key(&end) {
                    return Err(blocked("unconfirmed announcement boundary"));
                }
            }
            self.append_cues(&m, sys, end, &mut out);
        }
        Ok(out)
    }
}
