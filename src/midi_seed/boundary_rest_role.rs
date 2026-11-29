//! Bind an existing visible rest to its qualified original line before emission.
//! This obligation preserves visibility and carries no engraving-role assignment.
use super::{
    MidiSeedRhythmicCourses, NotationTimePlan, RhythmicCreationIdentity, SeedPrimaryCourse,
    SourceVoice,
};
use crate::midi::{MidiVoiceRole, source_time::WRITTEN_NOTE_VALUES};
use anyhow::{Context, Result, ensure};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::ops::Range;

#[derive(Clone, Debug)]
pub(crate) struct BoundaryRestOccurrence {
    pub(crate) root: RhythmicCreationIdentity,
    pub(crate) course: RhythmicCreationIdentity,
    pub(crate) source: Option<usize>,
    pub(crate) interval: Range<i64>,
    pub(crate) staff: u8,
    pub(crate) written_voice: usize,
    pub(crate) pitch: Option<i32>,
}

impl BoundaryRestOccurrence {
    pub(crate) fn append_ancestry(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.root.0.to_le_bytes());
        out.extend_from_slice(&self.course.0.to_le_bytes());
    }
}

#[derive(Clone, Debug)]
pub(crate) struct BoundBoundaryRest {
    pub(crate) left: BoundaryRestOccurrence,
    pub(crate) rests: Vec<BoundaryRestOccurrence>,
    pub(crate) right: BoundaryRestOccurrence,
}

pub(super) struct PlannedBoundaryRest {
    left: usize,
    rests: Vec<usize>,
    right: usize,
    staff: u8,
    written_voice: usize,
}

#[derive(Default)]
struct LineTiming {
    sounding: BTreeMap<usize, Range<i64>>,
    incomplete: bool,
}

impl LineTiming {
    fn is_silent(&self, interval: &Range<i64>) -> bool {
        !self.incomplete
            && self
                .sounding
                .values()
                .all(|note| note.end <= interval.start || interval.end <= note.start)
    }
}

fn line_timing(
    input: &MidiSeedRhythmicCourses,
    assignments: &BTreeMap<usize, SourceVoice>,
    time: &NotationTimePlan,
) -> Option<BTreeMap<MidiVoiceRole, LineTiming>> {
    if assignments.len() != input.sources.len() {
        return None;
    }
    let mut lines = BTreeMap::<_, LineTiming>::new();
    for source in &input.sources {
        let assignment = assignments.get(&source.source_ordinal)?;
        let line = lines.entry(assignment.declared_role).or_default();
        match time.exact_midi_written_interval(source.source_ordinal) {
            Some(interval)
                if interval.start == source.pos
                    && Some(interval.end) == source.pos.checked_add(source.len)
                    && assignment.staff == source.staff =>
            {
                line.sounding.insert(source.source_ordinal, interval);
            }
            _ => line.incomplete = true,
        }
    }
    Some(lines)
}

#[derive(Debug)]
enum NoProof {
    Flanks,
    SourceTime,
    Course,
    Sounding,
    RestPartition,
}

