//! Written roles are decided on owner occurrences before emission. Slot numbers
//! address this exact plan and are consumed once by its emission receipt.
use super::{MidiSeedRhythmicCourses, PlannedSeedOccurrence, RhythmicCreationIdentity};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

type Lane = (RhythmicCreationIdentity, usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WrittenRole {
    Upper,
    Lower,
}

#[derive(Clone, Debug)]
pub(crate) struct RoleMember {
    pub(crate) root: RhythmicCreationIdentity,
    pub(crate) course: RhythmicCreationIdentity,
    pub(crate) source: Option<usize>,
    pub(crate) interval: Range<i64>,
    pub(crate) staff: u8,
    pub(crate) written_voice: usize,
    pub(crate) role: WrittenRole,
    pub(crate) pitch: Option<i32>,
}

impl RoleMember {
    // Opaque births are included only in a run-local proof. They never select a role.
    pub(crate) fn append_ancestry(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.root.0.to_le_bytes());
        out.extend_from_slice(&self.course.0.to_le_bytes());
    }
}

#[derive(Clone, Debug)]
pub(crate) struct BoundInteriorRole {
    pub(crate) members: Vec<RoleMember>,
    pub(crate) flanks_and_rest: Vec<[RhythmicCreationIdentity; 3]>,
}

pub(super) struct PlannedRole {
    staff: u8,
    upper: Lane,
    slots: Vec<usize>,
    pauses: Vec<[usize; 3]>,
    cursor_voices: BTreeMap<usize, usize>,
}

impl PlannedRole {
    pub(super) fn staff_number(&self) -> u8 {
        self.staff
    }
    pub(super) fn pause_slots(&self) -> &[[usize; 3]] {
        &self.pauses
    }
    pub(super) fn member_slots(&self) -> &[usize] {
        &self.slots
    }
    pub(super) fn role_of(&self, row: &PlannedSeedOccurrence) -> WrittenRole {
        if lane(row, self.staff) == self.upper {
            WrittenRole::Upper
        } else {
            WrittenRole::Lower
        }
    }
}

fn intersects(a: &Range<i64>, b: &Range<i64>) -> bool {
    a.start.max(b.start) < a.end.min(b.end)
}

fn connect(edges: &mut [Vec<usize>], a: usize, b: usize) {
    edges[a].push(b);
    edges[b].push(a);
}

fn lane(row: &PlannedSeedOccurrence, staff: u8) -> Lane {
    (row.course, row.source_voice.unwrap_or(usize::from(staff)))
}

fn covers(
    slots: &[usize],
    rows: &[PlannedSeedOccurrence],
    span: &Range<i64>,
    sounding: bool,
) -> bool {
    let mut cursor = span.start;
    for &slot in slots {
        let row = &rows[slot];
        if !intersects(&row.interval, span) {
            continue;
        }
        if row.chord
            || row.interval.start.max(span.start) != cursor
            || (sounding && row.pitch.is_none())
            || row.pitch.is_some() != row.source.is_some()
        {
            return false;
        }
        cursor = row.interval.end.min(span.end);
    }
    cursor == span.end
}

fn connect_fragments(
    rows: &[PlannedSeedOccurrence],
    slots: &[usize],
    edges: &mut [Vec<usize>],
    invalid: &mut [bool],
) {
    let mut sources: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for &i in slots {
        if let Some(id) = rows[i].source {
            sources.entry(id).or_default().push(i);
        }
    }
    for fragments in sources.values() {
        let valid = fragments.iter().enumerate().all(|(idx, &slot)| {
            let current = &rows[slot];
            current.tie_stop == (idx > 0)
                && current.tie_start == (idx + 1 < fragments.len())
                && (idx == 0 || {
                    let previous = &rows[fragments[idx - 1]];
                    previous.interval.end == current.interval.start
                        && previous.pitch == current.pitch
                        && previous.course == current.course
                        && previous.source_voice == current.source_voice
                })
        });
        if valid {
            for pair in fragments.windows(2) {
                connect(edges, pair[0], pair[1]);
            }
        } else {
            for &slot in fragments {
                invalid[slot] = true;
            }
        }
    }
}

