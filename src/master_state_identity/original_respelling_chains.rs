//! Immutable original course evidence for the single #59 -> #60 invocation.
//! No identity, spelling decision, receipt or writer capability is minted here.
use super::*;
use crate::arrangement::OwnedRhythmicContinuation;
use std::ops::Range;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub(crate) struct OriginalFunctionalRespellingChains {
    received: Result<Arc<OwnedRhythmicContinuation>, String>,
    epoch: OriginalChainEpoch,
    trace: Option<Arc<Mutex<OriginalRespellingTrace>>>,
}

#[derive(Default)]
struct OriginalRespellingTrace {
    components: Vec<Vec<(Range<usize>, String)>>,
    families: Option<Vec<OriginalRespellingFamilyRow>>,
    keyed_sha256: Option<String>,
    veto: Option<&'static str>,
}

type OriginalRespellingFamilyRow = ((usize, usize), &'static str, [String; 2]);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OriginalChainEpoch { Received, FinalChord, MasterExport }

impl std::fmt::Debug for OriginalFunctionalRespellingChains {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("OriginalFunctionalRespellingChains")
            .field("original_binding", &self.received.is_ok()).field("epoch", &self.epoch).finish()
    }
}

impl OriginalFunctionalRespellingChains {
    pub(crate) fn received(received: Result<Arc<OwnedRhythmicContinuation>, String>) -> Self {
        Self { received, epoch: OriginalChainEpoch::Received, trace: None }
    }

    /// Binding readback of the supplied Master snapshot, including already
    /// encoded complete pitched fragments. It grants no spelling authority.
    pub(crate) fn spelling_master_occurrences(&self, xml: &str)
        -> anyhow::Result<Vec<(usize, Range<usize>)>> {
        self.received.as_ref().map_err(|error| anyhow::anyhow!("{error}"))?
            .spelling_master_occurrences(xml)
    }

    pub(crate) fn enable_original_respelling_trace(&mut self) {
        self.trace = Some(Arc::new(Mutex::new(OriginalRespellingTrace::default())));
    }

    /// The #60 owner observes only note edits that actually changed its exact output.
    pub(crate) fn observe_original_respelling_families(
        &self, keyed_sha256: Option<String>, rows: Vec<OriginalRespellingFamilyRow>,
    ) {
        if let Some(mut trace) = self.trace.as_ref().and_then(|trace| trace.lock().ok()) {
            trace.families = Some(rows);
            trace.keyed_sha256 = keyed_sha256;
        }
    }

    pub(crate) fn observe_original_respelling_veto(&self, reason: &'static str) {
        if let Some(mut trace) = self.trace.as_ref().and_then(|trace| trace.lock().ok()) {
            trace.veto = Some(reason);
        }
    }

