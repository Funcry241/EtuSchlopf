use super::{Bounds, Command, PREVIEW_RESERVE, Page, Shape, possible_contact};
use std::collections::{BTreeMap, BTreeSet};

type Locator = (usize, usize);

pub(crate) const fn required_rest_clearance_in_staff_spaces() -> f64 {
    0.50
}

pub(crate) struct Scene {
    pages: Vec<Page>,
    tags: BTreeMap<String, Option<Locator>>,
    marker_prefix: &'static str,
}

pub(crate) struct Reading {
    pub height: f64,
    pub goal: f64,
    pub space: f64,
    location: Locator,
    heads: [Locator; 2],
    within_flank_system: bool,
}

impl Scene {
    pub fn read(svg: &[String]) -> Option<Self> {
        Self::read_with_marker_prefix(svg, "#a2")
    }

    pub(crate) fn read_with_marker_prefix(
        svg: &[String],
        marker_prefix: &'static str,
    ) -> Option<Self> {
        let pages = svg
            .iter()
            .map(|s| Page::read(s))
            .collect::<Option<Vec<_>>>()?;
        let mut tags = BTreeMap::new();
        for (page, content) in pages.iter().enumerate() {
            for (index, shape) in content.shapes.iter().enumerate() {
                if let Some(color) = marker(shape, marker_prefix) {
                    tags.entry(color.to_owned())
                        .and_modify(|location| *location = None)
                        .or_insert(Some((page, index)));
                }
            }
        }
        Some(Self { pages, tags, marker_prefix })
    }

    pub fn proof_of_marks(&self, plain: &Self) -> bool {
        plain.tags.is_empty()
            && plain.marker_prefix == self.marker_prefix
            && self.pages.len() == plain.pages.len()
            && self.pages.iter().zip(&plain.pages).all(|(a, b)| {
                a.format == b.format
                    && a.shapes.len() == b.shapes.len()
                    && a.shapes
                        .iter()
                        .zip(&b.shapes)
                        .all(|(tagged, clean)| {
                            same_shape(clean, tagged, 0.0, Some(self.marker_prefix), 0.0)
                        })
            })
    }

    pub fn reading(&self, tags: &[String; 3]) -> Option<Reading> {
        let [left, rest, right] = tags
            .each_ref()
            .map(|tag| self.tags.get(tag).copied().flatten());
        let (left, location, right) = (left?, rest?, right?);
        let page = self.pages.get(left.0)?;
        if left.0 != location.0 || left.0 != right.0 {
            return None;
        }
        let (a, r, b) = (
            &page.shapes[left.1],
            &page.shapes[location.1],
            &page.shapes[right.1],
        );
        if a.class != "Note" || b.class != "Note" || r.class != "Rest" {
            return None;
        }
        let (x_left, x_rest, x_right) =
            (middle_x(a.bounds), middle_x(r.bounds), middle_x(b.bounds));
        if !(x_left < x_rest && x_rest < x_right) {
            return None;
        }
        let (ya, yb) = (middle_y(a.bounds), middle_y(b.bounds));
        if (ya - yb).abs() > PREVIEW_RESERVE {
            return None;
        }
        let goal = f64::midpoint(ya, yb);
        let bounds = page.systems(2)?;
        let system = bounds.partition_point(|boundary| *boundary < goal);
        let mut lines = page
            .shapes
            .iter()
            .filter(|shape| shape.class == "StaffLines")
            .map(|shape| shape.extent())
            .collect::<Option<Vec<_>>>()?;
        lines.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
        let bottom_staff = lines.get(system * 10 + 5..system * 10 + 10)?;
        let space = (bottom_staff[4].0.y - bottom_staff[0].0.y) / 4.0;
        if space <= 0.0
            || bottom_staff
                .iter()
                .any(|(start, end)| x_left < start.x || x_right > end.x)
            || bottom_staff
                .windows(2)
                .any(|pair| (pair[1].0.y - pair[0].0.y - space).abs() > PREVIEW_RESERVE)
        {
            return None;
        }
        // The contour proof needs the full glyph in its flank system. The
        // original rest can be outside it, so keep its reading for comparison.
        let boundary_reserve = 2.0 * PREVIEW_RESERVE;
        let system_at = |y| bounds.partition_point(|edge| *edge < y);
        let within_flank_system = [a, r, b].iter().all(|shape| {
            system_at(shape.bounds.top - boundary_reserve) == system
                && system_at(shape.bounds.bottom + boundary_reserve) == system
        }) && bottom_staff.iter().all(|(start, end)| {
            r.bounds.left >= start.x + boundary_reserve && r.bounds.right <= end.x - boundary_reserve
        });
        Some(Reading {
            height: middle_y(r.bounds),
            goal,
            space,
            location,
            heads: [left, right],
            within_flank_system,
        })
    }

