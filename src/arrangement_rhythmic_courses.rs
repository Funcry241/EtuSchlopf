use super::*;
#[path = "owned_rhythmic_continuation.rs"]
pub(crate) mod continuation;
#[path = "owned_native_rest_scope.rs"]
mod native_rest_scope;
use crate::midi_seed::{MidiSeedRhythmicCourses, RhythmicCreationIdentity, SeedArrangementCourse, SeedCoursePresentation};
use anyhow::{anyhow, ensure, Context, Result};
use std::ops::Range;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone)]
pub(super) struct CourseOccurrence {
    creation: RhythmicCreationIdentity,
    parent: Option<RhythmicCreationIdentity>,
    root: RhythmicCreationIdentity,
    course: RhythmicCreationIdentity,
    interval: Range<i64>,
    source: Option<usize>,
    note: String,
    restified: bool,
    restaffed: bool,
    written_staff_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CreationEdge {
    parent: Option<RhythmicCreationIdentity>,
    root: RhythmicCreationIdentity,
    course: RhythmicCreationIdentity,
    source: Option<usize>,
    interval: Range<i64>,
}

impl CreationEdge {
    pub(super) fn is_received_root(&self) -> bool {
        self.parent.is_none()
    }
}

impl CourseOccurrence {
    fn is_grace(&self) -> bool {
        self.source.is_some() && self.interval.start == self.interval.end
            && self.note.contains("<grace") && !self.note.contains("<duration>")
    }

    fn edge(&self) -> CreationEdge {
        CreationEdge {
            parent: self.parent, root: self.root, course: self.course,
            source: self.source, interval: self.interval.clone(),
        }
    }
}

/// The successful proof belongs to one immutable object. A clone is a
/// possible successor, so it starts without that proof.
#[derive(Default)]
struct ValidatedMemo(AtomicBool);

impl Clone for ValidatedMemo {
    fn clone(&self) -> Self { Self::default() }
}

impl ValidatedMemo {
    fn is_proved(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    fn record_proof(&self) {
        // This flag publishes no other writes. Concurrent misses on the same
        // immutable object can independently prove the same proposition.
        self.0.store(true, Ordering::Relaxed);
    }
}

/// Exact custody at the initial arrangement boundary. It supplies no authority
/// for a different later document and no canonical pitched-source role.
#[derive(Clone)]
pub(crate) struct ArrangementRhythmicCourses {
    pub(super) interior_roles: Vec<crate::midi_seed::interior_rest_role::BoundInteriorRole>,
    pub(super) boundary_rests: Vec<crate::midi_seed::boundary_rest_role::BoundBoundaryRest>,
    frozen_native_scope_available: bool,
    pub(super) local_voice_rests: Vec<crate::midi_seed::local_voice_rest::BoundLocalVoiceRest>,
    coverage: Vec<SeedArrangementCourse>,
    roots: BTreeMap<RhythmicCreationIdentity, CourseOccurrence>,
    history: BTreeMap<RhythmicCreationIdentity, CreationEdge>,
    occurrences: Vec<CourseOccurrence>,
    snapshot: String,
    validated: ValidatedMemo,
}

impl std::fmt::Debug for ArrangementRhythmicCourses {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ArrangementRhythmicCourses")
            .field("coverage", &self.coverage)
            .field("roots", &self.roots)
            .field("history", &self.history)
            .field("occurrences", &self.occurrences)
            .field("snapshot", &self.snapshot)
            .finish()
    }
}

pub(super) struct CourseMeasure {
    pub(super) written_values: bool,
    coverage: Vec<SeedArrangementCourse>,
    history: BTreeMap<RhythmicCreationIdentity, CreationEdge>,
    incoming: Vec<CourseOccurrence>,
    outgoing: Vec<CourseOccurrence>,
    offset: i64,
    duration: i64,
}

impl ArrangementRhythmicCourses {
    fn lose_frozen_native_scope(&mut self) {
        self.frozen_native_scope_available = false;
    }

    #[cfg(test)]
    pub(crate) fn same_origins_as(&self, other: &Self) -> bool {
        self.history == other.history
            && self.coverage.len() == other.coverage.len()
            && self.coverage.iter().zip(&other.coverage).all(|(a, b)|
                a.creation == b.creation && a.staff == b.staff && a.presentation == b.presentation && a.coverage == b.coverage)
            && self.occurrences.len() == other.occurrences.len()
            && self.occurrences.iter().zip(&other.occurrences).all(|(a, b)| a.creation == b.creation && a.edge() == b.edge())
    }

