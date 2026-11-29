//! Read back the complete local voice licensed by the early rest owner.
//! Coordinate equality checks the scope of already authenticated occurrences.

use super::*;

type PhysicalBySpan<'a> = BTreeMap<(usize, usize), &'a PhysicalOccurrence>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) struct ExchangeAnchor {
    pub(in super::super) input: (usize, usize),
    pub(in super::super) ordinal: usize,
    pub(in super::super) source: usize,
    pub(in super::super) interval: Range<i64>,
    pub(in super::super) emitted: Range<usize>,
    pub(super) pitch: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) struct LocalLaneExchange {
    pub(super) original_voice: usize,
    pub(super) other_voice: usize,
    pub(in super::super) anchors: Vec<ExchangeAnchor>,
}

/// Every counterparty is from an original sibling row of the same authenticated
/// #65 execution. Current note coordinates only verify that row's projection.
pub(in super::super) fn read_local_lane_exchange(
    rest_row: &FinalChordCourseRow,
    rows: &BTreeMap<(usize, usize), &FinalChordCourseRow>,
    before: &PhysicalBySpan<'_>,
    after: &PhysicalBySpan<'_>,
) -> Option<LocalLaneExchange> {
    let exchange = rest_row.written_lane_exchange()?;
    let original_voice = exchange.original_voice();
    let other_voice = exchange.other_voice();
    let original_voice_tag = i64::try_from(original_voice).ok()?;
    let other_voice_tag = i64::try_from(other_voice).ok()?;
    if original_voice == 0 || other_voice == 0 || original_voice == other_voice
        || exchange.anchors().is_empty()
        || rest_row.source().is_some() || rest_row.original_offset() != 0
        || rest_row.tied_chain() || rest_row.local_voice_successor(original_voice) != Some(original_voice)
        || rest_row.emission_ordinals() != [0]
    {
        return None;
    }
    let [(rest_output, false)] = rest_row.outputs() else { return None; };
    let original_rest = before.get(&(rest_row.input().start, rest_row.input().end))?;
    let current_rest = after.get(&(rest_output.start, rest_output.end))?;
    if ![original_rest, current_rest].into_iter().all(|note| {
        note.text.contains("<rest") && is_note_block_visible(&note.text)
            && extract_first_i64(&note.text, "voice") == Some(original_voice_tag)
    }) || original_rest.interval != current_rest.interval || original_rest.staff != current_rest.staff
    {
        return None;
    }

    let mut inputs = std::collections::BTreeSet::new();
    let mut outputs = std::collections::BTreeSet::new();
    let mut anchors = Vec::new();
    for (input, source) in exchange.anchors() {
        let span = (input.start, input.end);
        if !inputs.insert(span) {
            return None;
        }
        let row = rows.get(&span)?;
        let note = before.get(&span)?;
        let pitch = sounding_midi(&note.text)?;
        if row.input() != input || row.source() != Some(*source) || row.original_offset() != 0
            || row.written_lane_exchange().is_some()
            || row.local_voice_successor(other_voice) != Some(original_voice)
            || note.staff != original_rest.staff || note.interval.is_empty()
            || !is_note_block_visible(&note.text)
            || extract_first_i64(&note.text, "voice") != Some(other_voice_tag)
            || !row.emission_ordinals().iter().copied().eq(0..row.outputs().len())
            || row.outputs().is_empty() || (row.outputs().len() > 1 && !row.tied_chain())
        {
            return None;
        }
        let mut cursor = note.interval.start;
        for (ordinal, (bytes, forward)) in row.outputs().iter().enumerate() {
            let current = after.get(&(bytes.start, bytes.end))?;
            if *forward || !outputs.insert((bytes.start, bytes.end))
                || current.staff != note.staff || sounding_midi(&current.text) != Some(pitch)
                || !is_note_block_visible(&current.text)
                || extract_first_i64(&current.text, "voice") != Some(original_voice_tag)
                || note.text.contains("<chord") != current.text.contains("<chord")
                || current.interval.start != cursor || current.interval.end <= cursor
                || current.interval.end > note.interval.end
                || !preserves_split_ties(&note.text, &current.text, ordinal, row.outputs().len(), true).ok()?
            {
                return None;
            }
            cursor = current.interval.end;
            anchors.push(ExchangeAnchor { input: span, ordinal, source: *source, pitch,
                interval: current.interval.clone(), emitted: bytes.clone() });
        }
        if cursor != note.interval.end {
            return None;
        }
    }
    Some(LocalLaneExchange { original_voice, other_voice, anchors })
}

