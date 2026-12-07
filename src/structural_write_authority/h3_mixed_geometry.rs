//! Read-only, source-marked geometry for complete mixed H3 beam groups.
use super::{
    Bounds, Command, PREVIEW_RESERVE, Page, Point, Shape, number, possible_contact,
    witnessed_contact,
};
use crate::pipeline::{H3BeamBand, H3HookSide, H3MixedGroup, H3PrintDirection, H3PrintGroup};
use roxmltree::{Document, Node};
use std::collections::{BTreeMap, BTreeSet};

type Location = (usize, usize);
type Join = (usize, usize);

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct AttackMarks {
    pub(crate) stem: String,
    pub(crate) heads: Vec<String>,
}

pub(crate) type GroupMarks = Vec<AttackMarks>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Veto {
    Binding,
    Contact,
    ForeignBeamSlot,
}

pub(crate) struct Scene {
    pages: Vec<Page>,
    locations: BTreeMap<String, Location>,
}

pub(crate) struct GroupReading<'scene> {
    scene: &'scene Scene,
    group: H3PrintGroup,
    marks: GroupMarks,
    direction: H3PrintDirection,
    slot_verified: bool,
    page: usize,
    subjects: BTreeSet<usize>,
}

impl Scene {
    /// Marks may change paint only. A source colour denotes one unique drawing.
    pub(crate) fn read(plain: &[String], tagged: &[String], marks: &[GroupMarks]) -> Option<Self> {
        if plain.is_empty() || plain.len() != tagged.len() || marks.is_empty() {
            return None;
        }
        let expected = expected_marks(marks)?;
        let mut pages = Vec::new();
        let mut locations = BTreeMap::new();
        for (page_index, (clean, marked)) in plain.iter().zip(tagged).enumerate() {
            let clean = Page::read(clean)?;
            let marked = Page::read(marked)?;
            if !supported(&clean)
                || !supported(&marked)
                || clean.format != marked.format
                || clean.shapes.len() != marked.shapes.len()
            {
                return None;
            }
            for (index, (a, b)) in clean.shapes.iter().zip(&marked.shapes).enumerate() {
                if a.paint
                    .iter()
                    .any(|(_, value)| expected.contains_key(value))
                {
                    return None;
                }
                let mut hits = b.paint.iter().filter_map(|(name, value)| {
                    expected
                        .get(value)
                        .map(|wanted| (name.as_str(), value, *wanted))
                });
                if let Some((name, value, wanted)) = hits.next() {
                    if hits.next().is_some()
                        || name != wanted.attribute()
                        || a.class != wanted.class()
                        || !is_paint_only_mark(a, b, name, value)
                        || clean
                            .shapes
                            .iter()
                            .filter(|other| other.same_ink(a))
                            .count()
                            != 1
                        || locations
                            .insert(value.clone(), (page_index, index))
                            .is_some()
                    {
                        return None;
                    }
                } else if !a.same_ink(b) {
                    return None;
                }
            }
            pages.push(clean);
        }
        (locations.len() == expected.len()).then_some(Self { pages, locations })
    }

    /// A shared incumbent page requires exact raw paint-only equivalence in addition
    /// to the ordinary one-to-one marker and ink proof used by each separate trial.
    pub(crate) fn read_incumbent_page(
        plain: &String,
        tagged: &String,
        marks: &[GroupMarks],
    ) -> Result<Self, &'static str> {
        let expected = expected_marks(marks).ok_or("invalid_marker_plan")?;
        same_svg_except_marked_paint(plain, tagged, &expected).ok_or("marker_svg_drift")?;
        Self::read(std::slice::from_ref(plain), std::slice::from_ref(tagged), marks)
            .ok_or("marker_attribution")
    }

    pub(crate) fn incumbent_page_readings(
        &self,
        groups: &[&H3MixedGroup],
        marks: &[GroupMarks],
    ) -> Option<Vec<Result<GroupReading<'_>, Veto>>> {
        let mut claims = BTreeMap::new();
        groups
            .iter()
            .zip(marks)
            .enumerate()
            .map(|(owner, (group, marks))| {
                let direction = group.incumbent_direction;
                let Some(bound) = self.bind(group, marks, direction) else {
                    return Some(Err(Veto::Binding));
                };
                // The exact joins also identify the heads and ledger lines bound
                // to this group. Each drawing can occur in multiple local joins.
                let mut contours = bound.subjects.iter().copied()
                    .chain(bound.joins.iter().flat_map(|&(a, b)| [a, b]));
                if contours.any(|index| *claims.entry((bound.page_index, index)).or_insert(owner) != owner) {
                    return None;
                }
                Some(self.read_bound(group, marks, direction, None, bound))
            })
            .collect()
    }

    /// The caller binds a finite positive beam slot to the candidate style.
    /// An incumbent only needs the contour and source-binding proof.
    pub(crate) fn reading(
        &self,
        group: &H3MixedGroup,
        marks: &GroupMarks,
        direction: H3PrintDirection,
        beam_slot_sp: Option<f64>,
    ) -> Result<GroupReading<'_>, Veto> {
        if beam_slot_sp.is_some_and(|value| !value.is_finite() || value <= 0.0) {
            return Err(Veto::Binding);
        }
        let bound = self.bind(group, marks, direction).ok_or(Veto::Binding)?;
        self.read_bound(group, marks, direction, beam_slot_sp, bound)
    }

    fn read_bound<'scene>(
        &'scene self,
        group: &H3MixedGroup,
        marks: &GroupMarks,
        direction: H3PrintDirection,
        beam_slot_sp: Option<f64>,
        scene: BoundGroup<'scene>,
    ) -> Result<GroupReading<'scene>, Veto> {
        if let Some(slot) = beam_slot_sp {
            scene.prove_foreign_beam_slot(slot)?;
        }
        if !scene.clear_ink() {
            return Err(Veto::Contact);
        }
        Ok(GroupReading {
            scene: self,
            group: group.print.clone(),
            marks: marks.clone(),
            direction,
            slot_verified: beam_slot_sp.is_some(),
            page: scene.page_index,
            subjects: scene.subjects,
        })
    }

    /// Preserve every unaffected drawing, including paper and staff geometry.
    pub(crate) fn preserves_neighborhood(
        &self,
        before: &Self,
        old: &[&GroupReading<'_>],
        new: &[&GroupReading<'_>],
    ) -> bool {
        if self.pages.len() != before.pages.len() || old.is_empty() || old.len() != new.len() {
            return false;
        }
        let mut excluded_old = BTreeSet::new();
        let mut excluded_new = BTreeSet::new();
        for (a, b) in old.iter().zip(new) {
            if !std::ptr::eq(a.scene, before)
                || !std::ptr::eq(b.scene, self)
                || a.group != b.group
                || a.marks != b.marks
                || a.page != b.page
                || a.direction == a.group.direction
                || b.direction != b.group.direction
                || !b.slot_verified
                || !a.subjects.iter().all(|i| excluded_old.insert((a.page, *i)))
                || !b.subjects.iter().all(|i| excluded_new.insert((b.page, *i)))
            {
                return false;
            }
        }
        before
            .pages
            .iter()
            .zip(&self.pages)
            .enumerate()
            .all(|(page, (a, b))| {
                a.format == b.format && same_remaining_ink(a, b, page, &excluded_old, &excluded_new)
            })
    }
}

#[derive(Clone, Copy)]
enum MarkKind {
    Stem,
    Head,
}

impl MarkKind {
    fn attribute(self) -> &'static str {
        match self {
            Self::Stem => "stroke",
            Self::Head => "fill",
        }
    }

    fn class(self) -> &'static str {
        match self {
            Self::Stem => "Stem",
            Self::Head => "Note",
        }
    }
}

