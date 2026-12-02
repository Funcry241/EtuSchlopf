//! Match the rounded stock SVG brace observation to its PDF drawing scale.
//! These are layout measurements of staged files. No score is changed here.

use super::renderer_system_break_readback::decoded_pdf_page_contents;
use crate::pipeline::svg_notation_geometry::rests::native_observe::staff_anchors;
use roxmltree::Document;
use std::collections::BTreeMap;

fn transform<'a>(numbers: impl Iterator<Item = &'a str>) -> Option<[f64; 6]> {
    let values = numbers
        .map(str::parse)
        .collect::<Result<Vec<f64>, _>>()
        .ok()?;
    let matrix: [f64; 6] = values.try_into().ok()?;
    matrix
        .iter()
        .all(|value| value.is_finite())
        .then_some(matrix)
}

fn printed_matrices(stream: &[u8]) -> Option<Vec<[f64; 6]>> {
    let text = std::str::from_utf8(stream).ok()?;
    Some(
        text.lines()
            .filter_map(|line| {
                let operands = line.strip_suffix(" cm")?;
                transform(operands.split_ascii_whitespace())
            })
            .collect(),
    )
}

pub(crate) type BraceScales = BTreeMap<(usize, usize), f64>;

pub(crate) fn native_staff_brace_scales(
    svg: &[String],
    pdf: &[u8],
    preview_reserve: f64,
) -> Option<BraceScales> {
    let rows = staff_anchors(svg)?;
    let contents = decoded_pdf_page_contents(pdf)?;
    if contents.len() != svg.len() {
        return None;
    }
    let within_observation = |a: f64, b: f64| (a - b).abs() <= preview_reserve;

    let mut result = BTreeMap::new();
    for (page, (text, contents)) in svg.iter().zip(contents.iter()).enumerate() {
        let anchors = rows.iter().filter(|row| row.page == page && row.staff == 1);
        let doc = Document::parse(text).ok()?;
        let printed = printed_matrices(contents)?;
        for element in doc
            .root_element()
            .children()
            .filter(|node| node.attribute("class") == Some("Bracket"))
        {
            let text = element.attribute("transform")?;
            let [sx, 0.0, 0.0, sy, x, lower_edge] =
                transform(text.strip_prefix("matrix(")?.strip_suffix(')')?.split(','))?
            else {
                return None;
            };
            if sx <= 0.0 || sy <= 0.0 || !element.has_tag_name("path") {
                return None;
            }
            let mut systems = anchors.clone().filter(|upper| {
                rows.iter().any(|lower| {
                    lower.page == upper.page
                        && lower.system == upper.system
                        && lower.staff == 2
                        && within_observation(lower_edge, lower.y + 4.0 * lower.space)
                })
            });
            let upper = systems.next()?;
            if systems.next().is_some() {
                return None;
            }

            // Stock QPainter emits the brace at the upper line with the
            // shape in local coordinates. Match both scales and that origin
            // to the independent SVG geometry, then retain the raw PDF scale.
            let mut exact = None;
            for &matrix in &printed {
                let [bx, 0.0, 0.0, by, left, top] = matrix else {
                    continue;
                };
                if by > 0.0
                    && within_observation(bx, sx)
                    && within_observation(by, sy)
                    && within_observation(left, x)
                    && within_observation(top, upper.y)
                {
                    if exact.is_some_and(|previous| previous != matrix) {
                        return None;
                    }
                    exact = Some(matrix);
                }
            }
            if result.insert((page, upper.system), exact?[3]).is_some() {
                return None;
            }
        }
    }
    Some(result)
}
