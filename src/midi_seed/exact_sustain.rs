//! Complete a clipped, exactly timed primary attack using only its own silence.
use super::{
    MetricTimeline, MidiSeedNote, NotationTimePlan, PlannedSeedOccurrence,
    RhythmicCreationIdentity, bound_duration::next_fragment,
};
use crate::midi::source_time::WRITTEN_NOTE_VALUES;
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};

type RestIndex = BTreeMap<(RhythmicCreationIdentity, i64), usize>;

#[derive(Clone, Copy)]
struct Hold {
    head: usize,
    release: i64,
}

// Compare in original ticks, even for strikes omitted from the selected input.
// A key may be struck again at the exact release.
fn overlapping_keys(time: &NotationTimePlan) -> Result<BTreeSet<usize>> {
    let mut keys = BTreeMap::<_, Vec<_>>::new();
    for event in &time.events {
        let raw = time.source_event(event.source_ordinal)?;
        keys.entry(raw.midi).or_default().push(raw);
    }
    let mut busy = BTreeSet::new();
    for notes in keys.values_mut() {
        notes.sort_by_key(|note| note.pos);
        let mut last = None;
        for note in notes {
            if let Some((end, id)) = last
                && note.pos < end
            {
                busy.insert(id);
                busy.insert(note.source_ordinal);
            }
            let release = note.pos.saturating_add(note.len);
            if last.is_none_or(|(end, _)| end < release) {
                last = Some((release, note.source_ordinal));
            }
        }
    }
    Ok(busy)
}

// Reserve nothing unless every intervening bar is covered in the same course.
fn eligible_rest_chain(
    planned: &[PlannedSeedOccurrence],
    rests: &RestIndex,
    metric: &MetricTimeline,
    head: &PlannedSeedOccurrence,
    release: i64,
) -> Option<Vec<usize>> {
    let mut cursor = head.interval.end;
    let mut slots = Vec::new();
    while cursor < release {
        let bar = metric.measure(metric.ordinal_at(cursor)?)?;
        let slot = *rests.get(&(head.course, cursor))?;
        let end = planned[slot].interval.end;
        if bar.start != cursor
            || end <= cursor
            || end > bar.end
            || (end < release && end != bar.end)
        {
            return None;
        }
        slots.push(slot);
        cursor = end;
    }
    Some(slots)
}

// Split the cursor exactly once, even if several members have different ends.
// Each new segment chooses a carrier from the keys still held at that point.
fn partition(
    planned: &[PlannedSeedOccurrence],
    metric: &MetricTimeline,
    rest: &PlannedSeedOccurrence,
    mut holds: Vec<Hold>,
) -> Result<Vec<PlannedSeedOccurrence>> {
    holds.sort_by_key(|h| (planned[h.head].pitch, planned[h.head].source));
    let mut output = Vec::new();
    let mut cursor = rest.interval.start;
    while cursor < rest.interval.end {
        holds.retain(|hold| hold.release > cursor);
        let end = holds
            .iter()
            .fold(rest.interval.end, |end, h| end.min(h.release));
        let interval = if holds.is_empty() {
            next_fragment(metric, cursor, end)?.1
        } else {
            super::metric_value::fragments(metric, cursor..end)?
                .into_iter()
                .next()
                .context("Missing sustain fragment")?
                .1
        };
        cursor = interval.end;
        if holds.is_empty() {
            output.push(PlannedSeedOccurrence {
                interval,
                ..rest.clone()
            });
            continue;
        }
        for (member, hold) in holds.iter().enumerate() {
            output.push(PlannedSeedOccurrence {
                interval: interval.clone(),
                chord: member != 0,
                tie_stop: true,
                tie_start: cursor < hold.release,
                ..planned[hold.head].clone()
            });
        }
    }
    Ok(output)
}

// One channel carries the primary course across a measure. A silent prefix
// alone is not a reservation: another clipped key in either measure still
// needs a place. Holds sharing a measure are one local allocation problem.
struct Requirement {
    first: usize,
    last: usize,
    hold: Hold,
    slots: Option<Vec<usize>>,
}

