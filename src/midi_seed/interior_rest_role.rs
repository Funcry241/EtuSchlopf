//! Written roles are decided on owner occurrences before emission. Slot numbers
//! address this exact plan and are consumed once by its emission receipt.
use super::{MidiSeedRhythmicCourses, PlannedSeedOccurrence, RhythmicCreationIdentity};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::ops::Range;

#[path = "interior_rest_role/early_neighbors.rs"]
mod early_neighbors;
#[path = "interior_rest_role/graph.rs"]
mod graph;

use early_neighbors::{EarlyRestNeighbors, NativeGeometryGap};
use graph::Outcome;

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

#[derive(Clone, Debug)]
pub(crate) struct BoundInteriorRole {
    pub(crate) members: Vec<RoleMember>,
    pub(crate) flanks_and_rest: Vec<[RhythmicCreationIdentity; 3]>,
}

pub(super) struct PlannedRole {
    staff: u8,
    upper: Lane,
    baseline_orientation: bool,
    slots: Vec<usize>,
    pauses: Vec<[usize; 3]>,
    cursor_voices: BTreeMap<usize, usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum GroupRejection {
    UnboundSection,
    Chord,
    InvalidCarrier,
    TieChain,
    LaneCount,
    LaneCoverage,
    GraphUnresolved,
    LaneMismatch,
    NoProof(NativeGeometryGap),
    Cursor,
    ClaimConflict,
    StaffTransfer,
}

enum GroupDisposition {
    Bound { changed: bool },
    Rejected(GroupRejection),
}

fn report_group_outcome(
    plan: &MidiSeedRhythmicCourses,
    staff: u8,
    slots: &[usize],
    pauses: &[[usize; 3]],
    disposition: GroupDisposition,
    report: &mut String,
) {
    let rows = &plan.planned;
    let sources = slots
        .iter()
        .filter_map(|&slot| rows[slot].source)
        .collect::<BTreeSet<_>>();
    let ticks = pauses
        .iter()
        .map(|&[_, rest, _]| rows[rest].interval.start)
        .collect::<BTreeSet<_>>();
    let measures = ticks
        .iter()
        .filter_map(|&tick| plan.metric.ordinal_at(tick).map(|index| index + 1))
        .collect::<BTreeSet<_>>();
    let _ = write!(
        report,
        "WrittenRoleGroup: staff={staff}; measures={measures:?}; rest_ticks={ticks:?}; sources={sources:?}; "
    );
    match disposition {
        GroupDisposition::Bound { changed } => {
            let _ = writeln!(report, "outcome=bound; changed={changed}");
        }
        GroupDisposition::Rejected(GroupRejection::NoProof(gap)) => {
            let _ = write!(
                report,
                "outcome=not_admitted; reason=NoProof; detail=kein Nachweis"
            );
            if let NativeGeometryGap::UnmeasuredGrace { source } = gap {
                let _ = write!(
                    report,
                    "; unmeasured_neighbor=GraceNote; neighbor_source={source}"
                );
            }
            let _ = writeln!(report);
        }
        GroupDisposition::Rejected(reason) => {
            let _ = writeln!(report, "outcome=not_admitted; reason={reason:?}");
        }
    }
}

impl PlannedRole {
    fn report(
        &self,
        plan: &MidiSeedRhythmicCourses,
        outcome: GroupDisposition,
        report: &mut String,
    ) {
        report_group_outcome(plan, self.staff, &self.slots, &self.pauses, outcome, report);
    }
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
    invalid: &mut [Option<GroupRejection>],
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
                invalid[slot].get_or_insert(GroupRejection::TieChain);
            }
        }
    }
}

