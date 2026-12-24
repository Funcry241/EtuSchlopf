use super::{
    MidiKeySignature, MidiSeedRhythmicCourses, bound_duration, chromatic_spelling, interior_rest_role,
    written_seed_pitch,
};
use crate::model::key_spelling;
use crate::pipeline::{SeedOpeningTonality, seed_opening_tonality};
use anyhow::{Context, Result, ensure};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::ops::Range;
use std::sync::Arc;

type SeedPitch = (&'static str, i32, i32);
pub(crate) type SeedDiatonicSpelling = (SeedPitch, SeedPitch);

#[derive(Debug)]
pub(crate) struct SeedDiatonicSpellings(BTreeMap<usize, SeedDiatonicSpelling>);

#[derive(Clone, Debug)]
pub(super) struct ChromaticSpellingOutcome {
    sources: usize,
    groups: usize,
    applied: bool,
}

#[derive(Clone, Copy)]
pub(super) struct SeedPitchPlan<'a> {
    key: Option<MidiKeySignature>,
    chromatic: Option<&'a BTreeMap<usize, SeedPitch>>,
}

impl SeedPitchPlan<'_> {
    pub(super) fn base(key: Option<MidiKeySignature>) -> Self {
        Self { key, chromatic: None }
    }

    pub(super) fn pitch(self, source: Option<usize>, midi: i32) -> SeedPitch {
        source.and_then(|source| self.chromatic?.get(&source).copied())
            .unwrap_or_else(|| written_seed_pitch(midi, self.key))
    }
}

impl MidiSeedRhythmicCourses {
    pub(crate) fn opening_tonality(&self) -> &SeedOpeningTonality {
        &self.opening_tonality
    }

    pub(crate) fn has_early_diatonic_spellings(&self) -> bool {
        self.early_diatonic_spellings.is_some()
    }

    pub(crate) fn shared_early_diatonic_spellings(&self) -> Option<Arc<SeedDiatonicSpellings>> {
        self.early_diatonic_spellings.clone()
    }

    pub(crate) fn early_diatonic_spelling(
        &self,
        source_ordinal: usize,
    ) -> Option<SeedDiatonicSpelling> {
        self.early_diatonic_spellings.as_ref()?.early_diatonic_spelling(source_ordinal)
    }

    /// Valid only after the caller binds the current note to this Seed source.
    pub(crate) fn original_diatonic_pitch_for_written(
        &self,
        source_ordinal: usize,
        written: (&str, i32, i32),
    ) -> Option<SeedPitch> {
        self.early_diatonic_spellings.as_ref()?.original_diatonic_pitch_for_written(source_ordinal, written)
    }

