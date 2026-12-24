//! Exact owner fields, before any conversion to the planning style.
//! Only the product constructor is exported. There is no inferred paper.
use super::*;
use roxmltree::{Document, Node};
pub(super) const D: u64 = 10_000_000_000;
const LIMIT: u64 = 5000 * D;

fn one<'a, 'i>(p: Node<'a, 'i>, name: &str) -> Outcome<Node<'a, 'i>> {
    let mut it = p.children().filter(|x| x.has_tag_name(name));
    let node = it
        .next()
        .ok_or_else(|| blocked(format!("missing paper field {name}")))?;
    if it.next().is_some() || node.tag_name().namespace() != p.tag_name().namespace() {
        return Err(blocked(format!("ambiguous paper field {name}")));
    }
    Ok(node)
}
// Signed or exponential spellings are not in the fixed writer's grammar.
fn fixed(s: &str, places: usize) -> Outcome<u64> {
    let fail = || blocked("invalid or unrepresentable source decimal");
    let (a, b) = s.trim().split_once('.').unwrap_or((s.trim(), ""));
    let b = b.trim_end_matches('0');
    if a.is_empty()
        || b.len() > places
        || !a.bytes().chain(b.bytes()).all(|x| x.is_ascii_digit())
        || s.trim().ends_with('.')
    {
        return Err(fail());
    }
    a.bytes()
        .chain(b.bytes())
        .chain(std::iter::repeat_n(b'0', places - b.len()))
        .try_fold(0_u64, |n, d| {
            n.checked_mul(10)
                .and_then(|v| v.checked_add(u64::from(d - b'0')))
                .ok_or_else(fail)
        })
}
fn field(p: Node<'_, '_>, name: &str) -> Outcome<u64> {
    let v = one(p, name)?;
    if v.children().count() != 1 || !v.first_child().is_some_and(|c| c.is_text()) {
        return Err(blocked(format!("non-scalar {name}")));
    }
    // tenths -> 10^-10 staff spaces
    fixed(v.text().unwrap_or_default(), 9)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Paper {
    width: u64,
    height: u64,
    margin: u64,
}
fn read(xml: &str) -> Outcome<Paper> {
    let d = Document::parse(xml).map_err(|e| bad(e.to_string()))?;
    let root = d.root_element();
    if !root.has_tag_name("score-partwise") {
        return Err(blocked("paper needs score-partwise"));
    }
    let defs = one(root, "defaults")?;
    let scale = one(defs, "scaling")?;
    let page = one(defs, "page-layout")?;
    for v in root.descendants().filter(|x| x.is_element()) {
        let ok = match v.tag_name().name() {
            "defaults" => v == defs,
            "scaling" => v == scale,
            "page-layout" => v == page,
            "page-margins" | "page-height" | "page-width" => v.parent() == Some(page),
            "staff-size" => false,
            _ => true,
        };
        if !ok {
            return Err(blocked("conflicting local paper or staff scale"));
        }
    }
    if field(scale, "millimeters")? != 7_000_000_000 || field(scale, "tenths")? != 40_000_000_000 {
        return Err(blocked("product scale differs"));
    }
    let mut kinds = vec![];
    let margin = 85_714_300_000;
    for m in page.children().filter(|x| x.has_tag_name("page-margins")) {
        if m.tag_name().namespace() != page.tag_name().namespace() {
            return Err(blocked("foreign margin"));
        }
        kinds.push(m.attribute("type").unwrap_or("both"));
        for name in ["left-margin", "top-margin", "right-margin", "bottom-margin"] {
            if field(m, name)? != margin {
                return Err(blocked(format!("contradictory {name}")));
            }
        }
    }
    kinds.sort_unstable();
    if kinds != ["both"] && kinds != ["even", "odd"] {
        return Err(blocked("ambiguous margin parity"));
    }
    let p = Paper {
        width: field(page, "page-width")?,
        height: field(page, "page-height")?,
        margin,
    };
    if (p.width, p.height) != (1_200_330_000_000, 1_696_720_000_000) {
        return Err(blocked("different product page"));
    }
    Ok(p)
}
fn sp(n: u64) -> f64 {
    n as f64 / D as f64
}
fn inward(n: u64) -> f64 {
    let x = sp(n);
    if x.mul_add(D as f64, -(n as f64)) < 0. {
        x.next_up()
    } else {
        x
    }
}
// Exact ceiling of the binary value, without rounding the product first.
fn ceiling(x: f64) -> Outcome<u64> {
    if !(0.0..=5000.).contains(&x) {
        return Err(blocked("vertical extent outside grid"));
    }
    let v = x * D as f64;
    let whole = v.floor() as u64;
    Ok(whole + u64::from(x.mul_add(D as f64, -(whole as f64)) > 0.))
}
// The local visual envelope is compared on the carrier's grid, not
// promoted to a new minimum. Explicit constraints are admitted separately.
fn extent(x: f64) -> Outcome<u64> {
    let hi = ceiling(x)?;
    if hi == 0 {
        return Ok(0);
    }
    let d = x.mul_add(D as f64, -(hi as f64));
    Ok(if d < -0.5 || (d == -0.5 && hi % 2 == 1) {
        hi - 1
    } else {
        hi
    })
}
pub(super) fn constrained(needs: &[Need]) -> Outcome<Vec<Need>> {
    let mut copy = needs.to_vec();
    for n in &mut copy {
        if let Need::Above { min, .. } | Need::Below { min, .. } | Need::StaffGap { min, .. } = n {
            let written = extent(*min)?;
            if sp(written) != *min {
                *min = sp(ceiling(*min)?);
            }
        }
    }
    Ok(copy)
}
#[derive(Clone, Copy)]
pub(super) struct Grid {
    pub top: u64,
    pub room: u64,
}
/// Only the agreed, unrotated, one-point-user-unit output profile.
/// Caller must also verify the actual emitted page and its transform.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Media {
    right: u64,
}
impl Media {
    pub fn new(media_box: [i64; 4], crop_box: [i64; 4], origin: [i64; 2]) -> Outcome<Self> {
        if media_box != [0, 0, 595, 842] || crop_box != media_box || origin != [0, 0] {
            return Err(blocked("unverified media, crop or origin"));
        }
        // At 7 mm / 40 tenths: 25.4 / (72 * 1.75) = 127/630 sp/pt.
        let inside = |pt: i64| pt as u64 * 127 * D / 630;
        let pt = |n: u64| (n * 630 + 127 * D / 2) / (127 * D);
        if [pt(1_200_330_000_000), pt(1_696_720_000_000)]
            != [media_box[2] as u64, media_box[3] as u64]
        {
            return Err(blocked("profile contradicts physical product sheet"));
        }
        if inside(media_box[3]) < 1_696_720_000_000 {
            return Err(blocked("unsupported shorter medium"));
        }
        Ok(Self {
            right: 1_200_330_000_000_u64.saturating_sub(inside(media_box[2])),
        })
    }
}
pub struct Sheet<'p> {
    profiled: bool,
    plan: &'p Plan,
    style: Style,
    grid: Grid,
}
impl<'p> Sheet<'p> {
    pub fn for_output(
        input: &Input,
        plan: &'p Plan,
        original: &Style,
        planned: &Style,
        edge: u64,
        media: Media,
    ) -> Outcome<Self> {
        if edge != 12_096 {
            return Err(blocked("unknown coordinate reserve for this profile"));
        }
        Self::bind(input, plan, original, planned, edge, media.right)
    }
    fn bind(
        input: &Input,
        plan: &'p Plan,
        original: &Style,
        planned: &Style,
        edge: u64,
        right_inset: u64,
    ) -> Outcome<Self> {
        if input.print_xml != plan.print_xml
            || input.master_xml != plan.master_xml
            || input.source != plan.source
            || input.bindings != plan.bindings
            || input.warnings != plan.warnings
        {
            return Err(blocked("foreign input or plan"));
        }
        let paper = read(&plan.print_xml)?;
        if read(&plan.master_xml)? != paper {
            return Err(blocked("master/print geometry mismatch"));
        }
        // 7/40 mm per tenth. Both source dimensions divide exactly at 10^-12 mm.
        let mm = |v: u64| (v * 175) as f64 / 1e12;
        if original.paper_mm != [mm(paper.width), mm(paper.height)]
            || original.sp_mm != 1.75
            || original.margins_sp != [sp(paper.margin); 4]
        {
            return Err(blocked("original style contradicts product geometry"));
        }
        let mut expected = *original;
        let margin = paper
            .margin
            .checked_add(edge)
            .filter(|x| *x < paper.width.min(paper.height) / 2)
            .ok_or_else(|| blocked("profile consumes sheet"))?;
        if edge > 0 {
            expected.margins_sp = [inward(margin); 4];
            let gap = ceiling(original.gap_sp)? + 2 * edge;
            if gap > LIMIT {
                return Err(blocked("excessive profile gap"));
            }
            expected.gap_sp = inward(gap);
        }
        if right_inset > 0 {
            let right = margin
                .checked_add(right_inset)
                .filter(|v| *v < paper.width - margin)
                .ok_or_else(|| blocked("right inset consumes sheet"))?;
            expected.margins_sp[2] = inward(right);
        }
        if &expected != planned {
            return Err(blocked("unbound planning profile"));
        }
        Ok(Self {
            plan,
            profiled: right_inset > 0,
            style: *planned,
            grid: Grid {
                top: margin,
                room: paper.height - 2 * margin,
            },
        })
    }
}
impl Framed<'_> {
    pub fn with_sheet(mut self, sheet: &Sheet<'_>) -> Outcome<Self> {
        if self.grid.is_some() || !std::ptr::eq(sheet.plan, self.plan) || self.style != &sheet.style
        {
            return Err(blocked("sheet does not belong to this plan and style"));
        }
        self.grid = Some(sheet.grid);
        Ok(self)
    }
}
impl Grid {
    fn body(self, m: &Model<'_>) -> Outcome<(u64, u64)> {
        let header = ceiling(m.reserved.header)?;
        let fixed = header + ceiling(m.reserved.footer)?;
        let room = self
            .room
            .checked_sub(fixed)
            .ok_or_else(|| blocked("permanent bands exceed sheet"))?;
        Ok((self.top + header, room))
    }
    fn dimensions(m: &Model<'_>, a: usize, b: usize) -> Outcome<[u64; 3]> {
        let e = m.line(a, b, false)?.ext;
        Ok([extent(e.above)?, extent(e.gap(m.s))?, extent(e.below)?])
    }
    pub(super) fn solve(
        self,
        m: &Model<'_>,
        rows: &[Vec<Row>],
    ) -> Outcome<Result<Vec<partition::Cut>, String>> {
        let (_, room) = self.body(m)?;
        let title = ceiling(m.reserved.title)?;
        let heads = m
            .heads
            .iter()
            .map(|&x| ceiling(x))
            .collect::<Outcome<Vec<_>>>()?;
        let mut options = Vec::with_capacity(rows.len());
        for (i, v) in rows.iter().enumerate() {
            let mut line = Vec::with_capacity(v.len());
            for r in v {
                let [a, g, b] = Self::dimensions(m, i, r.end)?;
                line.push(Row {
                    end: r.end,
                    cost: r.cost,
                    page_before: r.page_before,
                    height: a + g + b + 8 * D + if i == 0 { title } else { 0 },
                });
            }
            options.push(line);
        }
        Ok(partition::choose_numbered(
            &options,
            room,
            ceiling(m.s.system_gap_sp)?,
            &heads,
        ))
    }
    pub(super) fn page(
        self,
        m: &Model<'_>,
        page: &[partition::Cut],
        mut start: usize,
    ) -> Outcome<Vec<[f64; 4]>> {
        let (top, room) = self.body(m)?;
        let extra = ceiling(m.heads.get(page[0].page).copied().unwrap_or_default())?;
        let band = extra
            + if start == 0 {
                ceiling(m.reserved.title)?
            } else {
                0
            };
        let mut free = room
            .checked_sub(band)
            .ok_or_else(|| blocked("page heading exceeds room"))?;
        let mut sizes = Vec::new();
        for c in page {
            let [a, g, b] = Self::dimensions(m, start, c.end)?;
            free = free
                .checked_sub(a + g + b + 8 * D)
                .ok_or_else(|| blocked("grid page overflow"))?;
            sizes.push([a, g, b]);
            start = c.end;
        }
        let min = ceiling(m.s.system_gap_sp)?;
        let gap = if page.len() == 1 {
            0
        } else {
            let each = free / ((page.len() - 1) as u64);
            if each < min {
                return Err(blocked("lost system gap"));
            }
            each.min(min * 3 / 2)
        };
        let mut y = top + band;
        let mut out = Vec::new();
        for [a, g, b] in sizes {
            let first = y + a + 2 * D;
            let second = first + 4 * D + g;
            let end = second + 2 * D + b;
            if end > top + room {
                return Err(blocked("grid overflow"));
            }
            // Keep the exact grid budget. When the binary coordinates
            // round in opposite directions, round the lower axis outwards.
            // It must still write the same coordinate on the carrier grid.
            let lower = separate(sp(second), sp(first), sp(4 * D + g));
            if extent(lower)? != second {return Err(blocked("staff grid drift"));}
            out.push([sp(y),sp(first),lower,sp(end)]);
            y = end + gap;
        }
        Ok(out)
    }
}
/// Retain the output owner's live, non-cloneable order. No serialised
/// identifier or geometry comparison can substitute for object identity.
pub struct OrderSheet<'p, 'j, T> {
    sheet: Sheet<'p>,
    order: &'j T,
}
impl<'p> Sheet<'p> {
    pub fn bind_order<T>(self, order: &T) -> Outcome<OrderSheet<'p, '_, T>> {
        if std::mem::size_of::<T>() == 0 || !self.profiled {
            return Err(blocked("absent order identity or media profile"));
        }
        Ok(OrderSheet { sheet: self, order })
    }
}
impl<T> OrderSheet<'_, '_, T> {
}
impl Framed<'_> {
    pub fn with_order<T>(self, sheet: &OrderSheet<'_, '_, T>, order: &T) -> Outcome<Self> {
        if !std::ptr::eq(sheet.order, order) {
            return Err(blocked("foreign print order"));
        }
        self.with_sheet(&sheet.sheet)
    }
}

#[cfg(test)]
#[path = "satz_z5_grid_tests.rs"]
mod grid_tests;