    pub(crate) fn continue_representation(&self, xml: &str,
        transport: &crate::arrangement::representation_transport::RhythmicRepresentationTransport) -> Result<Self> {
        let input = collect_raw_notes(&self.snapshot);
        let ranges = input.iter().map(|note| note.start..note.end).collect::<Vec<_>>();
        let carried = transport.carry(&self.snapshot, xml, ranges.clone())?;
        let output = collect_raw_notes(xml);
        ensure!(output.len() == self.occurrences.len(), "Representation lost or added an occurrence");
        let mut next = self.clone();
        for (((occurrence, original), destination), note) in next.occurrences.iter_mut()
            .zip(input).zip(carried).zip(output) {
            ensure!(destination == (note.start..note.end), "Owner transport does not identify the physical occurrence");
            let before = without_beams(&original.text);
            let after = without_beams(&note.text);
            ensure!(before == after || transport.permits_plain_stem_change()
                && before.matches("<stem>").count() == 1 && after.matches("<stem>").count() == 1
                && stem_neutral(&before) == stem_neutral(&after),
                "Representation changed a conserved occurrence obligation");
            occurrence.note = note.text;
        }
        next.snapshot = xml.to_owned();
        next.validate_binding(xml)?;
        if self.frozen_native_scope_available
            && !native_rest_scope::original_journal_preserves_scope(ranges, transport)
        {
            next.lose_frozen_native_scope();
        }
        Ok(next)
    }

    pub(super) fn receive(seed: &MidiSeedRhythmicCourses, xml: &str) -> Result<Self> {
        let inventory = seed.arrangement_inventory(xml)?;
        let coverage = inventory.courses;
        let origins = inventory.occurrences;
        let mut occurrences = Vec::new();
        let raw = collect_raw_notes(xml);
        ensure!(origins.len() == raw.len(), "Incomplete arrangement input inventory");
        for (origin, note) in origins.into_iter().zip(raw) {
            ensure!(xml.get(origin.bytes).map(str::trim) == Some(note.text.as_str()),
                "Seed origin does not identify the received physical note");
            occurrences.push(CourseOccurrence {
                creation: origin.creation, parent: None, root: origin.creation,
                course: origin.course, interval: origin.interval,
                source: origin.source, note: note.text,
                restified: false, restaffed: false, written_staff_only: false,
            });
        }
        let roots = occurrences.iter().map(|o| (o.creation, o.clone())).collect();
        let history = occurrences.iter().map(|o| (o.creation, o.edge())).collect();
        let state = Self {
            frozen_native_scope_available: !seed.interior_roles.is_empty(),
            interior_roles: seed.interior_roles.clone(), boundary_rests: seed.boundary_rests.clone(),
            local_voice_rests: seed.local_voice_rests.clone(), coverage, roots, history, occurrences, snapshot: xml.to_owned(),
            validated: ValidatedMemo::default(),
        };
        state.validate_binding(xml)?;
        Ok(state)
    }

    pub(super) fn index_measure_occurrences(&self, measures: &mut [ArrangementMeasureInput]) {
        // MusicXML can move its cursor backwards. Append in physical note order.
        for (ordinal, occurrence) in self.occurrences.iter().enumerate() {
            let onset = occurrence.interval.start;
            let index = measures.partition_point(|measure| measure.interval.end <= onset);
            if let Some(measure) = measures.get_mut(index)
                && measure.interval.contains(&onset) {
                measure.occurrences.push(ordinal);
            }
        }
    }

    pub(super) fn indexed_measure(&self, text: &str, input: &ArrangementMeasureInput) -> Result<CourseMeasure> {
        let duration = input.context.expected_duration();
        ensure!(duration > 0, "Unsupported course metric");
        let incoming = input.occurrences.iter().map(|&i| self.occurrences[i].clone()).collect();
        self.measure_from_occurrences(text, input.interval.start, duration, incoming)
    }

