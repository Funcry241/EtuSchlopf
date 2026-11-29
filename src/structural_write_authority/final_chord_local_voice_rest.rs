//! The existing FinalChord owner can continue a bound local rest in the
//! successor voice it already assigns to that group's original notes.
use super::*;
use std::{collections::{BTreeMap, BTreeSet}, ops::Range};
use crate::master_state_identity::FinalChordWrittenLaneExchange;

type Span = (usize, usize);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct LocalVoiceTransfer {
    members: Vec<Span>,
    original_voice: usize,
    successor_voice: usize,
    rest_edits: Vec<FinalChordEncodingEdit>,
    rests: BTreeSet<Span>,
    reciprocal: Option<ReciprocalLane>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ReciprocalLane {
    receipt: std::sync::Arc<FinalChordWrittenLaneExchange>,
    unchanged_other_notes: Vec<Span>,
}

struct ReciprocalLaneSource<'a> {
    xml: &'a str,
    measure: usize,
    staff: &'a str,
    original_label: &'a str,
    other_label: &'a str,
}

impl LocalVoiceTransfer {
    fn participants(&self) -> impl Iterator<Item = Span> + '_ {
        self.members.iter().copied().chain(self.reciprocal.iter().flat_map(|exchange| {
            exchange.receipt.anchors.iter().map(|(span, _)| (span.start, span.end))
                .chain(exchange.unchanged_other_notes.iter().copied())
        }))
    }
}

pub(super) fn bind_rest_relabels(
    plan: &mut FinalChordEncodingPlan,
    source: &FinalChordBindingSource<'_>,
    bindings: &[FinalChordCanonicalInputBindingRow],
    voices: &FrozenSerializedVoicePlan,
    roles: &crate::arrangement::InteriorRoleEpoch,
) {
    let mut groups = roles.local_voice_rest_inputs(source.xml).peekable();
    if groups.peek().is_none() || !plan.original_course_bindings.as_ref().is_some_and(Result::is_ok) {
        return;
    }
    let by_span = note_index(&source.measures);
    let canonical_origins = bindings.iter().map(|binding| {
        ((binding.source_note_start, binding.source_note_end), binding.source_event_id)
    }).collect::<BTreeMap<_, _>>();
    if canonical_origins.len() != bindings.len() {
        return;
    }
    plan.local_voice_rest_proposals = groups.filter_map(|group| bind_group(
        source.xml, &group, &by_span, &canonical_origins, voices, &plan.edits,
    )).collect::<Vec<_>>();
}

pub(super) fn select_proven_transfers(
    plan: &FinalChordEncodingPlan,
    source: &FinalChordBindingSource<'_>,
    replay_original_final_chord_scripts: impl Fn(&FinalChordEncodingPlan)
        -> Option<(FinalChordProjectionResult, Vec<FinalChordBindingMeasure>)>,
) -> Option<FinalChordEncodingPlan> {
    let transfers = &plan.local_voice_rest_proposals;
    let by_span = note_index(&source.measures);
    let mut participants = BTreeMap::<_, usize>::new();
    for transfer in transfers {
        for span in transfer.participants() {
            *participants.entry(span).or_default() += 1;
        }
    }
    let mut disjoint: Vec<_> = transfers.iter().filter(|group| {
        group.participants().all(|span| participants.get(&span) == Some(&1))
    }).collect();
    // Preview all disjoint choices against the same original owner script.
    // A failing successor lane leaves only its own group open. Recheck the
    // reduced plan so a success cannot depend on an abandoned transfer.
    while !disjoint.is_empty() {
        let mut private = plan.clone();
        private.local_voice_rest_proposals.clear();
        for transfer in &disjoint {
            for &span in &transfer.members {
                let successor = if let Some(exchange) = &transfer.reciprocal && transfer.rests.contains(&span) {
                    private.written_lane_exchanges.insert(span, exchange.receipt.clone());
                    transfer.original_voice
                } else {
                    transfer.successor_voice
                };
                private.local_voice_transfers.insert(span, (transfer.original_voice, successor));
            }
            if let Some(exchange) = &transfer.reciprocal {
                for (anchor, _) in &exchange.receipt.anchors {
                    private.local_voice_transfers.insert((anchor.start, anchor.end),
                        (transfer.successor_voice, transfer.original_voice));
                }
            }
            private.edits.extend(transfer.rest_edits.iter().cloned());
        }
        private.edits.sort_by_key(|edit| std::cmp::Reverse((edit.start, edit.end)));
        let (projected, measures) = replay_original_final_chord_scripts(&private)?;
        let previous = disjoint.len();
        disjoint.retain(|transfer| verifies_transfer(transfer, source.xml, &by_span, &projected, &measures));
        if previous == disjoint.len() {
            return Some(private);
        }
    }
    None
}