fn closed_groups(
    mut needs: Vec<Requirement>,
    starts: &mut BTreeSet<usize>,
    claims: &mut BTreeMap<usize, Vec<Hold>>,
) {
    needs.sort_by_key(|r| r.first);
    let mut group = needs.as_slice();
    while let Some(first) = group.first() {
        let mut last = first.last;
        let mut width = 1;
        while let Some(next) = group.get(width)
            && next.first <= last
        {
            last = last.max(next.last);
            width += 1;
        }
        let (connected, tail) = group.split_at(width);
        group = tail;
        if connected.iter().any(|need| need.slots.is_none()) {
            continue;
        }
        for need in connected {
            starts.insert(need.hold.head);
            for &slot in need.slots.iter().flatten() {
                claims.entry(slot).or_default().push(need.hold);
            }
        }
    }
}

pub(super) fn complete(
    planned: &mut Vec<PlannedSeedOccurrence>,
    sources: &[MidiSeedNote],
    metric: &MetricTimeline,
    time: &NotationTimePlan,
) -> Result<()> {
    let mut rests = RestIndex::new();
    let mut counts = BTreeMap::new();
    for (slot, note) in planned.iter().enumerate() {
        if let Some(id) = note.source {
            *counts.entry(id).or_insert(0usize) += 1;
        } else if note.pitch.is_none()
            && !note.independent
            && !note.chord
            && note.source_voice.is_none()
            && !note.tie_stop
            && !note.tie_start
        {
            rests.insert((note.course, note.interval.start), slot);
        }
    }
    if rests.is_empty() {
        return Ok(());
    }
    let retained = sources
        .iter()
        .map(|n| (n.source_ordinal, n))
        .collect::<BTreeMap<_, _>>();
    let mut conflicts = None;
    let mut needs = BTreeMap::<_, Vec<Requirement>>::new();
    for (head, note) in planned.iter().enumerate() {
        let Some(id) = note.source else { continue };
        if note.independent || note.source_voice.is_some() || note.tie_start {
            continue;
        }
        let Some(source) = retained.get(&id) else {
            return Ok(());
        };
        let Some(release) = source.pos.checked_add(source.len) else {
            return Ok(());
        };
        if release <= note.interval.end {
            continue;
        }
        let Some(first) = metric.ordinal_at(source.pos) else {
            return Ok(());
        };
        let mut slots = if !note.tie_stop
            && counts[&id] == 1
            && note.interval.start == source.pos
            && note.pitch == Some(source.midi)
            && WRITTEN_NOTE_VALUES.contains(&(note.interval.end - source.pos))
            && time.exact_midi_written_interval(id) == Some(source.pos..release)
            && time.source_event(id)?.midi == source.midi
        {
            eligible_rest_chain(planned, &rests, metric, note, release)
        } else {
            None
        };
        if slots.is_some() {
            if conflicts.is_none() {
                conflicts = Some(overlapping_keys(time)?);
            }
            if conflicts.as_ref().is_some_and(|busy| busy.contains(&id)) {
                slots = None;
            }
        }
        needs.entry(note.course).or_default().push(Requirement {
            first,
            last: metric.ordinal_at(release - 1).unwrap_or(metric.len()),
            hold: Hold { head, release },
            slots,
        });
    }
    let mut starts = BTreeSet::new();
    let mut claims = BTreeMap::<usize, Vec<Hold>>::new();
    for course in needs.into_values() {
        closed_groups(course, &mut starts, &mut claims);
    }
    if claims.is_empty() {
        return Ok(());
    }
    let mut patches = BTreeMap::new();
    for (slot, holds) in claims {
        patches.insert(slot, partition(planned, metric, &planned[slot], holds)?);
    }
    let previous = std::mem::take(planned);
    planned.reserve(previous.len());
    for (slot, mut note) in previous.into_iter().enumerate() {
        if let Some(fragments) = patches.remove(&slot) {
            planned.extend(fragments);
        } else {
            note.tie_start |= starts.contains(&slot);
            planned.push(note);
        }
    }
    Ok(())
}
