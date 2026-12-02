//! Read-only proof of a bound native pause translation on the stock SVG.
use super::super::{Point, witnessed_contact};
use super::{
    Bounds, Command, Locator, PREVIEW_RESERVE, Page, Shape, normalized_paint, possible_contact,
    required_rest_clearance_in_staff_spaces, same_shape, supported_contour_ink,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RestCell {
    /// Index in the current renderer's page list, starting at zero.
    pub(crate) page: usize,
    /// The top staff line of the measure, independent of the displaced glyph.
    pub(crate) measure_y: f64,
    pub(crate) x_left: f64,
    pub(crate) x_right: f64,
}

pub(crate) struct RestBinding {
    pub(crate) id: usize,
    pub(crate) staff: usize,
    pub(crate) eligible: bool,
    pub(crate) primary: String,
    pub(crate) dots: Vec<String>,
    pub(crate) cell: RestCell,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RestPlacement {
    pub(crate) id: usize,
    pub(crate) dx: f64,
    pub(crate) dy: f64,
}

pub(crate) struct BoundRest {
    pub(crate) id: usize,
    pub(crate) baseline_x: f64,
    pub(crate) baseline_y: f64,
    pub(crate) space: f64,
    pub(crate) min_dx: f64,
    pub(crate) max_dx: f64,
    pub(crate) min_dy: f64,
    pub(crate) max_dy: f64,
    pub(crate) needs_placement: bool,
    atoms: Vec<Locator>,
}

pub(crate) struct Observation {
    pub(crate) rests: Vec<BoundRest>,
    plain: Vec<Page>,
    marks: BTreeMap<String, Locator>,
    moving: BTreeSet<Locator>,
}

fn midpoint_y(bounds: Bounds) -> f64 {
    f64::midpoint(bounds.top, bounds.bottom)
}

fn midpoint_x(bounds: Bounds) -> f64 {
    f64::midpoint(bounds.left, bounds.right)
}

fn valid_marker(marker: &str) -> bool {
    marker.len() == 7
        && marker.starts_with('#')
        && marker
            .bytes()
            .skip(1)
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
        && marker != "#000000"
}

fn markers(bindings: &[RestBinding]) -> Option<BTreeMap<&str, &str>> {
    let mut result = BTreeMap::new();
    let mut ids = BTreeSet::new();
    for b in bindings {
        if !ids.insert(b.id) {
            return None;
        }
        let tags = std::iter::once((b.primary.as_str(), "Rest"))
            .chain(b.dots.iter().map(|tag| (tag.as_str(), "NoteDot")));
        for (marker, kind) in tags {
            if !valid_marker(marker) || result.insert(marker, kind).is_some() {
                return None;
            }
        }
    }
    Some(result)
}

fn read_pages(svg: &[String]) -> Option<Vec<Page>> {
    if svg.is_empty() {
        return None;
    }
    svg.iter().map(|page| Page::read(page)).collect()
}

fn tag_of<'a>(shape: &'a Shape, markers: &BTreeMap<&str, &str>) -> Option<&'a str> {
    shape.paint.iter().find_map(|(name, value)| {
        (name == "fill" && markers.contains_key(value.as_str())).then_some(value.as_str())
    })
}

fn compare_marked(
    plain: &[Page],
    tagged: &[Page],
    markers: &BTreeMap<&str, &str>,
) -> Option<BTreeMap<String, Locator>> {
    if plain.len() != tagged.len() {
        return None;
    }
    let mut observed = BTreeMap::new();
    for (p, (unmarked, marked)) in plain.iter().zip(tagged).enumerate() {
        if unmarked.format != marked.format || unmarked.shapes.len() != marked.shapes.len() {
            return None;
        }
        for (i, (a, b)) in unmarked.shapes.iter().zip(&marked.shapes).enumerate() {
            let mark = tag_of(b, markers);
            if tag_of(a, markers).is_some() || !same_shape(a, b, 0.0, mark, 0.0) {
                return None;
            }
            if let Some(tag) = mark
                && (markers.get(tag).copied() != Some(b.class.as_str())
                    || observed.insert(tag.to_owned(), (p, i)).is_some())
            {
                return None;
            }
        }
    }
    Some(observed)
}

