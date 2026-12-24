use super::{RenderPathBoundOutcome, RenderSinkKind, RenderSovereignState};
#[cfg(test)]
use crate::arrangement::InteriorRoleEpoch;
use crate::audit_only::phrase_boundary_evidence::PhraseNotationIntentProjection;
#[cfg(test)]
use crate::master_state_identity::RenderDiscardReason;
use crate::master_state_identity::RenderTransitionReceipts;
#[cfg(test)]
use crate::structural_write_authority::FinalPdfSourceOccurrenceContinuation;
#[cfg(test)]
use crate::structural_write_authority::final_notation_phrase_projection_transaction::FinalLayoutPhrasePreservingMint;
use crate::structural_write_authority::{HorizontalLayoutMaterializationDirective};
use crate::structural_write_authority::final_notation_phrase_projection_transaction::{
    PreparedFinalLayoutPhrase,
    prepare_final_render_notation_with_phrase_course,
};
use anyhow::{ensure, Context, Result};
use std::cell::RefCell;
use std::path::Path;
#[cfg(test)]
use crate::structural_write_authority::final_notation_phrase_projection_transaction::ApprovedPhraseOccurrenceCourse;

#[cfg(test)]
impl ApprovedPhraseOccurrenceCourse {
    /// Prepare the actual E007 projection on the witnessed shadow occurrences.
    /// Its original receipt is checked and retired without adopting state.
    pub(crate) fn preview_final_layout_for_shadow(
        &self,
        source: &FinalPdfSourceOccurrenceContinuation,
        directives: &[HorizontalLayoutMaterializationDirective],
        intents: &[PhraseNotationIntentProjection],
        roles: Option<&InteriorRoleEpoch>,
    ) -> Result<(String, Option<InteriorRoleEpoch>)> {
        let bound = self.carry(source)?;
        let pre = source.xml();
        ensure!(roles.is_none_or(|roles| roles.source() == pre), "E007 shadow roles belong to another source");
        let (prepared, receipt) = prepare_final_render_notation_with_phrase_course(
            pre, directives, intents, Some(&bound), None,
        );
        let prepared = prepared?;
        let post = prepared.final_post();
        let carried_roles = if let Some(receipt) = receipt {
            let (receipt, witness) = receipt.split_realized_post_document();
            let binding = receipt.validate_preserving_transition::<FinalLayoutPhrasePreservingMint>(pre, post);
            let mut receipts = RenderTransitionReceipts::new();
            receipts.push_preserving(Some(receipt), post);
            let carried_roles = binding.and_then(|()| {
                ensure!(witness.as_deref() == Some(post), "E007 shadow receipt does not carry its exact post");
                roles.map(|roles| receipts.interior_role_epoch_after(roles, pre, post, "FinalLayoutPhraseShadow")).transpose()
            });
            receipts.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
            carried_roles?
        } else {
            ensure!(pre == post, "E007 shadow changed its source without a receipt");
            roles.cloned()
        };
        Ok((prepared.into_parts().2, carried_roles))
    }
}

pub(crate) fn mutate_final_layout_phrase_insertions(
    source: &str,
    insertions: &[(usize, String)],
) -> Result<String> {
    // Transportgeometrie prÃƒÂ¼fen, kein neuer Musikguard/Selector.
    for (position, _) in insertions {
        ensure!(*position <= source.len() && source.is_char_boundary(*position),
            "phrase insertion escaped source bounds");
    }
    ensure!(insertions.windows(2).all(|pair| pair[0].0 <= pair[1].0),
        "phrase insertion order changed");
    let mut candidate = source.to_owned();
    for (position, text) in insertions.iter().rev() {
        candidate.insert_str(*position, text);
    }
    Ok(candidate)
}