#[cfg(test)]
#[path = "../../tests/unit/final_chord_local_voice_rest.rs"]
mod tests;

fn note_index(measures: &[FinalChordBindingMeasure]) -> BTreeMap<Span, (usize, &FinalChordEncodingNote)> {
    measures.iter().flat_map(|measure| measure.notes.iter().map(|note| {
        ((note.range.start, note.range.end), (measure.measure, note))
    })).collect()
}

fn bind_group(
    xml: &str,
    group: &[(Range<usize>, Option<usize>)],
    notes: &BTreeMap<Span, (usize, &FinalChordEncodingNote)>,
    canonical_origins: &BTreeMap<Span, usize>,
    voices: &FrozenSerializedVoicePlan,
    edits: &[FinalChordEncodingEdit],
) -> Option<LocalVoiceTransfer> {
    let mut final_voice = BTreeSet::new();
    let mut rests = Vec::new();
    let mut members = Vec::new();
    let mut sounding_sources = BTreeSet::new();
    let mut lane = None;
    for (range, original_source) in group {
        let span = (range.start, range.end);
        let &(measure, note) = notes.get(&span)?;
        let here = (measure, note.staff.as_str(), note.voice.as_str());
        if lane.replace(here).is_some_and(|previous| previous != here) {
            return None;
        }
        let fragment = xml.get(range.clone())?;
        if !final_chord_note_fragment_is_visible(fragment) {
            return None;
        }
        match original_source {
            Some(source) if !note.rest_like && canonical_origins.get(&span) == Some(source) => {
                final_voice.insert(voices.label_for_source(*source)?);
                sounding_sources.insert(*source);
            }
            None if note.rest_like && !note.chord_member
                && !edits.iter().any(|edit| edit.start < range.end && range.start < edit.end) =>
            {
                rests.push((range, fragment));
            }
            _ => return None,
        }
        members.push(span);
    }
    if final_voice.len() != 1 || rests.is_empty() {
        return None;
    }
    let label = *final_voice.first()?;
    let (measure, staff, original_label) = lane?;
    let original_voice: usize = original_label.parse().ok()?;
    let successor_voice: usize = label.parse().ok()?;
    if original_voice == 0 || successor_voice == 0 || original_voice == successor_voice {
        return None;
    }
    let rest_spans = rests.iter().map(|(span, _)| (span.start, span.end)).collect::<BTreeSet<_>>();
    let reciprocal = bind_reciprocal_lane(
        ReciprocalLaneSource { xml, measure, staff, original_label, other_label: label },
        &members, &rest_spans, &sounding_sources, notes, canonical_origins, voices,
    );
    let mut rest_edits = Vec::new();
    if reciprocal.is_none() {
        for (range, fragment) in rests {
            final_chord_push_edit(&mut rest_edits, range.start, range.end,
                final_chord_set_child_text(fragment, "voice", label)?);
        }
    }
    Some(LocalVoiceTransfer { members, original_voice, successor_voice,
        rest_edits, rests: rest_spans, reciprocal })
}

fn bind_reciprocal_lane(
    lane: ReciprocalLaneSource<'_>,
    owned: &[Span], rests: &BTreeSet<Span>, sounding_sources: &BTreeSet<usize>,
    notes: &BTreeMap<Span, (usize, &FinalChordEncodingNote)>,
    canonical_origins: &BTreeMap<Span, usize>, voices: &FrozenSerializedVoicePlan,
) -> Option<ReciprocalLane> {
    let ReciprocalLaneSource { xml, measure, staff, original_label, other_label } = lane;
    let mut returning = Vec::new();
    let mut unchanged = Vec::new();
    for (&span, &(bar, note)) in notes {
        if bar != measure || note.staff != staff || note.voice != other_label || note.duration == 0 {
            continue;
        }
        let source = *canonical_origins.get(&span)?;
        if !final_chord_physical_host_is_sounding(note) || sounding_sources.contains(&source)
            || !final_chord_note_fragment_is_visible(xml.get(span.0..span.1)?)
        {
            return None;
        }
        match voices.label_for_source(source)? {
            label if label == original_label => returning.push((span.0..span.1, source)),
            label if label == other_label => unchanged.push(span),
            _ => return None,
        }
    }
    if returning.is_empty() || unchanged.is_empty() {
        return None;
    }
    let support = |spans: Vec<Span>| merge_written_support(spans.into_iter().map(|span| notes[&span].1));
    let departed = owned.iter().copied().filter(|span| !rests.contains(span)).collect();
    let arrived = returning.iter().map(|(span, _)| (span.start, span.end)).collect();
    if support(departed)? != support(arrived)?
        || support(rests.iter().copied().collect())? != support(unchanged.clone())?
    {
        return None;
    }
    Some(ReciprocalLane {
        receipt: std::sync::Arc::new(FinalChordWrittenLaneExchange {
            original_voice: original_label.parse().ok()?,
            other_voice: other_label.parse().ok()?,
            anchors: returning,
        }),
        unchanged_other_notes: unchanged,
    })
}

