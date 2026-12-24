//! Measure-local rest obligations for an explicitly separated seed line.
use super::boundary_rest_role::{BoundaryRestOccurrence, bind_emitted_occurrence};
use super::{MidiSeedNote, MidiSeedRhythmicCourses, NotationEventKind, NotationTimePlan};
use crate::midi::source_time::WRITTEN_NOTE_VALUES;
use anyhow::Result;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::ops::Range;

#[derive(Clone, Debug)]
pub(crate) struct BoundLocalVoiceRest {
    pub(crate) sounding: Vec<BoundaryRestOccurrence>,
    pub(crate) rests: Vec<BoundaryRestOccurrence>,
    pub(crate) physical_measure: Range<i64>,
}

pub(super) struct PlannedLocalVoiceRest {
    sounding: Vec<usize>,
    rests: Vec<usize>,
    physical_measure: Range<i64>,
    staff: u8,
    written_voice: usize,
    register: Ordering,
}

#[derive(Debug)]
enum NoProof {
    WrittenSupport,
    IndependentLine,
    RestCoverage,
    SelectedVoice,
    ExistingRestRole,
}

fn overlaps(first: &Range<i64>, second: &Range<i64>) -> bool {
    first.start < second.end && second.start < first.end
}

fn exact_source(
    time: &NotationTimePlan,
    sources: &BTreeMap<usize, &MidiSeedNote>,
    source: usize,
    staff: u8,
) -> Option<Range<i64>> {
    let written = time.event(source).ok()?;
    let retained = sources.get(&source)?;
    let release = retained.pos.checked_add(retained.len)?;
    (!time.duration_is_open(source)
        && written.kind == NotationEventKind::Regular
        && (retained.staff, retained.pos, retained.len) == (staff, written.pos, written.len))
        .then_some(retained.pos..release)
}

/// Prove a local pair of course presentations from independent sounding
/// supports, apart from how the generator numbers the cursors. Each carried
/// pitched occurrence belongs to the same connected two-line conflict. A
/// recycled lane serving a second unrelated component cannot authorize rests.
fn separated_line_register(
    input: &MidiSeedRhythmicCourses,
    members: &[(usize, Range<i64>)],
    sounding: &[usize],
) -> Option<Ordering> {
    let mut present = BTreeSet::new();
    let mut pending = vec![sounding[0]];
    while let Some(slot) = pending.pop() {
        if !present.insert(slot) {
            continue;
        }
        let row = &input.planned[slot];
        let (_, support) = members.iter().find(|(index, _)| *index == slot)?;
        for (other, other_support) in members {
            let peer = &input.planned[*other];
            let same_line = row.source_voice == peer.source_voice;
            let original_continuation = same_line
                && row.source == peer.source
                && ((row.tie_start && peer.tie_stop && row.interval.end == peer.interval.start)
                    || (peer.tie_start && row.tie_stop && peer.interval.end == row.interval.start));
            let chord_cohort =
                same_line && row.interval == peer.interval && (row.chord || peer.chord);
            let independent_overlap =
                !same_line && support != other_support && overlaps(&row.interval, &peer.interval);
            if original_continuation || chord_cohort || independent_overlap {
                pending.push(*other);
            }
        }
    }

    // An independently occupied third line makes this two-line proof open.
    // This includes chords which could not join either sounding component.
    let own = input.planned[sounding[0]].source_voice;
    let counter_lines = present
        .iter()
        .map(|&slot| input.planned[slot].source_voice)
        .filter(|&line| line != own)
        .collect::<BTreeSet<_>>();
    let selected = |slot: usize| {
        input
            .presentation_voices
            .get(&slot)
            .copied()
            .or(input.planned[slot].source_voice)
    };
    let separated = counter_lines.len() == 1
        && sounding.iter().all(|slot| present.contains(slot))
        && present.iter().all(|&slot| {
            let row = &input.planned[slot];
            (row.source_voice == own) == (selected(slot) == own)
                && members
                    .iter()
                    .filter(|(peer, _)| !present.contains(peer))
                    .all(|(peer, _)| !overlaps(&row.interval, &input.planned[*peer].interval))
        });
    if !separated {
        return None;
    }

    // The register comparison describes only the sounding overlap of this
    // already bound group. It does not select a voice or a rest height.
    let mut side = None;
    for &slot in sounding {
        let note = &input.planned[slot];
        for &peer in &present {
            let other = &input.planned[peer];
            if other.source_voice == own || !overlaps(&note.interval, &other.interval) {
                continue;
            }
            let comparison = note.pitch.zip(other.pitch)
                .map_or(Ordering::Equal, |(pitch, other_pitch)| pitch.cmp(&other_pitch));
            if comparison == Ordering::Equal || side.is_some_and(|value| value != comparison) {
                return Some(Ordering::Equal);
            }
            side = Some(comparison);
        }
    }
    Some(side.unwrap_or(Ordering::Equal))
}