    pub(crate) fn adopted_original_respelling_evidence(
        &self, before: &str, render_bound: bool,
        fifths: Option<&ExactTransformationReceipt>, respelling: Option<&ExactTransformationReceipt>,
    ) -> String {
        use std::collections::{BTreeMap, BTreeSet};
        use std::fmt::Write;
        let before_sha = crate::sha256::hex(before.as_bytes());
        let mut out = String::new();
        if !render_bound {
            let _ = writeln!(out, "U0Stage\tmaster_59\tnot_applicable\t{before_sha}\t{before_sha}\tno_bound_render");
            let _ = writeln!(out, "U0Stage\tmaster_60\tnot_applicable\t{before_sha}\t{before_sha}\tno_bound_render");
            return out;
        }
        let adopted_fifths = fifths.and_then(|receipt| receipt.realize_post_document(before));
        if fifths.is_some() && adopted_fifths.is_none() {
            let _ = writeln!(out, "U0Stage\tmaster_59\tunknown\t{before_sha}\t?\treceipt_readback_failed");
            let _ = writeln!(out, "U0Stage\tmaster_60\tunknown\t?\t?\tmissing_master_59_readback");
            return out;
        }
        let before_respelling = adopted_fifths.as_deref().unwrap_or(before);
        let before_respelling_sha = adopted_fifths.as_ref().map_or_else(|| before_sha.clone(),
            |xml| crate::sha256::hex(xml.as_bytes()));
        let fifths_verdict = if fifths.is_some() { "adopted" } else { "evaluated_noop" };
        let _ = writeln!(out, "U0Stage\tmaster_59\t{fifths_verdict}\t{before_sha}\t{before_respelling_sha}");
        let trace = self.trace.as_ref().and_then(|trace| trace.lock().ok());
        let families = trace.as_ref().and_then(|trace| trace.families.as_ref());
        let Some(receipt) = respelling else {
            let (status, reason) = if let Some(reason) = trace.as_ref().and_then(|trace| trace.veto) {
                ("vetoed", reason)
            } else if families.is_some_and(Vec::is_empty) {
                ("evaluated_noop", "no_effective_exact_edit")
            } else {
                ("unknown", "evaluation_evidence_missing")
            };
            let _ = writeln!(out, "U0Stage\tmaster_60\t{status}\t{before_respelling_sha}\t{before_respelling_sha}\t{reason}");
            return out;
        };
        let Some(after_respelling) = receipt.realize_post_document(before_respelling)
            .filter(|_| receipt.minted_by::<crate::pipeline::FunctionalRespellingExactMint>()) else {
            let _ = writeln!(out, "U0Stage\tmaster_60\tunknown\t{before_respelling_sha}\t?\treceipt_readback_failed");
            return out;
        };
        let after_sha = crate::sha256::hex(after_respelling.as_bytes());
        let _ = writeln!(out, "U0Stage\tmaster_60\tadopted\t{before_respelling_sha}\t{after_sha}");
        let (Some(trace), Some(families)) = (trace.as_ref(), families) else {
            out.push_str("U0Master60Families\tunknown\tfamily_evidence_missing\n");
            return out;
        };
        let by_range = families.iter().map(|(range, family, pitch)| (*range, (*family, pitch)))
            .collect::<BTreeMap<_, _>>();
        let known_ranges = trace.components.iter().flatten().map(|(range, _)| (range.start, range.end))
            .collect::<BTreeSet<_>>();
        if by_range.len() != families.len() || !by_range.keys().all(|range| known_ranges.contains(range)) {
            out.push_str("U0Master60Families\tunknown\tinconsistent_original_ranges\n");
            return out;
        }
        let mut counts = BTreeMap::<_, usize>::new();
        for &(family, _) in by_range.values() { *counts.entry(family).or_default() += 1; }
        if let Some(keyed_sha256) = trace.keyed_sha256.as_deref() {
            let _ = writeln!(out, "U0Master60FragmentScope\t{keyed_sha256}");
        }
        let _ = writeln!(out, "U0Master60Families\tadopted\t{}", by_range.len());
        for (family, count) in counts { let _ = writeln!(out, "U0Master60Family\t{family}\t{count}"); }
        out.push_str("U0Master60FragmentColumns\tcomponent\tkeyed_span\tfamily\tpitch_before\tpitch_after\tsource\tcourse\tinterval\tstaff\tties\n");
        for (index, component) in trace.components.iter().enumerate() {
            if !component.iter().any(|(range, _)| by_range.contains_key(&(range.start, range.end))) { continue; }
            for (range, facts) in component {
                let (family, old_pitch, new_pitch) = by_range.get(&(range.start, range.end))
                    .map_or(("unchanged", "?", "?"), |(family, pitch)| (*family, pitch[0].as_str(), pitch[1].as_str()));
                let _ = writeln!(out, "U0Master60Fragment\t{index}\t{}:{}\t{family}\t{old_pitch}\t{new_pitch}\t{facts}", range.start, range.end);
            }
        }
        out
    }

    /// Same received course, before encoding; no respelling stage is advanced.
    pub(crate) fn joint_source_occurrences(&self, xml: &str)
        -> anyhow::Result<Vec<(Range<usize>, usize)>> {
        ensure!(self.epoch == OriginalChainEpoch::Received,
            "Joint source input has crossed its original course epoch");
        self.received.as_ref().map_err(|error| anyhow::anyhow!("{error}"))?
            .original_joint_source_occurrences(xml)
    }

