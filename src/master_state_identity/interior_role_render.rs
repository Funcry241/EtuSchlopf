//! Observe the exact adopted route. A historical checkpoint or a late origin
//! requires its own typed source, even when its bytes match an earlier epoch.
use super::*;
use crate::arrangement::InteriorRoleEpoch;
use std::sync::Arc;

type RoleState = Result<Arc<InteriorRoleEpoch>, String>;

impl VerifiedRenderTransition {
    pub(crate) fn continued_interior_roles(
        &self,
        early: &RoleState,
        current: Option<&RoleState>,
        checkpoint: Option<&RoleState>,
        label: &str,
    ) -> RoleState {
        let basis = if self.historical_checkpoint_58 {
            checkpoint.ok_or("Missing checkpoint interior role source")?
        } else if let Some((_, epoch, _, _)) = self.origin {
            if epoch != RenderMasterEpochKind::BeforeInitialRenderTrials {
                return Err(format!(
                    "{label}: late Master origin needs its own role receipt"
                ));
            }
            early
        } else {
            current.ok_or("Missing committed interior role predecessor")?
        };
        let input = basis.as_ref().map_err(Clone::clone)?;
        if input.is_empty() {
            return Ok(input.clone());
        }
        if input.has_bound_groups() && fingerprint(input.source()) != self.base_fingerprint {
            return Err(format!("{label}: role source is not the verified predecessor"));
        }
        continue_interior_roles(input, input.source(), &self.candidate, &self.steps, label).map(Arc::new)
    }
}

impl RenderTransitionReceipts {
    /// Read a protected role on an uncommitted owner output, using the same
    /// original operations as adoption. An unproven carrier cannot authorize
    /// the next writer in the transaction.
    pub(crate) fn interior_rest_reads_after(
        &self,
        state: Option<&InteriorRoleEpoch>,
        before: &str,
        after: &str,
        label: &str,
    ) -> anyhow::Result<crate::arrangement::InteriorRestReadSet> {
        let Some(state) = state else {
            return Ok(crate::arrangement::InteriorRestReadSet::default());
        };
        self.interior_role_epoch_after(state, before, after, label)?.rest_read_set(after)
    }

    pub(crate) fn interior_role_epoch_after(
        &self,
        state: &InteriorRoleEpoch,
        before: &str,
        after: &str,
        label: &str,
    ) -> anyhow::Result<InteriorRoleEpoch> {
        let continued = continue_interior_roles(state, before, after, &self.steps, label)
            .map_err(anyhow::Error::msg)?;
        anyhow::ensure!(
            continued.first_open().is_none(),
            "{label}: {}",
            continued.first_open().unwrap_or_default()
        );
        Ok(continued)
    }
}

fn continue_interior_roles(
    input: &InteriorRoleEpoch,
    before: &str,
    after: &str,
    steps: &[RenderStep],
    label: &str,
) -> Result<InteriorRoleEpoch, String> {
    let mut state = input.clone();
    if !state.has_bound_groups() {
        state.advance_open_document(after);
        return Ok(state);
    }
    if input.source() != before {
        return Err(format!("{label}: role source is not the transaction predecessor"));
    }
    let mut observer = |step: &RenderStep, pre: &str, post: &str| {
        if state.has_bound_groups()
            && let Err(error) = carry_role_step(&mut state, step, pre, post, label)
        {
            state.mark_open(&format!("{label}: {error:#}"));
        }
    };
    let (end, _) = replay_steps_observed(before, steps, Some(&mut observer))?;
    if end != after || (state.has_bound_groups() && state.source() != end) {
        return Err(format!("{label}: role replay differs from the verified render candidate"));
    }
    if !state.has_bound_groups() {
        state.advance_open_document(after);
    }
    Ok(state)
}