fn collect_staff(
    plan: &MidiSeedRhythmicCourses,
    staff: u8,
    mut slots: Vec<usize>,
) -> Vec<PlannedRole> {
    let rows = &plan.planned;
    slots.sort_by_key(|&i| (rows[i].interval.start, rows[i].interval.end, i));
    let mut lanes: BTreeMap<Lane, LaneIntervals> = BTreeMap::new();
    let mut edges = vec![Vec::new(); rows.len()];
    let mut invalid = vec![false; rows.len()];
    let mut overlaps = BTreeSet::new();
    let mut active = Vec::<usize>::new();
    for &i in &slots {
        let row = &rows[i];
        lanes
            .entry(lane(row, staff))
            .or_default()
            .push(i, row.interval.end);
        let scope = plan.metric.ordinal_at(row.interval.start);
        invalid[i] = scope.is_none_or(|bar| {
            !plan.bound_written_sections.contains(&(bar, staff))
                || plan
                    .metric
                    .measure(bar)
                    .is_none_or(|b| row.interval.end > b.end)
        }) || row.interval.is_empty()
            || row.chord
            || row.source.is_some() != row.pitch.is_some()
            || (row.source.is_none() && (row.tie_start || row.tie_stop));
        if row.source.is_none() && row.pitch.is_none() {
            continue;
        }
        active.retain(|&j| rows[j].interval.end > row.interval.start);
        for &j in &active {
            if intersects(&rows[j].interval, &row.interval) {
                connect(&mut edges, i, j);
                overlaps.insert((j, i));
            }
        }
        active.push(i);
    }
    connect_fragments(rows, &slots, &mut edges, &mut invalid);

    let mut ranked = BTreeSet::new();
    for &(a, b) in &overlaps {
        if lane(&rows[a], staff) != lane(&rows[b], staff) {
            ranked.extend([a, b]);
        }
    }
    let mut pauses = BTreeMap::new();
    for (own, entries) in &lanes {
        for triple in entries.slots.windows(3) {
            let [l, p, r] = [triple[0], triple[1], triple[2]];
            let (left, rest, right) = (&rows[l], &rows[p], &rows[r]);
            if rest.source.is_some()
                || rest.pitch.is_some()
                || rest.interval.is_empty()
                || left.interval.end != rest.interval.start
                || right.interval.start != rest.interval.end
                || left.source == right.source
                || left.tie_start
                || right.tie_stop
                || plan.metric.ordinal_at(left.interval.start)
                    != plan.metric.ordinal_at(right.interval.start)
                || !ranked.contains(&l)
                || !ranked.contains(&r)
            {
                continue;
            }
            let mut sounded = Vec::new();
            let mut covered = false;
            for (other, candidates) in &lanes {
                if other == own {
                    continue;
                }
                let window = candidates.window(rows, &rest.interval);
                covered |= covers(window, rows, &rest.interval, true);
                sounded.extend(window.iter().copied().filter(|&i| {
                    rows[i].pitch.is_some() && intersects(&rows[i].interval, &rest.interval)
                }));
            }
            if covered {
                connect(&mut edges, l, p);
                connect(&mut edges, p, r);
                for i in sounded {
                    connect(&mut edges, p, i);
                }
                pauses.insert(p, [l, p, r]);
            }
        }
    }

    let mut groups = Vec::new();
    let mut visited = vec![false; rows.len()];
    for &start in pauses.keys() {
        if visited[start] {
            continue;
        }
        let mut component = Vec::new();
        let mut pending = vec![start];
        visited[start] = true;
        while let Some(i) = pending.pop() {
            component.push(i);
            for &j in &edges[i] {
                if !visited[j] {
                    visited[j] = true;
                    pending.push(j);
                }
            }
        }
        component.sort_unstable();
        if component.iter().any(|&i| invalid[i]) {
            continue;
        }
        let occupied: BTreeSet<_> = component.iter().map(|&i| lane(&rows[i], staff)).collect();
        if occupied.len() != 2 {
            continue;
        }
        let min = component
            .iter()
            .map(|&i| rows[i].interval.start)
            .min()
            .unwrap();
        let max = component
            .iter()
            .map(|&i| rows[i].interval.end)
            .max()
            .unwrap();
        if !occupied.iter().all(|key| {
            let local = lanes[key].window(rows, &(min..max));
            local
                .iter()
                .all(|&i| !intersects(&rows[i].interval, &(min..max)) || !invalid[i])
                && covers(local, rows, &(min..max), false)
        }) {
            continue;
        }
        let mut upper = BTreeSet::new();
        let mut ordered = true;
        for &i in &component {
            for &j in &edges[i] {
                let (a, b) = (&rows[i], &rows[j]);
                let (Some(x), Some(y)) = (a.pitch, b.pitch) else {
                    continue;
                };
                if j <= i || !intersects(&a.interval, &b.interval) {
                    continue;
                }
                ordered &= x != y && lane(a, staff).1 != lane(b, staff).1;
                upper.insert(lane(if x > y { a } else { b }, staff));
            }
        }
        if ordered && upper.len() == 1 {
            let bound = component
                .iter()
                .filter_map(|i| pauses.get(i).copied())
                .collect();
            groups.push(PlannedRole {
                staff,
                upper: *upper.first().unwrap(),
                slots: component,
                pauses: bound,
                cursor_voices: BTreeMap::new(),
            });
        }
    }
    groups
}