fn expected_marks(groups: &[GroupMarks]) -> Option<BTreeMap<String, MarkKind>> {
    let mut result = BTreeMap::new();
    for group in groups {
        if group.is_empty() {
            return None;
        }
        for attack in group {
            if attack.heads.is_empty() {
                return None;
            }
            let marks = std::iter::once((&attack.stem, MarkKind::Stem))
                .chain(attack.heads.iter().map(|head| (head, MarkKind::Head)));
            for (color, kind) in marks {
                let code = color.strip_prefix('#')?;
                if code.len() != 6
                    || code == "000000"
                    || code == "ffffff"
                    || !code
                        .bytes()
                        .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
                    || result.insert(color.clone(), kind).is_some()
                {
                    return None;
                }
            }
        }
    }
    Some(result)
}

fn same_svg_except_marked_paint(
    plain: &str,
    tagged: &str,
    expected: &BTreeMap<String, MarkKind>,
) -> Option<()> {
    let clean_doc = Document::parse(plain).ok()?;
    let marked_doc = Document::parse(tagged).ok()?;
    let mut clean = clean_doc.descendants().filter(Node::is_element);
    let mut clean_end = 0;
    let mut marked_end = 0;
    let mut found = 0;
    for element in marked_doc.descendants().filter(Node::is_element) {
        let source = clean.next()?;
        if source.tag_name() != element.tag_name() {
            return None;
        }
        for attr in element.attributes() {
            let color = attr.value();
            let Some(kind) = expected.get(color) else {
                continue;
            };
            let attr_name = kind.attribute();
            let class = kind.class();
            if attr.namespace().is_some()
                || attr.name() != attr_name
                || source.attribute("class") != Some(class)
                || element.attribute("class") != Some(class)
                || tagged.get(attr.range_value())? != color
            {
                return None;
            }
            let (before, after) = match source.attribute_node(attr_name) {
                Some(black) if plain.get(black.range_value())? == "#000000" => {
                    (black.range_value(), attr.range_value())
                }
                // Stock MuseScore leaves default-black noteheads without a fill attribute.
                None if matches!(kind, MarkKind::Head) => {
                    let inserted = attr.range().start.checked_sub(1)?..attr.range().end;
                    if tagged.get(inserted.clone())?.strip_prefix(" fill=\"")?.strip_suffix('"')? != color {
                        return None;
                    }
                    let omitted = clean_end + inserted.start.checked_sub(marked_end)?;
                    (omitted..omitted, inserted)
                }
                _ => return None,
            };
            if plain.get(clean_end..before.start)? != tagged.get(marked_end..after.start)? {
                return None;
            }
            clean_end = before.end;
            marked_end = after.end;
            found += 1;
        }
    }
    (clean.next().is_none()
        && found == expected.len()
        && plain.get(clean_end..)? == tagged.get(marked_end..)?).then_some(())
}

fn is_paint_only_mark(a: &Shape, b: &Shape, attr: &str, color: &str) -> bool {
    fn paint<'a>(shape: &'a Shape, marker: Option<(&str, &str)>) -> BTreeMap<&'a str, &'a str> {
        shape
            .paint
            .iter()
            .filter_map(|(key, value)| {
                let chosen = if marker == Some((key.as_str(), value.as_str())) {
                    "#000000"
                } else {
                    value.as_str()
                };
                (key != "fill" || chosen != "#000000").then_some((key.as_str(), chosen))
            })
            .collect()
    }
    a.class == b.class
        && a.commands == b.commands
        && a.stroke_scale == b.stroke_scale
        && paint(a, None) == paint(b, Some((attr, color)))
}

fn same_remaining_ink(
    a: &Page,
    b: &Page,
    page: usize,
    first: &BTreeSet<Location>,
    second: &BTreeSet<Location>,
) -> bool {
    let retained = |shapes: &Page, excluded: &BTreeSet<Location>| {
        shapes
            .shapes
            .iter()
            .enumerate()
            .filter_map(|(i, _)| (!excluded.contains(&(page, i))).then_some(i))
            .collect::<Vec<_>>()
    };
    let x = retained(a, first);
    let y = retained(b, second);
    x.len() == y.len()
        && x.into_iter()
            .zip(y)
            .all(|(i, j)| a.shapes[i].same_ink(&b.shapes[j]))
}