    pub fn clearance(&self, reading: &Reading) -> f64 {
        let box_clearance = self.clearance_at(reading.location, reading.space);
        let required = required_rest_clearance_in_staff_spaces();
        if box_clearance >= required || !reading.within_flank_system {
            return box_clearance;
        }
        // The outer staff lines define four spaces with uncertain endpoints.
        // possible_contact already accounts for one preview reserve and the
        // contour approximation. Add the other reserve for the second glyph.
        let space = reading.space + PREVIEW_RESERVE / 2.0;
        let minimum = required * space + PREVIEW_RESERVE;
        if supported_contour_ink(&self.pages[reading.location.0])
            && self.contours_are_clear(reading.location, minimum)
        {
            required
        } else {
            box_clearance
        }
    }

    fn clearance_at(&self, (page, index): Locator, space: f64) -> f64 {
        let shapes = &self.pages[page].shapes;
        let rest = shapes[index].bounds;
        let gap = shapes
            .iter()
            .enumerate()
            .filter(|(i, s)| *i != index && !matches!(s.class.as_str(), "" | "StaffLines"))
            .map(|(_, s)| gap(rest, s.bounds))
            .fold(f64::INFINITY, f64::min);
        // Both enclosing boxes may shift by the renderer's rounding reserve.
        (gap - 2.0 * PREVIEW_RESERVE).max(0.0) / space
    }

    fn contours_are_clear(&self, (page, index): Locator, minimum: f64) -> bool {
        let shapes = &self.pages[page].shapes;
        shapes.iter().enumerate().all(|(i, other)| {
            i == index
                || matches!(other.class.as_str(), "" | "StaffLines")
                || !possible_contact(&shapes[index], other, minimum)
        })
    }

    pub(crate) fn automatic_rest_clearance(&self, tag: &str, staff: usize) -> Option<f64> {
        let location = self.tags.get(tag).copied().flatten()?;
        let (page_index, shape_index) = location;
        let page = self.pages.get(page_index)?;
        let shape = page.shapes.get(shape_index)?;
        if shape.class != "Rest" || !(1..=2).contains(&staff) {
            return None;
        }
        let systems = page.systems(2)?;
        let system = systems.partition_point(|&edge| edge < shape.bounds.top - PREVIEW_RESERVE);
        if system != systems.partition_point(|&edge| edge < shape.bounds.bottom + PREVIEW_RESERVE) {
            return None;
        }
        let mut lines = page
            .shapes
            .iter()
            .filter(|shape| shape.class == "StaffLines")
            .map(Shape::extent)
            .collect::<Option<Vec<_>>>()?;
        lines.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
        let first = system * 10 + (staff - 1) * 5;
        let lines = lines.get(first..first + 5)?;
        let space = (lines[4].0.y - lines[0].0.y) / 4.0;
        if space <= 0.0
            || lines.iter().any(|(start, end)| {
                shape.bounds.left < start.x || shape.bounds.right > end.x
            })
            || lines.windows(2).any(|pair| {
                (pair[1].0.y - pair[0].0.y - space).abs() > PREVIEW_RESERVE
            })
        {
            return None;
        }
        // The first and fifth lines bound four spaces. Round the resulting
        // staff space up so coordinate uncertainty cannot admit a narrow gap.
        let space = space + PREVIEW_RESERVE / 2.0;
        let box_clearance = self.clearance_at(location, space);
        let required_clearance = required_rest_clearance_in_staff_spaces();
        let minimum_ink_clearance = required_clearance * space;
        // A bounding box can cover white space between two curved glyphs.
        // If boxes alone cannot certify clearance, compare the rendered ink.
        let contour_clear = box_clearance < required_clearance
            && self.contours_are_clear(location, minimum_ink_clearance);
        Some(if contour_clear {
            required_clearance
        } else {
            box_clearance
        })
    }