fn staff_lines(page: &Page) -> Option<Vec<(Point, Point)>> {
    let mut lines = page
        .shapes
        .iter()
        .filter(|s| s.class == "StaffLines")
        .map(Shape::extent)
        .collect::<Option<Vec<_>>>()?;
    lines.sort_by(|(a, _), (b, _)| a.y.total_cmp(&b.y));
    if lines.is_empty()
        || lines.len() % 10 != 0
        || lines.iter().any(|(a, b)| a.x >= b.x || a.y != b.y)
        || lines.windows(2).any(|p| p[0].0.y >= p[1].0.y)
    {
        return None;
    }
    Some(lines)
}

fn staff_distance(lines: &[(Point, Point)]) -> Option<f64> {
    if lines.len() != 5 {
        return None;
    }
    let space = (lines[4].0.y - lines[0].0.y) / 4.0;
    (space > 2.0 * PREVIEW_RESERVE
        && lines
            .windows(2)
            .all(|w| (w[1].0.y - w[0].0.y - space).abs() <= PREVIEW_RESERVE))
    .then_some(space)
}

fn compound_bounds(plain: &[Page], atoms: &[Locator]) -> Option<Bounds> {
    let mut shapes = atoms.iter().map(|&(p, i)| plain.get(p)?.shapes.get(i));
    let mut bounds = shapes.next()??.bounds;
    for atom in shapes {
        let s = atom?.bounds;
        bounds.left = bounds.left.min(s.left);
        bounds.right = bounds.right.max(s.right);
        bounds.top = bounds.top.min(s.top);
        bounds.bottom = bounds.bottom.max(s.bottom);
    }
    Some(bounds)
}

fn bound_rest(
    binding: &RestBinding,
    plain: &[Page],
    lines: &[Vec<(Point, Point)>],
    found: &BTreeMap<String, Locator>,
) -> Option<Option<BoundRest>> {
    let Some(&primary) = found.get(&binding.primary) else {
        return binding
            .dots
            .iter()
            .all(|d| !found.contains_key(d))
            .then_some(None);
    };
    if primary.0 != binding.cell.page
        || !(1..=2).contains(&binding.staff)
        || ![
            binding.cell.measure_y,
            binding.cell.x_left,
            binding.cell.x_right,
        ]
        .iter()
        .all(|v| v.is_finite())
        || binding.cell.x_left >= binding.cell.x_right
    {
        return None;
    }
    let mut atoms = vec![primary];
    for dot in &binding.dots {
        let &at = found.get(dot)?;
        if at.0 != primary.0 {
            return None;
        }
        atoms.push(at);
    }

    let page_lines = lines.get(primary.0)?;
    let mut systems = page_lines
        .as_chunks::<10>()
        .0
        .iter()
        .filter(|s| (s[0].0.y - binding.cell.measure_y).abs() <= PREVIEW_RESERVE);
    let system = systems.next()?;
    if systems.next().is_some() {
        return None;
    }
    let staff_at = 5 * (binding.staff - 1);
    let staff = &system[staff_at..staff_at + 5];
    let space = staff_distance(staff)?;
    let band_top = staff.first()?.0.y - space;
    let band_bottom = staff.last()?.0.y + space;
    let staff_left = staff.iter().map(|(a, _)| a.x).max_by(f64::total_cmp)?;
    let staff_right = staff.iter().map(|(_, b)| b.x).min_by(f64::total_cmp)?;
    let reserve = PREVIEW_RESERVE;
    let bounds = compound_bounds(plain, &atoms)?;
    let shape = &plain[primary.0].shapes[primary.1];
    let min_dx = binding.cell.x_left.max(staff_left) + reserve - bounds.left;
    let max_dx = binding.cell.x_right.min(staff_right) - reserve - bounds.right;
    let min_dy = band_top + reserve - bounds.top;
    let max_dy = band_bottom - reserve - bounds.bottom;
    // The filter is about leaving the assigned staff band; the adjacent rhythm
    // columns constrain placement but cannot by themselves create a new repair.
    let needs_placement = binding.eligible && (min_dy > reserve || max_dy < -reserve);
    Some(Some(BoundRest {
        id: binding.id,
        baseline_x: midpoint_x(shape.bounds),
        baseline_y: midpoint_y(shape.bounds),
        space,
        min_dx,
        max_dx,
        min_dy,
        max_dy,
        needs_placement,
        atoms,
    }))
}