fn supported(page: &Page) -> bool {
    if page.format.iter().any(|(name, _)| {
        !matches!(
            name.as_str(),
            "width" | "height" | "viewBox" | "version" | "baseProfile"
        )
    }) {
        return false;
    }
    let view_box = page
        .format
        .iter()
        .find(|(name, _)| name == "viewBox")
        .and_then(|(_, data)| {
            data.split_ascii_whitespace()
                .map(number)
                .collect::<Option<Vec<_>>>()
        });
    let Some([left, top, width, height]) = view_box.as_deref() else {
        return false;
    };
    if *width <= 0.0 || *height <= 0.0 {
        return false;
    }
    page.shapes.iter().all(|shape| {
        let attribute = |key| {
            shape
                .paint
                .iter()
                .find_map(|(name, v)| (name == key).then_some(v.as_str()))
        };
        let plain_color = |value: &str| {
            value == "none"
                || value.strip_prefix('#').is_some_and(|hex| {
                    matches!(hex.len(), 3 | 6) && hex.bytes().all(|c| c.is_ascii_hexdigit())
                })
        };
        if !attribute("fill").is_none_or(plain_color)
            || !attribute("stroke").is_none_or(plain_color)
        {
            return false;
        }
        if shape.class.is_empty() {
            return attribute("fill") == Some("#ffffff")
                && shape.stroke_scale == [0.0, 0.0]
                && OrderedBand::read_quad(shape, "").is_some_and(|band| {
                    band.left == *left
                        && band.right == left + width
                        && band.top == [*top, *top]
                        && band.bottom == [top + height, top + height]
                });
        }
        // A multi-point polyline with default fill is not modelled by Shape.
        shape.filled || shape.commands.len() <= 2 || attribute("fill") == Some("none")
    })
}

#[derive(Clone, Copy)]
struct Stem {
    element: usize,
    head: Point,
    tip: Point,
    half_width: f64,
}

impl Stem {
    fn read(element: usize, shape: &Shape) -> Option<Self> {
        let (head, tip) = shape.extent()?;
        (shape.class == "Stem" && head.x == tip.x && head.y != tip.y && exact_butt_stroke(shape))
            .then_some(Self {
                element,
                head,
                tip,
                half_width: shape.half_stroke_width,
            })
    }

    fn direction(self) -> H3PrintDirection {
        if self.tip.y < self.head.y {
            H3PrintDirection::Up
        } else {
            H3PrintDirection::Down
        }
    }

    fn owns_head(self, stem_ink: &Shape, head: &Shape) -> bool {
        let width = head.bounds.right - head.bounds.left;
        let side = (self.head.x - head.bounds.left)
            .abs()
            .min((self.head.x - head.bounds.right).abs());
        head.class == "Note"
            && head.filled
            && head.radius == 0.0
            && head.contours.len() == 1
            && width > 0.0
            && side <= width / 4.0
            && self.head.y.min(self.tip.y) < head.bounds.bottom
            && head.bounds.top < self.head.y.max(self.tip.y)
            && witnessed_contact(stem_ink, head)
    }
}

fn exact_butt_stroke(shape: &Shape) -> bool {
    shape.stroke_scale[0] == shape.stroke_scale[1]
        && shape.half_stroke_width > 0.0
        && shape.radius == 0.0
        && shape.contours.len() == 1
        && shape.paint.iter().all(|(key, value)| {
            !matches!(key.as_str(), "stroke-dasharray" | "stroke-dashoffset")
                && (key != "stroke-linecap" || value == "butt")
        })
}

#[derive(Clone, Copy)]
struct Staff {
    left: f64,
    right: f64,
    middle: f64,
    spacing: f64,
}

fn staves(page: &Page) -> Option<Vec<Staff>> {
    let mut lines = Vec::new();
    for line in page
        .shapes
        .iter()
        .filter(|shape| shape.class == "StaffLines")
    {
        let (left, right) = line.extent()?;
        if left.x >= right.x || left.y != right.y || !exact_butt_stroke(line) {
            return None;
        }
        lines.push((left, right));
    }
    lines.sort_by(|(a, _), (b, _)| a.y.total_cmp(&b.y));
    if lines.is_empty() || lines.len() % 10 != 0 || lines.windows(2).any(|w| w[0].0.y >= w[1].0.y) {
        return None;
    }
    lines
        .as_chunks::<5>()
        .0
        .iter()
        .map(|row| {
            let [(first, first_end), (_, _), (middle, _), (_, _), (last, _)] = row;
            let spacing = (last.y - first.y) / 4.0;
            if spacing <= PREVIEW_RESERVE
                || row
                    .windows(2)
                    .any(|w| ((w[1].0.y - w[0].0.y) - spacing).abs() > PREVIEW_RESERVE)
                || row.iter().any(|(start, end)| {
                    (start.x - first.x).abs() > PREVIEW_RESERVE
                        || (end.x - first_end.x).abs() > PREVIEW_RESERVE
                })
            {
                return None;
            }
            Some(Staff {
                left: row
                    .iter()
                    .map(|(start, _)| start.x)
                    .fold(f64::NEG_INFINITY, f64::max),
                right: row
                    .iter()
                    .map(|(_, end)| end.x)
                    .fold(f64::INFINITY, f64::min),
                middle: middle.y,
                spacing,
            })
        })
        .collect()
}

#[derive(Clone, Copy)]
struct Head {
    element: usize,
    attack: usize,
    written_step: i64,
}

fn middle_y(bounds: Bounds) -> f64 {
    f64::midpoint(bounds.top, bounds.bottom)
}

fn bound_staff(rows: &[Staff], page: &Page, heads: &[Head], staff: u8) -> Option<usize> {
    let mut matching = rows.iter().enumerate().filter(|(index, row)| {
        index % 2 + 1 == usize::from(staff)
            && heads.iter().all(|head| {
                let expected = row.middle - row.spacing * head.written_step as f64 / 2.0;
                let glyph = page.shapes[head.element].bounds;
                glyph.left >= row.left - PREVIEW_RESERVE
                    && glyph.right <= row.right + PREVIEW_RESERVE
                    && (middle_y(glyph) - expected).abs() < row.spacing / 8.0
            })
    });
    let (index, _) = matching.next()?;
    matching.next().is_none().then_some(index)
}