fn collect_staff(
    plan: &MidiSeedRhythmicCourses,
    staff: u8,
    mut slots: Vec<usize>,
    report: &mut String,
) -> Vec<PlannedRole> {
    let rows = &plan.planned;
    slots.sort_by_key(|&i| (rows[i].interval.start, rows[i].interval.end, i));
    let proven_roles = staff_role_proof(rows, &slots, staff, report);
    let mut lanes: BTreeMap<Lane, LaneIntervals> = BTreeMap::new();
    let mut edges = vec![Vec::new(); rows.len()];
    let mut invalid = vec![None; rows.len()];
    let mut overlaps = BTreeSet::new();
    let mut active = Vec::<usize>::new();
    for &i in &slots {
        let row = &rows[i];
        lanes
            .entry(lane(row, staff))
            .or_default()
            .push(i, row.interval.end);
        let scope = plan.metric.ordinal_at(row.interval.start);
        invalid[i] = if scope.is_none_or(|bar| {
            !plan.bound_written_sections.contains(&(bar, staff))
                || plan
                    .metric
                    .measure(bar)
                    .is_none_or(|b| row.interval.end > b.end)
        }) {
            Some(GroupRejection::UnboundSection)
        } else if row.chord {
            // Frozen voice-channel transfer requires separable carriers.
            // Chords still participate in the proof above.
            Some(GroupRejection::Chord)
        } else if row.interval.is_empty()
            || row.source.is_some() != row.pitch.is_some()
            || (row.source.is_none() && (row.tie_start || row.tie_stop))
        {
            Some(GroupRejection::InvalidCarrier)
        } else {
            None
        };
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
        let bound = component
            .iter()
            .filter_map(|i| pauses.get(i).copied())
            .collect::<Vec<_>>();
        let refuse = |reason, report: &mut String| {
            report_group_outcome(
                plan,
                staff,
                &component,
                &bound,
                GroupDisposition::Rejected(reason),
                report,
            );
        };
        if let Some(reason) = component.iter().filter_map(|&i| invalid[i]).min() {
            refuse(reason, report);
            continue;
        }
        let occupied: BTreeSet<_> = component.iter().map(|&i| lane(&rows[i], staff)).collect();
        if occupied.len() != 2 {
            refuse(GroupRejection::LaneCount, report);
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
                .all(|&i| !intersects(&rows[i].interval, &(min..max)) || invalid[i].is_none())
                && covers(local, rows, &(min..max), false)
        }) {
            refuse(GroupRejection::LaneCoverage, report);
            continue;
        }
        let inherited_upper = baseline_upper_lane(rows, &edges, &component, staff);
        let upper = match inherited_upper {
            Some(upper) => upper,
            None => match graph_upper_lane(rows, &component, staff, &proven_roles) {
                Ok(upper) => upper,
                Err(reason) => {
                    refuse(reason, report);
                    continue;
                }
            },
        };
        groups.push(PlannedRole {
            staff,
            upper,
            baseline_orientation: inherited_upper.is_some(),
            slots: component,
            pauses: bound,
            cursor_voices: BTreeMap::new(),
        });
    }
    groups
}

// Preserve the orientation accepted by r2034, including members linked
// through a pause that have no sounding edge of their own.
fn baseline_upper_lane(
    rows: &[PlannedSeedOccurrence],
    edges: &[Vec<usize>],
    component: &[usize],
    staff: u8,
) -> Option<Lane> {
    let mut upper = BTreeSet::new();
    for &i in component {
        for &j in &edges[i] {
            let (a, b) = (&rows[i], &rows[j]);
            let (Some(x), Some(y)) = (a.pitch, b.pitch) else {
                continue;
            };
            if j <= i || !intersects(&a.interval, &b.interval) {
                continue;
            }
            if x == y || lane(a, staff).1 == lane(b, staff).1 {
                return None;
            }
            upper.insert(lane(if x > y { a } else { b }, staff));
        }
    }
    (upper.len() == 1).then(|| *upper.first().expect("one baseline upper lane"))
}

