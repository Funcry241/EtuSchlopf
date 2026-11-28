//! Observe the renderer's automatic placement of authenticated rests.
use super::{Edit, Scene, child, preview_xml};
use crate::arrangement::InteriorRestReadSet;
use crate::pipeline::svg_notation_geometry::rests::required_rest_clearance_in_staff_spaces;
use roxmltree::Document;
use std::ops::Range;

const REST_MARKER_PREFIX: &str = "#d4";

pub(crate) struct RestClearance {
    pub(crate) note: Range<usize>,
    pub(crate) staff_spaces: Option<f64>,
}

impl RestClearance {
    pub(crate) fn passes(&self) -> bool {
        self.staff_spaces
            .is_some_and(|space| space >= required_rest_clearance_in_staff_spaces())
    }
}

pub(crate) fn measure(
    source: &str,
    owned: &InteriorRestReadSet,
    mut render: impl FnMut(&str) -> Option<Vec<String>>,
) -> Option<Vec<RestClearance>> {
    let xml = Document::parse(source).ok()?;
    let score = xml.root_element();
    let mut marks = Vec::<Edit>::new();
    let mut observations = Vec::new();
    for note in score.descendants().filter(|n| n.has_tag_name("note")) {
        let span = note.range();
        if !owned.contains_note(span.start, span.end) {
            continue;
        }
        let rest = child(note, "rest")?;
        if note.attribute("color").is_some()
            || note.attribute("print-object") == Some("no")
            || child(rest, "display-step").is_some()
            || child(rest, "display-octave").is_some()
            || note.attribute("default-y").is_some()
            || note.attribute("relative-y").is_some()
        {
            return None;
        }
        let staff = child(note, "staff")?.text()?.parse::<usize>().ok()?;
        let number = u16::try_from(marks.len()).ok()?;
        let tag = format!("{REST_MARKER_PREFIX}{number:04x}");
        let point = span.start + "<note".len();
        marks.push((point, point, format!(" color=\"{tag}\"")));
        observations.push((span, staff, tag));
    }
    if observations.is_empty() {
        return Some(Vec::new());
    }
    if !score.has_tag_name("score-partwise")
        || score.children().filter(|n| n.has_tag_name("part")).count() != 1
        || !score
            .descendants()
            .filter(|n| n.has_tag_name("staves"))
            .map(|n| n.text())
            .eq(std::iter::once(Some("2")))
    {
        return None;
    }
    let plain = Scene::read_with_marker_prefix(&render(source)?, REST_MARKER_PREFIX)?;
    let marked = Scene::read_with_marker_prefix(
        &render(&preview_xml(source, &[], &marks)?)?,
        REST_MARKER_PREFIX,
    )?;
    if !marked.proof_of_marks(&plain) {
        return None;
    }
    Some(
        observations
            .into_iter()
            .map(|(note, staff, tag)| RestClearance {
                note,
                staff_spaces: marked.automatic_rest_clearance(&tag, staff),
            })
            .collect(),
    )
}

#[cfg(test)]
#[path = "../../tests/unit/automatic_owned_rest_clearance.rs"]
mod tests;