pub(super) fn adopt_prepared_final_layout_phrase_materialization(
    path: &Path, pre: &str, post: &str, prepared: PreparedFinalLayoutPhrase,
) -> Result<()> {
    let (bound_pre, layout_post, final_post, _changed_slots, phrase_write) = prepared.into_parts();
    ensure!(pre == bound_pre && post == final_post, "E007 ticket/sovereign bytes drift");
    ensure!(path.file_name().and_then(|name| name.to_str())
        .is_some_and(|name| name.ends_with(".musicxml")),
        "horizontal-layout final artifact path is not a MusicXML file");

    // Bestehende E011-Persistenz unverÃƒÂ¤ndert als typed Konsolidierung:
    // AÃ¢â€ â€™B physisch, exakter B-Readback; kein Dateiread berechnet B.
    let layout_trace = crate::audit_only::writer_trace::capture_before(path);
    #[cfg(test)]
    transport_fault(1, path)?;
    std::fs::write(path, layout_post.as_bytes())
        .with_context(|| format!("horizontal-layout final artifact could not be written: {}", path.display()))?;
    #[cfg(test)]
    transport_fault(2, path)?;
    let layout_readback = std::fs::read_to_string(path)
        .with_context(|| format!("horizontal-layout final artifact readback failed: {}", path.display()))?;
    ensure!(layout_readback == layout_post, "horizontal-layout final artifact exact readback mismatch");
    if layout_trace.is_some() {
        crate::audit_only::writer_trace::record_after(
            "horizontal_layout_persistence", path, layout_trace.as_deref(), &layout_readback,
        );
    }
    if phrase_write {
        let phrase_trace = crate::audit_only::writer_trace::capture_before(path);
        #[cfg(test)]
        transport_fault(3, path)?;
        std::fs::write(path, final_post.as_bytes())
            .with_context(|| format!("phrase-slur verified render candidate could not be persisted: {}", path.display()))?;
        #[cfg(test)]
        transport_fault(4, path)?;
        let phrase_readback = std::fs::read_to_string(path)?;
        if phrase_readback != final_post {
            // Heute restauriert E007 seinen vor-Phrase Layoutpost B, nicht State.
            let _ = std::fs::write(path, layout_post.as_bytes());
            anyhow::bail!("phrase-slur persisted candidate verification failed; source bytes restored");
        }
        crate::audit_only::writer_trace::record_after(
            "phrase_slur_policy_persistence", path, phrase_trace.as_deref(), &phrase_readback,
        );
    }
    // Receiptgebundenes C ist bereits vor beiden Writes souverÃƒÂ¤n verifiziert.
    // ZusÃƒÂ¤tzlicher State-Witness und einziger E007-Commit folgen in der API.
    Ok(())
}

pub(crate) fn adopt_final_layout_phrase_projection(
    state: &mut RenderSovereignState,
    directives: &[HorizontalLayoutMaterializationDirective],
    intents: &[PhraseNotationIntentProjection],
) -> Result<usize> {
    adopt_final_layout_phrase_projection_with_course(state, directives, intents, None, None)
}

pub(crate) fn adopt_final_layout_phrase_projection_with_course(
    state: &mut RenderSovereignState,
    directives: &[HorizontalLayoutMaterializationDirective],
    intents: &[PhraseNotationIntentProjection],
    course: Option<&crate::structural_write_authority::final_notation_phrase_projection_transaction::BoundPhraseOccurrenceCourse>,
    preview: Option<&mut crate::pipeline::PhraseSvgPreview>,
) -> Result<usize> {
    let root = state.require_state_root("Release/E007");
    let ticket = RefCell::<Option<PreparedFinalLayoutPhrase>>::new(None);
    state.adopt_path_bound_transition(
        root,
        RenderSinkKind::FinalLayoutPhraseProjection,
        |pre| {
            let (prepared, receipt) = prepare_final_render_notation_with_phrase_course(
                pre, directives, intents, course, preview,
            );
            match prepared {
                Err(error) => RenderPathBoundOutcome {
                    value: Err(error), planned_post: None,
                    receipts: RenderTransitionReceipts::new(), failed: true,
                },
                Ok(prepared) => {
                    let changed_slots = prepared.changed_slots();
                    let (receipt, post) = match receipt {
                        Some(receipt) => {
                            let (receipt, post) = receipt.split_realized_post_document();
                            (Some(receipt), post.expect("E007 file-bound PR must carry post"))
                        }
                        None => {
                            assert_eq!(pre, prepared.final_post());
                            (None, prepared.final_post().to_owned())
                        }
                    };
                    assert_eq!(post, prepared.final_post());
                    let mut receipts = RenderTransitionReceipts::new();
                    receipts.push_preserving(receipt, &post);
                    *ticket.borrow_mut() = Some(prepared);
                    RenderPathBoundOutcome {
                        value: Ok(changed_slots), planned_post: Some(post), receipts, failed: false,
                    }
                }
            }
        },
        |path, pre, post| {
            let prepared = ticket.borrow_mut().take().expect("accepted E007 prepared ticket");
            adopt_prepared_final_layout_phrase_materialization(path, pre, post, prepared)
        },
    )?
}

#[cfg(test)]
thread_local! {
    static TRANSPORT_FAULT: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}