// Chords can have non-monotone ends. The prefix maximum bounds a local
// query without discarding an earlier note that still overlaps the interval.
#[derive(Default)]
struct LaneIntervals {
    slots: Vec<usize>,
    latest_end: Vec<i64>,
}

impl LaneIntervals {
    fn push(&mut self, slot: usize, end: i64) {
        self.slots.push(slot);
        self.latest_end.push(
            self.latest_end
                .last()
                .copied()
                .map_or(end, |last| last.max(end)),
        );
    }

    fn window(&self, rows: &[PlannedSeedOccurrence], interval: &Range<i64>) -> &[usize] {
        let start = self
            .latest_end
            .partition_point(|&end| end <= interval.start);
        let stop = self
            .slots
            .partition_point(|&i| rows[i].interval.start < interval.end);
        &self.slots[start..stop]
    }
}

pub(super) fn plan(input: &MidiSeedRhythmicCourses) -> Vec<PlannedRole> {
    if input.source_voices || input.bound_written_sections.is_empty() {
        return Vec::new();
    }
    let staves: BTreeMap<_, _> = input
        .courses
        .iter()
        .map(|c| (c.creation, c.staff))
        .collect();
    let mut by_staff: BTreeMap<u8, Vec<usize>> = BTreeMap::new();
    for (i, row) in input.planned.iter().enumerate() {
        if let Some(&staff) = staves.get(&row.course) {
            by_staff.entry(staff).or_default().push(i);
        }
    }
    by_staff
        .into_iter()
        .flat_map(|(staff, rows)| collect_staff(input, staff, rows))
        .collect()
}

fn written_voice(row: &PlannedSeedOccurrence, group: &PlannedRole) -> usize {
    let lower = lane(row, group.staff) != group.upper;
    usize::from(group.staff) + 2 * usize::from(lower)
}