impl Observation {
    pub(crate) fn read(
        untagged: &[String],
        tagged: &[String],
        bindings: &[RestBinding],
    ) -> Option<Self> {
        let plain = read_pages(untagged)?;
        let marked = read_pages(tagged)?;
        let tags = markers(bindings)?;
        let mark_locations = compare_marked(&plain, &marked, &tags)?;
        if !plain.iter().all(supported_contour_ink) {
            return None;
        }
        let lines = plain.iter().map(staff_lines).collect::<Option<Vec<_>>>()?;
        let rests = bindings
            .iter()
            .map(|b| bound_rest(b, &plain, &lines, &mark_locations))
            .collect::<Option<Vec<_>>>()?
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
        let rendered = rests
            .iter()
            .flat_map(|rest| rest.atoms.iter().copied())
            .collect::<BTreeSet<_>>();
        // A rendered rest without its proof marker is a missing source binding,
        // not an eligible reason to repair a narrower selection.
        if plain.iter().enumerate().any(|(p, page)| {
            page.shapes
                .iter()
                .enumerate()
                .any(|(i, s)| s.class == "Rest" && !rendered.contains(&(p, i)))
        }) {
            return None;
        }
        let moving = rests
            .iter()
            .filter(|rest| rest.needs_placement)
            .flat_map(|rest| rest.atoms.iter().copied())
            .collect();
        Some(Self {
            rests,
            plain,
            marks: mark_locations,
            moving,
        })
    }

    fn rest(&self, id: usize) -> Option<&BoundRest> {
        self.rests.iter().find(|r| r.id == id)
    }

    fn translated_rest(&self, motion: RestPlacement) -> Option<Vec<(Locator, Shape)>> {
        let rest = self.rest(motion.id)?;
        if !rest.needs_placement
            || !motion.dx.is_finite()
            || !motion.dy.is_finite()
            || motion.dx < rest.min_dx
            || motion.dx > rest.max_dx
            || motion.dy < rest.min_dy
            || motion.dy > rest.max_dy
        {
            return None;
        }
        rest.atoms
            .iter()
            .map(|&at| {
                let s = translate(&self.plain[at.0].shapes[at.1], motion.dx, motion.dy)?;
                Some((at, s))
            })
            .collect()
    }

    pub(crate) fn candidate_clear(
        &self,
        id: usize,
        dx: f64,
        dy: f64,
        locked: &[RestPlacement],
    ) -> bool {
        if locked.iter().any(|p| p.id == id) {
            return false;
        }
        let Some(rest) = self.rest(id) else {
            return false;
        };
        let Some(moved) = self.translated_rest(RestPlacement { id, dx, dy }) else {
            return false;
        };
        let minimum = planning_minimum(rest.space);
        for (at, shape) in &moved {
            let page = &self.plain[at.0];
            if page.shapes.iter().enumerate().any(|(i, neighbor)| {
                !self.moving.contains(&(at.0, i))
                    && !guideline(neighbor)
                    && possible_contact(shape, neighbor, minimum)
            }) {
                return false;
            }
        }
        self.moved_pair_clear(&moved, minimum, locked)
    }

    fn moved_pair_clear(
        &self,
        moved: &[(Locator, Shape)],
        minimum: f64,
        locked: &[RestPlacement],
    ) -> bool {
        locked.iter().all(|&plan| {
            let Some(b) = self.rest(plan.id) else {
                return false;
            };
            let min = minimum.max(planning_minimum(b.space));
            self.translated_rest(plan).is_some_and(|others| {
                moved.iter().all(|(at, a)| {
                    others
                        .iter()
                        .all(|(bt, b)| at.0 != bt.0 || !possible_contact(a, b, min))
                })
            })
        })
    }

