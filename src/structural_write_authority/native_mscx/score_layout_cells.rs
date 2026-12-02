//! Rhythmic cells read from the pinned MuseScore position exporters.
//!
//! The caller supplies the complete native ChordRest segment order, including
//! silent carriers. SPos IDs are ordinals of that same score walk, not times
//! derived from the expanded playback event list. MPos IDs are bar ordinals.

use super::native_observe::RestCell;
use roxmltree::{Document, Node};

// SPos truncates positive page coordinates to an integer, while MPos prints
// fractional coordinates. In addition to that SPos unit, leave the same
// rounding margin as the SVG geometry evidence at either rhythmic boundary.
const POSITION_RESERVE: f64 = 0.16;

struct Position {
    page: usize,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl Position {
    fn center_x(&self) -> f64 {
        self.x + self.width * 0.5
    }
}

pub(crate) fn read(
    spos: &str,
    mpos: &str,
    measure_count: usize,
    segment_measures: &[usize],
    scale: f64,
) -> Result<Vec<RestCell>, String> {
    if !scale.is_finite() || scale <= 0.0 || measure_count == 0 {
        return Err("unbound MuseScore layout position profile".into());
    }
    let segments = positions(spos, scale, true)?;
    let measures = positions(mpos, scale, false)?;
    if segments.len() != segment_measures.len() || measures.len() != measure_count {
        return Err(format!(
            "layout position counts differ from the native score (segments {}/{}, measures {}/{measure_count})",
            segments.len(),
            segment_measures.len(),
            measures.len()
        ));
    }
    if segment_measures.windows(2).any(|p| p[0] > p[1]) {
        return Err("native layout segment order crosses a measure boundary backwards".into());
    }

    let quantum = scale.recip();
    let mut result = Vec::with_capacity(segments.len());
    for (index, segment) in segments.iter().enumerate() {
        let ordinal = segment_measures[index];
        let measure = ordinal
            .checked_sub(1)
            .and_then(|i| measures.get(i))
            .ok_or_else(|| format!("native segment #{index} lacks a bound measure"))?;
        let bar_end = measure.x + measure.width;
        if segment.page != measure.page
            || (segment.y - measure.y).abs() > quantum + POSITION_RESERVE
            || (segment.height - measure.height).abs() > POSITION_RESERVE
            || segment.x + quantum < measure.x - POSITION_RESERVE
            || segment.x > bar_end + POSITION_RESERVE
        {
            return Err(format!(
                "engraved segment #{index} does not lie in its native measure #{ordinal}"
            ));
        }

        let previous = index
            .checked_sub(1)
            .filter(|&i| segment_measures[i] == ordinal);
        let next = segment_measures.get(index + 1).filter(|&&m| m == ordinal);
        let center = segment.center_x();
        if !center.is_finite()
            || previous
                .is_some_and(|i| segments[i].center_x() >= center || segments[i].x >= segment.x)
            || next.is_some_and(|_| {
                center >= segments[index + 1].center_x() || segment.x >= segments[index + 1].x
            })
        {
            return Err(format!(
                "engraved rhythmic columns in measure #{ordinal} are not strictly ordered"
            ));
        }
        let left = previous
            .map(|i| f64::midpoint(segments[i].center_x(), center) + quantum)
            .unwrap_or(measure.x)
            .max(measure.x)
            + POSITION_RESERVE;
        let right = next
            .map(|_| f64::midpoint(center, segments[index + 1].center_x()))
            .unwrap_or(bar_end)
            .min(bar_end)
            - POSITION_RESERVE;
        if !left.is_finite() || !right.is_finite() || left >= right {
            return Err(format!(
                "engraved segment #{index} has no proved rhythmic cell"
            ));
        }
        result.push(RestCell {
            page: measure.page,
            measure_y: measure.y,
            x_left: left,
            x_right: right,
        });
    }
    Ok(result)
}

fn positions(data: &str, scale: f64, integer_origin: bool) -> Result<Vec<Position>, String> {
    let doc = Document::parse(data).map_err(|e| format!("invalid layout position XML: {e}"))?;
    let root = doc.root_element();
    if !root.has_tag_name("score") {
        return Err("layout position XML has no score root".into());
    }
    let mut lists = root.children().filter(|n| n.has_tag_name("elements"));
    let rows = lists
        .next()
        .ok_or("layout positions have no element list")?;
    if lists.next().is_some() {
        return Err("layout positions contain several element lists".into());
    }
    let mut output = Vec::new();
    for (index, node) in rows.children().filter(Node::is_element).enumerate() {
        if !node.has_tag_name("element") || index != attr::<usize>(node, "id")? {
            return Err(format!("noncontiguous layout position ID at #{index}"));
        }
        let page = attr(node, "page")?;
        let (x, y) = if integer_origin {
            (
                f64::from(attr::<u32>(node, "x")?) / scale,
                f64::from(attr::<u32>(node, "y")?) / scale,
            )
        } else {
            (coord(node, "x", scale)?, coord(node, "y", scale)?)
        };
        let width = coord(node, "sx", scale)?;
        let height = coord(node, "sy", scale)?;
        if !x.is_finite() || !y.is_finite() || height <= 0.0 || (!integer_origin && width <= 0.0) {
            return Err(format!(
                "unsupported layout position dimensions at #{index}"
            ));
        }
        output.push(Position {
            page,
            x,
            y,
            width,
            height,
        });
    }
    Ok(output)
}

fn attr<T: std::str::FromStr>(node: Node<'_, '_>, name: &str) -> Result<T, String> {
    node.attribute(name)
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| format!("invalid or absent layout position attribute `{name}`"))
}

fn coord(node: Node<'_, '_>, name: &str, scale: f64) -> Result<f64, String> {
    let value = attr::<f64>(node, name)? / scale;
    if !value.is_finite() || value < 0.0 {
        return Err(format!("unsupported layout position coordinate `{name}`"));
    }
    Ok(value)
}