    #[cfg(test)]
    fn measure(&self, text: &str, offset: i64, duration: i64) -> Result<CourseMeasure> {
        ensure!(duration > 0, "Unsupported course metric");
        let incoming = self.occurrences.iter().filter(|o| {
            o.interval.start >= offset && o.interval.start < offset + duration
        }).cloned().collect::<Vec<_>>();
        self.measure_from_occurrences(text, offset, duration, incoming)
    }

    fn measure_from_occurrences(&self, text: &str, offset: i64, duration: i64,
        incoming: Vec<CourseOccurrence>) -> Result<CourseMeasure> {
        let measure = CourseMeasure {
            written_values: false,
            coverage: self.coverage.clone(), history: BTreeMap::new(),
            incoming, outgoing: Vec::new(), offset, duration,
        };
        measure.validate_notes(text, &measure.incoming)?;
        ensure!(measure.unrepresented(&measure.incoming)?.is_empty(),
            "Initial arrangement requires complete received coverage");
        Ok(measure)
    }

    pub(super) fn finish(&self, occurrences: Vec<CourseOccurrence>,
        mut history: BTreeMap<RhythmicCreationIdentity, CreationEdge>, xml: &str) -> Result<Self> {
        for (id, edge) in &self.history {
            ensure!(history.get(id).is_none_or(|present| present == edge), "Conflicting creation history");
            history.insert(*id, edge.clone());
        }
        let state = Self {
            frozen_native_scope_available: self.frozen_native_scope_available
                && native_rest_scope::same_native_score_inputs(&self.snapshot, xml),
            interior_roles: self.interior_roles.clone(), boundary_rests: self.boundary_rests.clone(),
            local_voice_rests: self.local_voice_rests.clone(), coverage: self.coverage.clone(), roots: self.roots.clone(),
            history, occurrences, snapshot: xml.to_owned(), validated: ValidatedMemo::default(),
        };
        state.validate_binding(xml)?;
        Ok(state)
    }

    pub(crate) fn written_staff_only_events(
        &self, score: &crate::model::Score,
    ) -> Result<BTreeMap<usize, BTreeSet<usize>>> {
        if !self.occurrences.iter().any(|note| note.written_staff_only) {
            return Ok(BTreeMap::new());
        }
        let [part] = score.parts.as_slice() else { return Err(anyhow!("Expected a piano part")); };
        let mut occurrences = self.occurrences.iter();
        let mut written = BTreeMap::<usize, BTreeSet<usize>>::new();
        for (bar, measure) in part.measures.iter().enumerate() {
            for (ordinal, event) in measure.events.iter().enumerate() {
                let note = occurrences.next().ok_or_else(|| anyhow!("Missing written occurrence"))?;
                if note.written_staff_only {
                    ensure!(event.staff == "2" && event.pitch.as_ref().map(|p| p.midi)
                        == midi_from_note_text(&note.note)
                        && event.duration == note.interval.end - note.interval.start,
                        "Written staff differs from the bound occurrence");
                    written.entry(bar + 1).or_default().insert(ordinal + 1);
                }
            }
        }
        ensure!(occurrences.next().is_none(), "Incomplete written occurrence population");
        Ok(written)
    }

    pub(crate) fn original_opening_pitch_geometry(
        &self,
        xml: &str,
        seed: &MidiSeedRhythmicCourses,
    ) -> Result<BTreeMap<usize, crate::clef_readability_observation::ClefPitchObservation>> {
        let mut positions = BTreeMap::new();
        if !seed.has_early_diatonic_spellings() {
            return Ok(positions);
        }
        self.validate_binding(xml)?;
        let notes = collect_raw_notes(xml);
        ensure!(notes.len() == self.occurrences.len(), "Clef input has incomplete arrangement custody");
        for (note, occurrence) in notes.iter().zip(&self.occurrences) {
            ensure!(note.text == occurrence.note, "Clef input is not the bound arrangement occurrence");
            let Some(source) = occurrence.source.filter(|_| !occurrence.restified) else {
                continue;
            };
            if seed.early_diatonic_spelling(source).is_none() {
                continue;
            }
            let pitch = extract_first_text(&note.text, "pitch").context("Seed-spelled occurrence has no pitch")?;
            let step = extract_first_text(&pitch, "step").context("Seed-spelled occurrence has no step")?;
            let alter = extract_first_text(&pitch, "alter").as_deref().unwrap_or("0").parse()?;
            let octave = extract_first_text(&pitch, "octave").context("Seed-spelled occurrence has no octave")?.parse()?;
            let original = seed.original_diatonic_pitch_for_written(source, (&step, alter, octave))
                .context("Clef input no longer carries its Seed spelling")?;
            let position = crate::clef_readability_observation::observe_written_pitch(original.0, i64::from(original.2))
                .context("Seed source has no original written clef position")?;
            positions.insert(note.start, position);
        }
        Ok(positions)
    }

