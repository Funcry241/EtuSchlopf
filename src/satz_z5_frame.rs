//! Styles are joined by bar ID and staff only after Z1 has verified the source.
use super::*;

#[derive(Clone, Copy, Debug, Default)]
pub(super) enum Stroke {
    #[default]
    Regular,
    Final {
        width: f64,
        thick: f64,
    },
}
impl Stroke {
    pub fn before(self, outer: bool) -> f64 {
        match self {
            Self::Regular => {
                if outer {
                    2. * HALF_BARLINE
                } else {
                    HALF_BARLINE
                }
            }
            Self::Final { width, .. } => width,
        }
    }
    pub fn after(self) -> f64 {
        match self {
            Self::Regular => HALF_BARLINE,
            Self::Final { .. } => 0.,
        }
    }
    pub fn inset(self, outer: bool) -> f64 {
        match self {
            Self::Regular => {
                if outer {
                    HALF_BARLINE
                } else {
                    0.
                }
            }
            Self::Final { thick, .. } => thick / 2.,
        }
    }
}
pub type KeyMeasure = fn(&Plan, Id, Id) -> Outcome<Metric>;
pub struct Framed<'a> {
    pub(super) grid: Option<sheet::Grid>,
    pub(super) extras: extras::Extras,
    pub(super) key_measure: Option<KeyMeasure>,
    pub(super) plan: &'a Plan,
    pub(super) metrics: &'a Metrics,
    pub(super) style: &'a Style,
    pub(super) strokes: Vec<Stroke>,
    pub(super) reserved: Reservations,
}
impl<'a> Framed<'a> {
    pub(super) fn implicit(
        plan: &'a Plan,
        metrics: &'a Metrics,
        style: &'a Style,
    ) -> Outcome<Self> {
        if plan.events.iter().any(|e| e.kind == EventKind::Barline) {
            return Err(blocked("explicit barline requires verified bar_styles"));
        }
        Ok(Self {
            grid: None,
            reserved: Reservations::default(),
            key_measure: None,
            extras: extras::Extras::default(),
            plan,
            metrics,
            style,
            strokes: vec![Stroke::Regular; plan.measures.len()],
        })
    }
    /// In staff spaces, (thin, clear separation, thick). No font discovery.
    pub fn new(
        plan: &'a Plan,
        metrics: &'a Metrics,
        style: &'a Style,
        styles: &[(Id, u8, String)],
        dimensions: (f64, f64, f64),
    ) -> Outcome<Self> {
        let (thin, space, thick) = dimensions;
        let width = thin + space + thick;
        lengths(&[thin, space, thick, width])?;
        if (thin, space, thick) != (0.16, 0.40, 0.50) {
            return Err(bad("invalid light-heavy dimensions"));
        }
        let mut table = Map::new();
        for (bar, staff, value) in styles {
            if !(1..=2).contains(staff) || table.insert((*bar, *staff), value.as_str()).is_some() {
                return Err(bad(format!("ambiguous bar style {bar}/{staff}")));
            }
        }
        let mut explicit = Set::new();
        for e in plan.events.iter().filter(|e| e.kind == EventKind::Barline) {
            if !e.visible || !explicit.insert((e.bar, e.staff)) {
                return Err(bad(format!("hidden or duplicate barline {}", e.id)));
            }
        }
        let mut strokes = vec![];
        for b in &plan.measures {
            let value = table
                .remove(&(b.id, 1))
                .ok_or_else(|| bad(format!("missing style {}", b.id)))?;
            if table.remove(&(b.id, 2)) != Some(value) {
                return Err(blocked(format!("inconsistent bar styles {}", b.id)));
            }
            let stroke = match value {
                "regular" => Stroke::Regular,
                "light-heavy" => {
                    if !(1..=2).all(|s| explicit.contains(&(b.id, s))) {
                        return Err(blocked(format!("missing final barline anchor {}", b.id)));
                    }
                    Stroke::Final { width, thick }
                }
                _ => return Err(blocked(format!("unsupported style {value} in {}", b.id))),
            };
            strokes.push(stroke);
        }
        if !table.is_empty() {
            return Err(bad("foreign bar style"));
        }
        Ok(Self {
            grid: None,
            reserved: Reservations::default(),
            key_measure: None,
            extras: extras::Extras::default(),
            plan,
            metrics,
            style,
            strokes,
        })
    }
    pub(super) fn model(&self, needs: &[Need]) -> Outcome<Model<'a>> {
        let constraints;
        let needs = if self.grid.is_some() {
            constraints = sheet::constrained(needs)?;
            &constraints[..]
        } else {
            needs
        };
        let mut m = Model::new(self.plan, self.metrics, self.style, needs)?;
        if self.key_measure.is_some() {
            m.make_headers(self.key_measure)?;
        }
        m.strokes.clone_from(&self.strokes);
        m.reserved = self.reserved;
        self.extras.apply(&mut m)?;
        m.grid = self.grid;
        m.height -= self.reserved.header + self.reserved.footer;
        if m.grid.is_none() && m.height <= self.reserved.title {
            return Err(blocked("header, footer and title leave no music area"));
        }
        Ok(m)
    }
    pub fn bar_ends(&self, layout: &Layout) -> Outcome<Vec<(Id, usize, f64)>> {
        continuations::resolve(&self.model(&[])?, layout, true)
    }
}