fn ordered_pair(a: usize, b: usize) -> Join {
    (a.min(b), a.max(b))
}

struct BoundGroup<'scene> {
    page: &'scene Page,
    page_index: usize,
    subjects: BTreeSet<usize>,
    joins: BTreeSet<Join>,
    staff: Staff,
    beams: Vec<(usize, OrderedBand)>,
}

impl Scene {
    fn bind(
        &self,
        group: &H3MixedGroup,
        marks: &GroupMarks,
        direction: H3PrintDirection,
    ) -> Option<BoundGroup<'_>> {
        if group.attacks.len() < 2
            || group.attacks.len() != marks.len()
            || !group.print.beamed
            || group.print.pitched_ordinals.len() != marks.len()
            || !matches!(group.print.staff, 1..=2)
            || (direction != group.incumbent_direction && direction != group.print.direction)
        {
            return None;
        }
        let (page_index, _) = *self.locations.get(&marks.first()?.stem)?;
        let page = self.pages.get(page_index)?;
        let index = |color: &str| {
            let &(page_number, position) = self.locations.get(color)?;
            (page_number == page_index).then_some(position)
        };
        let mut stems = Vec::new();
        let mut heads = Vec::new();
        let mut joins = BTreeSet::new();
        for (attack_index, (attack, mark)) in group.attacks.iter().zip(marks).enumerate() {
            if attack.pitched_ordinals.first() != group.print.pitched_ordinals.get(attack_index)
                || attack.pitched_ordinals.len() != mark.heads.len()
                || attack.staff_steps.len() != mark.heads.len()
                || mark.heads.is_empty()
            {
                return None;
            }
            let stem_index = index(&mark.stem)?;
            let stem = Stem::read(stem_index, &page.shapes[stem_index])?;
            if stem.direction() != direction {
                return None;
            }
            stems.push(stem);
            for (color, &written_step) in mark.heads.iter().zip(&attack.staff_steps) {
                let element = index(color)?;
                if !stem.owns_head(&page.shapes[stem.element], &page.shapes[element])
                    || !joins.insert(ordered_pair(stem.element, element))
                {
                    return None;
                }
                heads.push(Head {
                    element,
                    attack: attack_index,
                    written_step,
                });
            }
        }
        if stems.windows(2).any(|w| w[0].head.x >= w[1].head.x)
            || heads
                .iter()
                .map(|head| head.element)
                .collect::<BTreeSet<_>>()
                .len()
                != heads.len()
        {
            return None;
        }
        let rows = staves(page)?;
        let rank = bound_staff(&rows, page, &heads, group.print.staff)?;
        let staff = rows[rank];
        let beams = page
            .shapes
            .iter()
            .enumerate()
            .filter(|(_, shape)| shape.class == "Beam")
            .map(|(i, shape)| OrderedBand::read_quad(shape, "Beam").map(|read| (i, read)))
            .collect::<Option<Vec<_>>>()?;
        let bands = bind_bands(page, &beams, &stems, &group.bands, &mut joins)?;
        let subjects = stems
            .iter()
            .map(|stem| stem.element)
            .chain(bands.iter().map(|band| band.element))
            .collect();
        if !subject_system(page, &subjects, staff) {
            return None;
        }
        add_ledger_joins(page, &rows, rank, &heads, &stems, &bands, &mut joins);
        Some(BoundGroup {
            page,
            page_index,
            staff,
            subjects,
            joins,
            beams,
        })
    }
}

fn subject_system(page: &Page, subjects: &BTreeSet<usize>, staff: Staff) -> bool {
    let Some(edges) = page.systems(2) else {
        return false;
    };
    let live_system = edges.partition_point(|edge| *edge < staff.middle);
    subjects.iter().all(|&i| {
        let bounds = page.shapes[i].bounds;
        let first = edges.partition_point(|edge| *edge < bounds.top - PREVIEW_RESERVE);
        let last = edges.partition_point(|edge| *edge < bounds.bottom + PREVIEW_RESERVE);
        first == live_system && last == live_system
    })
}

#[derive(Clone, Copy)]
struct OrderedBand {
    left: f64,
    right: f64,
    top: [f64; 2],
    bottom: [f64; 2],
}

impl OrderedBand {
    fn read_quad(shape: &Shape, class: &str) -> Option<Self> {
        let [
            Command::Move(a),
            Command::Line(b),
            Command::Line(c),
            Command::Line(d),
            Command::Line(end),
        ] = shape.commands.as_slice()
        else {
            return None;
        };
        if a != end || shape.class != class || !shape.filled || shape.stroke_scale != [0.0, 0.0] {
            return None;
        }
        let points = [*a, *b, *c, *d];
        let mut ordered = points;
        ordered.sort_by(|x, y| x.x.total_cmp(&y.x).then_with(|| x.y.total_cmp(&y.y)));
        let [lo_top, lo_bottom, hi_top, hi_bottom] = ordered;
        if lo_top.x != lo_bottom.x
            || hi_top.x != hi_bottom.x
            || lo_top.x >= hi_top.x
            || lo_top.y >= lo_bottom.y
            || hi_top.y >= hi_bottom.y
        {
            return None;
        }
        // A self-crossing path can have the same corners as this quadrilateral.
        // Each side must be traced once in perimeter order.
        let mut perimeter = [lo_top, lo_bottom, hi_bottom, hi_top];
        let begin = perimeter.iter().position(|p| p == a)?;
        perimeter.rotate_left(begin);
        let trace = [perimeter[0], perimeter[3], perimeter[2], perimeter[1]];
        if points != perimeter && points != trace {
            return None;
        }
        Some(Self {
            left: lo_top.x,
            right: hi_top.x,
            top: [lo_top.y, hi_top.y],
            bottom: [lo_bottom.y, hi_bottom.y],
        })
    }

    fn ordinate(self, edge: [f64; 2], x: f64) -> f64 {
        let t = (x.clamp(self.left, self.right) - self.left) / (self.right - self.left);
        edge[0] + (edge[1] - edge[0]) * t
    }