    pub(crate) fn append_received_notation_obligations(&self, xml: &str, out: &mut String)
        -> anyhow::Result<()> {
        ensure!(self.epoch == OriginalChainEpoch::Received,
            "Received notation input has crossed its original course epoch");
        let state = self.received.as_ref().map_err(|error| anyhow::anyhow!("{error}"))?;
        state.received_notation_obligations(xml)?.append_evidence(out);
        Ok(())
    }

    pub(crate) fn after_original_final_chord(
        &self,
        _: &crate::structural_write_authority::FinalChordEncodingExactMint,
        before: &str,
        after: &str,
        original_sources: &[(Range<usize>, usize)],
        receipt: Option<&ExactTransformationReceipt>,
    ) -> Self {
        let received = (|| -> anyhow::Result<_> {
            let state = self.received.as_ref().map_err(|error| anyhow::anyhow!("{error}"))?;
            ensure!(self.epoch == OriginalChainEpoch::Received, "Original chain input has already crossed FinalChord");
            state.validate_binding(before)?;
            state.validate_original_respelling_sources(original_sources)?;
            let next = match receipt {
                Some(receipt) => {
                    ensure!(receipt.minted_by::<crate::structural_write_authority::FinalChordEncodingExactMint>(),
                        "Original chain transport lacks the original FinalChord owner");
                    ensure!(receipt.final_chord_capture().is_some(), "Original FinalChord emission capture is absent");
                    state.continue_exact(receipt, None)?
                },
                None => {
                    ensure!(before == after, "Changed FinalChord cannot be an original no-op");
                    state.as_ref().clone()
                },
            };
            next.validate_binding(after)?;
            Ok(Arc::new(next))
        })().map_err(|error| error.to_string());
        Self { received, epoch: OriginalChainEpoch::FinalChord, trace: self.trace.clone() }
    }

    pub(crate) fn append_final_chord_notation_obligations(&self, xml: &str, out: &mut String)
        -> anyhow::Result<()> {
        ensure!(self.epoch == OriginalChainEpoch::FinalChord,
            "FinalChord notation readback requires its exact completed epoch");
        let state = self.received.as_ref().map_err(|error| anyhow::anyhow!("{error}"))?;
        state.final_chord_notation_obligations(xml)?.append_evidence(out);
        Ok(())
    }

    pub(crate) fn through_master_stems(
        &self, before: &str, after: &str, receipt: &PreservingTransformationReceipt,
    ) -> Self {
        let received = (|| -> anyhow::Result<_> {
            let state = self.received.as_ref().map_err(|error| anyhow::anyhow!("{error}"))?;
            ensure!(self.epoch == OriginalChainEpoch::FinalChord,
                "Master stems require a bound FinalChord course");
            receipt.validate_preserving_transition::<crate::pipeline::NotationPolishPreservingMint>(before, after)?;
            let transport = receipt.recorded_representation()
                .ok_or_else(|| anyhow::anyhow!("Master stems lack their original representation transport"))?;
            let next = state.continue_preserving_representation(receipt, transport)?;
            next.validate_binding(after)?;
            Ok(Arc::new(next))
        })().map_err(|error| error.to_string());
        Self { received, epoch: self.epoch, trace: self.trace.clone() }
    }

    pub(crate) fn after_original_master_export(
        &self, before: &str, after: &str, receipt: Option<&ExactTransformationReceipt>,
    ) -> Self {
        let received = (|| -> anyhow::Result<_> {
            let state = self.received.as_ref().map_err(|error| anyhow::anyhow!("{error}"))?;
            ensure!(self.epoch == OriginalChainEpoch::FinalChord, "Original chain input lacks its FinalChord epoch");
            state.validate_binding(before)?;
            let next = match receipt {
                Some(receipt) => {
                    ensure!(receipt.minted_by::<crate::structural_write_authority::MasterExportFifthsExactMint>(),
                        "Original chain transport lacks the original Master-export owner");
                    state.continue_exact(receipt, None)?
                },
                None => {
                    ensure!(before == after, "Changed Master export cannot be an original no-op");
                    state.as_ref().clone()
                },
            };
            next.validate_binding(after)?;
            Ok(Arc::new(next))
        })().map_err(|error| error.to_string());
        Self { received, epoch: OriginalChainEpoch::MasterExport, trace: self.trace.clone() }
    }