fn authorize_measure_line(
    input: &MidiSeedRhythmicCourses,
    time: &NotationTimePlan,
    sources: &BTreeMap<usize, &MidiSeedNote>,
    voice_slots: &[usize],
    staff_slots: &[usize],
    bar: Range<i64>,
    staff: u8,
) -> std::result::Result<PlannedLocalVoiceRest, NoProof> {
    let (&first, _) = voice_slots.split_first().ok_or(NoProof::RestCoverage)?;
    let voice = input.planned[first]
        .source_voice
        .ok_or(NoProof::SelectedVoice)?;
    let mut cursor = bar.start;
    let mut head = None;
    let mut sounding = Vec::new();
    let mut rests = Vec::new();
    for &slot in voice_slots {
        let row = &input.planned[slot];
        let span = &row.interval;
        let written_voice = input
            .presentation_voices
            .get(&slot)
            .copied()
            .or(row.source_voice);
        if written_voice != Some(voice) {
            return Err(NoProof::SelectedVoice);
        }
        if !row.independent || span.start < bar.start || span.end > bar.end || span.is_empty() {
            return Err(NoProof::WrittenSupport);
        }
        if row.chord {
            if head != Some(span) || row.source.is_none() || row.pitch.is_none() {
                return Err(NoProof::WrittenSupport);
            }
        } else {
            if span.start != cursor {
                return Err(NoProof::RestCoverage);
            }
            cursor = span.end;
            head = row.source.map(|_| span);
        }
        if row.source.is_some() && row.pitch.is_some() {
            sounding.push(slot);
        } else if row.source.is_none()
            && row.pitch.is_none()
            && !row.tie_stop
            && !row.tie_start
            && WRITTEN_NOTE_VALUES.contains(&(span.end - span.start))
        {
            // The existing owner's adopted rest group keeps sole custody of
            // this occurrence and its own transport requirements.
            if input.presentation_voices.contains_key(&slot) {
                return Err(NoProof::ExistingRestRole);
            }
            rests.push(slot);
        } else {
            return Err(NoProof::RestCoverage);
        }
    }
    if cursor != bar.end || sounding.is_empty() || rests.is_empty() {
        return Err(NoProof::RestCoverage);
    }
    let members = staff_slots
        .iter()
        .filter_map(|&slot| {
            let row = &input.planned[slot];
            let source = row.source?;
            if row.interval.is_empty() {
                return None;
            }
            Some(
                exact_source(time, sources, source, staff)
                    .and_then(|role| {
                        let clipped = role.start.max(bar.start)..role.end.min(bar.end);
                        (row.pitch == Some(sources[&source].midi)
                            && row.interval.start >= clipped.start
                            && row.interval.end <= clipped.end)
                            .then_some((slot, role))
                    })
                    .ok_or(NoProof::WrittenSupport),
            )
        })
        .collect::<std::result::Result<Vec<_>, _>>()?;
    // A V lane is not necessarily a melodic line. Even when its register
    // is open, a complete metric ledger with independently bound pitches
    // and an interior silence must retain its visible rests. This evidence
    // says nothing about which voice belongs above the other.
    let register = separated_line_register(input, &members, &sounding)
        .or_else(|| {
            let plan = input.exact_voices.as_ref()?;
            let places = plan.read(plan.fingerprint()).ok()?;
            let start = input.planned[*sounding.first()?].interval.start;
            let end = input.planned[*sounding.last()?].interval.end;
            let inside = rests.iter().any(|&i| {
                let t = &input.planned[i].interval;
                start < t.start && t.end < end
            });
            let bound = sounding.iter().all(|&i| {
                let row = &input.planned[i];
                row.source.and_then(|id| places.get(&id)).is_some_and(|place|
                    place.staff == staff && place.voice == voice && row.pitch == Some(place.pitch)
                    && place.parts.contains(&row.interval))
            });
            // A local, open-register group cannot vouch for a key held
            // beyond the group. The existing cross-measure proof retains
            // sole custody of such fragments, including their beam changes.
            let closed = members.iter().all(|(slot, interval)| {
                !sounding.contains(slot) || (bar.start <= interval.start && interval.end <= bar.end)
            });
            (inside && bound && closed).then_some(Ordering::Equal)
        })
        .ok_or(NoProof::IndependentLine)?;
    Ok(PlannedLocalVoiceRest {
        sounding,
        rests,
        physical_measure: bar,
        staff,
        written_voice: voice,
        register,
    })
}

