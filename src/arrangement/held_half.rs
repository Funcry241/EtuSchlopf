//! Preserve the arranger's written first half when a later pass no longer
//! has the seed partition. This reader never constructs or merges a note.
use super::{
    NoteMeta, RawNote, RhythmContext, extract_first_text, is_exact_notation_duration,
    visible_pitched_cohort, written_tie_flags,
};
use std::collections::BTreeMap;

pub(super) fn eligible_written_release(
    measure: &str,
    context: RhythmContext,
    raw: &[RawNote],
    metas: &BTreeMap<usize, NoteMeta>,
    host: &NoteMeta,
    halves: &BTreeMap<i32, &str>,
) -> bool {
    if !halves
        .values()
        .all(|note| written_tie_flags(note, true) == Some((false, true)))
    {
        return false;
    }
    let same_course = |note: &NoteMeta| note.staff == host.staff && note.voice == host.voice;
    let midpoint = host.duration;
    let mut releases = metas
        .range((host.raw_idx + 1)..)
        .map(|(_, note)| note)
        .filter(|note| !note.is_chord && note.start == midpoint && same_course(note));
    let Some(tail) = releases.next() else {
        return false;
    };
    if releases.next().is_some()
        || !(1..context.beat_duration()).contains(&tail.duration)
        || !is_exact_notation_duration(tail.duration, context.divisions)
        || metas.values().any(|note| {
            same_course(note)
                && !note.is_chord
                && note.raw_idx != host.raw_idx
                && note.raw_idx != tail.raw_idx
                && note.start < midpoint + tail.duration
        })
    {
        return false;
    }
    let Some(pitches) = visible_pitched_cohort(raw, metas, tail) else {
        return false;
    };
    if pitches.len() != halves.len()
        || !pitches.iter().all(|(pitch, note)| {
            halves.get(pitch).is_some_and(|first| {
                extract_first_text(first, "pitch") == extract_first_text(note, "pitch")
                    && written_tie_flags(note, false) == Some((true, false))
                    && matches_duration(note, tail.duration, context.divisions)
            })
        })
    {
        return false;
    }
    roxmltree::Document::parse(measure)
        .is_ok_and(|doc| doc.root_element().attribute("implicit") != Some("yes"))
}

fn matches_duration(note: &str, duration: i64, divisions: i64) -> bool {
    let Some(canonical) =
        crate::model::metric_rest_notation::scale_notation_duration(duration, divisions, 96)
    else {
        return false;
    };
    let (kind, dots) = crate::midi_seed::type_and_dots_for_duration(canonical);
    roxmltree::Document::parse(note).is_ok_and(|doc| {
        let root = doc.root_element();
        let mut types = root.children().filter(|n| n.has_tag_name("type"));
        types.next().is_some_and(|n| n.text() == Some(kind))
            && types.next().is_none()
            && root.children().filter(|n| n.has_tag_name("dot")).count() == dots
    })
}