    pub(crate) fn joint_clear(&self, moves: &[RestPlacement]) -> bool {
        complete(&self.rests, moves)
            && moves
                .iter()
                .enumerate()
                .all(|(i, p)| self.candidate_clear(p.id, p.dx, p.dy, &moves[..i]))
    }

    /// The final renderer may reorder opaque identical ink. It may not repair
    /// the preselected moves, move other symbols, or change any relevant contact.
    pub(crate) fn validate_final(
        &self,
        untagged: &[String],
        tagged: &[String],
        moves: &[RestPlacement],
    ) -> bool {
        let Some(plain) = read_pages(untagged) else {
            return false;
        };
        let Some(marked) = read_pages(tagged) else {
            return false;
        };
        let expected = self
            .marks
            .keys()
            .map(|s| {
                let at = self.marks[s];
                (s.as_str(), self.plain[at.0].shapes[at.1].class.as_str())
            })
            .collect();
        let Some(actual) = compare_marked(&plain, &marked, &expected) else {
            return false;
        };
        if actual.keys().ne(self.marks.keys())
            || !self.joint_clear(moves)
            || plain.len() != self.plain.len()
        {
            return false;
        }
        let moved_locations = self
            .marks
            .iter()
            .filter(|(_, at)| self.moving.contains(at))
            .map(|(marker, _)| actual[marker])
            .collect::<BTreeSet<_>>();
        for plan in moves {
            let Some(rest) = self.rest(plan.id) else {
                return false;
            };
            let Some(atoms) = self.translated_rest(*plan) else {
                return false;
            };
            let mut observed = Vec::new();
            for ((p, i), proposed) in atoms {
                let Some((marker, _)) = self.marks.iter().find(|(_, at)| **at == (p, i)) else {
                    return false;
                };
                let new = actual[marker];
                if p != new.0
                    || !same_shape(
                        &proposed,
                        &plain[new.0].shapes[new.1],
                        0.0,
                        None,
                        PREVIEW_RESERVE,
                    )
                {
                    return false;
                }
                observed.push(new);
            }
            let Some(bounds) = compound_bounds(&plain, &observed) else {
                return false;
            };
            let Some(old) = compound_bounds(&self.plain, &rest.atoms) else {
                return false;
            };
            if bounds.left < old.left + rest.min_dx
                || bounds.right > old.right + rest.max_dx
                || bounds.top < old.top + rest.min_dy
                || bounds.bottom > old.bottom + rest.max_dy
            {
                return false;
            }
            let [(p, _), ..] = observed.as_slice() else {
                return false;
            };
            let page = &plain[*p];
            if observed.iter().any(|&(_, i)| {
                page.shapes.iter().enumerate().any(|(j, s)| {
                    !observed.contains(&(*p, j))
                        && !guideline(s)
                        && possible_contact(&page.shapes[i], s, reserved_minimum(rest.space))
                })
            }) {
                return false;
            }
        }
        self.plain
            .iter()
            .zip(&plain)
            .enumerate()
            .all(|(p, (before, after))| {
                if before.format != after.format || !supported_contour_ink(after) {
                    return false;
                }
                let before = before
                    .shapes
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| !self.moving.contains(&(p, *i)))
                    .map(|(_, s)| s)
                    .collect::<Vec<_>>();
                let after = after
                    .shapes
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| !moved_locations.contains(&(p, *i)))
                    .map(|(_, s)| s)
                    .collect::<Vec<_>>();
                same_foreign_ink(&before, &after)
            })
    }
}

/// Useful for the neutral MusicXML-to-native bridge and final reopening:
/// no atom is exempt from the geometry check on these comparisons.
pub(crate) fn same_layout(before: &[String], after: &[String]) -> bool {
    let Some(before) = read_pages(before) else {
        return false;
    };
    let Some(after) = read_pages(after) else {
        return false;
    };
    before.len() == after.len()
        && before.iter().zip(&after).all(|(a, b)| {
            a.format == b.format
                && supported_contour_ink(a)
                && supported_contour_ink(b)
                && same_foreign_ink(
                    &a.shapes.iter().collect::<Vec<_>>(),
                    &b.shapes.iter().collect::<Vec<_>>(),
                )
        })
}

