//! Assess existing graphic endpoints on the unchanged document. No sound edits,
//! inferred attacks, new ties or cross-voice assignments are made here.
use super::{
    NotationEndpointNote, NotationEndpointTag, next_local_tie_target, previous_local_tie_source,
    same_notation_stream,
};
use crate::model::{Event, EventKind};
use roxmltree::{Document, Node};
use std::collections::{BTreeMap, BTreeSet};

type Span = (usize, usize);

/// One part, written pitch, tie number and physical instant. A lane occurs
/// at most once on each side. All duplicates in that lane remain together.
#[derive(Default)]
struct Junction {
    starts: Vec<NotationEndpointNote>,
    stops: Vec<NotationEndpointNote>,
}

impl Junction {
    fn record(&mut self, event: &Event, midi: i32, tag: NotationEndpointTag) {
        let side = if tag.type_attr == "start" {
            &mut self.starts
        } else {
            &mut self.stops
        };
        let mut lane = NotationEndpointNote {
            staff: event.staff.clone(),
            voice: event.voice.clone(),
            pitch_midi: Some(midi),
            visible: true,
            rest: false,
            slurs: Vec::new(),
            ties: Vec::new(),
        };
        if let Some(existing) = side
            .iter_mut()
            .find(|other| same_notation_stream(other, &lane))
        {
            existing.ties.push(tag);
        } else {
            lane.ties.push(tag);
            side.push(lane);
        }
    }

    fn collect_orphans(mut self, removed: &mut Vec<Span>) {
        // Direction orders the two sides. Within either side there is no
        // earlier or later copy of the same lane. Search only for support,
        // never select a particular partner in a many-to-one unison.
        let boundary = self.starts.len();
        self.starts.append(&mut self.stops);
        let lanes = self.starts;
        for (index, lane) in lanes.iter().enumerate() {
            let Some(midi) = lane.pitch_midi else {
                continue;
            };
            let peer = if index < boundary {
                next_local_tie_target(&lanes, index, midi)
            } else {
                previous_local_tie_source(&lanes, index, midi)
            };
            if peer.is_none() {
                removed.extend(lane.ties.iter().map(|tag| (tag.abs_start, tag.abs_end)));
            }
        }
    }
}

fn part_orphans(xml: &str, part: Node<'_, '_>, observed: &BTreeSet<Span>) -> Option<Vec<Span>> {
    let mut groups = BTreeMap::new();
    let mut removed = Vec::new();
    let (mut divisions, mut beats, mut unit) = (1, 4, 4);
    for (bar, node) in part
        .children()
        .filter(|n| n.has_tag_name("measure"))
        .enumerate()
    {
        let measure = crate::musicxml::parse_measure(node, bar + 1, divisions, beats, unit).ok()?;
        (divisions, beats, unit) = (measure.divisions, measure.beats, measure.beat_type);
        let limit = measure.expected;
        let scaled = |tick: i64| i128::from(tick) * i128::from(limit.denominator);
        if measure.cursor_min < 0 || scaled(measure.cursor_max) > i128::from(limit.numerator) {
            return None;
        }
        let mut events = measure.events.iter();
        let mut timed = false;
        let mut anchor = false;
        for note in node.children().filter(Node::is_element) {
            match note.tag_name().name() {
                "backup" | "forward" => {
                    timed = true;
                    anchor = false;
                    continue;
                }
                "attributes"
                    if timed
                        && note
                            .children()
                            .any(|c| c.has_tag_name("divisions") || c.has_tag_name("time")) =>
                {
                    return None;
                }
                "note" => {}
                _ => continue,
            }
            let event = events.next()?;
            if event.is_chord && !anchor {
                return None;
            }
            timed = true;
            anchor = true;
            let end = event.start.checked_add(event.duration)?;
            if event.start < 0 || scaled(end) > i128::from(limit.numerator) {
                return None;
            }
            for mark in note
                .children()
                .filter(|n| n.has_tag_name("notations"))
                .flat_map(|n| n.children().filter(|m| m.has_tag_name("tied")))
            {
                let range = mark.range();
                let span = (range.start, range.end);
                let kind = mark.attribute("type")?;
                let number = mark
                    .attribute("number")
                    .unwrap_or("1")
                    .parse::<std::num::NonZeroU32>()
                    .ok()?;
                // Local tag names alone also match elements from foreign vocabularies.
                if !observed.contains(&span)
                    || mark
                        .ancestors()
                        .any(|n| n.is_element() && n.tag_name().namespace().is_some())
                    || !xml[range].ends_with("/>")
                    || !matches!(kind, "start" | "stop")
                    || mark.attribute("time-only").is_some()
                    || note.children().any(|n| {
                        n.has_tag_name("grace")
                            || (n.has_tag_name("tie") && n.attribute("time-only").is_some())
                    })
                {
                    return None;
                }
                if !event.visible || event.kind == EventKind::Rest {
                    removed.push(span);
                    continue;
                }
                let pitch = event.pitch.as_ref()?;
                if event.duration <= 0 {
                    return None;
                }
                // Compare ticks only within one measure. The exact end of
                // this measure maps to zero of the next, even across a change
                // in divisions. A short ordinary bar is not a pickup.
                let point = match kind {
                    "stop" => (bar, event.start),
                    _ if scaled(end) == i128::from(limit.numerator) => (bar + 1, 0),
                    _ => (bar, end),
                };
                let spelling = (pitch.step.clone(), pitch.alter, pitch.octave);
                groups
                    .entry((point, spelling, number))
                    .or_insert_with(Junction::default)
                    .record(
                        event,
                        pitch.midi,
                        NotationEndpointTag {
                            type_attr: kind.to_owned(),
                            number: number.to_string(),
                            abs_start: span.0,
                            abs_end: span.1,
                        },
                    );
            }
        }
        if events.next().is_some() {
            return None;
        }
    }
    for group in groups.into_values() {
        group.collect_orphans(&mut removed);
    }
    Some(removed)
}

pub(super) fn orphan_ranges(xml: &str, notes: &[NotationEndpointNote]) -> Vec<Span> {
    let observed: BTreeSet<_> = notes
        .iter()
        .flat_map(|note| &note.ties)
        .map(|tag| (tag.abs_start, tag.abs_end))
        .collect();
    if observed.is_empty() {
        return Vec::new();
    }
    let Ok(document) = Document::parse(xml) else {
        return Vec::new();
    };
    let mut ranges = Vec::new();
    for part in document
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("part"))
    {
        // Unknown timing or unsupported notations give no deletion authority
        // for this part. Unrelated parts retain their independent decision.
        if let Some(spans) = part_orphans(xml, part, &observed) {
            ranges.extend(spans);
        }
    }
    ranges.sort_unstable();
    ranges
}