/// An external cursor keeps its own identity and interval. Its new voice can
/// follow several consecutive sounding occurrences when every part requires
/// the same exchange and their intersection covers that interval exactly.
fn accompanying_cursor_voices(
    input: &MidiSeedRhythmicCourses,
    group: &PlannedRole,
) -> Option<BTreeMap<usize, usize>> {
    let rows = &input.planned;
    let members: BTreeSet<_> = group.slots.iter().copied().collect();
    let lanes: BTreeSet<_> = group
        .slots
        .iter()
        .map(|&i| lane(&rows[i], group.staff))
        .collect();
    let mut voices = BTreeMap::new();
    for (slot, cursor) in rows.iter().enumerate() {
        let original = lane(cursor, group.staff);
        if members.contains(&slot)
            || cursor.source.is_some()
            || cursor.pitch.is_some()
            || cursor.interval.is_empty()
            || !lanes.contains(&original)
        {
            continue;
        }
        let mut covering: Vec<_> = group
            .slots
            .iter()
            .copied()
            .filter(|&i| {
                let note = &rows[i];
                note.pitch.is_some()
                    && lane(note, group.staff) != original
                    && intersects(&cursor.interval, &note.interval)
            })
            .collect();
        if covering.is_empty() {
            continue;
        }
        covering.sort_by_key(|&i| (rows[i].interval.start, rows[i].interval.end));
        if cursor.chord || !covers(&covering, rows, &cursor.interval, true) {
            return None;
        }
        let targets: BTreeSet<_> = covering
            .iter()
            .map(|&i| {
                let note = &rows[i];
                (written_voice(note, group) == original.1).then_some(lane(note, group.staff))
            })
            .collect();
        if targets.len() != 1 {
            return None;
        }
        if let Some(&Some((course, voice))) = targets.first() {
            if course != cursor.course {
                return None;
            }
            voices.insert(slot, voice);
        }
    }
    Some(voices)
}

fn group_voices<'a>(
    input: &'a MidiSeedRhythmicCourses,
    group: &'a PlannedRole,
) -> impl Iterator<Item = (usize, usize)> + 'a {
    group
        .slots
        .iter()
        .map(|&i| (i, written_voice(&input.planned[i], group)))
        .chain(group.cursor_voices.iter().map(|(&i, &voice)| (i, voice)))
}

/// Conflicting claims withdraw every group that needs the same occurrence.
/// Independent groups on other occurrences retain their assignments.
fn retain_compatible_claims(input: &MidiSeedRhythmicCourses, groups: &mut Vec<PlannedRole>) {
    let mut assigned = BTreeMap::new();
    let mut conflicts = BTreeSet::new();
    for (slot, voice) in groups.iter().flat_map(|group| group_voices(input, group)) {
        if assigned
            .insert(slot, voice)
            .is_some_and(|other| other != voice)
        {
            conflicts.insert(slot);
        }
    }
    if !conflicts.is_empty() {
        groups
            .retain(|group| group_voices(input, group).all(|(slot, _)| !conflicts.contains(&slot)));
    }
}

/// Decide cursor and role ownership with the staff transfer the arrangement
/// already uses. The immutable seed supplies the exact occurrences and spelling.
pub(super) fn admitted_presentation(
    input: &MidiSeedRhythmicCourses,
    key: Option<super::MidiKeySignature>,
) -> anyhow::Result<(Vec<PlannedRole>, BTreeMap<usize, usize>)> {
    let mut groups = plan(input);
    groups.retain_mut(|group| match accompanying_cursor_voices(input, group) {
        Some(voices) => {
            group.cursor_voices = voices;
            true
        }
        None => false,
    });
    groups.retain(|group| super::interior_rest_band::unique_for_group(input, group, key));
    retain_compatible_claims(input, &mut groups);
    if groups.is_empty() || !input.preserve_attacks {
        let voices = presentation_voices(input, &groups)?;
        return Ok((groups, voices));
    }
    let base_moves = opening_staff_transfers(input, key, &BTreeMap::new());
    loop {
        let voices = presentation_voices(input, &groups)?;
        let proposed_moves = opening_staff_transfers(input, key, &voices);
        let moved = base_moves
            .union(&proposed_moves)
            .copied()
            .collect::<BTreeSet<_>>();
        let previous = groups.len();
        groups.retain(|group| {
            !moved.iter().any(|&slot| {
                group.slots.contains(&slot)
                    || (group.staff == 2
                        && group.slots.iter().any(|&member| {
                            intersects(
                                &input.planned[member].interval,
                                &input.planned[slot].interval,
                            )
                        }))
            })
        });
        if groups.len() == previous {
            return Ok((groups, voices));
        }
    }
}