    fn meets_stem(self, stem: Stem, uncertainty: f64) -> bool {
        let mut left = self.left.max(stem.head.x - stem.half_width - uncertainty);
        let mut right = self.right.min(stem.head.x + stem.half_width + uncertainty);
        if left > right {
            return false;
        }
        let top = stem.head.y.min(stem.tip.y) - uncertainty;
        let bottom = stem.head.y.max(stem.tip.y) + uncertainty;
        // Two affine inequalities on the shared x interval prove intersection
        // with the actual rectangle. A beam bounding box alone cannot do so.
        let above = restrict_interval(&mut left, &mut right, |x| {
            self.ordinate(self.top, x) - bottom
        });
        above
            && restrict_interval(&mut left, &mut right, |x| {
                top - self.ordinate(self.bottom, x)
            })
    }

    fn offset_from_stem_tip(self, stem: Stem) -> f64 {
        let middle = f64::midpoint(
            self.ordinate(self.top, stem.head.x),
            self.ordinate(self.bottom, stem.head.x),
        );
        match stem.direction() {
            H3PrintDirection::Up => middle - stem.tip.y,
            H3PrintDirection::Down => stem.tip.y - middle,
        }
    }

    fn contains_tip(self, stem: Stem) -> bool {
        self.ordinate(self.top, stem.head.x) - PREVIEW_RESERVE <= stem.tip.y
            && stem.tip.y <= self.ordinate(self.bottom, stem.head.x) + PREVIEW_RESERVE
    }

    fn owns_ends(self, band: &H3BeamBand, stems: &[Stem]) -> bool {
        let first = stems[band.attacks[0]];
        let last = stems[*band.attacks.last().expect("nonempty band")];
        let within_stem =
            |x: f64, stem: Stem| (x - stem.head.x).abs() <= stem.half_width + PREVIEW_RESERVE;
        match band.hook {
            None => {
                band.attacks.len() >= 2
                    && within_stem(self.left, first)
                    && within_stem(self.right, last)
            }
            Some(H3HookSide::Forward) => {
                band.attacks.len() == 1
                    && within_stem(self.left, first)
                    && self.right > first.head.x + first.half_width + PREVIEW_RESERVE
            }
            Some(H3HookSide::Backward) => {
                band.attacks.len() == 1
                    && within_stem(self.right, first)
                    && self.left < first.head.x - first.half_width - PREVIEW_RESERVE
            }
        }
    }

    fn uncertainty(self, edge: [f64; 2]) -> f64 {
        PREVIEW_RESERVE * (1.0 + ((edge[1] - edge[0]) / (self.right - self.left)).abs())
    }

    fn slot_is_clear(self, other: Self, required: f64) -> bool {
        let lo = self.left.max(other.left) - PREVIEW_RESERVE;
        let hi = self.right.min(other.right) + PREVIEW_RESERVE;
        if lo > hi {
            return true;
        }
        // Clamping an affine edge to measured endpoints is piecewise affine.
        // Its minimum on the expanded overlap is checked at all breakpoints.
        let points = [lo, hi, self.left, self.right, other.left, other.right];
        let lower_gap = |above: Self, below: Self| {
            points
                .into_iter()
                .filter(|x| (lo..=hi).contains(x))
                .map(|x| below.ordinate(below.top, x) - above.ordinate(above.bottom, x))
                .fold(f64::INFINITY, f64::min)
                - above.uncertainty(above.bottom)
                - below.uncertainty(below.top)
        };
        lower_gap(self, other).max(lower_gap(other, self)) > required
    }
}

fn restrict_interval(left: &mut f64, right: &mut f64, violation: impl Fn(f64) -> f64) -> bool {
    let a = violation(*left);
    let b = violation(*right);
    match (a <= 0.0, b <= 0.0) {
        (true, true) => true,
        (false, false) => false,
        (true, false) => {
            *right = *left + (*right - *left) * (a / (a - b));
            true
        }
        (false, true) => {
            *left += (*right - *left) * (a / (a - b));
            true
        }
    }
}

struct BeamCandidate {
    element: usize,
    band: OrderedBand,
    attacks: Vec<usize>,
}

struct BoundBand {
    element: usize,
    attacks: Vec<usize>,
}

fn beam_candidates(beams: &[(usize, OrderedBand)], stems: &[Stem]) -> Vec<BeamCandidate> {
    beams
        .iter()
        .filter_map(|&(element, band)| {
            let attacks = stems
                .iter()
                .enumerate()
                .filter_map(|(i, &stem)| band.meets_stem(stem, PREVIEW_RESERVE).then_some(i))
                .collect::<Vec<_>>();
            (!attacks.is_empty()).then_some(BeamCandidate {
                element,
                band,
                attacks,
            })
        })
        .collect()
}

fn printed_levels(
    stems: &[Stem],
    candidates: &[BeamCandidate],
) -> Option<BTreeMap<(usize, usize), u8>> {
    let mut result = BTreeMap::new();
    for (attack, &stem) in stems.iter().enumerate() {
        let mut rows = candidates
            .iter()
            .filter(|band| band.attacks.contains(&attack))
            .map(|band| (band, band.band.offset_from_stem_tip(stem)))
            .collect::<Vec<_>>();
        rows.sort_by(|a, b| a.1.total_cmp(&b.1));
        if !rows.first()?.0.band.contains_tip(stem)
            || rows.windows(2).any(|w| w[1].1 - w[0].1 <= PREVIEW_RESERVE)
        {
            return None;
        }
        for (index, (band, _)) in rows.into_iter().enumerate() {
            result.insert((attack, band.element), u8::try_from(index + 1).ok()?);
        }
    }
    Some(result)
}