    pub fn verifies_move(&self, old: &Reading, new: &Reading) -> bool {
        old.location == new.location
            && old.heads == new.heads
            && improves(old, new)
            && self.clearance(new) >= required_rest_clearance_in_staff_spaces()
            && (old.space - new.space).abs() <= PREVIEW_RESERVE
    }

    pub fn verifies_neighborhood(&self, baseline: &Self, moves: &[&Reading]) -> bool {
        let shown = moves
            .iter()
            .map(|old| old.location)
            .collect::<BTreeSet<_>>();
        shown.len() == moves.len()
            && self.pages.len() == baseline.pages.len()
            && baseline
                .pages
                .iter()
                .zip(&self.pages)
                .enumerate()
                .all(|(page, (before, after))| {
                    before.format == after.format
                        && before.shapes.len() == after.shapes.len()
                        && before.shapes.iter().zip(&after.shapes).enumerate().all(
                            |(index, (a, b))| {
                                let dy = if shown.contains(&(page, index)) {
                                    middle_y(b.bounds) - middle_y(a.bounds)
                                } else {
                                    0.0
                                };
                                same_shape(a, b, dy, None, PREVIEW_RESERVE)
                            },
                        )
                })
    }
}

fn supported_contour_ink(page: &Page) -> bool {
    // The parser reads paint on individual shapes, not inherited root paint.
    page.format.iter().all(|(name, _)| {
        matches!(name.as_str(), "width" | "height" | "viewBox" | "version" | "baseProfile")
    }) && page.shapes.iter().all(|shape| {
        let fill = shape.paint.iter().find_map(|(name, value)| {
            (name == "fill").then_some(value.as_str())
        });
        if shape.class.is_empty() {
            // MuseScore's unclassified white page background is not notation.
            return fill == Some("#ffffff") && shape.stroke_scale == [0.0, 0.0];
        }
        // A polyline with an implicit fill can enclose ink the parser does
        // not model. Two endpoints have no fill area.
        shape.filled || shape.commands.len() <= 2 || fill == Some("none")
    })
}

pub(crate) fn improves(before: &Reading, after: &Reading) -> bool {
    (before.height - before.goal).abs() - (after.height - before.goal).abs() > PREVIEW_RESERVE
}

fn marker<'a>(shape: &'a Shape, prefix: &str) -> Option<&'a str> {
    shape.paint.iter().find_map(|(key, value)| {
        (key == "fill" && value.starts_with(prefix)).then_some(value.as_str())
    })
}

fn middle_x(b: Bounds) -> f64 {
    f64::midpoint(b.left, b.right)
}

fn middle_y(b: Bounds) -> f64 {
    f64::midpoint(b.top, b.bottom)
}

fn gap(a: Bounds, b: Bounds) -> f64 {
    let dx = (a.left - b.right).max(b.left - a.right).max(0.0);
    let dy = (a.top - b.bottom).max(b.top - a.bottom).max(0.0);
    dx.hypot(dy)
}

fn same_shape(a: &Shape, b: &Shape, shift_y: f64, marker: Option<&str>, tolerance: f64) -> bool {
    a.class == b.class
        && a.stroke_scale == b.stroke_scale
        && normalized_paint(a, None).eq(normalized_paint(b, marker))
        && a.commands.len() == b.commands.len()
        && a.commands.iter().zip(&b.commands).all(|(a, b)| {
            matches!(
                (a, b),
                (Command::Move(_), Command::Move(_))
                    | (Command::Line(_), Command::Line(_))
                    | (Command::Cubic(_), Command::Cubic(_))
            ) && a.points().iter().zip(b.points()).all(|(p, q)| {
                (p.x - q.x).abs() <= tolerance && (p.y + shift_y - q.y).abs() <= tolerance
            })
        })
}