    pub(super) fn finish_opening_emission(
        &mut self,
        reference: String,
        open_fifths: Option<Range<usize>>,
        declared: Option<MidiKeySignature>,
    ) -> Result<String> {
        // The unsealed reference is the writer's actual metrical and written
        // course. In particular, its spelling cannot depend on the result.
        let mut opening =
            seed_opening_tonality(&reference, self.tonal_opening_allowed && declared.is_none());
        let selected = opening.inferred_key();
        let inferred = selected.map(|key| key.0);
        let spelling_key = if let Some((fifths, minor)) = selected {
            Some(MidiKeySignature { fifths: fifths.try_into()?, minor })
        } else {
            declared
        };
        let Some(spelling_key) = spelling_key else {
            self.seal_emission(&reference, SeedPitchPlan::base(declared))?;
            self.opening_tonality = opening;
            return Ok(reference);
        };
        let open_fifths = inferred.map(|_| -> Result<_> {
            let span = open_fifths.context("Seed profile has no open signature slot")?;
            ensure!(reference.get(span.clone()) == Some("0"), "Seed profile signature lost its original slot");
            Ok(span)
        }).transpose()?;
        let diatonic = self
            .sources
            .iter()
            .filter_map(|source| {
                let original = written_seed_pitch(source.midi, declared);
                let target = key_spelling::diatonic_pitch(inferred?, source.midi)?;
                (original != target).then_some((source.source_ordinal, (original, target)))
            })
            .collect::<BTreeMap<_, _>>();

        let base = SeedPitchPlan::base(Some(spelling_key));
        self.validate_occurrences(&reference)?;
        if inferred.is_some() && !self.bound_written_sections.is_empty() {
            bound_duration::verify_written_intervals(
                &reference,
                &self.metric,
                &self.planned,
                &self.bound_written_sections,
                SeedPitchPlan::base(declared),
            )?;
        }
        if !diatonic.is_empty() && !self.presentation_voices.is_empty() {
            ensure!(self.role_geometry_preserved(SeedPitchPlan::base(declared), base)?,
                "Seed tonal spelling changes a previously admitted presentation or interior role");
        }
        let chromatic = chromatic_spelling::planned_spellings(self, spelling_key)?;
        ensure!(chromatic.targets.keys().all(|source| !diatonic.contains_key(source)),
            "Seed chromatic and diatonic spelling conflict at an original source");
        let proposed = SeedPitchPlan { chromatic: Some(&chromatic.targets), ..base };
        // All overlapping geometry dependencies are evaluated on one immutable plan.
        let admitted = chromatic.targets.is_empty() || (self.role_geometry_preserved(base, proposed)?
            && self.opening_staff_transfer_preserved(declared, proposed));
        let spelling = if admitted { proposed } else { base };
        let outcome = (!chromatic.targets.is_empty()).then_some(ChromaticSpellingOutcome {
            sources: chromatic.targets.len(), groups: chromatic.components.len(), applied: admitted,
        });
        if open_fifths.is_none() && spelling.chromatic.is_none_or(BTreeMap::is_empty) {
            self.seal_emission(&reference, base)?;
            self.chromatic_spelling = outcome;
            self.opening_tonality = opening;
            return Ok(reference);
        }
        let changes = self.sources.iter().filter_map(|source| {
            let original = written_seed_pitch(source.midi, declared);
            let target = spelling.pitch(Some(source.source_ordinal), source.midi);
            (original != target).then_some((source.source_ordinal, (original, target)))
        }).collect::<BTreeMap<_, _>>();

        ensure!(changes.values().all(|&(old, new)| spelling_midi(old).is_some()
            && spelling_midi(old) == spelling_midi(new)), "Seed spelling changed a sounding pitch");
        let mut xml = String::with_capacity(reference.len());
        let mut cursor = 0;
        if let Some(span) = open_fifths {
            xml.push_str(&reference[..span.start]);
            xml.push_str(&spelling_key.fifths.to_string());
            cursor = span.end;
        }
        let mut ranges = Vec::with_capacity(self.occurrences.len());
        let mut seen = BTreeSet::new();
        for occurrence in &self.occurrences {
            xml.push_str(
                reference
                    .get(cursor..occurrence.bytes.start)
                    .context("Seed spelling would cross an original occurrence")?,
            );
            let start = xml.len();
            let fragment = reference
                .get(occurrence.bytes.clone())
                .context("Missing original Seed occurrence")?;
            if let Some(source) = occurrence.source
                && let Some(&(original, target)) = changes.get(&source)
            {
                let mut old_pitch = String::new();
                append_reference_pitch(&mut old_pitch, original);
                let mut matches = fragment.match_indices(old_pitch.as_str());
                let (at, _) = matches
                    .next()
                    .context("Seed source lost its original written pitch slot")?;
                ensure!(
                    matches.next().is_none(),
                    "Seed source has multiple written pitch slots"
                );
                xml.push_str(&fragment[..at]);
                append_profiled_pitch(&mut xml, target);
                xml.push_str(&fragment[at + old_pitch.len()..]);
                seen.insert(source);
            } else {
                xml.push_str(fragment);
            }
            ranges.push(start..xml.len());
            cursor = occurrence.bytes.end;
        }
        xml.push_str(&reference[cursor..]);
        ensure!(
            seen.iter().eq(changes.keys()),
            "Seed spelling lost an original source"
        );

        for (occurrence, range) in self.occurrences.iter_mut().zip(ranges) {
            occurrence.bytes = range;
        }
        self.seal_emission(&xml, spelling)?;
        self.chromatic_spelling = outcome;
        opening.record_diatonic_emission(!diatonic.is_empty());
        self.early_diatonic_spellings = (!diatonic.is_empty()).then(|| Arc::new(SeedDiatonicSpellings(diatonic)));
        self.opening_tonality = opening;
        Ok(xml)
    }

    pub(super) fn append_chromatic_spelling_report(&self, report: &mut String) {
        if let Some(outcome) = &self.chromatic_spelling {
            let _ = writeln!(report,
                "K2aSeedSpelling: sources={}; groups={}; applied={}; disposition={}",
                outcome.sources, outcome.groups, if outcome.applied { outcome.sources } else { 0 },
                if outcome.applied { "admitted" } else { "unproved_role_geometry" });
        }
    }