fn bind_bands(
    page: &Page,
    beams: &[(usize, OrderedBand)],
    stems: &[Stem],
    logical: &[H3BeamBand],
    joins: &mut BTreeSet<Join>,
) -> Option<Vec<BoundBand>> {
    if logical.iter().filter(|band| band.level == 1).count() != 1
        || !logical
            .iter()
            .any(|band| band.level == 1 && band.hook.is_none() && band.attacks.len() == stems.len())
        || logical.iter().any(|band| {
            band.level == 0
                || band.attacks.is_empty()
                || band.attacks.iter().any(|&i| i >= stems.len())
                || band.attacks.windows(2).any(|w| w[0] >= w[1])
        })
    {
        return None;
    }
    let candidates = beam_candidates(beams, stems);
    let levels = printed_levels(stems, &candidates)?;
    let mut used = BTreeSet::new();
    let mut result = Vec::new();
    for band in logical {
        let mut matched = candidates.iter().filter(|candidate| {
            candidate.attacks == band.attacks
                && candidate.band.owns_ends(band, stems)
                && band.attacks.iter().all(|&attack| {
                    levels.get(&(attack, candidate.element)) == Some(&band.level)
                        && candidate.band.meets_stem(stems[attack], 0.0)
                })
        });
        let candidate = matched.next()?;
        if matched.next().is_some()
            || !used.insert(candidate.element)
            || touches_foreign_stem(page, candidate, stems)
        {
            return None;
        }
        for &attack in &band.attacks {
            joins.insert(ordered_pair(stems[attack].element, candidate.element));
        }
        result.push(BoundBand {
            element: candidate.element,
            attacks: band.attacks.clone(),
        });
    }
    (used.len() == candidates.len()).then_some(result)
}

fn touches_foreign_stem(page: &Page, beam: &BeamCandidate, stems: &[Stem]) -> bool {
    page.shapes.iter().enumerate().any(|(index, shape)| {
        shape.class == "Stem"
            && !stems.iter().any(|stem| stem.element == index)
            && Stem::read(index, shape).map_or_else(
                || possible_contact(&page.shapes[beam.element], shape, PREVIEW_RESERVE),
                |foreign| beam.band.meets_stem(foreign, PREVIEW_RESERVE),
            )
    })
}

fn ledger_step(
    line: &Shape,
    staff: Staff,
    staff_top: f64,
    staff_bottom: f64,
) -> Option<(Point, Point, f64)> {
    let (a, b) = line.extent()?;
    let step = ((a.y - staff.middle) / staff.spacing).round();
    if a.y != b.y
        || a.x == b.x
        || !exact_butt_stroke(line)
        || !(staff_top < a.y && a.y < staff_bottom)
        || step.abs() < 3.0
        || (a.y - (staff.middle + step * staff.spacing)).abs() > 2.0 * PREVIEW_RESERVE
    {
        return None;
    }
    let (left, right) = if a.x < b.x { (a, b) } else { (b, a) };
    Some((left, right, step))
}

fn ledger_owner(
    page: &Page,
    line: &Shape,
    staff: Staff,
    region: (f64, f64),
    heads: &[Head],
) -> Option<Head> {
    let (staff_top, staff_bottom) = region;
    let (left, right, step) = ledger_step(line, staff, staff_top, staff_bottom)?;
    let sign = step.signum();
    let mut candidates = page.shapes.iter().enumerate().filter(|(_, other)| {
        let b = other.bounds;
        other.class == "Note"
            && b.right >= left.x - PREVIEW_RESERVE
            && b.left <= right.x + PREVIEW_RESERVE
            && b.bottom > staff_top
            && b.top < staff_bottom
            && (middle_y(b) - left.y) * sign + PREVIEW_RESERVE >= -staff.spacing / 8.0
    });
    let (i, glyph) = candidates.next()?;
    if candidates.next().is_some()
        || glyph.bounds.left < left.x + PREVIEW_RESERVE
        || glyph.bounds.right > right.x - PREVIEW_RESERVE
    {
        return None;
    }
    let observed = *heads.iter().find(|head| head.element == i)?;
    let written = -(observed.written_step as f64) / 2.0;
    ((written - step) * sign >= 0.0).then_some(observed)
}

fn add_ledger_joins(
    page: &Page,
    rows: &[Staff],
    rank: usize,
    heads: &[Head],
    stems: &[Stem],
    bands: &[BoundBand],
    joins: &mut BTreeSet<Join>,
) {
    let staff = rows[rank];
    let top = rank.checked_sub(1).map_or(f64::NEG_INFINITY, |i| {
        f64::midpoint(rows[i].middle, staff.middle)
    });
    let bottom = rows
        .get(rank + 1)
        .map_or(f64::INFINITY, |row| f64::midpoint(row.middle, staff.middle));
    for (index, line) in page
        .shapes
        .iter()
        .enumerate()
        .filter(|(_, shape)| shape.class == "LedgerLine")
    {
        let Some(head) = ledger_owner(page, line, staff, (top, bottom), heads) else {
            continue;
        };
        let in_group = std::iter::once(stems[head.attack].element).chain(
            bands
                .iter()
                .filter(|band| band.attacks.contains(&head.attack))
                .map(|band| band.element),
        );
        for owner in in_group {
            // Both the ledger and a bound stem or beam are single convex
            // polygons. Any shared ink is local to this one physical join.
            if possible_contact(&page.shapes[owner], line, 0.0) {
                joins.insert(ordered_pair(owner, index));
            }
        }
    }
}