fn carry_role_step(
    state: &mut InteriorRoleEpoch,
    step: &RenderStep,
    before: &str,
    after: &str,
    label: &str,
) -> anyhow::Result<()> {
    use std::ops::Range;
    let owner = match &step.receipt {
        TransformationReceipt::Exact(receipt) => {
            format!("EXACT #{}", receipt.descriptor.population_report_row)
        }
        TransformationReceipt::Block(receipt) => {
            format!("BLOCK #{}", receipt.descriptor.population_report_row)
        }
        TransformationReceipt::Preserving(receipt) => {
            format!("PRESERVING {}", receipt.descriptor.exclusion_id)
        }
        TransformationReceipt::Additive(receipt) => {
            format!("ADDITIVE {}", receipt.descriptor.exclusion_id)
        }
    };
    let label = format!("{label}/{owner}");
    let label = label.as_str();
    match (&step.placement, &step.receipt) {
        (
            StepPlacement::Document | StepPlacement::Fragment { .. },
            TransformationReceipt::Exact(receipt),
        ) => {
            let offset = if let StepPlacement::Fragment { start, .. } = step.placement {
                start
            } else {
                0
            };
            let edits = ssc_exact_edit_spans(receipt)
                .into_iter()
                .map(|(start, end, value)| (offset + start..offset + end, value))
                .collect::<Vec<_>>();
            if matches!(step.placement, StepPlacement::Document)
                && receipt.descriptor == &FINAL_CHORD_ENCODING_EXACT
                && let Some(Ok(capture)) = receipt.final_chord_capture()
            {
                state.carry_boundary_final_chord(before, after, &edits, receipt, capture, label)
            } else if matches!(step.placement, StepPlacement::Document)
                && receipt.descriptor == &RENDER_ROW_30_EXACT
            {
                state.carry_boundary_rest_display(before, after, &edits, receipt, label)
            } else {
                state.carry_operations(before, after, &edits, label)
            }
        }
        (StepPlacement::Document, TransformationReceipt::Block(receipt))
            if step.original_beam.is_some() =>
        {
            let capture = step
                .original_beam
                .as_ref()
                .expect("matched populated owner observation")
                .as_ref()
                .map_err(|reason| anyhow::anyhow!("{label}: {reason}"))?;
            let copies = capture.original_copied_notes(receipt, before, after)?;
            state.carry_emitted_copies(before, after, copies, label)
        }
        (StepPlacement::Document, TransformationReceipt::Preserving(receipt))
            if receipt.descriptor == &FINAL_LAYOUT_PHRASE_PRESERVING => {
            let course = receipt.final_layout_course_transport()?
                .ok_or_else(|| anyhow::anyhow!("Missing original E007 layout and phrase copies"))?;
            anyhow::ensure!(course.documents() == (before, after), "Foreign E007 role predecessor or output");
            state.carry_final_layout(course, label)
        }
        (StepPlacement::Document, TransformationReceipt::Block(receipt))
            if receipt.descriptor == &RENDER_ROW_66_BLOCK && state.has_local_voice_rest_groups() =>
        {
            state.carry_local_respelling(before, after, receipt, label)
        }
        (StepPlacement::Document, TransformationReceipt::Block(_))
        | (StepPlacement::Document, TransformationReceipt::Preserving(_)) => {
            let journal = match &step.receipt {
                TransformationReceipt::Block(receipt) => {
                    step.original_transport.as_ref().or_else(|| {
                        receipt
                            .original_render_notes()
                            .and_then(|result| result.as_ref().ok())
                    })
                }
                TransformationReceipt::Preserving(receipt) => receipt.recorded_representation(),
                _ => None,
            }
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "{label}: {} has no original interior-rest operation journal",
                    step.placement.label()
                )
            })?;
            anyhow::ensure!(
                journal.recorded_documents()? == (before, after),
                "Foreign role journal"
            );
            let stem_write = match &step.receipt {
                TransformationReceipt::Preserving(receipt)
                    if receipt.descriptor == &NOTATION_POLISH_PRESERVING
                        && journal.interior_role_steps().len() == 1
                        && state.has_local_voice_rest_groups() => Some(receipt),
                _ => None,
            };
            for recorded in journal.interior_role_steps() {
                let (from, to) = recorded.original_documents();
                let edits: Vec<(Range<usize>, &str)> = recorded
                    .original_operations()
                    .iter()
                    .map(|(span, value)| (span.clone(), value.as_str()))
                    .collect();
                if let Some(receipt) = stem_write {
                    state.carry_local_stem_directions(from, to, &edits, receipt, label)?;
                } else {
                    state.carry_operations(from, to, &edits, label)?;
                }
            }
            Ok(())
        }
        (StepPlacement::Fragment { start, end }, TransformationReceipt::Block(_)) => {
            let replacement = step
                .post_bytes
                .as_deref()
                .ok_or_else(|| anyhow::anyhow!("Missing block post"))?;
            state.carry_operations(before, after, &[(*start..*end, replacement)], label)
        }
        // These owners do not advance the document. Replay requires a
        // generated fragment to be consumed by an advancing EXACT receipt,
        // whose replacement ranges are then checked above.
        (
            StepPlacement::Generated { .. }
            | StepPlacement::InstructionSource
            | StepPlacement::Enclosing { .. },
            _,
        ) => Ok(()),
        _ => anyhow::bail!(
            "Missing original carrier operations for {}",
            step.placement.label()
        ),
    }
}