/// Extra rooms in sp, in addition to paper margins. Header and footer
/// include their safety gap. First-page title is additional to the header.
/// Name widths describe ink only. None means no brace requested by the caller.
#[derive(Clone, Copy, Debug, Default)]
pub struct Reservations {
    pub brace_ink: Option<Bounds>,
    pub first_name: f64,
    pub next_name: f64,
    pub title: f64,
    pub header: f64,
    pub footer: f64,
}
impl Reservations {
    pub(super) fn indent(&self, first: bool, s: &Style) -> Outcome<f64> {
        let mut w = if first {
            self.first_name
        } else {
            self.next_name
        };
        if w > 0. {
            w += stroke_gap(s)
        }
        if let Some(b) = self.brace_ink {
            let width = b.right - b.left;
            let height = b.bottom - b.top;
            lengths(&[width, height])?;
            if width == 0. || height == 0. {
                return Err(bad("empty brace ink"));
            }
            // Use the immutable style height even after a staff gap revision.
            w += (8. + s.staff_gap_sp) * width / height + stroke_gap(s);
        }
        lengths(&[w])?;
        Ok(w)
    }
}
impl Framed<'_> {
    pub fn with_reservations(mut self, r: Reservations) -> Outcome<Self> {
        lengths(&[r.first_name, r.next_name, r.title, r.header, r.footer])?;
        r.indent(true, self.style)?;
        self.reserved = r;
        Ok(self)
    }
}

impl Framed<'_> {
    /// Signature of the provider: original plan, key event ID, active clef ID.
    pub fn with_keys(mut self, measure: KeyMeasure) -> Self {
        self.key_measure = Some(measure);
        self
    }
    pub fn repeats(&self, l: &Layout) -> Outcome<Vec<Anchor>> {
        continuations::copy_anchors(&self.model(&[])?, l)
    }
    pub fn variants(&self, l: &Layout) -> Outcome<Map<(usize, Id), Metric>> {
        Ok(self
            .key_bindings(l)?
            .into_iter()
            .map(|(key, (_, v))| (key, v))
            .collect())
    }
    pub fn key_bindings(&self, l: &Layout) -> Outcome<Map<(usize, Id), (Id, Metric)>> {
        let m = self.model(&[])?;
        let mut out = Map::new();
        for a in continuations::copy_anchors(&m, l)? {
            let i = m.bars[&l.systems[a.system].bars[0]];
            if let Some(pair) = m.variant.get(&(i, a.event)) {
                out.insert((a.system, a.event), pair.clone());
            }
        }
        Ok(out)
    }
}