    fn replay_geometry(&self, spelling:SeedPitchPlan<'_>)
        -> Result<(Vec<interior_rest_role::PlannedRole>,BTreeMap<usize,usize>)> {
        let baseline=interior_rest_role::admitted_presentation(self,spelling,&mut String::new())?;
        if baseline.1==self.presentation_voices {return Ok(baseline)}
        // Recreate the unexpanded presentation and require the very same
        // notes, rests, slots and labels after the allocation is run again.
        let mut input=self.clone();
        input.presentation_voices.clear();
        input.planned=self.planned.iter().enumerate().filter(|(i,row)|
            !(row.independent && row.source.is_none() && row.source_voice.is_none()
                && self.presentation_voices.contains_key(i))).map(|(_,r)|r.clone()).collect();
        let (mut roles,mut labels)=interior_rest_role::admitted_presentation(&input,spelling,&mut String::new())?;
        if super::independent_lines::complete(&mut input,&mut labels,&mut roles).is_some()
            && input.planned==self.planned && labels==self.presentation_voices {
            return Ok((roles,labels))
        }
        Ok(baseline)
    }

    fn role_geometry_preserved(
        &self,
        reference: SeedPitchPlan<'_>,
        proposed: SeedPitchPlan<'_>,
    ) -> Result<bool> {
        let (before, reference_voices) = self.replay_geometry(reference)?;
        let (after, final_voices) = self.replay_geometry(proposed)?;
        Ok(reference_voices == self.presentation_voices && final_voices == reference_voices
            && before.len() == after.len()
                && before.iter().zip(&after).all(|(original, final_role)| {
                    original.staff_number() == final_role.staff_number()
                        && original.member_slots() == final_role.member_slots()
                        && original.pause_slots() == final_role.pause_slots()
                }))
    }

    fn opening_staff_transfer_preserved(
        &self,
        declared: Option<MidiKeySignature>,
        proposed: SeedPitchPlan<'_>,
    ) -> bool {
        // The arrangement reads original geometry for previously adopted diatonic spellings.
        !self.preserve_attacks || self.source_voices
            || interior_rest_role::opening_staff_transfers(self, SeedPitchPlan::base(declared), &self.presentation_voices)
                == interior_rest_role::opening_staff_transfers(self, SeedPitchPlan { key: declared, ..proposed }, &self.presentation_voices)
    }
}

impl SeedDiatonicSpellings {
    pub(crate) fn early_diatonic_spelling(&self, source_ordinal: usize) -> Option<SeedDiatonicSpelling> {
        self.0.get(&source_ordinal).copied()
    }

    /// Valid only after the caller binds the current note to this Seed source.
    pub(crate) fn original_diatonic_pitch_for_written(
        &self,
        source_ordinal: usize,
        written: (&str, i32, i32),
    ) -> Option<SeedPitch> {
        let (original, target) = self.early_diatonic_spelling(source_ordinal)?;
        if written != target || original == target {
            return None;
        }
        let written_midi = spelling_midi(written)?;
        (spelling_midi(original)? == written_midi).then_some(original)
    }
}

pub(super) fn spelling_midi((step, alter, octave): (&str, i32, i32)) -> Option<i32> {
    octave
        .checked_add(1)?
        .checked_mul(12)?
        .checked_add(key_spelling::natural_pitch_class(step)?)?
        .checked_add(alter)
}

pub(super) fn append_reference_pitch(xml: &mut String, (step, alter, octave): SeedPitch) {
    xml.push_str("        <pitch>\n");
    xml.push_str(&format!("          <step>{step}</step>\n"));
    if alter != 0 {
        xml.push_str(&format!("          <alter>{alter}</alter>\n"));
    }
    xml.push_str(&format!("          <octave>{octave}</octave>\n"));
    xml.push_str("        </pitch>\n");
}

fn append_profiled_pitch(xml: &mut String, (step, alter, octave): SeedPitch) {
    xml.push_str(&format!("        <pitch><step>{step}</step>"));
    if alter != 0 {
        xml.push_str(&format!("<alter>{alter}</alter>"));
    }
    xml.push_str(&format!("<octave>{octave}</octave></pitch>\n"));
}