fn prove_candidate_gap(
    input: &MidiSeedRhythmicCourses,
    course: &SeedPrimaryCourse,
    assignments: &BTreeMap<usize, SourceVoice>,
    lines: &BTreeMap<MidiVoiceRole, LineTiming>,
    slots: &[usize],
) -> std::result::Result<PlannedBoundaryRest, NoProof> {
    let (&left_slot, remaining) = slots.split_first().ok_or(NoProof::Flanks)?;
    let (&right_slot, rest_slots) = remaining.split_last().ok_or(NoProof::Flanks)?;
    let left = &input.planned[left_slot];
    let right = &input.planned[right_slot];
    let left_id = left.source.ok_or(NoProof::Flanks)?;
    let right_id = right.source.ok_or(NoProof::Flanks)?;
    let left_assignment = assignments.get(&left_id).ok_or(NoProof::Flanks)?;
    let right_assignment = assignments.get(&right_id).ok_or(NoProof::Flanks)?;
    if left_id == right_id
        || left.pitch.is_none()
        || right.pitch.is_none()
        || left.chord
        || right.chord
        || left.tie_start
        || right.tie_stop
        || left_assignment.declared_role != right_assignment.declared_role
    {
        return Err(NoProof::Flanks);
    }

    let gap = left.interval.end..right.interval.start;
    let written_voice = course.voice.ok_or(NoProof::Course)?;
    if gap.is_empty()
        || course.coverage.start > gap.start
        || course.coverage.end < gap.end
        || left_assignment.staff != course.staff
        || right_assignment.staff != course.staff
        || left_assignment.voice != written_voice
        || right_assignment.voice != written_voice
        || left.source_voice != Some(written_voice)
        || right.source_voice != Some(written_voice)
    {
        return Err(NoProof::Course);
    }

    let line = lines.get(&left_assignment.declared_role).ok_or(NoProof::SourceTime)?;
    let left_time = line.sounding.get(&left_id).ok_or(NoProof::SourceTime)?;
    let right_time = line.sounding.get(&right_id).ok_or(NoProof::SourceTime)?;
    if line.incomplete || left_time.end != gap.start || right_time.start != gap.end {
        return Err(NoProof::SourceTime);
    }
    if line.sounding.iter().any(|(&source, interval)| {
        (source != left_id && interval.end == gap.start)
            || (source != right_id && interval.start == gap.end)
    }) {
        return Err(NoProof::Flanks);
    }
    if !line.is_silent(&gap) {
        return Err(NoProof::Sounding);
    }

    let mut cursor = gap.start;
    // An existing declared-voice seed emits one rest for each partial edge.
    // Validate that its complete authored partition is already exactly writable.
    for &slot in rest_slots {
        let rest = &input.planned[slot];
        let interval = &rest.interval;
        let bar = input
            .metric
            .ordinal_at(interval.start)
            .and_then(|ordinal| input.metric.measure(ordinal))
            .ok_or(NoProof::RestPartition)?;
        if interval.start != cursor
            || interval.end > gap.end
            || interval.end > bar.end
            || (interval.start == bar.start) == (interval.end == bar.end)
            || !WRITTEN_NOTE_VALUES.contains(&(interval.end - interval.start))
            || rest.source.is_some()
            || rest.pitch.is_some()
            || rest.chord
            || rest.tie_start
            || rest.tie_stop
            || rest.source_voice != Some(written_voice)
        {
            return Err(NoProof::RestPartition);
        }
        cursor = interval.end;
    }
    if cursor != gap.end {
        return Err(NoProof::RestPartition);
    }

    Ok(PlannedBoundaryRest {
        left: left_slot,
        rests: rest_slots.to_vec(),
        right: right_slot,
        staff: course.staff,
        written_voice,
    })
}