impl BoundGroup<'_> {
    fn prove_foreign_beam_slot(&self, slot: f64) -> Result<(), Veto> {
        // The first and fifth observed staff lines span four spaces.
        // Round the measured space upward because the slot is a lower limit.
        let required = slot * (self.staff.spacing + PREVIEW_RESERVE / 2.0);
        for &(i, owned) in self.beams.iter().filter(|(i, _)| self.subjects.contains(i)) {
            for &(j, foreign) in &self.beams {
                if i != j && !self.subjects.contains(&j) && !owned.slot_is_clear(foreign, required)
                {
                    return Err(Veto::ForeignBeamSlot);
                }
            }
        }
        Ok(())
    }

    fn clear_ink(&self) -> bool {
        self.subjects.iter().all(|&i| {
            let shape = &self.page.shapes[i];
            self.page.shapes.iter().enumerate().all(|(j, other)| {
                i == j
                    || matches!(other.class.as_str(), "" | "StaffLines")
                    || self.joins.contains(&ordered_pair(i, j))
                    || !possible_contact(shape, other, PREVIEW_RESERVE)
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(class: &str, left: i32, top: i32, right: i32, bottom: i32, paint: &str) -> String {
        format!(
            r#"<path class="{class}"{paint} d="M{left},{top} L{right},{top} L{right},{bottom} L{left},{bottom} L{left},{top}"/>"#
        )
    }

    fn line(class: &str, head: [i32; 2], tip: [i32; 2], color: &str) -> String {
        let [x, y] = head;
        let [other_x, other_y] = tip;
        format!(
            r#"<polyline class="{class}" fill="none" stroke="{color}" stroke-width="2" points="{x},{y} {other_x},{other_y}"/>"#
        )
    }

    fn page_ink(
        direction: H3PrintDirection,
        groups: &[(i32, Option<&GroupMarks>)],
        extra: &str,
    ) -> String {
        let mut svg =
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 300 400">"#.to_owned();
        for middle in [120, 280] {
            for step in -2..=2 {
                let y = middle + step * 10;
                svg.push_str(&line("StaffLines", [0, y], [300, y], "#000000"));
            }
        }
        for &(x_offset, marks) in groups {
            for (i, y) in [125, 110].into_iter().enumerate() {
                let offset = x_offset + i as i32 * 20;
                let stem_color = marks.map_or("#000000", |marks| marks[i].stem.as_str());
                let head_paint = marks.map_or_else(String::new, |marks| {
                    format!(r#" fill="{}""#, marks[i].heads[0])
                });
                let (x, tip) = match direction {
                    H3PrintDirection::Up => (50 + offset, 80),
                    H3PrintDirection::Down => (40 + offset, 150),
                };
                svg.push_str(&rect(
                    "Note",
                    39 + offset,
                    y - 4,
                    51 + offset,
                    y + 4,
                    &head_paint,
                ));
                svg.push_str(&line("Stem", [x, y], [x, tip], stem_color));
            }
            let (left, right, prim, sec) = match direction {
                H3PrintDirection::Up => (49, 71, 80, 88),
                H3PrintDirection::Down => (39, 61, 145, 137),
            };
            svg.push_str(&rect("Beam", left + x_offset, prim, right + x_offset, prim + 5, ""));
            svg.push_str(&rect("Beam", left + x_offset, sec, right + x_offset, sec + 5, ""));
        }
        svg.push_str(extra);
        svg.push_str("</svg>");
        svg
    }

    fn input(direction: H3PrintDirection, painted: bool, extra: &str) -> String {
        page_ink(direction, &[(0, painted.then(marks).as_ref())], extra)
    }

    fn marks() -> GroupMarks {
        marks_after(0)
    }

    fn marks_after(offset: usize) -> GroupMarks {
        (offset + 1..=offset + 2)
            .map(|i| AttackMarks {
                stem: format!("#3200{i:02x}"),
                heads: vec![format!("#3100{i:02x}")],
            })
            .collect()
    }

    fn scene(direction: H3PrintDirection, extra: &str) -> Scene {
        Scene::read(
            &[input(direction, false, extra)],
            &[input(direction, true, extra)],
            &[marks()],
        )
        .expect("paint-only marked SVG")
    }

    fn plan(label: &str) -> Vec<H3MixedGroup> {
        let score = format!(
            concat!(
                    "<score-partwise><part><measure number=\"{}\"><attributes><divisions>8</divisions>",
                    "<clef><sign>G</sign><line>2</line></clef></attributes>",
                    "<note><pitch><step>A</step><octave>4</octave></pitch><duration>2</duration><voice>1</voice>",
                    "<type>16th</type><stem>up</stem><staff>1</staff><beam>begin</beam><beam number=\"2\">begin</beam></note>",
                    "<note><pitch><step>D</step><octave>5</octave></pitch><duration>2</duration><voice>1</voice>",
                    "<type>16th</type><stem>up</stem><staff>1</staff><beam>end</beam><beam number=\"2\">end</beam></note>",
                    "</measure></part></score-partwise>",
                ),
            label,
        );
        crate::pipeline::notation::plan_h3_mixed_stems(&score).expect("mixed source group")
    }

    #[test]
    fn exact_staff_and_band_attachments_bind_and_preserve_unaffected_print() {
        let groups = plan("synthetic");
        let relabeled = plan("arbitrary-label");
        let [group] = groups.as_slice() else {
            panic!("expected one mixed group")
        };
        let [renamed] = relabeled.as_slice() else {
            panic!("expected relabeled mixed group")
        };
        assert_eq!(group.print, renamed.print);
        assert_eq!(group.attacks, renamed.attacks);
        assert_eq!(group.bands, renamed.bands);
        let before = scene(H3PrintDirection::Up, "");
        let after = scene(H3PrintDirection::Down, "");
        let old = before
            .reading(group, &marks(), H3PrintDirection::Up, None)
            .expect("old group");
        let new = after
            .reading(group, &marks(), H3PrintDirection::Down, Some(0.75))
            .expect("new group");
        assert!(after.preserves_neighborhood(&before, &[&old], &[&new]));
        let topology_only = after
            .reading(group, &marks(), H3PrintDirection::Down, None)
            .expect("contours alone still read");
        assert!(!after.preserves_neighborhood(&before, &[&old], &[&topology_only]));

        let alternate = scene(H3PrintDirection::Down, &rect("Beam", 45, 154, 68, 159, ""));
        assert!(matches!(
            alternate.reading(group, &marks(), H3PrintDirection::Down, Some(0.75)),
            Err(Veto::ForeignBeamSlot)
        ));
        assert!(
            alternate
                .reading(group, &marks(), H3PrintDirection::Down, None)
                .is_ok()
        );

        let later = scene(H3PrintDirection::Down, &rect("Beam", 64, 154, 80, 159, ""));
        let later_reading = later
            .reading(group, &marks(), H3PrintDirection::Down, Some(0.75))
            .expect("same y, separated x");
        assert!(!later.preserves_neighborhood(&before, &[&old], &[&later_reading]));
    }

    #[test]
    fn shared_incumbent_projects_each_group_and_rejects_an_unproven_page() {
        let groups = plan("grouped-page");
        let mut later = groups[0].clone();
        later.print.measure += 1;
        let groups = [&groups[0], &later];
        let marks = [marks(), marks_after(2)];
        let direction = H3PrintDirection::Up;
        let page = |first, second, extra| page_ink(direction, &[(0, first), (100, second)], extra);
        let plain = page(None, None, "");
        let tagged = page(Some(&marks[0]), Some(&marks[1]), "");
        let batch = Scene::read_incumbent_page(&plain, &tagged, &marks).expect("shared page proof");
        let projected = batch.incumbent_page_readings(&groups, &marks).expect("disjoint drawings");
        for (index, group) in groups.into_iter().enumerate() {
            let single_marks = std::slice::from_ref(&marks[index]);
            let tagged = if index == 0 {
                page(Some(&marks[0]), None, "")
            } else {
                page(None, Some(&marks[1]), "")
            };
            let single = Scene::read(std::slice::from_ref(&plain), &[tagged], single_marks)
                .expect("ordinary one-group proof");
            let old = single.reading(group, &marks[index], direction, None).expect("ordinary reading");
            let reused = projected[index].as_ref().expect("projected reading");
            assert_eq!(old.subjects, reused.subjects);
            assert_eq!(old.marks, reused.marks);
        }

        let aliased = [marks[0].clone(), marks[0].clone()];
        assert_eq!(
            Scene::read_incumbent_page(&plain, &tagged, &aliased).err(),
            Some("invalid_marker_plan"),
        );
        assert!(batch.incumbent_page_readings(&groups, &aliased).is_none());

        let explicit_black = plain.replacen(r#"class="Note""#, r##"class="Note" fill="#000000""##, 1);
        assert!(Scene::read_incumbent_page(&explicit_black, &tagged, &marks).is_ok());
        let drifted = tagged.replacen("M39,121", "M39.0,121", 1);
        assert!(Scene::read(std::slice::from_ref(&plain), std::slice::from_ref(&drifted), &marks).is_some());
        assert_eq!(Scene::read_incumbent_page(&plain, &drifted, &marks).err(), Some("marker_svg_drift"));

        let duplicate = rect("Note", 39, 121, 51, 129, "");
        let plain_duplicate = page(None, None, &duplicate);
        let tagged_duplicate = page(Some(&marks[0]), Some(&marks[1]), &duplicate);
        assert_eq!(
            Scene::read_incumbent_page(&plain_duplicate, &tagged_duplicate, &marks).err(),
            Some("marker_attribution"),
        );
    }

    #[test]
    fn shared_incumbent_preserves_the_foreign_stem_binding_veto() {
        let groups = plan("foreign-stem");
        let mut later = groups[0].clone();
        later.print.measure += 1;
        let groups = [&groups[0], &later];
        let marks = [marks(), marks_after(2)];
        let direction = H3PrintDirection::Up;
        // Move only the second group's first stem under the first group's beam.
        let page = |first, second| {
            let drawing = page_ink(direction, &[(0, first), (100, second)], "");
            let crowded = drawing.replacen("150,125 150,80", "60,125 60,85", 1);
            assert_ne!(drawing, crowded);
            crowded
        };
        let plain = page(None, None);
        let tagged = page(Some(&marks[0]), Some(&marks[1]));
        let batch = Scene::read_incumbent_page(&plain, &tagged, &marks).expect("exact marker attribution");
        let projected = batch.incumbent_page_readings(&groups, &marks).expect("no shared owner claims");
        assert!(matches!(projected[0], Err(Veto::Binding)));

        let single = Scene::read(
            std::slice::from_ref(&plain), &[page(Some(&marks[0]), None)], &marks[..1],
        ).expect("ordinary one-group proof");
        assert!(matches!(single.reading(groups[0], &marks[0], direction, None), Err(Veto::Binding)));
    }

    #[test]
    fn foreign_slot_compares_vertical_edges_at_shared_x() {
        let slant = OrderedBand {
            left: 0.0,
            right: 20.0,
            top: [8.0, 18.0],
            bottom: [10.0, 20.0],
        };
        let distant = OrderedBand {
            left: 16.0,
            right: 40.0,
            top: [30.0, 42.0],
            bottom: [32.0, 44.0],
        };
        assert!(slant.slot_is_clear(distant, 8.0));
        let crowded = OrderedBand {
            top: [19.9, 31.9],
            bottom: [21.9, 33.9],
            ..distant
        };
        assert!(!slant.slot_is_clear(crowded, 4.0));
        let separate = OrderedBand {
            left: 21.0,
            right: 40.0,
            ..crowded
        };
        assert!(slant.slot_is_clear(separate, 8.0));
    }

    #[test]
    fn geometry_with_ambiguous_marker_is_not_a_reading() {
        let duplicate_ink = rect("Note", 39, 121, 51, 129, "");
        let plain = input(H3PrintDirection::Up, false, &duplicate_ink);
        let marked = input(H3PrintDirection::Up, true, &duplicate_ink);
        assert!(Scene::read(&[plain], &[marked], &[marks()]).is_none());
    }

    #[test]
    fn ledger_requires_a_unique_source_bound_head_at_the_written_height() {
        let ledger = line("LedgerLine", [36, 160], [55, 160], "#000000");
        let own = rect("Note", 40, 161, 51, 169, "");
        let alien = rect("Note", 44, 168, 50, 176, "");
        let make = |extra: &str| {
            Page::read(&format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 300 400">{ledger}{own}{extra}</svg>"#,
        )).expect("synthetic staff neighborhood")
        };
        let staff = Staff {
            left: 0.0,
            right: 300.0,
            middle: 120.0,
            spacing: 10.0,
        };
        let clean = make("");
        let contested = make(&alien);
        let shown = Head {
            element: 1,
            attack: 0,
            written_step: -9,
        };
        let too_high = Head {
            written_step: -7,
            ..shown
        };
        assert!(ledger_owner(&clean, &clean.shapes[0], staff, (0.0, 250.0), &[shown]).is_some());
        assert!(ledger_owner(&clean, &clean.shapes[0], staff, (0.0, 250.0), &[too_high]).is_none());
        assert!(
            ledger_owner(
                &contested,
                &contested.shapes[0],
                staff,
                (0.0, 250.0),
                &[shown]
            )
            .is_none()
        );
    }
}