fn tied_boundary_sources(
    input: &MidiSeedRhythmicCourses,
    group: &PlannedLocalVoiceRest,
    staff_by_course: &BTreeMap<super::RhythmicCreationIdentity, u8>,
) -> (BTreeSet<usize>, BTreeSet<usize>) {
    let mut previous = BTreeSet::new();
    let mut next = BTreeSet::new();
    for &slot in &group.sounding {
        let row = &input.planned[slot];
        let Some(source) = row.source else { continue };
        let at_start = row.tie_stop && row.interval.start == group.physical_measure.start;
        let at_end = row.tie_start && row.interval.end == group.physical_measure.end;
        if !at_start && !at_end {
            continue;
        }
        let mut left_matches = 0;
        let mut right_matches = 0;
        for (other_slot, other) in input.planned.iter().enumerate() {
            if other.source != Some(source)
                || other.pitch != row.pitch
                || other.interval.is_empty()
                || staff_by_course.get(&other.course) != Some(&group.staff)
                || input.presentation_voices.get(&other_slot).copied().or(other.source_voice)
                    != Some(group.written_voice)
            {
                continue;
            }
            if at_start && other.tie_start && other.interval.end == row.interval.start {
                left_matches += 1;
            }
            if at_end && other.tie_stop && other.interval.start == row.interval.end {
                right_matches += 1;
            }
        }
        if left_matches == 1 {
            previous.insert(source);
        }
        if right_matches == 1 {
            next.insert(source);
        }
    }
    (previous, next)
}

pub(super) fn plan(
    input: &MidiSeedRhythmicCourses,
    time: &NotationTimePlan,
    report: &mut String,
) -> Vec<PlannedLocalVoiceRest> {
    if input.source_voices || input.bound_written_sections.is_empty() {
        return Vec::new();
    }
    let staff_by_course = input
        .courses
        .iter()
        .map(|course| (course.creation, course.staff))
        .collect::<BTreeMap<_, _>>();
    let sources = input
        .sources
        .iter()
        .map(|source| (source.source_ordinal, source))
        .collect::<BTreeMap<_, _>>();
    let mut section = BTreeMap::<_, Vec<usize>>::new();
    for (slot, row) in input.planned.iter().enumerate() {
        let staff = staff_by_course[&row.course];
        if let Some(bar) = input.metric.ordinal_at(row.interval.start)
            && input.bound_written_sections.contains(&(bar, staff))
        {
            section.entry((bar, staff)).or_default().push(slot);
        }
    }

    let mut admitted = Vec::new();
    for ((ordinal, staff), staff_slots) in section {
        let Some(bar) = input.metric.measure(ordinal) else {
            continue;
        };
        let mut lanes = BTreeMap::<_, Vec<usize>>::new();
        for &slot in &staff_slots {
            if let Some(voice) = input.planned[slot].source_voice {
                lanes.entry(voice).or_default().push(slot);
            }
        }
        for (voice, slots) in lanes {
            if !slots
                .iter()
                .any(|&slot| input.planned[slot].source.is_none())
            {
                continue;
            }
            // The complete rhythmic ledger is retained. Only the exact
            // pre-rest plan may attest to a separate, isolated stem.
            if let Some(plan) = &input.exact_voices
                && slots.iter().filter_map(|&i| input.planned[i].source).any(|s| plan.isolated_edges(s))
            {
                let _ = writeln!(report,
                    "LocalVoiceRestGroup: measure_ordinal={ordinal}; staff={staff}; written_voice={voice}; outcome=isolated_edges");
                continue;
            }
            match authorize_measure_line(
                input,
                time,
                &sources,
                &slots,
                &staff_slots,
                bar.start..bar.end,
                staff,
            ) {
                Ok(group) => {
                    let _ = writeln!(
                        report,
                        "LocalVoiceRestGroup: measure_ordinal={ordinal}; staff={staff}; written_voice={voice}; outcome=bound; rests={}",
                        group.rests.len()
                    );
                    let register = match group.register {
                        Ordering::Less => "below",
                        Ordering::Equal => "open",
                        Ordering::Greater => "above",
                    };
                    let (prior_ties, next_ties) = tied_boundary_sources(input, &group, &staff_by_course);
                    let _ = writeln!(
                        report,
                        "LocalVoiceRestRegister: measure_ordinal={ordinal}; staff={staff}; written_voice={voice}; register={register}; seed_prior_tie_sources={prior_ties:?}; seed_next_tie_sources={next_ties:?}"
                    );
                    admitted.push(group);
                }
                Err(reason) => {
                    let _ = writeln!(
                        report,
                        "LocalVoiceRestGroup: measure_ordinal={ordinal}; staff={staff}; written_voice={voice}; outcome=no_proof; reason={reason:?}"
                    );
                }
            }
        }
    }
    let _ = writeln!(report, "LocalVoiceRestAdmission: groups={}", admitted.len());
    admitted
}

pub(super) fn bind_emitted(
    input: &MidiSeedRhythmicCourses,
    groups: Vec<PlannedLocalVoiceRest>,
) -> Result<Vec<BoundLocalVoiceRest>> {
    groups
        .into_iter()
        .map(|group| {
            let bind =
                |slot| bind_emitted_occurrence(input, slot, group.staff, group.written_voice);
            Ok(BoundLocalVoiceRest {
                sounding: group
                    .sounding
                    .into_iter()
                    .map(bind)
                    .collect::<Result<_>>()?,
                rests: group.rests.into_iter().map(bind).collect::<Result<_>>()?,
                physical_measure: group.physical_measure,
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "../../tests/unit/written_local_voice_rest.rs"]
mod tests;
