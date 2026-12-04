use super::{
    MidiKeySignature, MidiSeedRhythmicCourses, bound_duration, interior_rest_role,
    written_seed_pitch,
};
use crate::model::key_spelling;
use crate::pipeline::{SeedOpeningTonality, seed_opening_tonality};
use anyhow::{Context, Result, ensure};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::sync::Arc;

type SeedPitch = (&'static str, i32, i32);
pub(crate) type SeedDiatonicSpelling = (SeedPitch, SeedPitch);

#[derive(Debug)]
pub(crate) struct SeedDiatonicSpellings(BTreeMap<usize, SeedDiatonicSpelling>);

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
        let Some(fifths) = opening.inferred_fifths() else {
            self.seal_emission(&reference, declared)?;
            self.opening_tonality = opening;
            return Ok(reference);
        };
        let open_fifths = open_fifths.context("Seed profile has no open signature slot")?;
        ensure!(
            reference.get(open_fifths.clone()) == Some("0"),
            "Seed profile signature lost its original slot"
        );

        let spellings = self
            .sources
            .iter()
            .filter_map(|source| {
                let original = written_seed_pitch(source.midi, declared);
                let target = key_spelling::diatonic_pitch(fifths, source.midi)?;
                (original != target).then_some((source.source_ordinal, (original, target)))
            })
            .collect::<BTreeMap<_, _>>();

        // The written-interval verifier uses only the fifths for target pitch
        // spelling. This parameter is not a MIDI declaration or an XML mode.
        let spelling_key = MidiKeySignature {
            fifths: fifths.try_into()?,
            minor: false,
        };
        if !self.bound_written_sections.is_empty() {
            bound_duration::verify_written_intervals(
                &reference,
                &self.metric,
                &self.planned,
                &self.bound_written_sections,
                declared,
            )?;
        }
        if !spellings.is_empty() && !self.presentation_voices.is_empty() {
            self.verify_opening_role_geometry(declared, spelling_key)?;
        }

        let mut xml = String::with_capacity(reference.len());
        xml.push_str(&reference[..open_fifths.start]);
        xml.push_str(&fifths.to_string());
        let mut cursor = open_fifths.end;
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
                && let Some(&(original, target)) = spellings.get(&source)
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
            seen.iter().eq(spellings.keys()),
            "Seed diatonic spelling lost an original source"
        );

        for (occurrence, range) in self.occurrences.iter_mut().zip(ranges) {
            occurrence.bytes = range;
        }
        self.seal_emission(&xml, Some(spelling_key))?;
        opening.record_diatonic_emission(!spellings.is_empty());
        self.early_diatonic_spellings = (!spellings.is_empty()).then(|| Arc::new(SeedDiatonicSpellings(spellings)));
        self.opening_tonality = opening;
        Ok(xml)
    }

    fn verify_opening_role_geometry(
        &self,
        declared: Option<MidiKeySignature>,
        spelling_key: MidiKeySignature,
    ) -> Result<()> {
        let (before, reference_voices) =
            interior_rest_role::admitted_presentation(self, declared, &mut String::new())?;
        let (after, final_voices) = interior_rest_role::admitted_presentation(
            self,
            Some(spelling_key),
            &mut String::new(),
        )?;
        ensure!(
            reference_voices == self.presentation_voices && final_voices == reference_voices,
            "Seed tonal spelling changes a previously admitted presentation"
        );
        ensure!(
            before.len() == after.len()
                && before.iter().zip(&after).all(|(original, final_role)| {
                    original.staff_number() == final_role.staff_number()
                        && original.member_slots() == final_role.member_slots()
                        && original.pause_slots() == final_role.pause_slots()
                }),
            "Seed tonal spelling changes a previously admitted interior role"
        );
        Ok(())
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

fn spelling_midi((step, alter, octave): (&str, i32, i32)) -> Option<i32> {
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