fn complete(rests: &[BoundRest], moves: &[RestPlacement]) -> bool {
    let expected = rests
        .iter()
        .filter(|r| r.needs_placement)
        .map(|r| r.id)
        .collect::<BTreeSet<_>>();
    expected.len() == moves.len() && moves.iter().map(|p| p.id).collect::<BTreeSet<_>>() == expected
}

fn guideline(shape: &Shape) -> bool {
    matches!(shape.class.as_str(), "" | "StaffLines")
}

fn reserved_minimum(space: f64) -> f64 {
    required_rest_clearance_in_staff_spaces() * (space + PREVIEW_RESERVE / 2.0) + PREVIEW_RESERVE
}

/// Both the target and neighboring ink can round on the stock rerender.
/// This extra planning allowance does not alter the accepted output gate.
fn planning_minimum(space: f64) -> f64 {
    reserved_minimum(space) + 2.0 * PREVIEW_RESERVE
}

fn translate(shape: &Shape, dx: f64, dy: f64) -> Option<Shape> {
    let shift = |p: Point| Point {
        x: p.x + dx,
        y: p.y + dy,
    };
    let delta = Point { x: dx, y: dy }.grid()?;
    let commands = shape
        .commands
        .iter()
        .map(|command| match *command {
            Command::Move(p) => Command::Move(shift(p)),
            Command::Line(p) => Command::Line(shift(p)),
            Command::Cubic(points) => Command::Cubic(points.map(shift)),
        })
        .collect();
    let mut contours = shape.contours.clone();
    for point in contours.iter_mut().flatten() {
        let x = point.x.checked_add(delta.x)?;
        let y = point.y.checked_add(delta.y)?;
        i32::try_from(x).ok()?;
        i32::try_from(y).ok()?;
        point.x = x;
        point.y = y;
    }
    let bounds = shape.bounds;
    Some(Shape {
        class: shape.class.clone(),
        paint: shape.paint.clone(),
        commands,
        contours,
        bounds: Bounds {
            left: bounds.left + dx,
            right: bounds.right + dx,
            top: bounds.top + dy,
            bottom: bounds.bottom + dy,
        },
        stroke_scale: shape.stroke_scale,
        half_stroke_width: shape.half_stroke_width,
        radius: shape.radius,
        round_inner_radius: shape.round_inner_radius,
        filled: shape.filled,
        even_odd: shape.even_odd,
    })
}

fn same_foreign_ink(before: &[&Shape], after: &[&Shape]) -> bool {
    if before.len() != after.len() {
        return false;
    }
    if before.iter().zip(after).all(|(a, b)| a.same_ink(b)) {
        return true;
    }
    let in_order = before
        .iter()
        .zip(after)
        .all(|(a, b)| same_shape(a, b, 0.0, None, PREVIEW_RESERVE));
    let ordered_after = if in_order {
        (0..after.len()).collect::<Vec<_>>()
    } else {
        let Some(indices) = match_shapes(before, after) else {
            return false;
        };
        indices
    };
    for (i, &a) in before.iter().enumerate() {
        let new_a = after[ordered_after[i]];
        for (j, &b) in before.iter().enumerate().skip(i + 1) {
            let new_b = after[ordered_after[j]];
            let order_changed = ordered_after[i] > ordered_after[j];
            if !order_changed && a.same_ink(new_a) && b.same_ink(new_b) {
                continue;
            }
            let maybe_old = possible_contact(a, b, 0.0);
            let maybe_new = possible_contact(new_a, new_b, 0.0);
            if maybe_old != maybe_new {
                return false;
            }
            if maybe_old {
                let old_contact = witnessed_contact(a, b);
                let new_contact = witnessed_contact(new_a, new_b);
                if old_contact != new_contact
                    || (order_changed && (!old_contact || !opaque_black(a) || !opaque_black(b)))
                {
                    return false;
                }
            }
        }
    }
    true
}

fn opaque_black(shape: &Shape) -> bool {
    normalized_paint(shape, None).all(|(key, value)| {
        !matches!(key, "fill" | "stroke") || matches!(value, "none" | "#000000")
    })
}