#[cfg(test)]
pub(crate) fn set_final_layout_transport_fault(phase: u8) {
    TRANSPORT_FAULT.with(|fault| fault.set(phase));
}
#[cfg(test)]
fn transport_fault(phase: u8, path: &Path) -> Result<()> {
    if TRANSPORT_FAULT.with(|fault| fault.get()) != phase { return Ok(()); }
    if phase == 1 || phase == 3 { anyhow::bail!("injected typed E007 transport failure"); }
    std::fs::write(path, "wrong E007 readback")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::master_state_identity::{MasterLineage, tests::synthetic_genesis_for_tests};
    use crate::structural_write_authority::{
        HorizontalSystemBreakMaterialization, MasterAdoptedState,
        write_pruned_pdf_render_trial_authorized,
    };

    #[test]
    fn shadow_layout_uses_a_unique_verified_occurrence_readback() {
        use crate::structural_write_authority::{
            CanonicalFinalChordStructuralPlan, approve_phrase_occurrence_course,
            bind_final_pdf_source_occurrence_continuation_to_exact_persisted_readback,
        };
        let input = crate::pipeline::actual_beam_owner_capture_tests::input().replace("probe", "17");
        let (canonical, voices, source, _) =
            CanonicalFinalChordStructuralPlan::original_beam_alignment_test_fixture(&input);
        let bind = |xml| bind_final_pdf_source_occurrence_continuation_to_exact_persisted_readback(
            &source, xml, &canonical, &voices, Some(&Default::default()),
        );
        let (_, wrong) = FinalPdfSourceOccurrenceContinuation::observe_shadow_final_notation(|| {
            assert!(bind("stale").is_err());
        });
        let (_, multiple) = FinalPdfSourceOccurrenceContinuation::observe_shadow_final_notation(|| {
            assert!(bind(source.xml()).is_ok());
            assert!(bind(source.xml()).is_ok());
        });
        assert!(wrong.is_none());
        assert!(multiple.is_none());
        let (validated, witnessed) = FinalPdfSourceOccurrenceContinuation::observe_shadow_final_notation(|| {
            bind(source.xml()).unwrap()
        });
        let witnessed = witnessed.unwrap();
        assert_eq!(witnessed, validated);

        let approval = approve_phrase_occurrence_course(&source, &[]).unwrap();
        let directives = [HorizontalLayoutMaterializationDirective {
            explicit_width: Some("901".to_owned()),
            system_break: HorizontalSystemBreakMaterialization::None,
            starts_new_page: false,
        }];
        let (post, roles) = approval.preview_final_layout_for_shadow(
            &witnessed, &directives, &[], None,
        ).unwrap();
        assert!(roles.is_none());
        assert!(post.contains("width=\"901\""));
        assert!(!witnessed.xml().contains("width=\"901\""));
    }

    #[test]
    fn final_render_report_uses_the_committed_layout_of_its_exact_document() {
        let _guard = crate::registernotation::sperre_fuer_tests();
        for label in [7, 103] {
            assert_report_for_synthetic_layout(label);
        }
    }

    fn assert_report_for_synthetic_layout(label: usize) {
        let xml = format!(
            concat!(
                "<score-partwise><part id=\"P1\"><measure number=\"{label}\">",
                "<attributes><divisions>1</divisions><time><beats>4</beats><beat-type>4</beat-type></time></attributes>",
                "<note><pitch><step>D</step><octave>4</octave></pitch><duration>4</duration></note>",
                "</measure></part></score-partwise>",
            ),
            label = label,
        );
        let xml = xml.as_str();
        let path = std::env::temp_dir().join(format!(
            "etuschlopf-layout-report-{}-{}.render.musicxml",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos(),
        ));
        let master = MasterAdoptedState::adopt_genesis_state(
            xml.to_owned(), MasterLineage::lineage_from_genesis(synthetic_genesis_for_tests(xml)),
        );
        let mut render = RenderSovereignState::begin_project_render(&path, &master);
        render.adopt_transition(
            render.initial_trial_root(true), xml, RenderTransitionReceipts::new(),
            RenderSinkKind::PrunedPdfTrial,
            |path, before, after| (write_pruned_pdf_render_trial_authorized(before, after, path), None),
        ).unwrap();

        let directives = [HorizontalLayoutMaterializationDirective {
            explicit_width: Some("901".to_owned()),
            system_break: HorizontalSystemBreakMaterialization::None,
            starts_new_page: false,
        }];
        crate::pipeline::assert_final_render_report_tracks_committed_layout(xml, || {
            adopt_final_layout_phrase_projection(&mut render, &directives, &[]).unwrap();
            render.document().unwrap().to_owned()
        });
        std::fs::remove_file(path).unwrap();
    }
}