pub(super) fn plan(
    input: &MidiSeedRhythmicCourses,
    assignments: Option<&BTreeMap<usize, SourceVoice>>,
    time: &NotationTimePlan,
    report: &mut String,
) -> Vec<PlannedBoundaryRest> {
    let Some(assignments) = assignments.filter(|_| input.source_voices) else {
        let _ = writeln!(report, "BoundaryRestAdmission: groups=0; reason=NoQualifiedSourceVoices");
        return Vec::new();
    };
    let Some(lines) = line_timing(input, assignments, time) else {
        let _ = writeln!(report, "BoundaryRestAdmission: groups=0; detail=kein Nachweis; reason=SourceMembership");
        return Vec::new();
    };
    let mut slots_by_course = BTreeMap::<_, Vec<usize>>::new();
    for (slot, occurrence) in input.planned.iter().enumerate() {
        slots_by_course.entry(occurrence.course).or_default().push(slot);
    }
    let mut admitted = Vec::new();
    for course in &input.courses {
        let Some(slots) = slots_by_course.get(&course.creation) else {
            continue;
        };
        let mut cursor = 0;
        while let Some(&left_slot) = slots.get(cursor) {
            let start = cursor;
            cursor += 1;
            let left = &input.planned[left_slot];
            if left.source.is_none() {
                continue;
            }
            let rest_start = cursor;
            cursor += slots[cursor..]
                .iter()
                .take_while(|&&slot| input.planned[slot].source.is_none())
                .count();
            let Some(&right_slot) = slots.get(cursor) else {
                break;
            };
            if rest_start == cursor {
                continue;
            }
            let right = &input.planned[right_slot];
            let Some(left_bar) = input.metric.ordinal_at(left.interval.start) else {
                continue;
            };
            if input.metric.ordinal_at(right.interval.start) != left_bar.checked_add(1) {
                continue;
            }
            let gap = left.interval.end..right.interval.start;
            let _ = write!(report, "BoundaryRestGroup: staff={}; gap_ticks={gap:?}; ", course.staff);
            match prove_candidate_gap(input, course, assignments, &lines, &slots[start..=cursor]) {
                Ok(group) => {
                    let _ = writeln!(report, "outcome=bound; rest_parts={}", group.rests.len());
                    admitted.push(group);
                }
                Err(reason) => {
                    let _ = writeln!(report, "outcome=not_admitted; reason={reason:?}; detail=kein Nachweis");
                }
            }
        }
    }
    let _ = writeln!(report, "BoundaryRestAdmission: groups={}", admitted.len());
    admitted
}

pub(super) fn bind_emitted(
    input: &MidiSeedRhythmicCourses,
    groups: Vec<PlannedBoundaryRest>,
) -> Result<Vec<BoundBoundaryRest>> {
    if groups.is_empty() {
        return Ok(Vec::new());
    }
    groups
        .into_iter()
        .map(|group| {
            let bind = |slot| bind_emitted_occurrence(input, slot, group.staff, group.written_voice);
            Ok(BoundBoundaryRest {
                left: bind(group.left)?,
                rests: group.rests.into_iter().map(bind).collect::<Result<_>>()?,
                right: bind(group.right)?,
            })
        })
        .collect()
}

pub(super) fn bind_emitted_occurrence(
    input: &MidiSeedRhythmicCourses,
    slot: usize,
    staff: u8,
    written_voice: usize,
) -> Result<BoundaryRestOccurrence> {
    let xml = input.emission_snapshot.as_ref().context("Missing rhythmic seed emission")?;
    ensure!(input.planned.len() == input.occurrences.len(), "Incomplete rhythmic seed emission");
    let planned = &input.planned[slot];
    let emitted = &input.occurrences[slot];
    ensure!(
        emitted.course == planned.course
            && emitted.source == planned.source
            && emitted.interval == planned.interval,
        "Rest obligation refers to a different emitted occurrence"
    );
    let note = roxmltree::Document::parse(xml[emitted.bytes.clone()].trim())?;
    let note = note.root_element();
    let number = |tag| {
        note.children()
            .find(|child| child.has_tag_name(tag))
            .and_then(|child| child.text())
            .and_then(|value| value.parse::<usize>().ok())
    };
    ensure!(
        note.attribute("print-object") != Some("no")
            && note.children().any(|child| child.has_tag_name("rest")) == emitted.source.is_none()
            && number("staff") == Some(usize::from(staff))
            && number("voice") == Some(written_voice),
        "Rhythmic seed emission changed its visible carrier or line"
    );
    Ok(BoundaryRestOccurrence {
        root: emitted.creation,
        course: emitted.course,
        source: emitted.source,
        interval: emitted.interval.clone(),
        staff,
        written_voice,
        pitch: planned.pitch,
    })
}

#[cfg(test)]
#[path = "../../tests/unit/written_boundary_rest_role.rs"]
pub(crate) mod tests;
