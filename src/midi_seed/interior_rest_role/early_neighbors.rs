//! The written seed provides rhythmic candidates. Native distances and all
//! future engravings are still unresolved at this boundary.

use super::{MidiSeedRhythmicCourses, PlannedRole, PlannedSeedOccurrence};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum NativeGeometryGap {
    NativeEngravingUnbound,
    UnmeasuredGrace { source: usize },
}

enum SeedGlyph {
    Pitched,
    Rest,
    Grace { source: usize },
}

struct Neighbor<'a> {
    row: &'a PlannedSeedOccurrence,
    slot: usize,
    glyph: SeedGlyph,
}

impl<'a> Neighbor<'a> {
    fn from_row(slot: usize, row: &'a PlannedSeedOccurrence) -> Option<Self> {
        let glyph = match (row.source, row.pitch) {
            (Some(source), Some(_)) if row.interval.is_empty() => SeedGlyph::Grace { source },
            (Some(_), Some(_)) => SeedGlyph::Pitched,
            (None, None) => SeedGlyph::Rest,
            _ => return None,
        };
        Some(Self { row, slot, glyph })
    }
}

pub(super) struct EarlyRestNeighbors<'a> {
    seed: &'a MidiSeedRhythmicCourses,
    by_staff: BTreeMap<u8, Vec<Neighbor<'a>>>,
}

impl<'a> EarlyRestNeighbors<'a> {
    /// MuseScore's alignment can reach rests outside the role's flanks, but
    /// never across a measure. Keep all seed voices and both seed staves until
    /// the eventual staff, track and interruption points have been proved.
    pub(super) fn report_alignment_input(
        &self,
        group: &PlannedRole,
        report: &mut String,
    ) -> BTreeSet<usize> {
        let mut targets_by_measure = BTreeMap::<usize, BTreeSet<i64>>::new();
        for &[_, slot, _] in group.pause_slots() {
            let tick = self.seed.planned[slot].interval.start;
            if let Some(measure) = self.seed.metric.ordinal_at(tick) {
                targets_by_measure.entry(measure).or_default().insert(tick);
            }
        }
        let measures = targets_by_measure.keys().copied().collect();
        for (measure, target_ticks) in targets_by_measure {
            let Some(bar) = self.seed.metric.measure(measure) else {
                continue;
            };
            let mut seed_rests = Vec::new();
            for (&staff, neighbors) in &self.by_staff {
                let start = neighbors.partition_point(|item| item.row.interval.start < bar.start);
                let end = neighbors.partition_point(|item| item.row.interval.start < bar.end);
                for neighbor in &neighbors[start..end] {
                    if matches!(neighbor.glyph, SeedGlyph::Rest) {
                        let row = neighbor.row;
                        seed_rests.push((
                            staff,
                            row.source_voice.unwrap_or(usize::from(staff)),
                            row.interval.start,
                            row.interval.end,
                        ));
                    }
                }
            }
            seed_rests.sort_unstable();
            let staff = group.staff_number();
            let _ = writeln!(
                report,
                "WrittenRestAlignmentInput: staff={staff}; measure={}; target_ticks={target_ticks:?}; seed_rests={seed_rests:?}; native_binding=unresolved",
                measure + 1,
            );
        }
        measures
    }

    /// The first seed is still written. The native import may assign its
    /// tracks differently and add ChordRest segments.
    pub(super) fn report_selected_seed_input(
        &self,
        measures: &BTreeSet<usize>,
        selected_voices: &BTreeMap<usize, usize>,
        opening_moves: &BTreeSet<usize>,
        report: &mut String,
    ) {
        let written_voice = |staff, neighbor: &Neighbor<'_>| {
            selected_voices
                .get(&neighbor.slot)
                .copied()
                .or(neighbor.row.source_voice)
                .unwrap_or(usize::from(staff))
        };
        let part_voices: BTreeSet<_> = self.by_staff.iter().flat_map(|(&staff, notes)| {
            notes.iter().map(move |note| (staff, written_voice(staff, note)))
        }).collect();
        let _ = writeln!(
            report,
            "WrittenRestSelectedSeedPart: staff_voices={part_voices:?}; native_tracks=unresolved",
        );
        for &measure in measures {
            let Some(bar) = self.seed.metric.measure(measure) else {
                continue;
            };
            let mut rows = Vec::new();
            let mut transfers = Vec::new();
            for (&staff, notes) in &self.by_staff {
                let start = notes.partition_point(|item| item.row.interval.start < bar.start);
                let end = notes.partition_point(|item| item.row.interval.start < bar.end);
                for note in &notes[start..end] {
                    let row = note.row;
                    let voice = written_voice(staff, note);
                    rows.push((
                        row.interval.start,
                        staff,
                        voice,
                        row.interval.end,
                        row.source,
                        row.chord,
                    ));
                    if opening_moves.contains(&note.slot) {
                        transfers.push((row.interval.start, voice, row.interval.end, row.source));
                    }
                }
            }
            rows.sort_unstable();
            let _ = writeln!(
                report,
                "WrittenRestSelectedSeedMeasure: measure={}; order=onset; fields=tick,staff,voice,end,source,chord; rows={rows:?}",
                measure + 1,
            );
            transfers.sort_unstable();
            let _ = writeln!(
                report,
                "WrittenRestOpeningStaffTransferInput: measure={}; from_staff=1; to_staff=2; fields=tick,voice,end,source; predicted={transfers:?}; native_binding=unresolved",
                measure + 1,
            );
        }
    }

    pub(super) fn gap(&self, group: &PlannedRole) -> NativeGeometryGap {
        let Some(neighbors) = self.by_staff.get(&group.staff_number()) else {
            return NativeGeometryGap::NativeEngravingUnbound;
        };

        for &[_, pause_slot, _] in group.pause_slots() {
            let pause = &self.seed.planned[pause_slot].interval;
            let start = neighbors.partition_point(|item| item.row.interval.start < pause.start);
            let end = neighbors.partition_point(|item| item.row.interval.start < pause.end);
            for neighbor in &neighbors[start..end] {
                if let SeedGlyph::Grace { source } = neighbor.glyph {
                    // The writer emits a zero-duration pitched source as a
                    // grace note. On the same staff during the pause it needs
                    // a native-neighbor witness we do not yet have.
                    return NativeGeometryGap::UnmeasuredGrace { source };
                }
            }
        }

        NativeGeometryGap::NativeEngravingUnbound
    }

    pub(super) fn bind(seed: &'a MidiSeedRhythmicCourses) -> Self {
        let staff_by_course: BTreeMap<_, _> = seed
            .courses
            .iter()
            .map(|course| (course.creation, course.staff))
            .collect();
        let mut by_staff = BTreeMap::<u8, Vec<Neighbor<'_>>>::new();
        for (slot, row) in seed.planned.iter().enumerate() {
            if let (Some(&staff), Some(neighbor)) =
                (staff_by_course.get(&row.course), Neighbor::from_row(slot, row))
            {
                by_staff.entry(staff).or_default().push(neighbor);
            }
        }
        for neighbors in by_staff.values_mut() {
            neighbors.sort_by_key(|item| item.row.interval.start);
        }
        Self { seed, by_staff }
    }
}