fn match_shapes(before: &[&Shape], after: &[&Shape]) -> Option<Vec<usize>> {
    fn bucket(shape: &Shape) -> (i64, i64) {
        let grid = |v: f64| (v / PREVIEW_RESERVE).floor() as i64;
        (grid(shape.bounds.left), grid(shape.bounds.top))
    }
    let mut buckets = BTreeMap::<(&str, i64, i64), Vec<usize>>::new();
    for (i, s) in after.iter().enumerate() {
        let (x, y) = bucket(s);
        buckets.entry((s.class.as_str(), x, y)).or_default().push(i);
    }
    let mut taken = BTreeSet::new();
    let mut matched = Vec::with_capacity(before.len());
    for s in before {
        let (x, y) = bucket(s);
        let mut candidates = (x - 1..=x + 1)
            .flat_map(|i| (y - 1..=y + 1).map(move |j| (i, j)))
            .filter_map(|(i, j)| buckets.get(&(s.class.as_str(), i, j)))
            .flatten()
            .copied()
            .filter(|&i| same_shape(s, after[i], 0.0, None, PREVIEW_RESERVE));
        let index = candidates.next()?;
        if candidates.next().is_some() || !taken.insert(index) {
            return None;
        }
        matched.push(index);
    }
    Some(matched)
}

#[derive(Clone, Copy)]
pub(crate) struct TempoAnchor {
    pub(crate) page: usize,
    pub(crate) top: f64,
    pub(crate) space: f64,
}

pub(crate) fn tempo_vertical_anchors(svg: &[String]) -> Option<Vec<TempoAnchor>> {
    let pages = read_pages(svg)?;
    let mut anchors = Vec::new();
    for (index, page) in pages.iter().enumerate() {
        let lines = staff_lines(page)?;
        let systems = page.systems(2)?;
        for shape in page.shapes.iter().filter(|s| s.class == "Tempo") {
            let at = systems.partition_point(|edge| *edge < midpoint_y(shape.bounds));
            let space = staff_distance(lines.get(10 * at..10 * at + 5)?)?;
            anchors.push(TempoAnchor {
                page: index,
                top: shape.bounds.top,
                space,
            });
        }
    }
    Some(anchors)
}

// A preview with no edit may use the existing typed stroke proof as an
// additional witness that the final PDF used the same font/page geometry.
pub(crate) fn stock_pdf_stroke_evidence(svg: &[String], pdf: &[u8]) -> bool {
    crate::audit_only::engraving_native_export_proof::verify_strokes(svg, pdf).is_ok()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StaffAnchor {
    pub(crate) page: usize,
    /// The page-local physical system ordinal, starting at zero.
    pub(crate) system: usize,
    /// One-based staff number within this system.
    pub(crate) staff: usize,
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) space: f64,
}