    /// The #60 owner's own key operations transport pre-existing ranges. This
    /// verifies their replay and unchanged complete notes; it infers no origins.
    pub(crate) fn components_through_original_key_operations(
        &self, before: &str, after: &str, edits: &[ExactEdit], requested: &[(usize, usize)],
    ) -> anyhow::Result<Vec<Vec<Range<usize>>>> {
        let state = self.received.as_ref().map_err(|error| anyhow::anyhow!("{error}"))?;
        ensure!(self.epoch == OriginalChainEpoch::MasterExport, "Original chain input lacks its Master-export epoch");
        state.validate_binding(before)?;
        let mut facts = Vec::new();
        let mut observe = |observation: std::fmt::Arguments<'_>| {
            if self.trace.is_some() { facts.push(observation.to_string()); }
        };
        let components = if edits.is_empty() {
            ensure!(before == after, "Unrecorded key operation before original chain repair");
            state.original_respelling_components(
                |range| Ok(requested.contains(&(range.start, range.end))), &mut observe,
            )?
        } else {
            ensure!(exact_edits_reproduce(before, after, edits), "Original key operations do not reproduce their post");
            let readback = ExactOperationReadback {
                pre_document: before, post_document: after.to_owned(), edits,
            };
            let components = state.original_respelling_components(|range| {
                let carried = readback.carry_range(range.clone())?;
                Ok(requested.contains(&(carried.start, carried.end)))
            }, &mut observe)?;
            components.into_iter().map(|component| component.into_iter().map(|range| {
                let carried = readback.carry_range(range.clone())?;
                ensure!(before.get(range) == after.get(carried.clone()),
                    "Original key operations changed a complete pitched occurrence");
                Ok(carried)
            }).collect()).collect::<anyhow::Result<Vec<_>>>()?
        };
        if let Some(mut trace) = self.trace.as_ref().and_then(|trace| trace.lock().ok()) {
            let mut observed = facts.into_iter();
            trace.components = components.iter().map(|component| component.iter().cloned()
                .zip(observed.by_ref()).collect()).collect();
        }
        Ok(components)
    }
}

#[cfg(test)]
#[path = "../../tests/unit/final_chord_notation_obligation_epoch.rs"]
mod final_chord_notation_readback_tests;

impl OriginalFunctionalRespellingChains {
    /// Replay the same master-only #59/#60 owner receipts before they move.
    pub(crate) fn source_plan_master(
        &self,
        received: &Self,
        original: &etuschlopf::z1::Snapshot<'_>,
        before: &str,
        fifths: Option<&ExactTransformationReceipt>,
        spelling: Option<&ExactTransformationReceipt>,
    ) -> anyhow::Result<(String, Vec<etuschlopf::z1::HeadReceipt>)> {
        ensure!(
            received.epoch == OriginalChainEpoch::Received,
            "wrong received epoch"
        );
        let prior = received
            .received
            .as_ref()
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        let keyed = fifths
            .map(|r| {
                r.realize_post_document(before)
                    .ok_or_else(|| anyhow::anyhow!("master fifths replay failed"))
            })
            .transpose()?;
        let keyed = keyed.as_deref().unwrap_or(before);
        let stage = self.after_original_master_export(before, keyed, fifths);
        let state = stage
            .received
            .as_ref()
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        let changed = spelling
            .map(|r| {
                ensure!(
                    r.minted_by::<crate::pipeline::FunctionalRespellingExactMint>(),
                    "wrong respelling owner"
                );
                state.continue_exact(r, None)
            })
            .transpose()?;
        let final_state = changed.as_ref().unwrap_or(state.as_ref());
        Ok((
            final_state.document().to_owned(),
            final_state.source_plan_master_heads(prior, original)?,
        ))
    }
}