fn opening_staff_transfers(
    input: &MidiSeedRhythmicCourses,
    key: Option<super::MidiKeySignature>,
    voices: &BTreeMap<usize, usize>,
) -> BTreeSet<usize> {
    use crate::arrangement::{OpeningCourseNote, opening_accompaniment_staff_moves};
    use crate::clef_readability_observation::observe_written_pitch;
    let staves = input
        .courses
        .iter()
        .map(|c| (c.creation, c.staff))
        .collect::<BTreeMap<_, _>>();
    let labels = input
        .planned
        .iter()
        .enumerate()
        .map(|(slot, row)| {
            voices
                .get(&slot)
                .copied()
                .or(row.source_voice)
                .unwrap_or(usize::from(staves[&row.course]))
                .to_string()
        })
        .collect::<Vec<_>>();
    let mut bars = BTreeMap::<usize, Vec<OpeningCourseNote<'_>>>::new();
    for (slot, row) in input.planned.iter().enumerate() {
        let Some(ordinal) = input.metric.ordinal_at(row.interval.start) else {
            continue;
        };
        let Some(bar) = input.metric.measure(ordinal) else {
            continue;
        };
        let pitch = row.pitch.and_then(|midi| {
            let (step, _, octave) = super::written_seed_pitch(midi, key);
            observe_written_pitch(step, i64::from(octave))
        });
        bars.entry(ordinal).or_default().push(OpeningCourseNote {
            slot,
            staff: staves[&row.course],
            voice: &labels[slot],
            start: row.interval.start - bar.start,
            duration: row.interval.end - row.interval.start,
            midi: row.pitch,
            pitch,
            independent: row.independent,
            chord: row.chord,
            tied: row.tie_start || row.tie_stop,
            tie_stop: row.tie_stop,
        });
    }
    bars.into_iter()
        .flat_map(|(ordinal, notes)| {
            let bar = input
                .metric
                .measure(ordinal)
                .expect("planned metric measure");
            let beat = (input.metric.divisions * 4 / i64::from(bar.beat_type)).max(1);
            opening_accompaniment_staff_moves(&notes, beat)
        })
        .collect()
}

/// Consume exactly the note and cursor assignments that passed the shared test.
fn presentation_voices(
    input: &MidiSeedRhythmicCourses,
    groups: &[PlannedRole],
) -> anyhow::Result<BTreeMap<usize, usize>> {
    let mut voices = BTreeMap::new();
    for (slot, voice) in groups.iter().flat_map(|group| group_voices(input, group)) {
        let old = voices.insert(slot, voice);
        anyhow::ensure!(
            old.is_none_or(|prior| prior == voice),
            "Conflicting admitted voice assignments"
        );
    }
    Ok(voices)
}

pub(super) fn bind_emitted(
    plan: &MidiSeedRhythmicCourses,
    proposals: Vec<PlannedRole>,
) -> anyhow::Result<Vec<BoundInteriorRole>> {
    anyhow::ensure!(
        plan.planned.len() == plan.occurrences.len() && plan.emission_snapshot.is_some(),
        "Written roles require the sealed occurrence sequence"
    );
    proposals
        .into_iter()
        .map(|group| {
            let members = group
                .slots
                .iter()
                .map(|&i| {
                    let row = &plan.planned[i];
                    let event = &plan.occurrences[i];
                    anyhow::ensure!(
                        row.course == event.course
                            && row.interval == event.interval
                            && row.source == event.source,
                        "Role plan refers to a different emission"
                    );
                    let key = lane(row, group.staff);
                    let written_voice = *plan
                        .presentation_voices
                        .get(&i)
                        .ok_or_else(|| anyhow::anyhow!("Missing planned written voice"))?;
                    Ok(RoleMember {
                        root: event.creation,
                        course: row.course,
                        interval: row.interval.clone(),
                        source: row.source,
                        staff: group.staff,
                        written_voice,
                        pitch: row.pitch,
                        role: if key == group.upper {
                            WrittenRole::Upper
                        } else {
                            WrittenRole::Lower
                        },
                    })
                })
                .collect::<anyhow::Result<Vec<_>>>()?;
            let flanks_and_rest = group
                .pauses
                .iter()
                .map(|triple| triple.map(|i| plan.occurrences[i].creation))
                .collect();
            Ok(BoundInteriorRole {
                members,
                flanks_and_rest,
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "../../tests/unit/written_interior_rest_role.rs"]
pub(crate) mod tests;