pub(crate) fn staff_anchors(svg: &[String]) -> Option<Vec<StaffAnchor>> {
    let pages = read_pages(svg)?;
    let mut anchors = Vec::new();
    for (page, content) in pages.iter().enumerate() {
        let lines = staff_lines(content)?;
        for (row, staff) in lines.as_chunks::<5>().0.iter().enumerate() {
            anchors.push(StaffAnchor {
                page,
                system: row / 2,
                staff: row % 2 + 1,
                x: staff[0].0.x,
                y: staff[0].0.y,
                space: staff_distance(staff)?,
            });
        }
    }
    Some(anchors)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MarkedRestCenter {
    pub(crate) page: usize,
    pub(crate) x: f64,
    pub(crate) y: f64,
}

/// Marker-only readback to calibrate the stock renderer's native offset
/// origin. This is intentionally not an unchanged-geometry proof.
pub(crate) fn tagged_rest_centers(
    svg: &[String],
    bindings: &[RestBinding],
) -> Option<BTreeMap<usize, MarkedRestCenter>> {
    let pages = read_pages(svg)?;
    let known = markers(bindings)?;
    let by_primary: BTreeMap<_, _> = bindings
        .iter()
        .map(|b| (b.primary.as_str(), b.id))
        .collect();
    let mut seen = BTreeSet::new();
    let mut centers = BTreeMap::new();
    for (index, page) in pages.iter().enumerate() {
        for s in &page.shapes {
            let Some(tag) = tag_of(s, &known) else {
                continue;
            };
            if known.get(tag).copied() != Some(s.class.as_str()) || !seen.insert(tag) {
                return None;
            }
            if let Some(&id) = by_primary.get(tag) {
                centers.insert(
                    id,
                    MarkedRestCenter {
                        page: index,
                        x: midpoint_x(s.bounds),
                        y: midpoint_y(s.bounds),
                    },
                );
            }
        }
    }
    Some(centers)
}

impl Observation {
    /// A calibration screen only. It ignores per-atom vertical movement but
    /// keeps foreign horizontal ink, paint, pages, and the marker inventory.
    /// Final acceptance uses the full, independent two-axis proof.
    pub(crate) fn foreign_horizontal_unchanged(
        &self,
        tagged: &[String],
        touched_ids: &BTreeSet<usize>,
    ) -> bool {
        let Some(pages) = read_pages(tagged) else {
            return false;
        };
        if pages.len() != self.plain.len() {
            return false;
        }
        let Some(excluded) = touched_ids
            .iter()
            .map(|id| self.rest(*id))
            .collect::<Option<Vec<_>>>()
        else {
            return false;
        };
        let excluded = excluded
            .into_iter()
            .flat_map(|r| r.atoms.iter().copied())
            .collect::<BTreeSet<_>>();
        let mut seen = BTreeSet::new();
        for (page, (before, after)) in self.plain.iter().zip(&pages).enumerate() {
            if before.format != after.format || !supported_contour_ink(after) {
                return false;
            }
            let mut a = before
                .shapes
                .iter()
                .enumerate()
                .filter(|(index, _)| !excluded.contains(&(page, *index)))
                .map(|(_, shape)| HorizontalInk::of(shape, None))
                .collect::<Vec<_>>();
            let mut b = Vec::new();
            for s in &after.shapes {
                let tag = s.paint.iter().find_map(|(name, value)| {
                    (name == "fill" && self.marks.contains_key(value)).then_some(value.as_str())
                });
                if let Some(tag) = tag {
                    let old = self.marks[tag];
                    if page != old.0
                        || self.plain[old.0].shapes[old.1].class != s.class
                        || !seen.insert(tag)
                    {
                        return false;
                    }
                    if excluded.contains(&old) {
                        continue;
                    }
                }
                b.push(HorizontalInk::of(s, tag));
            }
            if a.len() != b.len() {
                return false;
            }
            a.sort_by(HorizontalInk::compare);
            b.sort_by(HorizontalInk::compare);
            if !a.iter().zip(&b).all(|(a, b)| a.same(b)) {
                return false;
            }
        }
        seen.len() == self.marks.len()
    }
}

struct HorizontalInk<'a> {
    class: &'a str,
    paint: Vec<(&'a str, &'a str)>,
    command_kinds: Vec<u8>,
    x: Vec<f64>,
    stroke: f64,
}

impl<'a> HorizontalInk<'a> {
    fn of(s: &'a Shape, marker: Option<&'a str>) -> Self {
        let mut paint: Vec<_> = normalized_paint(s, marker).collect();
        paint.sort_unstable();
        let command_kinds = s
            .commands
            .iter()
            .map(|cmd| match cmd {
                Command::Move(_) => 0,
                Command::Line(_) => 1,
                Command::Cubic(_) => 2,
            })
            .collect();
        let x = s
            .commands
            .iter()
            .flat_map(Command::points)
            .map(|p| p.x)
            .collect();
        Self {
            class: &s.class,
            paint,
            command_kinds,
            x,
            stroke: s.stroke_scale[0],
        }
    }

    fn compare(a: &Self, b: &Self) -> std::cmp::Ordering {
        a.class
            .cmp(b.class)
            .then_with(|| a.paint.cmp(&b.paint))
            .then_with(|| a.command_kinds.cmp(&b.command_kinds))
            .then_with(|| {
                a.x.iter()
                    .zip(&b.x)
                    .find_map(|(a, b)| {
                        let order = a.total_cmp(b);
                        (!order.is_eq()).then_some(order)
                    })
                    .unwrap_or_else(|| a.x.len().cmp(&b.x.len()))
            })
            .then_with(|| a.stroke.total_cmp(&b.stroke))
    }