fn graph_upper_lane(
    rows: &[PlannedSeedOccurrence],
    component: &[usize],
    staff: u8,
    proven_roles: &BTreeMap<usize, WrittenRole>,
) -> Result<Lane, GroupRejection> {
    let mut lane_roles = BTreeMap::new();
    for &slot in component {
        let note = &rows[slot];
        let Some(source) = note.source else {
            continue;
        };
        let role = *proven_roles
            .get(&source)
            .ok_or(GroupRejection::GraphUnresolved)?;
        if lane_roles
            .insert(lane(note, staff), role)
            .is_some_and(|prior| prior != role)
        {
            return Err(GroupRejection::LaneMismatch);
        }
    }
    let mut upper_lanes = lane_roles
        .iter()
        .filter_map(|(&lane, &role)| (role == WrittenRole::Upper).then_some(lane));
    if lane_roles.len() == 2
        && let Some(upper) = upper_lanes.next()
        && upper_lanes.next().is_none()
    {
        return Ok(upper);
    }
    Err(GroupRejection::LaneMismatch)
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

fn staff_role_proof(
    rows: &[PlannedSeedOccurrence],
    slots: &[usize],
    staff: u8,
    report: &mut String,
) -> BTreeMap<usize, WrittenRole> {
    // Only sounding intervals participate. The first and last fragment delimit
    // one source tone; connect_fragments separately checks that each writable
    // group retains an exact, contiguous tie chain.
    let mut sources = BTreeMap::<usize, (Range<i64>, i32)>::new();
    for &slot in slots {
        let row = &rows[slot];
        if let (Some(source), Some(pitch), false) = (row.source, row.pitch, row.interval.is_empty())
        {
            sources
                .entry(source)
                .and_modify(|(interval, _)| interval.end = interval.end.max(row.interval.end))
                .or_insert((row.interval.clone(), pitch));
        }
    }
    let components = graph::classify(
        sources
            .iter()
            .map(|(&source, (interval, pitch))| (source, interval.clone(), *pitch)),
    );
    let mut counts = [0; 6];
    let mut roles = BTreeMap::new();
    for component in components {
        let outcome = component.outcome;
        let index = match outcome {
            Outcome::Oriented { .. } => 0,
            Outcome::Crossing => 1,
            Outcome::Interleaved => 2,
            Outcome::Unisono => 3,
            Outcome::Isolated => 4,
            Outcome::ThirdLayer => 5,
        };
        counts[index] += 1;
        if let Outcome::Oriented { upper } = outcome {
            roles.extend(component.members.into_iter().map(|(source, color)| {
                let role = if color == upper {
                    WrittenRole::Upper
                } else {
                    WrittenRole::Lower
                };
                (source, role)
            }));
        } else if !matches!(outcome, Outcome::Isolated) {
            let sources = component
                .members
                .iter()
                .map(|&(id, _)| id)
                .collect::<Vec<_>>();
            let _ = write!(
                report,
                "\nWrittenRoleOpen: staff={staff}; reason={outcome:?}; sources={sources:?}"
            );
            if !matches!(outcome, Outcome::ThirdLayer) {
                let _ = write!(report, "; partition={:?}", component.members);
            }
        }
    }
    let [
        oriented,
        crossing,
        interleaved,
        unisono,
        isolated,
        third_layer,
    ] = counts;
    let _ = writeln!(
        report,
        "\nWrittenRoleGraph: staff={staff}; oriented={oriented}; crossing={crossing}; interleaved={interleaved}; unisono={unisono}; isolated={isolated}; third_layer={third_layer}"
    );
    roles
}

fn role_plan(input: &MidiSeedRhythmicCourses, report: &mut String) -> Vec<PlannedRole> {
    if input.has_fixed_voices() || input.bound_written_sections.is_empty() {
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
        .flat_map(|(staff, rows)| collect_staff(input, staff, rows, report))
        .collect()
}

#[cfg(test)]
fn plan(input: &MidiSeedRhythmicCourses) -> Vec<PlannedRole> {
    role_plan(input, &mut String::new())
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
fn retain_compatible_claims(
    input: &MidiSeedRhythmicCourses,
    groups: &mut Vec<PlannedRole>,
    report: &mut String,
) {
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
        groups.retain(|group| {
            let compatible = group_voices(input, group).all(|(slot, _)| !conflicts.contains(&slot));
            if !compatible {
                group.report(
                    input,
                    GroupDisposition::Rejected(GroupRejection::ClaimConflict),
                    report,
                );
            }
            compatible
        });
    }
}

/// Decide cursor and role ownership with the staff transfer the arrangement
/// already uses. The immutable seed supplies the exact occurrences and spelling.
pub(super) fn admitted_presentation(
    input: &MidiSeedRhythmicCourses,
    spelling: super::tonal_spelling::SeedPitchPlan<'_>,
    report: &mut String,
) -> anyhow::Result<(Vec<PlannedRole>, BTreeMap<usize, usize>)> {
    let _ = writeln!(
        report,
        "WrittenRoleAdmissionPolicy: baseline=r2034; new_group_geometry=unavailable"
    );
    // Historical r2034 bindings have their existing proof. New groups
    // require a native envelope for the actual engraving.
    let neighbors = std::cell::OnceCell::new();
    let mut open_measures = BTreeSet::new();
    let selected = admitted_presentation_with(input, spelling, report, |group, report| {
        if group.baseline_orientation
            && super::interior_rest_band::unique_for_group(input, group, spelling)
        {
            Ok(())
        } else {
            let neighbors = neighbors.get_or_init(|| EarlyRestNeighbors::bind(input));
            open_measures.extend(neighbors.report_alignment_input(group, report));
            Err(neighbors.gap(group))
        }
    })?;
    // These are the written terms that actually reach the first emission.
    // Resolve the shared baseline voice assignment before recording them.
    if let Some(neighbors) = neighbors.get() {
        neighbors.report_selected_seed_input(&open_measures, &selected.1, report);
    }
    Ok(selected)
}

fn admitted_presentation_with(
    input: &MidiSeedRhythmicCourses,
    spelling: super::tonal_spelling::SeedPitchPlan<'_>,
    report: &mut String,
    mut geometry_proof: impl FnMut(&PlannedRole, &mut String) -> Result<(), NativeGeometryGap>,
) -> anyhow::Result<(Vec<PlannedRole>, BTreeMap<usize, usize>)> {
    let mut groups = role_plan(input, report);
    groups.retain(|group| match geometry_proof(group, report) {
        Ok(()) => true,
        Err(gap) => {
            group.report(
                input,
                GroupDisposition::Rejected(GroupRejection::NoProof(gap)),
                report,
            );
            false
        }
    });
    groups.retain_mut(|group| match accompanying_cursor_voices(input, group) {
        Some(voices) => {
            group.cursor_voices = voices;
            true
        }
        None => {
            group.report(
                input,
                GroupDisposition::Rejected(GroupRejection::Cursor),
                report,
            );
            false
        }
    });
    retain_compatible_claims(input, &mut groups, report);
    if groups.is_empty() || !input.preserve_attacks {
        let voices = presentation_voices(input, &groups)?;
        report_admission(input, &groups, &voices, report);
        return Ok((groups, voices));
    }
    let base_moves = opening_staff_transfers(input, spelling, &BTreeMap::new());
    loop {
        let voices = presentation_voices(input, &groups)?;
        let proposed_moves = opening_staff_transfers(input, spelling, &voices);
        let moved = base_moves
            .union(&proposed_moves)
            .copied()
            .collect::<BTreeSet<_>>();
        let previous = groups.len();
        groups.retain(|group| {
            let affected = moved.iter().any(|&slot| {
                group.slots.contains(&slot)
                    || (group.staff == 2
                        && group.slots.iter().any(|&member| {
                            intersects(
                                &input.planned[member].interval,
                                &input.planned[slot].interval,
                            )
                        }))
            });
            if affected {
                group.report(
                    input,
                    GroupDisposition::Rejected(GroupRejection::StaffTransfer),
                    report,
                );
            }
            !affected
        });
        if groups.len() == previous {
            report_admission(input, &groups, &voices, report);
            return Ok((groups, voices));
        }
    }
}

fn report_admission(
    input: &MidiSeedRhythmicCourses,
    groups: &[PlannedRole],
    voices: &BTreeMap<usize, usize>,
    report: &mut String,
) {
    if report.is_empty() {
        return;
    }
    let mut changed = BTreeSet::new();
    for group in groups {
        let group_changed = group_voices(input, group)
            .any(|(slot, voice)| lane(&input.planned[slot], group.staff).1 != voice);
        group.report(
            input,
            GroupDisposition::Bound {
                changed: group_changed,
            },
            report,
        );
        for &slot in &group.slots {
            let row = &input.planned[slot];
            let original = lane(row, group.staff).1;
            if let Some(source) = row.source
                && original != voices[&slot]
                && changed.insert(source)
            {
                let _ = writeln!(
                    report,
                    "WrittenRoleSeedChange: staff={}; source={source}; tick={}; voice={original}->{}",
                    group.staff, row.interval.start, voices[&slot]
                );
            }
        }
    }
    let _ = writeln!(
        report,
        "WrittenRoleSeedAdmission: groups={}; changed_sources={}",
        groups.len(),
        changed.len()
    );
}

pub(super) fn opening_staff_transfers(
    input: &MidiSeedRhythmicCourses,
    spelling: super::tonal_spelling::SeedPitchPlan<'_>,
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
            let (step, _, octave) = spelling.pitch(row.source, midi);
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

impl PlannedRole {
    pub(super) fn relocate(&mut self, positions: &[usize]) {
        for slot in self.slots.iter_mut().chain(self.pauses.iter_mut().flatten()) {
            *slot = positions[*slot];
        }
        self.cursor_voices = self.cursor_voices.iter()
            .map(|(&slot,&voice)| (positions[slot],voice)).collect();
    }
}