    pub(crate) fn validate_binding(&self, xml: &str) -> Result<()> {
        ensure!(self.snapshot == xml, "Course custody belongs to another document state");
        if self.validated.is_proved() {
            return Ok(());
        }
        let mut offset = 0;
        let mut context = RhythmContext::default();
        let mut count = 0;
        let mut identities = self.coverage.iter().map(|c| c.creation).collect::<BTreeSet<_>>();
        ensure!(identities.len() == self.coverage.len(), "Duplicate course creation");
        for occurrence in &self.occurrences {
            ensure!(identities.insert(occurrence.creation), "Duplicate physical creation");
            ensure!(self.history.get(&occurrence.creation) == Some(&occurrence.edge()), "Missing actual creation edge");
            let root = self.roots.get(&occurrence.root).ok_or_else(|| anyhow!("Foreign root origin"))?;
            let mut visited = BTreeSet::new();
            let mut id = occurrence.creation;
            loop {
                ensure!(visited.insert(id), "Cyclic creation ancestry");
                let edge = self.history.get(&id).ok_or_else(|| anyhow!("Missing creation ancestor"))?;
                ensure!(edge.root == root.creation && edge.course == root.course && edge.source == root.source,
                    "Creation ancestry changed course or source");
                if let Some(parent) = edge.parent {
                    let ancestor = self.history.get(&parent).ok_or_else(|| anyhow!("Missing parent creation"))?;
                    ensure!(edge.interval.start >= ancestor.interval.start && edge.interval.end <= ancestor.interval.end,
                        "Creation ancestry extended licensed support");
                    id = parent;
                } else {
                    ensure!(id == root.creation && edge.interval == root.interval, "Foreign creation root");
                    break;
                }
            }
            let root_staff = extract_first_i64(&root.note, "staff");
            let final_staff = extract_first_i64(&occurrence.note, "staff");
            let course = self.coverage.iter().find(|c| c.creation == root.course)
                .ok_or_else(|| anyhow!("Missing original course"))?;
            ensure!(course.presentation == SeedCoursePresentation::Primary && root_staff == Some(i64::from(course.staff)),
                "Original presentation is not the issued seed decision");
            ensure!(if occurrence.restaffed { root.source.is_some() && root_staff == Some(1) && final_staff == Some(2) }
                else { final_staff == root_staff }, "Unbound staff transition");
            ensure!(if occurrence.restified { root.source.is_some() && root.note.contains("<pitch>") && occurrence.note.contains("<rest") }
                else { extract_first_text(&occurrence.note, "pitch") == extract_first_text(&root.note, "pitch") },
                "Unbound sounding disposition change");
        }
        // Group once instead of scanning the complete score for every root.
        // Retain physical order within each bucket, including coincident members.
        let mut by_root = BTreeMap::<_, Vec<_>>::new();
        for occurrence in &self.occurrences {
            by_root.entry(occurrence.root).or_default().push(occurrence);
        }
        for root in self.roots.values() {
            let mut fragments = by_root.get(&root.creation).cloned().unwrap_or_default();
            fragments.sort_by_key(|o| (o.interval.start, o.interval.end));
            let mut end = root.interval.start;
            for fragment in fragments {
                ensure!(fragment.interval.start == end && (fragment.interval.end > end
                    || (root.is_grace() && fragment.is_grace())),
                    "Source-origin split lost or duplicated represented support");
                end = fragment.interval.end;
            }
            ensure!(end == root.interval.end, "Source-origin split does not cover its original interval");
        }
        // Range lookup preserves the original half-open onset predicate. Restore
        // physical order before the unchanged note and coverage validators.
        let by_onset = self.occurrences.iter().enumerate()
            .map(|(ordinal, occurrence)| ((occurrence.interval.start, ordinal), occurrence))
            .collect::<BTreeMap<_, _>>();
        let mut measure_boundaries = BTreeSet::from([0]);
        for span in find_measure_spans(xml) {
            let text = &xml[span.start..span.end];
            context = context.update_from_measure(text);
            let duration = context.expected_duration();
            ensure!(duration > 0, "Unsupported course metric");
            let mut incoming = by_onset.range((offset, 0)..(offset + duration, 0))
                .map(|((_, ordinal), occurrence)| (*ordinal, *occurrence)).collect::<Vec<_>>();
            incoming.sort_by_key(|(ordinal, _)| *ordinal);
            let measure = self.measure_from_occurrences(text, offset, duration,
                incoming.into_iter().map(|(_, occurrence)| occurrence.clone()).collect())?;
            count += measure.incoming.len();
            offset += context.expected_duration();
            measure_boundaries.insert(offset);
        }
        ensure!(count == self.occurrences.len(), "Unbound occurrence outside the metric domain");
        ensure!(self.coverage.iter().any(|c| c.coverage == (0..offset))
            && self.coverage.iter().all(|c| {
                !c.coverage.is_empty()
                    && measure_boundaries.contains(&c.coverage.start)
                    && measure_boundaries.contains(&c.coverage.end)
            }),
            "Arrangement implicitly changed the declared lifetime");
        self.validated.record_proof();
        Ok(())
    }
}

fn stem_neutral(note: &str) -> String {
    note.replace("<stem>down</stem>", "<stem>up</stem>")
}

fn without_beams(note: &str) -> String {
    let mut out = String::new();
    let mut cursor = 0;
    while let Some(relative) = note[cursor..].find("<beam") {
        let start = cursor + relative;
        let Some(relative_end) = note[start..].find("</beam>") else { break; };
        out.push_str(&note[cursor..start]);
        cursor = start + relative_end + "</beam>".len();
    }
    out.push_str(&note[cursor..]);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl CourseMeasure {
    pub(super) fn received_source(&self, raw_index: usize, note_text: &str) -> Option<usize> {
        let occurrence = self.incoming.get(raw_index)?;
        if occurrence.note != note_text || occurrence.creation != occurrence.root
            || occurrence.parent.is_some() || occurrence.restified || occurrence.restaffed
        {
            return None;
        }
        occurrence.source
    }

    pub(super) fn binds_distinct_sources(&self, notes: Range<usize>) -> bool {
        self.incoming.get(notes).is_some_and(|occurrences| {
            let mut sources = BTreeSet::new();
            occurrences.iter().all(|note| note.source.is_some_and(|source| sources.insert(source)))
        })
    }

    pub(super) fn binds_received_pitched_roots(&self, notes: Range<usize>) -> bool {
        self.incoming.get(notes).is_some_and(|notes| notes.iter().all(|note| {
            note.creation == note.root && note.parent.is_none() && !note.restified
        }))
    }

    fn validate_notes(&self, text: &str, occurrences: &[CourseOccurrence]) -> Result<()> {
        let raw = collect_raw_notes(text);
        let metas = collect_note_metas(text, &raw);
        ensure!(raw.len() == occurrences.len() && metas.len() == raw.len(),
            "Incomplete physical course continuation");
        for ((note, meta), occurrence) in raw.iter().zip(metas).zip(occurrences) {
            ensure!(note.text == occurrence.note
                && occurrence.interval.start == self.offset + meta.start
                && occurrence.interval.end == self.offset + meta.start + meta.duration,
                "Physical course continuation moved or changed support: expected {:?}, observed {:?}, exact_note={}; {}",
                occurrence.interval, self.offset + meta.start..self.offset + meta.start + meta.duration,
                note.text == occurrence.note,
                crate::audit_only::panic_origin_observation::difference_evidence(&occurrence.note, &note.text));
        }
        Ok(())
    }

    /// Licensed domain minus the complete represented union. Hidden sounding
    /// members, physical rest hosts and source-bound restifications all count.
    /// XML voice labels and visibility never select course membership.
    fn unrepresented(&self, occurrences: &[CourseOccurrence]) -> Result<Vec<Range<i64>>> {
        let mut gaps = Vec::new();
        for course in &self.coverage {
            let lifetime = &course.coverage;
            let begin = lifetime.start.max(self.offset);
            let end = lifetime.end.min(self.offset + self.duration);
            if begin >= end { continue; }
            let mut support = occurrences.iter().filter(|o| o.course == course.creation && !o.is_grace())
                .map(|o| o.interval.clone()).collect::<Vec<_>>();
            support.sort_by_key(|r| (r.start, r.end));
            let mut cursor = begin;
            for interval in support {
                ensure!(interval.start >= begin && interval.end <= end && interval.start < interval.end,
                    "Occurrence extends beyond its declared course support");
                if interval.start > cursor { gaps.push(cursor..interval.start); }
                cursor = cursor.max(interval.end);
            }
            if cursor < end { gaps.push(cursor..end); }
        }
        ensure!(occurrences.iter().all(|o| self.coverage.iter().any(|c| c.creation == o.course)),
            "Foreign course membership");
        Ok(gaps)
    }

    pub(super) fn disposition(
        &mut self, index: usize, note: &str, action: ArrangementMaterialDispositionKind,
        projected_staff: u8, moved: bool, written_staff_only: bool,
    ) -> Result<()> {
        let occurrence = self.incoming.get_mut(index).ok_or_else(|| anyhow!("Missing owner origin"))?;
        let old_staff = extract_first_i64(&occurrence.note, "staff").unwrap_or(0);
        ensure!(note.contains("<chord") == occurrence.note.contains("<chord"),
            "Disposition changed physical host membership");
        ensure!(extract_first_i64(note, "duration") == Some(occurrence.interval.end - occurrence.interval.start)
            || (occurrence.is_grace() && note.contains("<grace") && !note.contains("<duration>")),
            "Disposition changed licensed support");
        ensure!(extract_first_i64(note, "staff") == Some(i64::from(projected_staff)),
            "Staff transition does not match the physical action");
        if moved {
            ensure!(occurrence.source.is_some() && old_staff == 1 && projected_staff == 2,
                "Staff transition lacks source-bound owner action");
            occurrence.restaffed = true;
            occurrence.written_staff_only = written_staff_only;
        } else {
            ensure!(old_staff == i64::from(projected_staff), "Implicit course staff transition");
        }
        if action == ArrangementMaterialDispositionKind::RestifiedPitched {
            ensure!(occurrence.source.is_some() && occurrence.note.contains("<pitch>")
                && !occurrence.note.contains("<chord") && note.contains("<rest"),
                "Restification lacks source-bound pitched origin");
            occurrence.parent = Some(occurrence.creation);
            occurrence.creation = RhythmicCreationIdentity::arrangement_fragment(&ArrangementRhythmicMint { _sealed: () })?;
            occurrence.restified = true;
        } else {
            ensure!(extract_first_text(&occurrence.note, "pitch") == extract_first_text(note, "pitch"),
                "Unlicensed disposition change");
        }
        occurrence.note = note.to_owned();
        if occurrence.parent.is_some() { self.history.insert(occurrence.creation, occurrence.edge()); }
        Ok(())
    }

    pub(super) fn normalized(&mut self, index: usize, replacement: &str) -> Result<Vec<CourseOccurrence>> {
        let origin = self.incoming.get(index).ok_or_else(|| anyhow!("Missing normalization origin"))?;
        let parts = collect_raw_notes(replacement);
        ensure!(!parts.is_empty(), "Normalization removed an obligation");
        ensure!(parts.len() == 1 || (!origin.note.contains("<tie") && !origin.note.contains("<grace")
            && !origin.note.contains("<notations")), "Existing ties/notations require their own continuation owner");
        ensure!(parts.iter().map(|n| extract_first_i64(&n.text, "duration").unwrap_or(0)).sum::<i64>()
            == origin.interval.end - origin.interval.start, "Normalization partition changed support");
        let mut cursor = origin.interval.start;
        let mut fragments = Vec::new();
        for (ordinal, note) in parts.iter().enumerate() {
            let duration = extract_first_i64(&note.text, "duration").unwrap_or(0);
            ensure!((duration > 0 || (origin.is_grace() && note.text.contains("<grace")
                && !note.text.contains("<duration>"))) && cursor + duration <= origin.interval.end,
                "Split extends source-bound support");
            ensure!(extract_first_i64(&note.text, "staff") == extract_first_i64(&origin.note, "staff")
                && extract_first_text(&note.text, "pitch") == extract_first_text(&origin.note, "pitch")
                && extract_first_text(&note.text, "voice") == extract_first_text(&origin.note, "voice")
                && note.text.contains("<chord") == origin.note.contains("<chord")
                && is_note_block_visible(&note.text) == is_note_block_visible(&origin.note),
                "Normalization changed disposition or staff without an owner action");
            let mut fragment = origin.clone();
            if parts.len() > 1 {
                fragment.parent = Some(origin.creation);
                fragment.creation = RhythmicCreationIdentity::arrangement_fragment(&ArrangementRhythmicMint { _sealed: () })?;
            }
            fragment.interval = cursor..cursor + duration;
            fragment.note = note.text.clone();
            if parts.len() > 1 && fragment.note.contains("<pitch>") {
                ensure!(fragment.note.contains("<tie type=\"start\"/>") == (ordinal + 1 < parts.len())
                    && fragment.note.contains("<tie type=\"stop\"/>") == (ordinal > 0)
                    && fragment.note.contains("<tied type=\"start\"/>") == (ordinal + 1 < parts.len())
                    && fragment.note.contains("<tied type=\"stop\"/>") == (ordinal > 0),
                    "Split changed source attack or tie continuity");
            }
            cursor += duration;
            self.history.insert(fragment.creation, fragment.edge());
            fragments.push(fragment);
        }
        ensure!(cursor == origin.interval.end, "Normalization lost course support");
        Ok(fragments)
    }

    pub(super) fn push_normalized(&mut self, index: usize, replacement: &str) -> Result<()> {
        let fragments = self.normalized(index, replacement)?;
        self.outgoing.extend(fragments);
        Ok(())
    }

    pub(super) fn cohort_support(&self, first: usize, end: usize, parts: &[i64]) -> Result<()> {
        let host = self.incoming.get(first).ok_or_else(|| anyhow!("Missing chord host origin"))?;
        ensure!(end > first && end <= self.incoming.len() && !parts.is_empty()
            && parts.iter().all(|d| *d > 0)
            && parts.iter().sum::<i64>() == host.interval.end - host.interval.start,
            "Unsupported chord host partition");
        for (ordinal, occurrence) in self.incoming[first..end].iter().enumerate() {
            ensure!(occurrence.interval == host.interval && !occurrence.note.contains("<grace")
                && !occurrence.note.contains("<tie")
                && !occurrence.note.contains("<notations")
                && occurrence.note.contains("<chord") == (ordinal > 0),
                "Cohort requires independently proven support and existing-tie continuation");
        }
        Ok(())
    }

    pub(super) fn cohort_normalized(&mut self, first: usize, replacements: &[String]) -> Result<()> {
        let fragments = replacements.iter().enumerate().map(|(member, text)| {
            self.normalized(first + member, text)
        }).collect::<Result<Vec<_>>>()?;
        let count = fragments.first().ok_or_else(|| anyhow!("Empty cohort"))?.len();
        ensure!(fragments.iter().all(|v| v.len() == count), "Incomplete cohort partition");
        for ordinal in 0..count {
            for member in &fragments { self.outgoing.push(member[ordinal].clone()); }
        }
        Ok(())
    }

    pub(super) fn complete(&mut self, text: &str) -> Result<()> {
        self.validate_notes(text, &self.outgoing)?;
        ensure!(self.unrepresented(&self.outgoing)?.is_empty(), "Ledger lost licensed coverage");
        Ok(())
    }

    pub(super) fn take(self) -> (Vec<CourseOccurrence>, BTreeMap<RhythmicCreationIdentity, CreationEdge>) {
        (self.outgoing, self.history)
    }
}

#[cfg(test)]
#[path = "../tests/unit/arrangement_rhythmic_course_continuation.rs"]
mod tests;

#[cfg(test)]
pub(super) type SourceOriginSupportRow = (usize, RhythmicCreationIdentity, RhythmicCreationIdentity, i64, i64);

#[cfg(test)]
impl ArrangementRhythmicCourses {
    pub(super) fn source_origin_support_rows(&self) -> Vec<SourceOriginSupportRow> {
        self.occurrences.iter().filter_map(|o| o.source.map(|s| (s, o.root, o.course, o.interval.start, o.interval.end))).collect()
    }
}

#[cfg(test)]
#[path = "../tests/unit/indexed_rhythmic_custody_validation.rs"]
mod indexed_validation_tests;