    fn same(&self, b: &Self) -> bool {
        self.class == b.class
            && self.paint == b.paint
            && self.command_kinds == b.command_kinds
            && self.x.len() == b.x.len()
            && (self.stroke - b.stroke).abs() <= PREVIEW_RESERVE
            && self
                .x
                .iter()
                .zip(&b.x)
                .all(|(a, b)| (a - b).abs() <= PREVIEW_RESERVE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write as _;

    const BODY: &str = "#a20001";
    const DOT: &str = "#a20002";

    fn outline(class: &str, x: i32, y: i32, color: &str) -> String {
        format!(
            r#"<path class="{class}" fill="{color}" d="M{x},{y} L{right},{y} L{right},{bottom} L{x},{bottom} L{x},{y}"/>"#,
            right = x + 3,
            bottom = y + 3,
        )
    }

    fn svg(rest: [i32; 2], dot: [i32; 2], note: [i32; 2], marked: bool) -> Vec<String> {
        let mut page =
            String::from(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 280 250">"#);
        for y in (40..=80).step_by(10).chain((120..=160).step_by(10)) {
            write!(
                &mut page,
                r##"<polyline class="StaffLines" points="10,{y} 270,{y}" fill="none" stroke="#000000" stroke-width="1"/>"##
            )
            .unwrap();
        }
        page.push_str(&outline(
            "Rest",
            rest[0],
            rest[1],
            if marked { BODY } else { "#000000" },
        ));
        page.push_str(&outline(
            "NoteDot",
            dot[0],
            dot[1],
            if marked { DOT } else { "#000000" },
        ));
        page.push_str(&outline("Note", note[0], note[1], "#000000"));
        page.push_str("</svg>");
        vec![page]
    }

    fn binding() -> RestBinding {
        RestBinding {
            id: 8,
            staff: 2,
            eligible: true,
            primary: BODY.to_owned(),
            dots: vec![DOT.to_owned()],
            cell: RestCell {
                page: 0,
                measure_y: 40.0,
                x_left: 95.0,
                x_right: 145.0,
            },
        }
    }

    #[test]
    fn stock_geometry_proves_joint_rest_and_dot_without_foreign_motion() {
        let plain = svg([120, 200], [124, 201], [155, 141], false);
        let tagged = svg([120, 200], [124, 201], [155, 141], true);
        let binding = [binding()];
        let observation = Observation::read(&plain, &tagged, &binding).expect("A/A");
        let moves = [RestPlacement {
            id: 8,
            dx: 0.0,
            dy: -56.0,
        }];
        assert!(observation.joint_clear(&moves));
        let plain = svg([120, 144], [124, 145], [155, 141], false);
        let tagged = svg([120, 144], [124, 145], [155, 141], true);
        assert!(observation.validate_final(&plain, &tagged, &moves));

        let wrong_dot = svg([120, 144], [125, 145], [155, 141], false);
        let wrong_dot_tagged = svg([120, 144], [125, 145], [155, 141], true);
        assert!(!observation.validate_final(&wrong_dot, &wrong_dot_tagged, &moves));
    }

    #[test]
    fn calibration_projection_is_not_the_final_geometric_gate() {
        let rest = [120, 200];
        let dot = [124, 201];
        let plain = svg(rest, dot, [155, 141], false);
        let tagged = svg(rest, dot, [155, 141], true);
        let binding = [binding()];
        let observation = Observation::read(&plain, &tagged, &binding).expect("A/A");
        let touched = BTreeSet::from([8]);
        let only_y = svg([120, 144], [124, 145], [155, 145], true);
        assert!(observation.foreign_horizontal_unchanged(&only_y, &touched));
        let also_x = svg([120, 144], [124, 145], [156, 145], true);
        assert!(!observation.foreign_horizontal_unchanged(&also_x, &touched));
        let only_y_plain = svg([120, 144], [124, 145], [155, 145], false);
        let moves = [RestPlacement {
            id: 8,
            dx: 0.0,
            dy: -56.0,
        }];
        assert!(!observation.validate_final(&only_y_plain, &only_y, &moves));
    }
}