pub(super) fn continue_local_note_from_final_chord(
    before: &str,
    after: &str,
    row: &FinalChordCourseRow,
    member: &BoundaryRestOccurrence,
    written_voice: usize,
    has_source_bindings: bool,
) -> Option<(Range<usize>, usize)> {
    continue_retention_note_from_final_chord(
        before, after, row, member, written_voice, Some(has_source_bindings),
    )
}

pub(super) fn continue_local_tied_pieces(
    before: &str,
    after: &str,
    row: &FinalChordCourseRow,
    member: &BoundaryRestOccurrence,
    piece: &RoleLocation,
    output: &BTreeMap<(usize, usize), &PhysicalOccurrence>,
) -> Option<Vec<RoleLocation>> {
    if member.source.is_none() || row.source() != member.source || !row.tied_chain()
        || row.original_offset() != 0 || row.outputs().len() < 2
        || !row.emission_ordinals().iter().copied().eq(0..row.outputs().len())
    {
        return None;
    }
    let original = before.get(row.input().clone())?;
    let voice = row.local_voice_successor(piece.written_voice)?;
    if extract_first_i64(original, "voice") != i64::try_from(piece.written_voice).ok() {
        return None;
    }
    let mut notes = Vec::new();
    for (bytes, forward) in row.outputs() {
        let note = output.get(&(bytes.start, bytes.end))?;
        if *forward || note.staff != member.staff || note.text.contains("<rest")
            || extract_first_i64(&note.text, "voice") != i64::try_from(voice).ok()
            || sounding_midi(&note.text) != member.pitch.map(i64::from)
            || !is_note_block_visible(&note.text)
            || original.contains("<chord") != note.text.contains("<chord")
        {
            return None;
        }
        notes.push(*note);
    }
    notes.sort_by_key(|note| (note.interval.start, note.interval.end));
    let count = notes.len();
    let mut cursor = piece.interval.start;
    let mut continued = Vec::new();
    for (index, note) in notes.into_iter().enumerate() {
        if note.interval.start != cursor || note.interval.end <= cursor || note.interval.end > piece.interval.end
            || !preserves_split_ties(original, after.get(note.bytes.clone())?, index, count, true).ok()?
        {
            return None;
        }
        cursor = note.interval.end;
        continued.push(RoleLocation { carrier: piece.carrier.clone(), interval: note.interval.clone(),
            bytes: note.bytes.clone(), written_voice: voice });
    }
    (cursor == piece.interval.end).then_some(continued)
}

pub(super) fn validate_local_voice_rest_members(
    members: &[BoundaryRestOccurrence],
    measure: &Range<i64>,
) -> Result<()> {
    let first = members.first().context("Empty local voice rest group")?;
    ensure!(
        first.written_voice > 0 && measure.start < measure.end,
        "Invalid local voice or metric interval"
    );
    let mut roots = std::collections::BTreeSet::new();
    let mut covering = Vec::new();
    let mut sounding_slots = std::collections::BTreeSet::new();
    let mut rests = 0;
    for member in members {
        let interval = &member.interval;
        ensure!(
            member.staff == first.staff
                && member.written_voice == first.written_voice
                && member.course == first.course
                && measure.start <= interval.start
                && interval.start < interval.end
                && interval.end <= measure.end
                && roots.insert(member.root),
            "Local rest group lost its original course, voice or metric support"
        );
        match (member.source, member.pitch) {
            (None, None) => {
                covering.push(interval);
                rests += 1;
            }
            (Some(_), Some(_)) => {
                if sounding_slots.insert((interval.start, interval.end)) {
                    covering.push(interval);
                }
            }
            _ => bail!("Incomplete sounding or rest carrier in local voice"),
        }
    }
    ensure!(rests > 0 && !sounding_slots.is_empty(), "Local group needs sound and silence");
    covering.sort_by_key(|span| span.start);
    let mut cursor = measure.start;
    for interval in covering {
        ensure!(interval.start == cursor, "Local voice coverage is not a partition");
        cursor = interval.end;
    }
    ensure!(cursor == measure.end, "Local voice coverage is incomplete");
    Ok(())
}