fn normalized_paint<'a>(
    shape: &'a Shape,
    marker: Option<&'a str>,
) -> impl Iterator<Item = (&'a str, &'a str)> {
    shape.paint.iter().filter_map(move |(key, value)| {
        let value =
            if matches!(key.as_str(), "fill" | "stroke")
                && marker.is_some_and(|prefix| value.starts_with(prefix))
            {
                "#000000"
            } else {
                value.as_str()
            };
        // Unstyled paths use the same black fill as an explicit fill attribute.
        (key != "fill" || value != "#000000").then_some((key.as_str(), value))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(kind: &str, x: i32, y: i32, color: &str) -> String {
        format!(
            r#"<path class="{kind}" fill="{color}" d="M{x},{y} L{right},{y} L{right},{bottom} L{x},{bottom} L{x},{y}" />"#,
            right = x + 4,
            bottom = y + 4,
        )
    }

    fn scene(a: i32, b: i32, independent: Option<i32>) -> Scene {
        let mut svg = r#"<svg xmlns="http://www.w3.org/2000/svg">"#.to_owned();
        for y in (10..=50).step_by(10).chain((110..=150).step_by(10)) {
            svg.push_str(&format!(
                r##"<polyline class="StaffLines" fill="none" stroke="#000000" stroke-width="1" points="0,{y} 200,{y}"/> "##
            ));
        }
        for (lane, x, head, y) in [(0, 45, 130, a), (3, 45, 132, b)]
            .into_iter()
            .chain(independent.map(|y| (6, 145, 130, y)))
        {
            for (offset, kind, x, y) in [
                (0, "Note", x - 20, head),
                (1, "Rest", x, y),
                (2, "Note", x + 20, head),
            ] {
                svg.push_str(&shape(kind, x, y, &format!("#a2{:04x}", lane + offset)));
            }
        }
        svg.push_str("</svg>");
        Scene::read(&[svg]).expect("synthetic SVG")
    }

    fn reading(scene: &Scene, start: u16) -> Reading {
        scene
            .reading(&[start, start + 1, start + 2].map(|tag| format!("#a2{tag:04x}")))
            .expect("one rest and two noteheads")
    }

    const CLEAR_CONTOUR_NEIGHBOR: &str =
        r#"<path class="Note" d="M60.5,124.5 L60.5,134.5 L50.5,134.5 L60.5,124.5"/>"#;

    fn contour_scene(
        (x, y): (f64, f64),
        staff_left: f64,
        obstacle: &str,
        root_attributes: &str,
    ) -> Scene {
        let mut svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" {root_attributes}>"#);
        for start in [10, 110, 240, 340] {
            for y in (start..=start + 40).step_by(10) {
                svg.push_str(&format!(
                    r##"<polyline class="StaffLines" fill="none" stroke="#000000" stroke-width="1" points="{staff_left},{y} 200,{y}"/>"##
                ));
            }
        }
        svg.push_str(&shape("Note", 28, 123, "#a20000"));
        svg.push_str(&format!(
            r##"<path class="Rest" fill="#a20001" d="M{x},{y} L{right},{y} L{x},{bottom} L{x},{y}"/>"##,
            right = x + 10.0,
            bottom = y + 10.0,
        ));
        svg.push_str(&shape("Note", 65, 123, "#a20002"));
        svg.push_str(obstacle);
        svg.push_str("</svg>");
        Scene::read(&[svg]).expect("synthetic SVG")
    }

    #[test]
    fn anchored_contours_allow_clear_ink_only_with_both_rounding_reserves() {
        let before = contour_scene((45.0, 190.0), 0.0, CLEAR_CONTOUR_NEIGHBOR, "");
        let clear = contour_scene((45.0, 120.0), 0.0, CLEAR_CONTOUR_NEIGHBOR, "");
        let old = reading(&before, 0);
        let new = reading(&clear, 0);
        let required = required_rest_clearance_in_staff_spaces();
        assert!(clear.clearance_at(new.location, new.space) < required);
        assert!(clear.verifies_move(&old, &new));
        assert!(clear.verifies_neighborhood(&before, &[&old]));

        let near = contour_scene(
            (45.0, 120.0),
            0.0,
            r#"<path class="Note" d="M59,123.55 L59,133.55 L49,133.55 L59,123.55"/>"#,
            "",
        );
        // The contour gap is 7.55 / sqrt(2). It would qualify if the proof
        // omitted the rounding reserve for one glyph.
        assert!(near.clearance(&reading(&near, 0)) < required);
        assert!(near.automatic_rest_clearance("#a20001", 2).unwrap() >= required);
    }

    #[test]
    fn anchored_contours_require_supported_ink_within_the_flank_system_and_staff_span() {
        let cases = [
            (
                (45.0, 190.0),
                0.0,
                r#"<path class="Note" d="M60.5,194.5 L60.5,204.5 L50.5,204.5 L60.5,194.5"/>"#,
                "",
            ),
            (
                (30.1, 135.0),
                30.0,
                r#"<path class="Note" d="M45.6,139.5 L45.6,149.5 L35.6,149.5 L45.6,139.5"/>"#,
                "",
            ),
            (
                (45.0, 120.0),
                0.0,
                r#"<polyline class="Note" points="10,80 200,80 200,170 10,170"/>"#,
                "",
            ),
            (
                (45.0, 120.0),
                0.0,
                CLEAR_CONTOUR_NEIGHBOR,
                r#"stroke="black" stroke-width="50""#,
            ),
        ];
        for (position, staff_left, obstacle, root_attributes) in cases {
            let scene = contour_scene(position, staff_left, obstacle, root_attributes);
            let reading = reading(&scene, 0);
            assert!(scene.contours_are_clear(reading.location, 5.2));
            assert!(scene.clearance(&reading) < required_rest_clearance_in_staff_spaces());
        }
    }

    #[test]
    fn anchored_contours_check_ledger_ink_and_reject_unmodelled_paths() {
        let ledger = contour_scene(
            (45.0, 120.0),
            0.0,
            r#"<polyline class="LedgerLine" fill="none" stroke="black" stroke-width="1" points="45,125 55,125"/>"#,
            "",
        );
        let rest = reading(&ledger, 0);
        assert!(supported_contour_ink(&ledger.pages[0]));
        assert!(!ledger.contours_are_clear(rest.location, 5.2));
        assert!(ledger.clearance(&rest) < required_rest_clearance_in_staff_spaces());

        let unknown = r#"<svg xmlns="http://www.w3.org/2000/svg"><path class="Note" d="M0,0 Q2,3 5,0"/></svg>"#;
        assert!(Scene::read(&[unknown.to_owned()]).is_none());

        use super::super::{Point, flatten};
        let curve = [
            Point { x: 0.0, y: 0.0 },
            Point { x: 0.0, y: 2.0 },
            Point { x: 2.0, y: 2.0 },
            Point { x: 2.0, y: 0.0 },
        ];
        assert!(flatten(&mut Vec::new(), curve, 18).is_none());
    }

    #[test]
    fn individually_clear_moves_can_collide_in_the_combined_render() {
        let before = scene(105, 158, None);
        let first_only = scene(130, 158, None);
        let second_only = scene(105, 132, None);
        let combined = scene(130, 132, None);
        let a = reading(&before, 0);
        let b = reading(&before, 3);
        assert!(first_only.verifies_move(&a, &reading(&first_only, 0)));
        assert!(second_only.verifies_move(&b, &reading(&second_only, 3)));
        assert!(!combined.verifies_move(&a, &reading(&combined, 0)));
        assert!(!combined.verifies_move(&b, &reading(&combined, 3)));
    }

    #[test]
    fn an_independent_move_keeps_its_clearance_when_another_is_added() {
        let before = scene(105, 158, Some(105));
        let first_only = scene(130, 158, Some(105));
        let both = scene(130, 158, Some(130));
        let a = reading(&before, 0);
        let c = reading(&before, 6);
        let clearance = first_only.clearance(&reading(&first_only, 0));
        assert!((both.clearance(&reading(&both, 0)) - clearance).abs() < f64::EPSILON);
        assert!(both.verifies_move(&a, &reading(&both, 0)));
        assert!(both.verifies_move(&c, &reading(&both, 6)));
        assert!(both.verifies_neighborhood(&before, &[&a, &c]));
        assert!(!both.verifies_neighborhood(&before, &[&a]));
    }
}

#[path = "native_mscx/observe.rs"]
pub(crate) mod native_observe;
#[path = "native_mscx/placement.rs"]
pub(crate) mod native_placement;
#[path = "native_mscx/score_layout_cells.rs"]
pub(crate) mod native_cells;