fn merge_written_support<'a>(notes: impl Iterator<Item = &'a FinalChordEncodingNote>) -> Option<Vec<Range<i64>>> {
    let mut spans = notes.map(|note| Some(note.onset..note.onset.checked_add(note.duration)?))
        .collect::<Option<Vec<_>>>()?;
    spans.sort_by_key(|span| (span.start, span.end));
    let mut support: Vec<Range<i64>> = Vec::new();
    for span in spans {
        if span.is_empty() { return None; }
        if let Some(last) = support.last_mut() && span.start <= last.end {
            last.end = last.end.max(span.end);
        } else {
            support.push(span);
        }
    }
    Some(support)
}

fn verifies_transfer(
    transfer: &LocalVoiceTransfer,
    source_xml: &str,
    original: &BTreeMap<Span, (usize, &FinalChordEncodingNote)>,
    projection: &FinalChordProjectionResult,
    measures: &[FinalChordBindingMeasure],
) -> bool {
    let output = note_index(measures);
    let origin_rows = projection.provenance.iter().map(|row| {
        ((row.source_note_start, row.source_note_end),
            (row.projected_note_start, row.projected_note_end),
            row.kind == FinalChordProjectionMaterializationKind::TiedAnchorChain)
    }).chain(projection.non_pitched_continuations.iter()
        .filter(|row| row.carrier == FinalChordNonPitchedCarrier::Note)
        .map(|row| ((row.source_note_start, row.source_note_end), (row.projected_start, row.projected_end), false)));
    let mut by_origin = BTreeMap::<Span, Vec<(Span, bool)>>::new();
    for (before, after, tied) in origin_rows {
        by_origin.entry(before).or_default().push((after, tied));
    }
    let original_label = transfer.original_voice.to_string();
    let successor_label = transfer.successor_voice.to_string();
    let mut assigned = transfer.members.iter().map(|span| {
        let held_rest = transfer.reciprocal.is_some() && transfer.rests.contains(span);
        (*span, if held_rest { original_label.as_str() } else { successor_label.as_str() }, held_rest)
    }).collect::<Vec<_>>();
    if let Some(exchange) = &transfer.reciprocal {
        assigned.extend(exchange.receipt.anchors.iter().map(|(span, _)| {
            ((span.start, span.end), original_label.as_str(), false)
        }));
        assigned.extend(exchange.unchanged_other_notes.iter().map(|&span| {
            (span, successor_label.as_str(), false)
        }));
    }
    let mut expected_lanes: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
    for (span, expected_label, held_rest) in assigned {
        let (Some(targets), Some(&(measure, before))) = (by_origin.get(&span), original.get(&span))
            else { return false; };
        let count = targets.len();
        if count == 0 || (before.rest_like && count != 1) { return false; }
        let mut physical = Vec::new();
        for &(target, tied) in targets {
            let Some(&(after_measure, after)) = output.get(&target) else { return false; };
            if measure != after_measure || before.staff != after.staff
                || before.pitch_midi != after.pitch_midi || before.rest_like != after.rest_like
                || before.chord_member != after.chord_member || after.voice != expected_label
                || (count > 1 && !tied) || (before.rest_like && tied)
                || projection.xml.get(target.0..target.1).is_none_or(|fragment| {
                    !final_chord_note_fragment_is_visible(fragment)
                        || (held_rest && source_xml.get(span.0..span.1) != Some(fragment))
                })
                || !expected_lanes.entry((after_measure, after.staff.as_str(), expected_label))
                    .or_default().insert(target)
            {
                return false;
            }
            physical.push(after);
        }
        physical.sort_by_key(|note| note.onset);
        let mut cursor = before.onset;
        for (index, after) in physical.into_iter().enumerate() {
            if after.onset != cursor || after.duration <= 0
                || after.tie_start != (index + 1 < count || before.tie_start)
                || after.tie_stop != (index > 0 || before.tie_stop)
            {
                return false;
            }
            cursor += after.duration;
        }
        if cursor != before.onset + before.duration { return false; }
    }
    !expected_lanes.is_empty() && expected_lanes.into_iter().all(|((measure, staff, label), expected)| {
        let actual = output.iter().filter(|(_, (bar, note))| {
            *bar == measure && note.staff == staff && note.voice == label
                && (transfer.reciprocal.is_none() || note.duration > 0)
        }).map(|(&span, _)| span);
        actual.eq(expected)
    })
}