pub(super) fn verify_complete_local_voice(
    members: &[BoundaryRestOccurrence],
    locations: &[RoleLocation],
    measure: &Range<i64>,
    physical: &[PhysicalOccurrence],
    exchange: Option<(usize, usize)>,
) -> Result<()> {
    let lane = members.first().context("Local voice missing its original lane")?;
    let successor = locations.first().context("Missing continued local voice")?.written_voice;
    let mut selected = std::collections::BTreeSet::new();
    let voice = i64::try_from(exchange.map_or(successor, |(original, _)| original))?;
    let mut silence = Vec::new();
    let mut original_sound = Vec::new();
    let mut alternate_sound = Vec::new();
    let mut moved = std::collections::BTreeSet::new();
    for location in locations {
        let bytes = (location.bytes.start, location.bytes.end);
        if let Some((original, other)) = exchange {
            ensure!(original == lane.written_voice && original != other && other > 0,
                "Foreign original exchange lane");
            if location.member(members).is_some_and(|member| member.source.is_some()) {
                ensure!(location.written_voice == other && moved.insert(bytes),
                    "Original pitches lack their independent reciprocal voice");
                original_sound.push(&location.interval);
                continue;
            }
            ensure!(location.written_voice == original, "Exchange rest or anchor left its original lane");
            if location.is_rest(members) {
                silence.push(&location.interval);
            } else {
                alternate_sound.push(&location.interval);
            }
        } else {
            ensure!(location.written_voice == successor && location.member(members).is_some(),
                "One local lane needs one authenticated successor voice");
        }
        ensure!(selected.insert(bytes), "Duplicate continued local lane carrier");
    }
    if let Some((_, other)) = exchange {
        let original_sound = sounding_union(original_sound)?;
        let alternate_sound = sounding_union(alternate_sound)?;
        ensure!(!original_sound.is_empty() && original_sound == alternate_sound,
            "Reciprocal sounding time changed across the exchange");
        ensure!(!silence.is_empty(), "Exchange lost its original silence");
        let mut coverage = alternate_sound.iter().chain(silence).collect::<Vec<_>>();
        coverage.sort_by_key(|span| span.start);
        let mut cursor = measure.start;
        for span in coverage {
            ensure!(span.start == cursor && span.end > cursor, "Exchange did not tile the original lane");
            cursor = span.end;
        }
        ensure!(cursor == measure.end, "Exchange left uncovered original metric time");
        let other = i64::try_from(other)?;
        ensure!(physical.iter().filter(|note| {
            note.staff == lane.staff && extract_first_i64(&note.text, "voice") == Some(other)
                && original_sound.iter().any(|slot| note.interval.start < slot.end
                    && note.interval.end > slot.start)
        }).map(|note| (note.bytes.start, note.bytes.end)).eq(moved.iter().copied()),
            "The exchanged interval in the other voice has a foreign member");
    }
    let actual = physical.iter().filter(|note| {
        note.staff == lane.staff
            && extract_first_i64(&note.text, "voice") == Some(voice)
            && note.interval.start < measure.end
            && (note.interval.end > measure.start || note.interval.start == measure.start)
    });
    ensure!(actual.map(|note| (note.bytes.start, note.bytes.end)).eq(selected.iter().copied()),
        "A written local-voice carrier is missing or lacks its original root");
    Ok(())
}

fn sounding_union(mut spans: Vec<&Range<i64>>) -> Result<Vec<Range<i64>>> {
    spans.sort_by_key(|span| (span.start, span.end));
    spans.dedup();
    let mut union: Vec<Range<i64>> = Vec::new();
    for span in spans {
        ensure!(!span.is_empty(), "Exchange anchor supplies no sounding time");
        if let Some(last) = union.last_mut() {
            ensure!(last.end <= span.start, "Exchange intervals overlap outside a chord");
            if last.end == span.start {
                last.end = span.end;
                continue;
            }
        }
        union.push(span.clone());
    }
    Ok(union)
}

#[cfg(test)]
#[path = "../tests/unit/local_voice_transport.rs"]
mod tests;
