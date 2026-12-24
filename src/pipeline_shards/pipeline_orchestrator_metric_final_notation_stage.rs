struct MetricBeamAndFinalNotationStageInputs<'a> {
    initial_render: &'a InitialRenderTransaction,
    render_state: &'a mut structural_write_authority::RenderSovereignState,
    source: &'a source::SourcePlan,
    reference: ReferenceReport,
    no_pdf: bool,
    final_blockers: usize,
    horizontal_layout_seed: &'a HorizontalLayoutSeedPlan,
    notation_time: &'a crate::midi::notation_time::NotationTimePlan,
}

struct MetricBeamAndFinalNotationStageOutcome {
    release_evidence: MetricFinalNotationReleaseEvidence,
    committed_pdf_source_and_renderer_oracle:
        CommittedPdfSourceAndRendererOracleOutcome,
}

// Cross-phase ownership contract: Release/Report receives one explicit evidence
// projection, never the internal Metric/Beam/Register/Notation stage outcomes.
// The productive stage-local values die before this boundary.

struct MetricFinalNotationReleaseEvidence {
    repair_loop_invocation_evidence: RestArticulationRepairLoopInvocationEvidence,
    external_feedback_closure_render_write_audit: ExternalFeedbackClosureRenderWriteAudit,
    key_signature_enharmonic_spelling_render_write_audit:
        KeySignatureEnharmonicSpellingRenderWriteAudit,
    lower_clef_surface_materialization_audit: LowerClefSurfaceMaterializationAudit,
    notation_voice_pre_serialization_constraint_audit:
        crate::audit_only::notation_voice_pre_serialization_constraint_closure_audit::
            NotationVoicePreSerializationConstraintClosureAuditProjection,
    notation_voice_causal_lane_pressure_audit:
        crate::audit_only::notation_voice_causal_lane_pressure_audit::
            NotationVoiceCausalLanePressureAuditProjection,
}

// Source completion follows the existing selection and blocker checks.
// Only the two print routes may open a renderer-dependent proof scope.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum NotationCompletionTarget {
    NoCommit,
    RenderOnly,
    PrintedRender,
    PrintedMaster,
}

impl NotationCompletionTarget {
    fn select(clear: bool, render_selected: bool, print: bool) -> Self {
        match (clear, render_selected, print) {
            (true, true, false) => Self::RenderOnly,
            (true, true, true) => Self::PrintedRender,
            (true, false, true) => Self::PrintedMaster,
            _ => Self::NoCommit,
        }
    }

    fn closes_render(self) -> bool {
        matches!(self, Self::RenderOnly | Self::PrintedRender)
    }
}

#[test]
fn selected_render_completion_is_independent_of_print_request() {
    use NotationCompletionTarget as Target;
    let local = Target::select(true, true, false);
    let print = Target::select(true, true, true);
    assert_eq!(local, Target::RenderOnly);
    assert_eq!(print, Target::PrintedRender);
    assert!(local.closes_render() && print.closes_render());
}

#[test]
fn a_blocker_or_unselected_render_must_not_advance_the_render_source() {
    use NotationCompletionTarget as Target;
    for selected in [true, false] {
        for print in [true, false] {
            assert_eq!(Target::select(false, selected, print), Target::NoCommit);
        }
    }
    assert_eq!(Target::select(true, false, false), Target::NoCommit);
    assert_eq!(Target::select(true, false, true), Target::PrintedMaster);
    assert!(!Target::PrintedMaster.closes_render());
    assert!(!Target::NoCommit.closes_render());
}

fn run_metric_beam_and_final_notation_stage(
    inputs: MetricBeamAndFinalNotationStageInputs<'_>,
) -> anyhow::Result<MetricBeamAndFinalNotationStageOutcome> {
    let mut metric_clock = Instant::now();
    let MetricBeamAndFinalNotationStageInputs {
        initial_render,
        render_state,
        source,
        reference,
        no_pdf,
        final_blockers,
        horizontal_layout_seed,
        notation_time,
    } = inputs;
    // The opening-tempo contract fixes the real_main handoff. Release the
    // owned reference here after its last consumer in initial render.
    drop(reference);
    if !initial_render.final_render_source_available {
        eprintln!(
            "ETUSCHLOPF: IR14UpperStaffDuplicateRest: suppressed=0; phase=skipped; projection_only=true"
        );
    }
    let receipt_checkpoint_metric_entry = render_state.document()
        .unwrap_or(&initial_render.pre_preview_render_xml_for_gap).to_owned();
    crate::audit_only::destructive_edit_attribution::observe_lineage_checkpoint(
        "MetricFinalNotationEntryRender",
        &receipt_checkpoint_metric_entry,
    );
    let render_pruned_final_chord_omissions =
        initial_render.render_pruned_final_chord_omissions.clone();
    let mut render_final_chord_structural_plan = initial_render
        .frozen_sounding_temporal_lane_plan
        .final_chord_structural_plan
        .clone();
    // Cross-file interface closure: RestAndArticulationRenderStageInputs is physically owned by the dedicated private include.
    initial_render.render_beam_custody.observe_handoff("before_rest_articulation", render_state.document());
    let mut rest_and_articulation =
        run_rest_and_articulation_render_stage(RestAndArticulationRenderStageInputs {
            render_state: &mut *render_state,
            final_render_source_available: initial_render.final_render_source_available,
            render_xml_trial_path: &initial_render.render_xml_trial_path,
            pre_preview_render_xml_for_gap: &initial_render.pre_preview_render_xml_for_gap,
            render_final_chord_structural_plan: &mut render_final_chord_structural_plan,
            frozen_serialized_voice_plan: &initial_render
                .frozen_sounding_temporal_lane_plan
                .frozen_serialized_voice_plan,
            render_pruned_final_chord_omissions: &render_pruned_final_chord_omissions,
        })?;
    crate::master_state_identity::record_render_stage_boundary(
        crate::master_state_identity::RenderStageBoundary::MetricBeam,
    );
    let receipt_checkpoint_after_rest = render_state.document()
        .unwrap_or(&initial_render.pre_preview_render_xml_for_gap).to_owned();
    crate::audit_only::destructive_edit_attribution::observe_lineage_checkpoint(
        "MetricAfterRestArticulationRenderStage",
        &receipt_checkpoint_after_rest,
    );
    if initial_render.final_render_source_available {
        let whole_rest_truth_source_xml = render_state.require_state_root("Metric WholeRest truth").document().to_owned();
        let whole_rest_truth =
            verify_whole_rest_display_coordinate_readback_truth(&whole_rest_truth_source_xml);
        let readback_green = whole_rest_truth.residual_candidates == 0;
        if !readback_green {
            anyhow::bail!(
                "WholeRestDisplayCoordinateReadbackVerifier: {} residuale Ganztaktpausen-Kandidaten (measure=yes {}, fehlende Koordinaten {}); der typisierte produktive Writer ist nicht vollstaendig und der Lauf bleibt fail-closed",
                whole_rest_truth.residual_candidates,
                whole_rest_truth.measure_yes_rows,
                whole_rest_truth.missing_coordinate_rows
            );
        }
    }
    initial_render.render_beam_custody.observe_handoff("after_rest_articulation", render_state.document());
    metric_clock = pipeline_stage_timing(
        &source.input_label, "MetricBeamAndFinalNotation/RestAndArticulation", metric_clock,
    );
    let mut bridge_transition_pre = render_state.document().map(str::to_owned);
    let mut external_feedback_closure_render_write_audit = ExternalFeedbackClosureRenderWriteAudit::default();
    let mut key_signature_enharmonic_spelling_render_write_audit = if initial_render.final_render_source_available {
        let key_signature_root = render_state.require_state_root("M4 KeySignatureSpelling");
        let key_signature_source_xml = key_signature_root.document().to_owned();
        let ((key_signature_after_xml, mut audit), key_signature_receipt) = apply_key_signature_enharmonic_spelling_render_write(
            &key_signature_source_xml,
            "finale Render-MusicXML vor KeySignatureEnharmonicSpelling",
            &initial_render.render_xml_trial_path,
        );
        anyhow::ensure!(audit.u0.veto != Some("seed_diatonic_spelling_unbound"),
            "Die am Seed gebundene Tonart oder diatonische Schreibung erreicht den Render-Eingang nicht vollständig");
        let mut key_signature_receipts = crate::master_state_identity::RenderTransitionReceipts::new();
        key_signature_receipts.push_block(key_signature_receipt, &key_signature_after_xml);
        if audit.written {
            render_state.adopt_transition(
                key_signature_root, &key_signature_after_xml, key_signature_receipts,
                structural_write_authority::RenderSinkKind::Checkpoint(structural_write_authority::RenderCheckpointSink::KeySignatureSpelling),
                |path, _pre, post| structural_write_authority::write_key_signature_spelling_checkpoint_authorized(path, post),
            ).with_context(|| "M4 KeySignatureSpelling sovereign adoption")?;
            audit.u0.adopted = true;
            if let Some(decision) = audit.major_third_decision.take() {
                record_committed_render_major_third(decision, &key_signature_after_xml)?;
            }
        } else {
            key_signature_receipts.discard_unadopted(crate::master_state_identity::RenderDiscardReason::LosingCandidate);
        }
        audit
    } else {
        KeySignatureEnharmonicSpellingRenderWriteAudit {
            source_label: "keine finale Render-XML-Quelle".to_string(),
            output_path: initial_render.render_xml_trial_path.display().to_string(),
            evidence_intake_open: false,
            verdict: "key_signature_enharmonic_spelling_skipped_no_render_source".to_string(),
            ..KeySignatureEnharmonicSpellingRenderWriteAudit::default()
        }
    };
    if let Some(pre) = bridge_transition_pre.take() {
        let post = render_state.require_document("Metric M4 committed");
        render_final_chord_structural_plan.continue_rest_bridge_extensions(&pre, post)?;
    }
    let receipt_checkpoint_before_final_notation = render_state.document()
        .unwrap_or(&initial_render.pre_preview_render_xml_for_gap).to_owned();
    crate::audit_only::destructive_edit_attribution::observe_lineage_checkpoint(
        "MetricBeforeFinalRenderNotationAuthority",
        &receipt_checkpoint_before_final_notation,
    );
    initial_render.render_beam_custody.observe_handoff("before_final_chord_projection", render_state.document());
    let final_notation_authority = run_final_render_notation_authority_stage(
        FinalRenderNotationAuthorityStageInputs {
            render_state: &mut *render_state,
            final_render_source_available: initial_render.final_render_source_available,
            render_xml_trial_path: &initial_render.render_xml_trial_path,
            final_export_xml: &initial_render.final_export_xml,
            frozen_sounding_temporal_lane_plan:
                &initial_render.frozen_sounding_temporal_lane_plan,
            render_final_chord_structural_plan: &mut render_final_chord_structural_plan,
            frozen_sounding_material_attacks:
                &initial_render.frozen_sounding_material_attacks,
            render_pruned_final_chord_omissions:
                &render_pruned_final_chord_omissions,
        },
    )?;
    metric_clock = pipeline_stage_timing(
        &source.input_label, "MetricBeamAndFinalNotation/SpellingAndFinalRenderAuthority", metric_clock,
    );
    let receipt_checkpoint_after_final_notation = render_state.document()
        .unwrap_or(&initial_render.pre_preview_render_xml_for_gap).to_owned();
    crate::audit_only::destructive_edit_attribution::observe_lineage_checkpoint(
        "MetricAfterFinalRenderNotationAuthority",
        &receipt_checkpoint_after_final_notation,
    );
    initial_render.render_beam_custody.observe_handoff("after_final_notation_authority", render_state.document());
    let mut render_pdf_source_occurrence_continuation = final_notation_authority
        .final_pdf_source_occurrence_continuation
        .clone();
    // r342: CrossStaffHandProjectionReadability must consume the committed Staff/Voice
    // render state. r341 proved that an earlier projection can be overwritten by the
    // final notation authority even though the shared BeamHierarchy decision is sound.
    if initial_render.final_render_source_available {
        let committed_cross_staff_root = render_state.require_state_root("M5 post-FinalNotation");
        let committed_source_xml = committed_cross_staff_root.document().to_owned();
        let note_count_before = committed_source_xml.matches("<note").count();
        external_feedback_closure_render_write_audit.attempted = true;
        external_feedback_closure_render_write_audit.note_count_before = note_count_before;
        external_feedback_closure_render_write_audit.note_count_after = note_count_before;
        external_feedback_closure_render_write_audit.parse_after_ok = parse_musicxml(&committed_source_xml).is_ok();
        external_feedback_closure_render_write_audit.sounding_stable = true;
        external_feedback_closure_render_write_audit.verdict = "committed_cross_staff_beam_projection_no_change".to_owned();
        let (before_events, backup_forward_before_ok) =
            collect_render_xml_note_events(&committed_source_xml);
        let before_signature = render_visible_sounding_signature(&before_events);
        let mut committed_after_xml = committed_source_xml.clone();
        let (committed_cross_staff_stats, committed_cross_staff_receipt) =
            close_committed_cross_staff_beam_gestures(&mut committed_after_xml);
        let mut committed_cross_staff_receipts = crate::master_state_identity::RenderTransitionReceipts::new();
        committed_cross_staff_receipts.push_preserving(committed_cross_staff_receipt, &committed_after_xml);
        let changed = committed_after_xml != committed_source_xml;
        if changed {
            let (after_events, backup_forward_after_ok) =
                collect_render_xml_note_events(&committed_after_xml);
            let after_signature = render_visible_sounding_signature(&after_events);
            let invariant_green = parse_musicxml(&committed_source_xml).is_ok()
                && parse_musicxml(&committed_after_xml).is_ok()
                && backup_forward_before_ok
                && backup_forward_after_ok
                && before_signature == after_signature
                && note_count_before == committed_after_xml.matches("<note").count();
            if !invariant_green {
                crate::master_state_identity::count_render_closure_failure(crate::master_state_identity::RenderClosureMetric::CandidateCoverageFailures);
                committed_cross_staff_receipts.discard_unadopted(crate::master_state_identity::RenderDiscardReason::LosingCandidate);
                anyhow::bail!(
                    "CommittedCrossStaffBeamProjection: finaler Staff/Voice-Snapshot verletzt Parse/Cursor/Sounding/NoteCount-Invariante; kein Write"
                );
            }
            let transported_occurrence_continuation_result = render_pdf_source_occurrence_continuation
                .as_ref()
                .map(|continuation| {
                    structural_write_authority::transport_final_pdf_source_occurrence_continuation_through_committed_cross_staff_beam_projection(
                        continuation,
                        &committed_source_xml,
                        &committed_after_xml,
                        &render_final_chord_structural_plan,
                        &initial_render.frozen_sounding_temporal_lane_plan.frozen_serialized_voice_plan,
                        Some(&render_pruned_final_chord_omissions),
                    )
                })
                .transpose()
                .with_context(|| {
                    "CommittedCrossStaffBeamProjection durfte die FinalChord-Occurrence-Continuation nicht verÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¤ndern"
                });
            let transported_occurrence_continuation = match transported_occurrence_continuation_result {
                Ok(continuation) => continuation,
                Err(error) => {
                    crate::master_state_identity::count_render_closure_failure(crate::master_state_identity::RenderClosureMetric::CandidateCoverageFailures);
                    committed_cross_staff_receipts.discard_unadopted(crate::master_state_identity::RenderDiscardReason::LosingCandidate);
                    return Err(error);
                }
            };
            if render_pdf_source_occurrence_continuation.is_none() {
                crate::master_state_identity::count_render_closure_failure(crate::master_state_identity::RenderClosureMetric::CandidateCoverageFailures);
                committed_cross_staff_receipts.discard_unadopted(crate::master_state_identity::RenderDiscardReason::LosingCandidate);
                anyhow::bail!(
                    "CommittedCrossStaffBeamProjection kann ohne FinalChord-Occurrence-Continuation nicht kausal fortsetzen"
                );
            }
            render_state.adopt_transition(
                committed_cross_staff_root, &committed_after_xml, committed_cross_staff_receipts,
                structural_write_authority::RenderSinkKind::Checkpoint(structural_write_authority::RenderCheckpointSink::ExternalFeedbackClosure),
                |path, _pre, post| structural_write_authority::write_external_feedback_closure_checkpoint_authorized(path, post),
            ).with_context(|| "M5 CommittedCrossStaffBeamProjection sovereign adoption")?;
            render_pdf_source_occurrence_continuation = transported_occurrence_continuation;
            external_feedback_closure_render_write_audit.written = true;
            external_feedback_closure_render_write_audit.parse_after_ok = true;
            external_feedback_closure_render_write_audit.sounding_stable = true;
            external_feedback_closure_render_write_audit.note_count_after = note_count_before;
            external_feedback_closure_render_write_audit.verdict =
                "external_feedback_closure_written_render_xml_only".to_string();
            external_feedback_closure_render_write_audit.done_fragment.push_str(&format!(
                "; CommittedCrossStaffVoiceBeat {} Gruppen / {} Notenprojektionen nach finaler Staff/Voice-Authority",
                committed_cross_staff_stats.cross_staff_groups,
                committed_cross_staff_stats.rows_written,
            ));
            external_feedback_closure_render_write_audit.pipeline_line.push_str(&format!(
                " CommittedCrossStaffBeamProjection: Groups {}; Rows {}; BeamLevel1Rows {}; BeamLevel2Rows {}; FinalStaffVoiceSnapshot ja;",
                committed_cross_staff_stats.cross_staff_groups,
                committed_cross_staff_stats.rows_written,
                committed_cross_staff_stats.level1_rows,
                committed_cross_staff_stats.level2_rows,
            ));
        } else {
            committed_cross_staff_receipts.discard_unadopted(crate::master_state_identity::RenderDiscardReason::LosingCandidate);
        }
        external_feedback_closure_render_write_audit.cross_staff_beam_groups +=
            committed_cross_staff_stats.cross_staff_groups;
        external_feedback_closure_render_write_audit.beam_rows_written +=
            committed_cross_staff_stats.rows_written;
        external_feedback_closure_render_write_audit.beam_level1_rows +=
            committed_cross_staff_stats.level1_rows;
        external_feedback_closure_render_write_audit.beam_level2_rows +=
            committed_cross_staff_stats.level2_rows;
    }
    external_feedback_closure_render_write_audit.done_fragment = format!(
        "CommittedCrossStaffBeamProjection: {} Gruppen; {} Notenprojektionen; RenderXmlWrite {}",
        external_feedback_closure_render_write_audit.cross_staff_beam_groups,
        external_feedback_closure_render_write_audit.beam_rows_written,
        yes_no(external_feedback_closure_render_write_audit.written),
    );
    external_feedback_closure_render_write_audit.pipeline_line = format!(
        "CommittedCrossStaffBeamProjection: Attempted {}; Written {}; Groups {}; Rows {};",
        yes_no(external_feedback_closure_render_write_audit.attempted),
        yes_no(external_feedback_closure_render_write_audit.written),
        external_feedback_closure_render_write_audit.cross_staff_beam_groups,
        external_feedback_closure_render_write_audit.beam_rows_written,
    );
    let notation_voice_causal_lane_pressure_audit = {
        use crate::audit_only::notation_voice_causal_lane_pressure_audit::{
            build_notation_voice_causal_lane_pressure_audit_projection,
            NotationVoiceCanonicalOccurrenceIdentityRow,
            NotationVoiceCausalSourceEvidenceRow,
        };

        let attack_by_source = initial_render
            .frozen_sounding_material_attacks
            .iter()
            .filter(|attack| attack.exists)
            .map(|attack| (attack.source_event_id, attack))
            .collect::<std::collections::BTreeMap<_, _>>();
        let mut source_rows = Vec::<NotationVoiceCausalSourceEvidenceRow>::new();
        for lane_row in initial_render
            .frozen_sounding_temporal_lane_plan
            .rows
            .iter()
        {
            for member in lane_row.members.iter() {
                let Some(attack) = attack_by_source.get(&member.source_event_id).copied() else {
                    continue;
                };
                if attack.attack_id != member.attack_id {
                    continue;
                }
                let Ok(staff) = attack.staff.parse::<u8>() else {
                    continue;
                };
                if staff != lane_row.staff || !matches!(staff, 1 | 2) {
                    continue;
                }
                source_rows.push(NotationVoiceCausalSourceEvidenceRow {
                    source_event_id: member.source_event_id.0,
                    attack_id: member.attack_id.0,
                    measure: attack.measure,
                    onset: attack.onset,
                    pitch: attack.pitch,
                    staff,
                    absolute_start: lane_row.absolute_start,
                    absolute_end: lane_row.absolute_end,
                    technical_lane: lane_row.lane,
                });
            }
        }

        let occurrence_rows = render_pdf_source_occurrence_continuation
            .as_ref()
            .map(|continuation| {
                continuation
                    .declassified_occurrence_identity_rows()
                    .into_iter()
                    .map(|(
                        source_event_id,
                        attack_id,
                        measure,
                        pitched_ordinal,
                        materialization_kind_rank,
                        fragment_ordinal,
                    )| {
                        NotationVoiceCanonicalOccurrenceIdentityRow {
                            source_event_id,
                            attack_id,
                            measure,
                            pitched_ordinal,
                            materialization_kind_rank,
                            fragment_ordinal,
                        }
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let audit_xml = render_pdf_source_occurrence_continuation
            .as_ref()
            .map_or_else(
                || {
                    render_state.document().unwrap_or(&initial_render.pre_preview_render_xml_for_gap).to_string()
                },
                |continuation| continuation.xml().to_string(),
            );
        build_notation_voice_causal_lane_pressure_audit_projection(
            &audit_xml,
            &source_rows,
            &occurrence_rows,
            initial_render
                .frozen_sounding_temporal_lane_plan
                .authority_bound,
        )
    };

    metric_clock = pipeline_stage_timing(
        &source.input_label, "MetricBeamAndFinalNotation/CrossStaffAndVoiceReadback", metric_clock,
    );
    console_artifact_line(
        ConsoleArtifactLine::MasterMusicXml,
        format!(
            "schreibe kanonische Master-MusicXML {}",
            source.musicxml_out.display()
        ),
    );
    let artifact_progress_started = Instant::now();
    console_artifact_progress(
        ConsoleArtifactLine::MasterMusicXml,
        "Master-MusicXML schreiben",
        1,
        1,
        artifact_progress_started,
    );
    // TonalFrameFact: the only Render information #59/#60 consume, bound to
    // the Render snapshot this stage reads. The retired thread-local view is
    // compared once inside the binding; any divergence is fatal.
    let master_export_tonal_frame =
        structural_write_authority::bind_tonal_frame_fact_from_render_snapshot(
            render_state.document().map(str::to_owned),
        )
        .with_context(|| {
            "TonalFrameFact konnte nicht fail-closed an den Render-Snapshot gebunden werden"
        })?;
    let master_has_bound_render_tonal_frame = master_export_tonal_frame.is_some();
    let functional_master_respelling =
        structural_write_authority::FunctionalMasterRespellingOperation::new(
            canonical_master_functional_respelling_from_render,
        )
        .bind_tonal_frame(master_export_tonal_frame);
    let frozen_lane = &initial_render.frozen_sounding_temporal_lane_plan;
    let master_voice_label_alpha_audit =
        structural_write_authority::audit_musicxml_voice_label_binding_alpha(
            &initial_render.final_export_xml,
            &frozen_lane.final_chord_structural_plan,
            &frozen_lane.frozen_serialized_voice_plan,
            true,
        )
        .with_context(|| {
            "FrozenSerializedVoiceChordConstraintCutover Master-Label-Alpha-Gate konnte nicht ausgewertet werden"
        })?;
    if !master_voice_label_alpha_audit.green() {
        anyhow::bail!(
            "FrozenSerializedVoiceChordConstraintCutover Master-Label-Alpha-Gate blockiert: cases={} semantic_role_delta={} paired_binding_failures={} stale_binding_false_accepts={}",
            master_voice_label_alpha_audit.cases(),
            master_voice_label_alpha_audit.semantic_role_deltas(),
            master_voice_label_alpha_audit.paired_binding_failures(),
            master_voice_label_alpha_audit.stale_binding_false_accepts(),
        );
    }
    let final_chord_encoding_plan =
        structural_write_authority::bind_canonical_final_chord_encoding_plan(
            &initial_render.final_export_xml,
            &frozen_lane.final_chord_structural_plan,
            &frozen_lane.frozen_serialized_voice_plan,
            true,
        )
        .with_context(|| {
            "FrozenSerializedVoiceChordConstraintCutover konnte den Master-Kandidaten nicht an den kanonischen Plan binden"
        })?;
    let (final_chord_encoding_candidate, final_chord_encoding_receipt) =
        structural_write_authority::project_final_chord_encoding_plan(
            &initial_render.final_export_xml,
            &final_chord_encoding_plan,
        );
    let final_chord_encoding_candidate = final_chord_encoding_candidate.with_context(|| {
        "FinalChordEncodingPlan konnte den Master-Kandidaten nicht materialisieren"
    })?;
    let master_advances = final_chord_encoding_candidate.contains("<forward").then(||
        final_chord_encoding_plan.master_advance_book(
            &initial_render.final_export_xml, &final_chord_encoding_candidate,final_chord_encoding_receipt.as_ref()));
    let original_chains = final_chord_encoding_plan.continue_original_respelling_chains(
        &initial_render.final_export_xml, &final_chord_encoding_candidate,
        final_chord_encoding_receipt.as_ref(),
    );
    let mut final_chord_obligation_evidence = String::new();
    if let Err(error) = original_chains.append_final_chord_notation_obligations(
        &final_chord_encoding_candidate, &mut final_chord_obligation_evidence,
    ) {
        final_chord_obligation_evidence.push_str(&format!(
            "FinalChordNotationObligations: Unknown; {error}; canonical_role_authority=none\n"));
    }
    final_chord_encoding_plan.append_primary_beam_pair_readback(
        &mut final_chord_obligation_evidence,
        &frozen_lane.final_chord_structural_plan,
        &frozen_lane.actual_source_beam_binding,
        &frozen_lane.frozen_serialized_voice_plan,
        (&initial_render.final_export_xml, &final_chord_encoding_candidate,
            final_chord_encoding_receipt.as_ref()),
    );
    let pdf_render_requested = final_blockers == 0 && !no_pdf;
    // A Master fallback with a Render history keeps its established stem course.
    let direct_master = final_blockers == 0
        && render_state.document().is_none()
        && !final_notation_authority.final_render_source_available
        && !final_notation_authority.lower_clef_surface_materialization_audit.written;
    let mut h3_master_score = None;
    let master_stems = notation::project_master_stem_directions_with_h3(
        &final_chord_encoding_candidate, direct_master, |before, candidate, groups| {
            h3_master_score = render::H3ScorePlan::bind(before, candidate, groups);
            h3_master_score.is_some()
        },
    ).context("Master-Halsrichtungen konnten nicht an den FinalChord-Plan gebunden werden")?;
    let master_export_candidate = master_stems.as_ref()
        .map_or(final_chord_encoding_candidate.as_str(), |(xml, _)| xml.as_str());
    let stem_pass=(|| -> anyhow::Result<_> {
        if let Some((written,receipt))=&master_stems {
            receipt.validate_preserving_transition::<crate::pipeline::NotationPolishPreservingMint>(
                &final_chord_encoding_candidate,written)?;
        }
        let pass=etuschlopf::z1::projection::stem_course::observe(
            &final_chord_encoding_candidate,master_export_candidate)
            .map_err(|why|anyhow::anyhow!("{why:?}"))?;
        Ok((pass,crate::sha256::hex(master_export_candidate.as_bytes())))
    })();
    let mut original_chains = if let Some((post, receipt)) = master_stems.as_ref() {
        original_chains.through_master_stems(&final_chord_encoding_candidate, post, receipt)
    } else {
        original_chains
    };
    original_chains.enable_original_respelling_trace();
    let master_respelling_readback = original_chains.clone();
    let functional_master_respelling = functional_master_respelling.bind_original_chains(original_chains);
    let (master_written, master_export_fifths_receipt, functional_respelling_receipt) =
        structural_write_authority::write_master_musicxml_output_authorized(
            &source.musicxml_out,
            master_export_candidate,
            functional_master_respelling,
        );
    master_written.with_context(|| {
        format!(
            "Konnte MusicXML-Ausgabe nicht schreiben: {}",
            source.musicxml_out.display()
        )
    })?;
    key_signature_enharmonic_spelling_render_write_audit.master_original_respelling_evidence =
        master_respelling_readback.adopted_original_respelling_evidence(
            master_export_candidate, master_has_bound_render_tonal_frame,
            master_export_fifths_receipt.as_ref(), functional_respelling_receipt.as_ref(),
        );
    // Diagnostic sibling only. Neither a source of approval nor a fallback.
    let source_plan_master = (|| -> anyhow::Result<_> {
        let canonical = &frozen_lane.final_chord_structural_plan;
        let (original, _) = canonical.z1_original(&initial_render.final_export_xml)?;
        let (document, heads) = master_respelling_readback.source_plan_master(
            canonical.source_plan_received()?, &original, master_export_candidate,
            master_export_fifths_receipt.as_ref(), functional_respelling_receipt.as_ref(),
        )?;
        let by_source = initial_render.frozen_sounding_material_attacks.iter()
            .filter(|a| a.exists).map(|a| (a.source_event_id.0, a))
            .collect::<std::collections::BTreeMap<_,_>>();
        anyhow::ensure!(by_source.len()==initial_render.frozen_sounding_material_attacks.iter()
            .filter(|a|a.exists).count(), "duplicate frozen source");
        let mut covered = std::collections::BTreeSet::new();
        for head in &heads {
            let id = usize::try_from(head.source)?;
            let attack = by_source.get(&id).ok_or_else(||anyhow::anyhow!("absent attack {id}"))?;
            let source_event = notation_time.source_event(id)?;
            let written = notation_time.event(id)?;
            anyhow::ensure!(attack.attack_id.0 as u64==head.attack && source_event.midi==attack.pitch
                && source_event.pos>=0 && source_event.len>0 && source_event.pos.checked_add(source_event.len).is_some()
                && notation_time.source_domain.divisions>0
                && match written.kind {
                    crate::midi::notation_time::NotationEventKind::Grace{host} =>
                        attack.is_grace && written.len==0 && by_source.get(&host).is_some_and(|a|!a.is_grace)
                        && notation_time.event(host)?.pos==written.pos,
                    crate::midi::notation_time::NotationEventKind::Regular =>
                        !attack.is_grace && written.len>0 && written.pos.checked_add(written.len).is_some(),
                    crate::midi::notation_time::NotationEventKind::PlaybackOnly => false,
                }, "source/attack clock mismatch {id}");
            covered.insert(id);
        }
        anyhow::ensure!(covered.len()==by_source.len(),"unrepresented frozen attack");
        let mut missing=Vec::new();
        for i in 0..notation_time.events.len() {
            notation_time.source_event(i)?;
            notation_time.event(i)?;
            if !covered.contains(&i) && !notation_time.declared_playback(i) {missing.push(i);}
        }
        anyhow::ensure!(missing.is_empty(), "sources without active coverage {missing:?}");
        anyhow::ensure!(!notation_time.has_open_durations(), "unresolved durations");
        Ok((document,heads,covered.len()))
    })();
    let committed_master_export = CommittedMasterExport::realize(
        &initial_render.final_export_xml,
        &final_chord_encoding_candidate,
        final_chord_encoding_receipt,
        master_stems,
        master_export_fifths_receipt,
        functional_respelling_receipt,
    );
    let committed_master_source =
        render::final_pdf_source_commit::bind_committed_master_source_before_renderer_authorized(
            &source.musicxml_out,
        );
    let committed_master_xml = committed_master_source
        .committed_xml()
        .map(str::to_string)
        .with_context(|| {
            format!(
                "RendererFeasibilityCommittedSourcePhase konnte committed Master-Quelle nicht binden: {}",
                source.musicxml_out.display()
            )
        })?;
    let _ = validate_musicxml_export_semantics_from_xml(
        &source.musicxml_out,
        &committed_master_xml,
    )?;
    // The written Master file is an artifact witness only: its bytes must equal
    // the in-memory export realized from the owners' EXACT scripts.
    if committed_master_xml != committed_master_export.document() {
        master_state_identity::master_sovereignty_violation(
            "MasterExport: written Master artifact bytes differ from the realized owner export",
        );
    }

    if let Some((receipt, seal)) = &frozen_lane.early_voices {
        receipt.read(*seal)?;
        let (document, heads, _) = source_plan_master.as_ref().map_err(|error|
            anyhow::anyhow!("VoicePlanV/Master: {error:#}"))?;
        anyhow::ensure!(document == &committed_master_xml, "VoicePlanV/Master: foreign document");
        receipt.verify_xml("Master", document, heads.iter()
            .map(|head| (head.source as usize, head.bytes.clone())))?;
        eprintln!("VoicePlanV: stage=Master seal={seal:016x} heads={}", heads.len());
    }
    match &source_plan_master {
        Ok((document, heads, count)) if document == &committed_master_xml => {
            final_chord_obligation_evidence.push_str(&format!(
                "SourcePlanMaster: bound_sources={count} heads={} print=unchecked authority=none\n", heads.len()));
        }
        Ok(_) => final_chord_obligation_evidence.push_str(
            "SourcePlanMaster: blocked master bytes differ authority=none\n"),
        Err(error) => final_chord_obligation_evidence.push_str(&format!(
            "SourcePlanMaster: blocked {error} authority=none\n")),
    }
    // The existing phrase owner receives the same freshly committed Master
    // bytes as before, now before technical Render channel closure. In a cold
    // project this artifact does not exist at InitialRender entry.
    let phrase_capture_start = std::time::Instant::now();
    capture_phrase_boundary_evidence_foundation(source, &committed_master_xml);
    let _ = pipeline_stage_timing(&source.input_label, "PhraseBoundaryEvidenceCapture", phrase_capture_start);

    metric_clock = pipeline_stage_timing(
        &source.input_label, "MetricBeamAndFinalNotation/MasterExport", metric_clock,
    );
    let render_pdf_source_evidence_ledger = RenderPdfSourceEvidenceLedger::new([
        (
            final_notation_authority
                .authorized_writer_entry_boundary_audit
                .write_produced(),
            "Render-MusicXML nach AuthorizedCursorNeutralWriter",
        ),
        (
            final_notation_authority
                .lower_clef_surface_materialization_audit
                .written,
            "Render-XML nach TypedLowerClefSurfaceMaterialization",
        ),
        (
            rest_and_articulation
                .piano_final_rest_glyph_canonical_height_write_audit
                .written,
            "Render-XML nach PianoFinalRestGlyphCanonicalHeightRenderWrite",
        ),
        (
            rest_and_articulation
                .fragmented_rest_chain_transactional_write_trial
                .written,
            "Render-XML nach FragmentedRestChainTransactionalWrite",
        ),
        (
            initial_render
                .final_visible_rest_role_purge_and_vertical_placement_write_audit
                .written,
            "Render-XML nach RestGlyphVisualEnvelopeStandardFix",
        ),
        (
            initial_render
                .strict_visible_rest_arithmetic_materializer_trial
                .written,
            "Render-XML nach FinalRestClosureByInvariantProof",
        ),
        (
            initial_render
                .strict_staff_local_release_completeness_trial
                .written,
            "Render-XML nach StrictStaffOverfullCoverageNormalization",
        ),
        (
            rest_and_articulation
                .wav_truth_binding_clear_tiny_accent_render_write_audit
                .written,
            "Render-XML nach WavTruthBindingClearAccentRenderWrite",
        ),
        (
            external_feedback_closure_render_write_audit.written,
            "Render-XML nach ExternalFeedbackClosureRenderWrite",
        ),
        (
            rest_and_articulation
                .external_notation_feedback_beam_variant_a_tiny_render_write_audit
                .written,
            "Render-XML nach ExternalNotationFeedbackBeamVariantATinyRenderWriteWithPdfReadback",
        ),
        (
            rest_and_articulation
                .single_clear_staccato_render_write_audit
                .written,
            "Render-XML nach SingleClearStaccatoRenderWriteWithPlacementReadback",
        ),
        (
            initial_render.external_feedback_safe_notation_write_audit.written,
            "Render-XML nach TieMergeAccountingAndTrueTransactionalRestCoalesce",
        ),
        (
            initial_render.upper_staff_final_duplicate_rest_rewrite_written,
            "Render-XML nach UpperStaffDuplicateRestIntervalForwardRewriteProof",
        ),
        (
            initial_render.cursor_lane_end_invariant_repair_audit.reanchor_contract_active
                && final_notation_authority.final_render_source_available,
            "Render-XML nach CursorLaneReanchorRestVisibilityContract",
        ),
        (
            initial_render
                .lower_staff_secondary_reanchored_lane_rest_visibility_suppression_trial
                .written,
            "Render-XML nach ReanchorRestVisibilitySafetyNet",
        ),
        (
            initial_render
                .lower_staff_visible_rhythm_rest_lane_trial
                .written,
            "Render-XML nach UpperStaffDuplicateRestIntervalForwardRewriteProof",
        ),
        (
            initial_render.cross_staff_hand_role_materialization_trial.written,
            "Render-XML nach CrossStaffHandRoleMaterializationTrial",
        ),
        (
            initial_render.behind_bars_rule_check_rest_and_tie_audit.written,
            "Render-XML nach BehindBarsRestAndTieAudit",
        ),
        (
            initial_render.render_xml_pruned_pdf_trial.pdf_source_selected,
            "Render-XML",
        ),
        (
            key_signature_enharmonic_spelling_render_write_audit.written,
            "MusicXML",
        ),
    ]);
    // Boundary eligibility: only these two Rest/Articulation values survive their
    // final productive consumer. They remain local variables until the single
    // MetricFinalNotationReleaseEvidence contract is assembled at stage exit.
    let RestAndArticulationRenderStageOutcome {
        repair_loop_invocation_evidence,
        ..
    } = rest_and_articulation;
    let render_xml_candidate = render_state.document().map(str::to_string);
    // r48 committed-plan single-owner runtime closure: keep PDF-source adoption inside the already-live
    // Metric/FinalNotation owner. Do not introduce a new writer-reachable
    // helper outside StructuralWriteAuthority. The decision consumes only the
    // in-memory snapshot and existing writer-boundary evidence.
    let mut authorized_writer_entry_boundary_audit = final_notation_authority
        .authorized_writer_entry_boundary_audit
        .clone();
    let mut render_xml_selected_for_pdf = render_pdf_source_evidence_ledger.render_requested();
    let mut render_xml_pdf_source_raw_cursor_evidence =
        RenderXmlPdfSourceRawCursorGuardEvidence::default();
    let mut authorized_writer_candidate_file_exact_match = false;
    let mut render_occurrence_continuation_file_exact_match = false;
    if render_xml_selected_for_pdf {
        if let Some(render_xml_candidate) = render_xml_candidate.as_deref() {
            authorized_writer_candidate_file_exact_match =
                authorized_writer_entry_boundary_audit.write_produced()
                    && render_xml_candidate
                        == final_notation_authority.authorized_writer_candidate_xml.as_str();
            render_occurrence_continuation_file_exact_match =
                render_pdf_source_occurrence_continuation
                    .as_ref()
                    .is_some_and(|continuation| continuation.xml() == render_xml_candidate);
            let render_raw_rows = scan_raw_cursor_xml("RenderXML", render_xml_candidate);
            let render_hard = render_raw_rows
                .iter()
                .filter(|row| row.hard_violation)
                .count();
            let render_max_overflow = render_raw_rows
                .iter()
                .map(|row| (row.cursor_max - row.expected_duration).max(0))
                .max()
                .unwrap_or(0);
            let render_partial_backups: usize = render_raw_rows
                .iter()
                .map(|row| row.partial_backup_count)
                .sum();
            let render_post_expected: usize = render_raw_rows
                .iter()
                .map(|row| row.post_expected_events)
                .sum();
            let render_raw_green = render_hard == 0
                && render_max_overflow == 0
                && render_partial_backups == 0
                && render_post_expected == 0;
            render_xml_pdf_source_raw_cursor_evidence =
                RenderXmlPdfSourceRawCursorGuardEvidence {
                    checked: true,
                    green: render_raw_green,
                    measures: render_raw_rows.len(),
                    hard_violations: render_hard,
                    max_overflow: render_max_overflow,
                    partial_backups: render_partial_backups,
                    post_expected_events: render_post_expected,
                };
            if !render_raw_green {
                render_xml_selected_for_pdf = false;
            }
        } else {
            render_xml_selected_for_pdf = false;
            render_xml_pdf_source_raw_cursor_evidence =
                RenderXmlPdfSourceRawCursorGuardEvidence {
                    checked: true,
                    green: false,
                    ..RenderXmlPdfSourceRawCursorGuardEvidence::default()
                };
        }
    }

    let semantic_lower_clef_pdf_force_reason =
        semantic_lower_clef_pdf_render_input_force_reason(
            final_notation_authority
                .lower_clef_surface_materialization_audit
                .written,
            &source.musicxml_out,
            &initial_render.render_xml_trial_path,
        );
    if semantic_lower_clef_pdf_force_reason.is_some() {
        render_xml_selected_for_pdf = true;
    }

    if authorized_writer_entry_boundary_audit.write_produced() {
        let authorized_writer_adoption_release_green = render_xml_pdf_source_raw_cursor_evidence
            .checked
            && render_xml_pdf_source_raw_cursor_evidence.green
            && authorized_writer_entry_boundary_audit.renderer_contiguity_green()
            && final_notation_authority
                .authorized_materialization_equivalence_audit
                .green()
            && authorized_writer_candidate_file_exact_match
            && render_occurrence_continuation_file_exact_match;
        render_xml_selected_for_pdf = authorized_writer_adoption_release_green;
    }
    anyhow::ensure!(!direct_master || !render_xml_selected_for_pdf,
        "Direct Master stem projection lost its exclusive print-source binding");

    let pdf_source_label = if render_xml_selected_for_pdf {
        render_pdf_source_evidence_ledger.selected_label()
    } else {
        "MusicXML"
    };
    let authorized_writer_pdf_source_selected =
        authorized_writer_entry_boundary_audit.write_produced() && render_xml_selected_for_pdf;
    authorized_writer_entry_boundary_audit.bind_pdf_source_adoption_truth(
        render_xml_pdf_source_raw_cursor_evidence.checked
            && render_xml_pdf_source_raw_cursor_evidence.green,
        final_notation_authority
            .renderer_cross_staff_beam_capability_audit
            .green(),
        final_notation_authority
            .authorized_materialization_equivalence_audit
            .green(),
        authorized_writer_candidate_file_exact_match,
        authorized_writer_pdf_source_selected,
        pdf_source_label,
    );
    let render_write_pdf_source_adoption_truth_gate_audit =
        build_render_write_pdf_source_adoption_truth_gate(
            "AuthorizedCursorNeutralWriter",
            !no_pdf,
            authorized_writer_entry_boundary_audit.write_produced(),
            render_xml_pdf_source_raw_cursor_evidence,
            authorized_writer_entry_boundary_audit.renderer_contiguity_green(),
            final_notation_authority
                .renderer_cross_staff_beam_capability_audit
                .green(),
            final_notation_authority
                .authorized_materialization_equivalence_audit
                .green(),
            authorized_writer_candidate_file_exact_match,
            authorized_writer_pdf_source_selected,
            pdf_source_label,
        );
    let render_write_pdf_source_adoption_truth_gate_blocks_release =
        render_write_pdf_source_adoption_truth_gate_audit.blocks_release;

    crate::master_state_identity::record_render_stage_boundary(
        crate::master_state_identity::RenderStageBoundary::PdfSourceSelection);
    metric_clock = pipeline_stage_timing(
        &source.input_label, "MetricBeamAndFinalNotation/PdfSourceAdoption", metric_clock,
    );
    let mut render_pdf_source_voice_plan = initial_render
        .frozen_sounding_temporal_lane_plan
        .frozen_serialized_voice_plan
        .clone();
    let mut approved_phrase_occurrence_course = None;
    let mut primary_beam_voice_partition_plan:
        Option<structural_write_authority::PrimaryBeamVoicePartitionBoundPlan> = None;

    let notation_target = NotationCompletionTarget::select(
        final_blockers == 0, render_xml_selected_for_pdf, pdf_render_requested,
    );
    if notation_target.closes_render() {
        let baseline_occurrence_continuation = render_pdf_source_occurrence_continuation
            .as_ref()
            .with_context(|| {
                "PrimaryBeamVoicePartition baseline lost FinalChord occurrence continuation"
            })?;
        approved_phrase_occurrence_course = Some(structural_write_authority::approve_phrase_occurrence_course(
            baseline_occurrence_continuation,
            &crate::audit_only::phrase_boundary_evidence::pending_visual_notation_intents(),
        )?);
        // A print request cannot select a different voice assignment. Derive
        // it once from the same bound occurrences, before every H3 trial.
        let plan = structural_write_authority::bind_primary_beam_voice_partition_plan(
            structural_write_authority::PrimaryBeamVoicePartitionBindingContext {
                source_continuation: baseline_occurrence_continuation,
                voice_plan: &render_pdf_source_voice_plan,
            },
        )?;
        if plan.scope_candidates() > 0 {
            primary_beam_voice_partition_plan = Some(plan);
        }

        // Preserve the cohort census for diagnostics. It observes exact XML
        // positions only, after the decision. No print or geometry is read.
        let scope_projection = &initial_render
            .frozen_sounding_temporal_lane_plan
            .notation_voice_pre_serialization_constraint_audit;
        let repair_candidates = scope_projection
            .metric_line_candidates()
            .iter()
            .filter_map(|candidate| {
                let closed_matches = scope_projection
                    .closed_candidates()
                    .iter()
                    .filter(|closed| {
                        closed.staff == candidate.staff
                            && closed.source_event_ids == candidate.source_event_ids
                            && closed.members == candidate.members
                    })
                    .collect::<Vec<_>>();
                if closed_matches.len() != 1 {
                    return None;
                }
                let closed = closed_matches[0];
                if !scope_projection
                    .pre_final_primary_beam_exact_proof_chain_ids()
                    .contains(&closed.proof_chain_id)
                {
                    return None;
                }
                let receipts = scope_projection
                    .canonical_primary_beam_owner_receipts()
                    .iter()
                    .filter(|receipt| receipt.proof_chain_id == closed.proof_chain_id)
                    .collect::<Vec<_>>();
                if receipts.len() != 1 {
                    return None;
                }
                let receipt = receipts[0];
                if receipt.event_count != candidate.members.len()
                    || receipt.primary_states.len() != candidate.members.len()
                {
                    return None;
                }
                let target_evidence = scope_projection
                    .materialization_safety_primary_target_evidence_rows()
                    .iter()
                    .filter(|row| row.metric_line_id == candidate.metric_line_id)
                    .collect::<Vec<_>>();
                if target_evidence.len() != 1 {
                    return None;
                }
                let target_evidence = target_evidence[0];
                Some(structural_write_authority::PrimaryBeamVoicePartitionRepairCandidate::new(
                    candidate.metric_line_id.clone(),
                    candidate
                        .members
                        .iter()
                        .map(|member| (member.source_event_id, member.attack_id))
                        .collect(),
                    candidate.measure,
                    candidate.staff,
                    receipt
                        .primary_states
                        .iter()
                        .map(|state| (*state).to_string())
                        .collect(),
                    (
                        target_evidence.target_primary_source_event_id,
                        target_evidence.target_primary_attack_id,
                    ),
                    target_evidence.target_channel,
                ))
            })
            .collect::<Vec<_>>();

        for cohort in structural_write_authority::primary_beam_voice_partition_renderer_cohorts(
            baseline_occurrence_continuation,
            &repair_candidates,
        ) {
            let unusual = crate::audit_only::original_beam_diagnostics::record(
                crate::audit_only::original_beam_diagnostics::Observation::CohortProject,
            );
            if unusual || crate::audit_only::original_beam_diagnostics::detail_requested_for_measure(cohort.measure()) {
                eprintln!(
                    "OriginalBeamCohortProject: project={}; group={}; measure={}; staff={}; pitched_ordinals={:?}; origin=actual_owner_continuation; authority=none",
                    source.input_label, cohort.metric_line_id(), cohort.measure(),
                    cohort.staff(), cohort.pitched_ordinals(),
                );
            }
        }
    }

    // Retract only the real metric continuation operation whose carried connection would be
    // separated by this already-bound simultaneous assignment. The existing
    // metric continuation owner and its typed sink still own every beam write.
    // r1484: provisional bridges are decided here even without a late plan; if
    // their custody never reached this continuation the run fails visibly.
    anyhow::ensure!(render_pdf_source_occurrence_continuation.is_some()
        || !render_final_chord_structural_plan.has_provisional_rest_bridges(),
        "Provisional rest bridge reached no withdrawal decision");
    let provisional_without_plan = primary_beam_voice_partition_plan.is_none()
        && render_pdf_source_occurrence_continuation.as_ref()
            .is_some_and(|course| course.has_provisional_rest_bridges());
    if let (Some(plan_or_fallback), Some(course)) = (
        primary_beam_voice_partition_plan.as_ref().map(Some).or(provisional_without_plan.then_some(None)),
        render_pdf_source_occurrence_continuation.as_ref())
    {
        let guard = match plan_or_fallback {
            Some(plan) => render_final_chord_structural_plan.bind_rest_bridge_withdrawal(course, plan)?,
            None => render_final_chord_structural_plan.bind_provisional_rest_bridge_fallback(course)?,
        };
        let root = render_state.require_state_root("Bound rest bridge withdrawal");
        anyhow::ensure!(root.document() == course.xml(), "Bridge withdrawal Main/source mismatch");
        let ((post, audit), receipt, pending) = realize_metric_rest_continuation(
            course.xml(), "carried metric continuation connection before bound final voice assignment",
            &initial_render.render_xml_trial_path, &guard);
        anyhow::ensure!(pending.is_none(), "Bridge withdrawal may not mint replacement extension evidence");
        if audit.written {
            let carried = course.through_rest_bridge_withdrawal(&post, &guard,
                receipt.as_ref().context("Bridge withdrawal lacks owner receipt")?)?;
            render_state.adopt_metric_rest_continuation(root, &post, receipt.context("Metric rest continuation lacks its owner receipt")?)?;
            render_pdf_source_occurrence_continuation = Some(carried);
        } else {
            let mut chain = crate::master_state_identity::RenderTransitionReceipts::new();
            chain.push_preserving(receipt, &post);
            chain.discard_unadopted(crate::master_state_identity::RenderDiscardReason::LosingCandidate);
        }
    }

    // The same metric continuation owner receives only wholly unowned connections in the actual
    // FinalChord output. Established/provisional early connections stay intact.
    if render_xml_selected_for_pdf {
        let course = render_pdf_source_occurrence_continuation.as_ref()
            .context("Projected metric continuation source lost occurrence continuation")?;
        let root = render_state.require_state_root("Projected metric continuation current State");
        anyhow::ensure!(root.document() == course.xml(), "Projected metric continuation Main/source mismatch");
        let mut guard = render_final_chord_structural_plan.bind_projected_bridge_voice_guard(
            course, &render_pdf_source_voice_plan, primary_beam_voice_partition_plan.as_ref(),
            &render_pruned_final_chord_omissions)?;
        guard.bind_rest_bridge_main_state(render_state);
        let ((post, mut audit), receipt, pending) = realize_metric_rest_continuation(
            course.xml(), "actual FinalChord output before primary beam voice assignment",
            &initial_render.render_xml_trial_path, &guard);
        if audit.written {
            anyhow::ensure!(receipt.is_some(), "Projected metric continuation lacks owner receipt");
            render_state.adopt_metric_rest_continuation(root, &post, receipt.context("Metric rest continuation lacks its owner receipt")?)?;
            let carried = render_final_chord_structural_plan.adopt_projected_rest_bridge_output(
                course, pending, render_state, &render_pdf_source_voice_plan,
                &render_pruned_final_chord_omissions)?;
            render_pdf_source_occurrence_continuation = Some(carried);
        } else {
            let mut chain = crate::master_state_identity::RenderTransitionReceipts::new();
            chain.push_preserving(receipt, &post);
            chain.discard_unadopted(crate::master_state_identity::RenderDiscardReason::LosingCandidate);
        }
        if audit.written {
            let early = &rest_and_articulation.external_notation_feedback_beam_variant_a_tiny_render_write_audit;
            audit.target_rows += early.target_rows;
            audit.written_rows += early.written_rows;
            audit.beam_level1_rows += early.beam_level1_rows;
            audit.beam_level2_rows += early.beam_level2_rows;
            audit.done_fragment = format!("{}; PostProjectionmetric continuation: {}", early.done_fragment, audit.done_fragment);
            audit.pipeline_line = format!("{} PostProjectionmetric continuation: {}", early.pipeline_line, audit.pipeline_line);
            rest_and_articulation.external_notation_feedback_beam_variant_a_tiny_render_write_audit = audit;
        }
    }

    metric_clock = pipeline_stage_timing(
        &source.input_label, "MetricBeamAndFinalNotation/BeamPartitionAndContinuation", metric_clock,
    );
    // Boundary eligibility: the complete FinalRenderNotationAuthorityStageOutcome
    // remains local through its writer/source-adoption consumers. Only the remaining
    // live audits survive until the single release-evidence contract is assembled.
    let FinalRenderNotationAuthorityStageOutcome {
        final_render_source_available: terminal_render_source_available,
        lower_clef_surface_materialization_audit,
        ..
    } = final_notation_authority;
    let written_sources = {
        use etuschlopf::vertrag::{Source,Time};
        let time = |x| Time::new(x,crate::source_event::CANONICAL_DIVISIONS as u64)
            .map_err(|why|anyhow::anyhow!("{why:?}"));
        (0..notation_time.events.len()).map(|i| -> anyhow::Result<_> {
            let raw = notation_time.source_event(i)?;
            let n = notation_time.event(i)?;
            Ok(Source{id:i as u64, midi:u8::try_from(raw.midi)?, onset:time(n.pos)?,
                end:time(n.pos.checked_add(n.len).context("written clock overflow")?)?,inactive:notation_time.declared_playback(i).then(|| "v2 playback".into())})
        }).collect::<anyhow::Result<Vec<_>>>()
    };
    // Bind the live inputs before entering the two output paths. Missing
    // print input stays distinct from a separately bound identical document.
    let raw_print = if render_xml_selected_for_pdf {render_state.document()} else {None};
    for (stage,xml) in [("origin",Some(initial_render.final_export_xml.as_str())),
        ("master",Some(committed_master_xml.as_str())),("print",raw_print)] {
        let detail = match xml {
            Some(data) => format!("sha256={} advances={} read={:?}",
                crate::sha256::hex(data.as_bytes()), data.matches("<forward").count(),
                etuschlopf::z1::inspect_surface(data)),
            None => "separate_source=absent".to_owned(),
        };
        let row=format!("SourcePlanInput: stage={stage} {detail} authority=none");
        eprintln!("{row}");
        final_chord_obligation_evidence.push_str(&format!("{row}\n"));
    }
    let early_master = || -> anyhow::Result<_> {
        let (doc,heads,_) = source_plan_master.as_ref().map_err(|why|anyhow::anyhow!("{why}"))?;
        anyhow::ensure!(doc==&committed_master_xml,"master changed");
        Ok(etuschlopf::z1::Snapshot{xml:doc,heads:heads.clone()})
    };
    let early_print = || -> anyhow::Result<_> {
        let xml=raw_print.context("no separate print source selected")?;
        let course=render_pdf_source_occurrence_continuation.as_ref().context("missing print course")?;
        let print=course.z1_snapshot()?;
        anyhow::ensure!(xml==print.xml,"stale print course");
        Ok(print)
    };
    // Diagnostic only. Neither neighbour depends on success of the other.
    // In particular, master-only output has no second independent receipt.
    for (edge, first) in [("origin-master",true),("master-print",false)] {
        let report=(|| -> anyhow::Result<_> {
            let sources=written_sources.as_ref().map_err(|why|anyhow::anyhow!("{why}"))?;
            let master=early_master()?;
            let (left,right) = if first {
                let (original,_)=frozen_lane.final_chord_structural_plan.z1_original(&initial_render.final_export_xml)?;
                (original,master)
            } else {
                (master,early_print()?)
            };
            etuschlopf::z1::inspect_bound_pair(sources,&frozen_lane.source_plan_warnings,&left,&right)
                .map_err(|why|anyhow::anyhow!("{why:?}"))
        })();
        let detail=match report {
            Ok(r)=>format!("z1={:?} geometry={:?} changes={} parts={:?}",r.comparison,r.geometry,r.changes.len(),r.changes),
            Err(why)=>format!("unavailable reason={why:#}"),
        };
        let row=format!("SourcePlanPair: edge={edge} {detail} authority=none");
        eprintln!("{row}");
        final_chord_obligation_evidence.push_str(&format!("{row}\n"));
    }
    // Independent observations of the two actual writers. This occurs before
    // the H3 oracle. Failure cannot authorize a cursor in the source reader.
    let advance_books = || -> anyhow::Result<_> {
        let m = master_advances.as_ref().context("no master rest projection")?
            .as_ref().map_err(|why|anyhow::anyhow!("master: {why}"))?;
        let p = render_pdf_source_occurrence_continuation.as_ref().context("no print course")?.rest_advances()?;
        Ok((m,p))
    };
    let mut verified_clocks = None;
    let mut advance_failure = None;
    let mut projected_plan=None;
    let mut rest_forecast=None;
    let advance_check = (|| -> anyhow::Result<_> {
        let (m,p)=advance_books()?;
        let master=early_master()?;
        let print=early_print()?;
        let pair=m.bind(p,&master,&print)?;
        let early=pair.verify(m,p,&master,&print)?;
        let (original,_)=frozen_lane.final_chord_structural_plan.z1_original(&initial_render.final_export_xml)?;
        let sources=written_sources.as_ref().map_err(|why|anyhow::anyhow!("{why}"))?;
        // A live pair is required. Neither the inventory nor a successful
        // raw parse can substitute for the two cursor books and voice owner.
        if !early[0].is_empty() {
            projected_plan=Some(early_source_plan::project(sources,&frozen_lane.source_plan_warnings,
                &original,&master,&print,&early,(&frozen_lane.frozen_serialized_voice_plan,notation_time)));
        }
        let checks=etuschlopf::z1::compare_rest_advances(sources,&original,&master,&print,&early);
        let strict=etuschlopf::z1::audit_origin_advances(
            sources,&frozen_lane.source_plan_warnings,&original,&master,&print,&early);
        if let Err(why)=&strict {
            advance_failure=Some(format!("Quellplan mit bestätigten Vorschüben {why:?}"));
        }
        let report=format!("{}ForwardPreflight: matched={} comparison={checks:?} authority=none\nForwardPlanAudit: stage=early matched={} check={strict:?} authority=none\n",pair.report(m,p),early[0].len(),early[0].len());
        eprintln!("{}",report.trim_end());
        final_chord_obligation_evidence.push_str(&report);
        verified_clocks=Some(early);
        Ok(pair)
    })();
    if let Err(why)=&advance_check {
        let message=format!("ForwardOrigin: unavailable reason={why:#} authority=none");
        eprintln!("{message}");
        final_chord_obligation_evidence.push_str(&format!("{message}\n"));
    }
    let (print_history,mut local_print,mixed_history)=crate::master_state_identity::print_cursor::finish_observed(
        &initial_render.final_export_xml, &committed_master_xml, raw_print);
    let status=match &print_history {
        Ok((rows,retired,restored))=>format!("checked retired={retired} restored={restored} surviving={}",rows.len()),
        Err(why)=>format!("unavailable {why:#}"),
    };
    let row=format!("PrintCursorHistory: {status} print_permission=none");
    eprintln!("{row}");
    final_chord_obligation_evidence.push_str(&format!("{row}\n"));
    if let Ok((rows,_,_))=&print_history {
        for r in rows {
            let item=format!("PrintCursorSpan: bytes={}..{} bar={} unit={} staff={} voice={:?} at={} end={} print_permission=none",
                r.bytes.start,r.bytes.end,r.bar,r.unit,r.staff,r.voice,r.at,r.end);
            eprintln!("{item}");
            final_chord_obligation_evidence.push_str(&format!("{item}\n"));
        }
    }
    // A verified note clock can survive an unresolved rest, notation or
    // beam comparison on a different surface. It never grants print rights.
    for (slot,stage) in ["master","print"].into_iter().enumerate() {
        let bound=(|| -> anyhow::Result<_> {
            let sources=written_sources.as_ref().map_err(|why|anyhow::anyhow!("{why}"))?;
            let (origin,_)=frozen_lane.final_chord_structural_plan.z1_original(&initial_render.final_export_xml)?;
            let target=if slot==0 {early_master()?} else {early_print()?};
            let proof=verified_clocks.as_ref().map_or(&[][..],|p|p[slot].as_slice());
            let receipt=if slot==1 && verified_clocks.is_none() && let Ok((rows,_,_))=&print_history {
                let groups=etuschlopf::z1::projection::printed_groups(sources,&origin,&target,rows);
                let check=format!("PrintCursorNotation: full_read={groups:?} print_permission=none");
                eprintln!("{check}");
                final_chord_obligation_evidence.push_str(&format!("{check}\n"));
                etuschlopf::z1::projection::timed_print(sources,&origin,&target,rows)
            }else{
                let strict=etuschlopf::z1::projection::timed_pair(sources,&origin,&target,proof);
                if let Err(why)=&strict {
                    final_chord_obligation_evidence.push_str(&format!(
                        "PairedClockNotation: target={stage} full_read={why:?} print_permission=none\n"));
                    etuschlopf::z1::projection::master_clock(sources,&origin,&target,proof)
                } else {strict}
            }.map_err(|why|anyhow::anyhow!("{why:?}"))?;
            Ok(format!("verified {receipt:?} origin_sha256={} target_sha256={}",
                crate::sha256::hex(origin.xml.as_bytes()),crate::sha256::hex(target.xml.as_bytes())))
        })();
        let status=bound.unwrap_or_else(|why|format!("unresolved {why:#}"));
        let row=format!("SourceTimeProof: target={stage} {status} print_permission=none");
        eprintln!("{row}");
        final_chord_obligation_evidence.push_str(&format!("{row}\n"));
    }
    // No selected second writer: keep the actual master clock observable
    // even if the full reading stops earlier at a beam conflict.
    if raw_print.is_none() {
        let clock=(|| -> anyhow::Result<_> {
            let master=early_master()?;
            let sources=written_sources.as_ref().map_err(|why|anyhow::anyhow!("{why}"))?;
            let (origin,_)=frozen_lane.final_chord_structural_plan.z1_original(&initial_render.final_export_xml)?;
            if let Some(book)=master_advances.as_ref(){
                book.as_ref().map_err(|why|anyhow::anyhow!("master: {why}"))?.master_clock(sources,&origin,&master)
            } else {
                etuschlopf::z1::projection::master_clock(sources,&origin,&master,&[])
                    .map_err(|why|anyhow::anyhow!("{why:?}"))
            }
        })();
        let fingerprint=crate::sha256::hex(committed_master_xml.as_bytes());
        final_chord_obligation_evidence.push_str(&format!(
            "MasterClockAudit: result={clock:?} master_sha256={fingerprint} separate_print=absent print_permission=none\n"));
    }
    // Keep the receipt of the actual owner distinct from plain XML reading.
    // Always retain failures of the ordinary path as independent evidence.
    let census_stems=stem_pass.as_ref().ok().map(|(pass,_)|pass.clone());
    let stem_observation=(|| -> anyhow::Result<_> {
        let (pass,written)=stem_pass?;
        let (o,_)=frozen_lane.final_chord_structural_plan.z1_original(&initial_render.final_export_xml)?;
        let master=early_master()?;
        let render=early_print()?;
        let (heads,rows)=pass.compare([&o,&master,&render]).map_err(|why|anyhow::anyhow!("{why:?}"))?;
        let ids=[o.xml,master.xml,render.xml].map(|s|crate::sha256::hex(s.as_bytes()));
        Ok((ids,written,heads,rows))
    })();
    let local_master=master_advances.as_ref().and_then(|b|b.as_ref().ok())
        .and_then(|b|b.direct_steps(&early_master().ok()?).ok()).unwrap_or_default();
    if let Some(course)=render_pdf_source_occurrence_continuation.as_ref()
        && let (Ok(book),Ok(snapshot))=(course.rest_advances(),early_print())
        && let Ok(cuts)=book.inventory_cuts(&snapshot){
        local_print.extend(cuts);
    }
    let mixed_steps=raw_print.and_then(|print|source_census::partition_proof::mixed_steps(
        &committed_master_xml,print,&local_master,&local_print));
    // Bind the master's original beam starts even when the independent
    // print proof later stops on an unrelated retirement or voice operation.
    if raw_print.is_some() && !local_master.is_empty() {
        let master_chain=(|| -> anyhow::Result<_> {
            let sources=written_sources.as_ref().map_err(|why|anyhow::anyhow!("{why}"))?;
            let (origin,_)=frozen_lane.final_chord_structural_plan.z1_original(&initial_render.final_export_xml)?;
            let master=early_master()?;
            let file=std::fs::read(&source.musicxml_out)?;
            anyhow::ensure!(file==committed_master_xml.as_bytes(),"master bytes differ");
            let (clock,groups,_)=etuschlopf::z1::projection::course::direct_master_source(
                sources,&origin,&master,&file,&local_master,|id,v|usize::try_from(id).ok()
                    .and_then(|i|frozen_lane.frozen_serialized_voice_plan.label_for_source(i))==Some(v),
                census_stems.as_ref()).map_err(|why|anyhow::anyhow!("{why:?}"))?;
            Ok((clock,groups))
        })();
        let state=match master_chain {
            Ok((clock,groups))=>format!("verified groups={groups} clock={clock:?}"),
            Err(why)=>format!("unresolved {why:#}"),
        };
        final_chord_obligation_evidence.push_str(&format!("MasterBeamChain: {state} print_permission=none\n"));
    }
    let independent_beams=(|| -> anyhow::Result<_> {
        use etuschlopf::z1::projection::course::{self,Passage};
        let sources=written_sources.as_ref().map_err(|why|anyhow::anyhow!("{why}"))?;
        let (original,_)=frozen_lane.final_chord_structural_plan.z1_original(&initial_render.final_export_xml)?;
        let mid=early_master()?;
        let target=early_print()?;
        let operations=render_pdf_source_occurrence_continuation.as_ref()
            .context("missing print course")?.beam_operations()?;
        let empty=[Vec::new(),Vec::new()];
        let path=if let Some(pair)=&verified_clocks {
            Passage::Paired(pair)
        } else if let Ok((rows,_,_))=&print_history {
            Passage::Printed(rows)
        } else if let Some(full)=&mixed_steps {
            Passage::Mixed(&local_master,full)
        } else {
            // All three readers must positively establish the absence of advances.
            Passage::Paired(&empty)
        };
        let report=course::verify_with_stems(sources,&frozen_lane.source_plan_warnings,[&original,&mid,&target],path,&operations,census_stems.as_ref(),|s,v| {
            usize::try_from(s).ok().and_then(|i|frozen_lane.frozen_serialized_voice_plan.label_for_source(i))==Some(v)
        }).map_err(|why|anyhow::anyhow!("{why:?}"))?;
        let bindings=[original.xml,mid.xml,target.xml].map(|s|crate::sha256::hex(s.as_bytes()));
        Ok((bindings,report))
    })();
    if !local_master.is_empty() && raw_print.is_some() {
        let merged=mixed_steps.as_ref().map(|rows|local_master.iter().filter(|x|rows.iter().any(|y|
            (x.bar,x.staff,&x.voice,x.unit,x.end)==(y.bar,y.staff,&y.voice,y.unit,y.end) && y.at<x.at)).count());
        let line=format!("MixedClockAudit: master={} local={} history={} combined={:?} joined={merged:?} authority=none",
            local_master.len(),local_print.len(),mixed_history.is_some(),mixed_steps.as_ref().map(Vec::len));
        eprintln!("{line}");
        final_chord_obligation_evidence.push_str(&format!("{line}\n"));
    }
    // A separate mixed course needs both actual writers. The diagnostic
    // mixed_steps list above is deliberately not an input to admission.
    let mut mixed_candidate=false;
    let mut mixed_edits=Vec::new();
    if projected_plan.is_none() && stem_observation.is_ok() && independent_beams.is_ok()
        && !local_master.is_empty() && let Some(history)=mixed_history.as_ref() {
        let trial=(|| -> anyhow::Result<_> {
            let sources=written_sources.as_ref().map_err(|why|anyhow::anyhow!("{why}"))?;
            let (origin,_)=frozen_lane.final_chord_structural_plan.z1_original(&initial_render.final_export_xml)?;
            let master=early_master()?;
            let target=early_print()?;
            let (m,_)=advance_books()?;
            let left=m.direct_steps(&master)?;
            let right=history.verify(origin.xml,master.xml,target.xml,&left)?;
            let operations=render_pdf_source_occurrence_continuation.as_ref()
                .context("missing mixed course")?.beam_operations()?;
            let (display,_)=render::projected_rest_display(target.xml,&render_pdf_source_voice_plan)
                .context("unresolved mixed rest display")?;
            let target=etuschlopf::z1::Snapshot{xml:rest_forecast.insert(display).as_str(),heads:target.heads};
            let proof=etuschlopf::z1::projection::course::mixed_course(
                sources,&frozen_lane.source_plan_warnings,[&origin,&master,&target],[&left,&right],&operations,|s,v| {
                    usize::try_from(s).ok().and_then(|i|frozen_lane.frozen_serialized_voice_plan.label_for_source(i))==Some(v)
                }).map_err(|why|anyhow::anyhow!("{why:?}"))?;
            if let Some(plan)=&primary_beam_voice_partition_plan {
                let continuation=render_pdf_source_occurrence_continuation.as_ref().context("partition source")?;
                anyhow::ensure!(target.xml==continuation.xml(),"mixed layout before partition");
                let bound=structural_write_authority::rebind_primary_beam_voice_partition_plan_to_current_xml(
                    target.xml,continuation,plan)?;
                mixed_edits=bound.edits().iter().map(|edit|(edit.voice_text_start(),
                    edit.voice_text_end(),edit.target_label().to_owned())).collect();
            }
            early_source_plan::project_printed(sources,&proof,notation_time)
        })();
        let state=match &trial{
            Ok(_) => {mixed_candidate=true;"verified".to_owned()},
            Err(why)=>format!("blocked {why:#}"),
        };
        eprintln!("MixedPrintCourse: {state}");
        final_chord_obligation_evidence.push_str(&format!("MixedPrintCourse: {state}\n"));
        projected_plan=Some(trial);
    }
    // The print writer alone may retire a rest. Bind its exact live history
    // and independently replay all three scores, including the silent master.
    if projected_plan.is_none() && stem_observation.is_ok()
        && let Ok((rows,_,_))=&print_history && !rows.is_empty() {
        projected_plan=Some((|| -> anyhow::Result<_> {
            let sources=written_sources.as_ref().map_err(|why|anyhow::anyhow!("{why}"))?;
            let (original,_)=frozen_lane.final_chord_structural_plan.z1_original(&initial_render.final_export_xml)?;
            let mid=early_master()?;
            let target=early_print()?;
            let operations=render_pdf_source_occurrence_continuation.as_ref()
                .context("missing print course")?.beam_operations()?;
            let (display,positions)=render::projected_rest_display(target.xml,&render_pdf_source_voice_plan)
                .context("unresolved vertical rest plan")?;
            eprintln!("SourceRestForecast: positions={positions} input_sha256={} planned_sha256={}",
                crate::sha256::hex(target.xml.as_bytes()),crate::sha256::hex(display.as_bytes()));
            let target=etuschlopf::z1::Snapshot{xml:rest_forecast.insert(display).as_str(),heads:target.heads};
            let proof=etuschlopf::z1::projection::course::printed_course(
                sources,&frozen_lane.source_plan_warnings,[&original,&mid,&target],rows,&operations,|s,v| {
                    usize::try_from(s).ok().and_then(|i|frozen_lane.frozen_serialized_voice_plan.label_for_source(i))==Some(v)
                }).map_err(|why|anyhow::anyhow!("{why:?}"))?;
            early_source_plan::project_printed(sources,&proof,notation_time)
        })());
    }
    // A verified terminal key may accompany installed beam extensions even
    // when neither writer used a cursor. Bind all three actual surfaces.
    let tonal=&key_signature_enharmonic_spelling_render_write_audit;
    let section=tonal.final_section_boundary.zip(tonal.source_fifths.zip(tonal.target_fifths))
        .filter(|_| tonal.written && tonal.render_xml_write && tonal.final_section_mode
            && tonal.sounding_stable && tonal.structural_scope_bound
            && tonal.parse_before_ok && tonal.parse_after_ok
            && tonal.backup_forward_before_ok && tonal.backup_forward_after_ok
            && tonal.note_count_before==tonal.note_count_after);
    let mut verified_section=None;
    if projected_plan.is_none() && stem_observation.is_ok() && independent_beams.is_ok()
        && let Some((measure,(opening,target)))=section {
        projected_plan=Some((|| -> anyhow::Result<_> {
            use etuschlopf::z1::projection::course::{SectionKey,section_course};
            let sources=written_sources.as_ref().map_err(|why|anyhow::anyhow!("{why}"))?;
            let (origin,_)=frozen_lane.final_chord_structural_plan.z1_original(&initial_render.final_export_xml)?;
            let master=early_master()?;
            let print=early_print()?;
            let operations=render_pdf_source_occurrence_continuation.as_ref()
                .context("missing section print course")?.beam_operations()?;
            let proof=section_course(sources,&frozen_lane.source_plan_warnings,
                [&origin,&master,&print],&operations,|s,v|usize::try_from(s).ok()
                    .and_then(|i|frozen_lane.frozen_serialized_voice_plan.label_for_source(i))==Some(v),
                SectionKey{measure,opening,target}).map_err(|why|anyhow::anyhow!("Abschnitt {why:?}"))?;
            let result=early_source_plan::project_printed(sources,&proof,notation_time)?;
            verified_section=Some((measure,opening,target));
            Ok(result)
        })());
    }
    let mut beam_rows=Vec::new();
    match stem_observation {
        Ok(([origin,master,render],written,heads,rows))=>{
            beam_rows.push(format!("EarlyStemCourse: verified heads={heads} changes={} origin={origin} written={written} master={master} render={render} render_branch=original print_permission=none",rows.len()));
            beam_rows.extend(rows.into_iter().map(|row|format!("EarlyStemReceipt: {row} print_permission=none")));
        }
        Err(why)=>beam_rows.push(format!("EarlyStemCourse: unresolved {why:#} print_permission=none")),
    }
    let mut replayed_inventory=None;
    match independent_beams {
        Ok(([origin,mid,target],r))=>{
            replayed_inventory=Some(r.inventory);
            beam_rows.extend(r.rows.into_iter().map(|line|format!("EarlyBeamReceipt: {line} print_permission=none")));
            beam_rows.push(format!("EarlyBeamCourse: verified groups={} original_edges={} added_edges={} hooks={} changed_heads={} extensions={} cursors={} cursor_edges={} origin={origin} master={mid} print={target} clock={:?} print_permission=none",
                r.groups,r.edges,r.added,r.hooks,r.changed,r.extensions,r.steps,r.step_edges,r.clock));
            beam_rows.push(format!("EarlyBeamNext: octave={:?} checks={:?} print_permission=none",r.display,r.checks));
        }
        Err(why)=>beam_rows.push(format!("EarlyBeamCourse: unresolved {why:#} print_permission=none")),
    }
    for line in beam_rows {
        eprintln!("{line}");
        final_chord_obligation_evidence.push_str(&format!("{line}\n"));
    }
    // Resolve each writer separately. A failure on one side must not hide
    // a populated, missing or demonstrably empty surface on the other.
    let left=early_source_plan::population(Some(&committed_master_xml),|| {
        let m=master_advances.as_ref().context("no master rest projection")?
            .as_ref().map_err(|why|anyhow::anyhow!("master: {why}"))?;
        m.checked_population(&early_master()?)
    });
    let right=early_source_plan::population(raw_print,|| {
        if let Ok((rows,_,_))=&print_history {
            early_print()?;
            return Ok(rows.len());
        }
        let p=render_pdf_source_occurrence_continuation.as_ref().context("no print course")?.rest_advances()?;
        p.checked_population(&early_print()?)
    });
    // A genuinely empty population is distinct from missing evidence.
    // The source reader checks absence again on all three bound surfaces.
    if left=="empty" && right=="empty" && projected_plan.is_none(){
        projected_plan=Some((|| -> anyhow::Result<_>{
            let (original,_)=frozen_lane.final_chord_structural_plan.z1_original(&initial_render.final_export_xml)?;
            let sources=written_sources.as_ref().map_err(|why|anyhow::anyhow!("{why}"))?;
            early_source_plan::project(sources,&frozen_lane.source_plan_warnings,
                &original,&early_master()?,&early_print()?,&[Vec::new(),Vec::new()],
                (&frozen_lane.frozen_serialized_voice_plan,notation_time))
        })());
    }
    let preparation=(|| -> anyhow::Result<_> {
        let print=early_print()?;
        let (original,_)=frozen_lane.final_chord_structural_plan.z1_original(&initial_render.final_export_xml)?;
        let sources=written_sources.as_ref().map_err(|why|anyhow::anyhow!("{why}"))?;
        early_source_plan::prepare(sources,&frozen_lane.source_plan_warnings,original,early_master()?,print)
    })();
    // Keep the unassisted check and forbid promotion by a diagnostic audit.
    // If both stop, expose the independently proven downstream cause as well.
    let preparation=match (preparation, advance_failure) {
        (Err(raw), Some(why))=>Err(anyhow::anyhow!("{why} | ohne Vorschubbeleg {raw:#}")),
        (value, _)=>value,
    };
    let mut sheet=None;
    let preparation=match (projected_plan,preparation) {
        (Some(Ok(early_source_plan::Projection{prepared,summary,permission})),Err(raw))=>{
            if matches!(notation_target,NotationCompletionTarget::RenderOnly|NotationCompletionTarget::PrintedRender)
               && render_xml_selected_for_pdf && final_blockers==0 {
                let message=match permission {
                    Ok(bound)=>{
                        let data=format!("approved anchors={} rests={} chords={} groups={} scene_sha256={} transport=native",
                            bound.anchors,bound.rests,bound.chords,bound.groups,crate::sha256::hex(bound.prepared().snapshot()));
                        sheet=Some(bound);
                        data
                    }
                    Err(why)=>format!("blocked {why:#}"),
                };
                eprintln!("SourcePlanSeal: {message}");
                final_chord_obligation_evidence.push_str(&format!("SourcePlanSeal: {message}\n"));
            }
            let row=format!("SourceProjection: {summary} raw={raw:#} authority=none");
            eprintln!("{row}");
            final_chord_obligation_evidence.push_str(&format!("{row}\n"));
            Ok(prepared)
        }
        (Some(Err(why)),Err(raw))=>Err(anyhow::anyhow!("{raw:#} | Projektion {why:#}")),
        (_,result)=>result,
    };
    let mut observations = replayed_inventory.unwrap_or_else(||etuschlopf::z1::inventory_with_sources([
        frozen_lane.final_chord_structural_plan.z1_original(&initial_render.final_export_xml)
            .map(|(snapshot,_)| snapshot).map_err(|why| format!("{why:#}")),
        early_master().map_err(|why| format!("{why:#}")),
        early_print().map_err(|why| format!("{why:#}")),
    ],census_stems.as_ref(),written_sources.as_deref().unwrap_or_default(),|s,v| {
        usize::try_from(s).ok().and_then(|i|frozen_lane.frozen_serialized_voice_plan.label_for_source(i))==Some(v)
    }));
    if let (Some(bound),Some(xml))=(&sheet,raw_print) {
        if let Some((measure,opening,target))=verified_section {
            let prefix=format!("O-M\tSperre\t{measure}\t-\tBestand\tTonart\tlinks=[] rechts=");
            for row in &mut observations {
                if let Some(ids)=row.strip_prefix(&prefix) {
                    *row=format!("O-M\tBelegt\t{measure}\t-\tBestand\tTonart\tAbschnitt {opening}->{target} Master+Druck={ids}");
                }
            }
        }
        let spans=if let Some(pair)=&verified_clocks {
            [pair[0].as_slice(),pair[1].as_slice()]
        } else {
            [&[][..],print_history.as_ref().map_or(&[][..],|(rows,_,_)|rows.as_slice())]
        };
        let count=source_census::rest_account::explain(&mut observations,bound,&committed_master_xml,
            xml,rest_forecast.as_deref().unwrap_or(xml),spans);
        final_chord_obligation_evidence.push_str(&format!("SilenceAccounting: verified={count:?} authority=none\n"));
    }
    // Direct output owns one committed file, never a substitute Render receipt.
    let verified_master_path = if raw_print.is_none() && !render_xml_selected_for_pdf && final_blockers==0 {
        let direct=(|| -> anyhow::Result<_> {
            let master=early_master()?;
            let (origin,_)=frozen_lane.final_chord_structural_plan.z1_original(&initial_render.final_export_xml)?;
            let sources=written_sources.as_ref().map_err(|why|anyhow::anyhow!("{why}"))?;
            let steps=match master_advances.as_ref(){
                Some(result)=>result.as_ref().map_err(|why|anyhow::anyhow!("{why}"))?.direct_steps(&master)?,
                None=>Vec::new(),
            };
            let bytes=std::fs::read(&source.musicxml_out)?;
            etuschlopf::z1::projection::course::direct_master_source(sources,&origin,&master,&bytes,&steps,
                |s,v|usize::try_from(s).ok().and_then(|i|frozen_lane.frozen_serialized_voice_plan.label_for_source(i))==Some(v),
                census_stems.as_ref()).map_err(|why|anyhow::anyhow!("{why:?}"))
        })();
        match direct{
            Ok((clock,groups,rows))=>{
                observations=rows;
                let digest=crate::sha256::hex(committed_master_xml.as_bytes());
                observations.push(format!("E\tBelegt\t-\t-\tDruckquelle\tZ1.Eingang\tDirekter Master, Datei und Quellplan bestätigt sha256={digest}"));
                final_chord_obligation_evidence.push_str(&format!(
                    "DirectMasterSource: verified clock={clock:?} beam_groups={groups} sha256={} separate=false scene_permission=none\n",
                    crate::sha256::hex(committed_master_xml.as_bytes())));
                Some(source.musicxml_out.as_path())
            }
            Err(why)=>{
                final_chord_obligation_evidence.push_str(&format!(
                    "DirectMasterSource: unresolved reason={why:#} scene_permission=none\n"));
                None
            }
        }
    } else {None};
    // When the committed file is the selected print input, its time advances
    // have the very same byte ranges and owner. No second writer exists.
    let (selected_xml,selected_steps)=if verified_master_path.is_some() {
        (Some(committed_master_xml.as_str()), &local_master)
    } else { (raw_print,&local_print) };
    let local_count=source_census::partition_proof::explain(&mut observations,
        &initial_render.final_export_xml,&committed_master_xml,selected_xml,&local_master,selected_steps);
    final_chord_obligation_evidence.push_str(&format!("RestPartition: bound={local_count} master={} print={} authority=none\n",local_master.len(),selected_steps.len()));
    // A selected master is authenticated by its real file and voice plan above.
    // Bind the bytes read at the output path again, never invent a Render writer.
    let mut scene_match = None;
    let preparation=if let Some(path)=verified_master_path{
        (|| -> anyhow::Result<_>{
            let selected=std::fs::read_to_string(path)?;
            let master=early_master()?;
            anyhow::ensure!(selected==master.xml && selected==committed_master_xml,"different direct selection");
            let file=etuschlopf::z1::Snapshot{xml:&selected,heads:master.heads.clone()};
            let (origin,_)=frozen_lane.final_chord_structural_plan.z1_original(&initial_render.final_export_xml)?;
            let sources=written_sources.as_ref().map_err(|why|anyhow::anyhow!("{why}"))?;
            let (projection,live_course)=early_source_plan::project_direct(sources,&frozen_lane.source_plan_warnings,
                &origin,&master,&file,&local_master,(census_stems.as_ref(),&frozen_lane.frozen_serialized_voice_plan,notation_time))?;
            let bound=projection.permission?;
            bound.verify_xml(master.xml,&selected)?;
            if let Some(h3) = &h3_master_score {
                let mut detail = String::new();
                let (observation, evidence) = h3.compare_scenes(&master, &local_master, &live_course, bound.prepared(),
                    |prior, steps| {
                        let pass = etuschlopf::z1::projection::stem_course::observe(
                            &final_chord_encoding_candidate, prior.xml)
                            .inspect_err(|why| detail = format!(" stage=stems reason={why:?}")).ok()?;
                        let (old, course) = early_source_plan::project_direct(
                            sources, &frozen_lane.source_plan_warnings, &origin, prior, prior,
                            steps, (Some(&pass), &frozen_lane.frozen_serialized_voice_plan, notation_time))
                            .inspect_err(|why| detail = format!(" stage=projection reason={why:#}")).ok()?;
                        old.permission.and_then(|sheet| sheet.verify_xml(prior.xml, prior.xml))
                            .inspect_err(|why| detail = format!(" stage=sheet reason={why:#}")).ok()?;
                        Some((course, old.prepared))
                    }, |prior| early_source_plan::compare_at_breaks(sources, &live_course, notation_time, prior));

                scene_match = evidence;
                let detail: String = detail.chars().take(180).map(|c| if c.is_control() { ' ' } else { c }).collect();
                let row = format!("H3SceneObservation: {observation} authority=none{detail}");
                eprintln!("{row}");
                final_chord_obligation_evidence.push_str(&format!("{row}\n"));
            }
            let row=format!("DirectScene: approved {} anchors={} rests={} chords={} scene_sha256={}",
                projection.summary,bound.anchors,bound.rests,bound.chords,crate::sha256::hex(bound.prepared().snapshot()));
            final_chord_obligation_evidence.push_str(&format!("{row}\n"));
            sheet=Some(bound);
            Ok(projection.prepared)
        })().inspect_err(|why|final_chord_obligation_evidence.push_str(&format!("DirectScene: blocked {why:#}\n")))
    }else{preparation};
    let prepared_for_census = preparation.is_ok();
    let forecast=if mixed_candidate && sheet.is_some(){rest_forecast.as_deref()}else{None};
    let early_decision=early_source_plan::Decision::new(&committed_master_xml,forecast.or(raw_print),preparation);
    for row in [format!("ForwardPopulation: master={left} print={right} authority=none"),early_decision.report()] {
        eprintln!("{row}");
        final_chord_obligation_evidence.push_str(&format!("{row}\n"));
    }
    source_census::observe(
        [Some(initial_render.final_export_xml.as_str()), Some(committed_master_xml.as_str()), raw_print],
        &early_decision.report(), observations, no_pdf, prepared_for_census, &mut final_chord_obligation_evidence,
    )?;
    let pdf_source_path = if let Some(path)=verified_master_path { path } else if render_xml_selected_for_pdf {
        initial_render.render_xml_trial_path.as_path()
    } else {
        source.musicxml_out.as_path()
    };
    let mut source_plan_readback = None;
    let late_scope = forecast.map(|_| crate::master_state_identity::print_cursor::LateScope::start()).transpose()?;
    let mut final_pdf_source_commit = match notation_target {
        NotationCompletionTarget::RenderOnly | NotationCompletionTarget::PrintedRender => {
            let render_occurrence_continuation = render_pdf_source_occurrence_continuation
                .as_ref()
                .with_context(|| {
                    "FinalPdfSourceCommit selected Render source lost FinalChord occurrence continuation"
                })?;
            match crate::audit_only::cross_bar_source_sustain::report(render_occurrence_continuation, notation_time) {
                Ok(line) => console_progress(line),
                Err(error) => console_progress(format!(
                    "CrossBarSourceSustainReadback: status=unknown authority=none reason={error}"
                )),
            }
            let sustain_input = render_occurrence_continuation.with_source_sustain_inputs(notation_time);
            let finish = || {
                render::final_pdf_source_commit::finalize_pdf_source_before_renderer_authorized(
                    &mut *render_state, pdf_source_path,
                    render::final_pdf_source_commit::FinalPdfSourceDisposition::Live,
                    render::final_pdf_source_commit::FinalPdfSourcePlans {
                        chord: &render_final_chord_structural_plan,
                        voice: &render_pdf_source_voice_plan,
                    },
                    &render_pruned_final_chord_omissions, &sustain_input,
                    primary_beam_voice_partition_plan.as_ref(),
                )
            };
            // Project the exact single writer witness into the independent
            // comparison only. Scope excludes preliminary mixed and page trials.
            let finish = || structural_write_authority::FinalPdfSourceOccurrenceContinuation::
                observe_shadow_final_notation(finish);
            let ((commit, witnessed), _) = render::capture_h3_score_plan(finish);
            let commit = commit?;
            source_plan_readback = witnessed;
            Some(commit)
        }
        NotationCompletionTarget::PrintedMaster => {
            if let Some(bound) = sheet.as_ref().filter(|_| verified_master_path.is_some()) {
                let score=h3_master_score.as_ref();
                if let Some(plan)=score {
                    anyhow::ensure!(scene_match.is_some_and(|evidence| evidence.consume(plan,&committed_master_xml,bound.prepared())),
                        "H3: bestätigte Halsgeometrie fehlt");
                    final_chord_obligation_evidence.push_str("H3MasterCheck: route=scene authority=none\n");
                }
            }
            Some(committed_master_source)
        }
        NotationCompletionTarget::NoCommit => None,
    };
    if let (Some(commit), Some(course)) = (final_pdf_source_commit.as_mut(), approved_phrase_occurrence_course.as_ref().filter(|_|sheet.is_none())) {
        commit.continue_phrase_course(course)?;
    }
    if let Some(commit) = final_pdf_source_commit.as_ref() {
        if let Some(committed_voice_plan) = commit.committed_voice_plan() {
            render_pdf_source_voice_plan = committed_voice_plan.clone();
        }
        let changed = commit.primary_beam_voice_partition_changed_voice_elements();
        if primary_beam_voice_partition_plan.is_none() && changed != 0 {
            anyhow::bail!(
                "PrimaryBeamVoicePartition existing writer root wrote without a bound plan"
            );
        }
    }
    metric_clock = pipeline_stage_timing(
        &source.input_label, "MetricBeamAndFinalNotation/PrintSourceAndH3Trials", metric_clock,
    );
    // r490: The terminal temporal replay remains the existing read-only
    // checkpoint-bound proof. Its productive call edge stays in this owner, but
    // it now runs only after the existing FinalPdfSourceCommit had the chance to
    // canonicalize a selected Render source and register that exact committed
    // checkpoint. If Render is not selected or completion is blocked, the same
    // proof still observes the last committed Render checkpoint and remains
    // fail-closed rather than manufacturing a new truth in Release/Report code.
    if terminal_render_source_available {
        structural_write_authority::validate_terminal_render_temporal_postcondition_authorized(
            &initial_render.render_xml_trial_path,
            render_state.document().ok_or_else(|| anyhow::anyhow!("terminal render has no sovereign state"))?,
        )
        .with_context(|| {
            format!(
                "Finale Render-MusicXML verletzt nach FinalPdfSourceCommit die terminale serialisierte Zeitinvariante: {}",
                initial_render.render_xml_trial_path.display()
            )
        })?;
    }
    let committed_source_xml = if let Some(final_commit) = final_pdf_source_commit.as_ref() {
        final_commit
            .committed_xml()
            .map(str::to_string)
            .with_context(|| {
                format!(
                    "RendererFeasibilityCommittedSourcePhase konnte committed PDF-Quelle nicht binden: {}",
                    pdf_source_path.display()
                )
            })?
    } else if render_xml_selected_for_pdf {
        render_xml_candidate.with_context(|| {
            format!(
                "RendererFeasibilityCommittedSourcePhase konnte ausgewaehlte Render-Quelle nicht binden: {}",
                initial_render.render_xml_trial_path.display()
            )
        })?
    } else {
        committed_master_xml.clone()
    };
    if mixed_candidate && let Some(bound)=&mut sheet {
        anyhow::ensure!(render_xml_selected_for_pdf && committed_source_xml==std::fs::read_to_string(pdf_source_path)?,
            "mixed print file changed");
        let changed=final_pdf_source_commit.as_ref().context("mixed commit")?
            .primary_beam_voice_partition_changed_voice_elements();
        anyhow::ensure!(changed==mixed_edits.len(),"mixed partition count");
        let before=forecast.context("missing mixed forecast")?;
        let mut detail=String::new();
        let late=late_scope.context("missing late scope")?.finish(
            mixed_history.as_ref().context("missing mixed history")?,before,&mut detail)?;
        let retired:usize=late.iter().map(|batch|batch.spans.len()).sum();
        if changed>0 || retired>0 {
            bound.bind_partition(before,&committed_source_xml,&mixed_edits,&late)?;
        }
        final_chord_obligation_evidence.push_str(&detail);
        final_chord_obligation_evidence.push_str(&format!("MixedPartition: verified edits={changed} late_rests={retired}\n"));
    }
    if render_xml_selected_for_pdf && let Some(bound)=&mut sheet {
        bound.commit_stems(&committed_source_xml)?;
        bound.verify_xml(&committed_master_xml,&committed_source_xml)?;
    }
    if let Some(path)=verified_master_path{
        anyhow::ensure!(path==pdf_source_path && !render_xml_selected_for_pdf
            && committed_source_xml==committed_master_xml && std::fs::read(path)?==committed_source_xml.as_bytes(),
            "direct master changed after selection");
        if let Some(proof)=&sheet{proof.verify_xml(&committed_master_xml,&committed_source_xml)?;}
        let permission=if sheet.is_some(){"sealed"}else{"none"};
        final_chord_obligation_evidence.push_str(&format!("DirectPrintSource: committed sha256={} separate=false scene_permission={permission}\n",
            crate::sha256::hex(committed_source_xml.as_bytes())));
    }
    crate::audit_only::destructive_edit_attribution::observe_lineage_checkpoint(
        "MetricCommittedPdfSource",
        &committed_source_xml,
    );

    metric_clock = pipeline_stage_timing(
        &source.input_label, "MetricBeamAndFinalNotation/TemporalReplayAndSourceBinding", metric_clock,
    );
    if let Some((receipt, seal)) = &frozen_lane.early_voices {
        receipt.read(*seal)?;
        if render_xml_selected_for_pdf {
            let course = source_plan_readback.as_ref().context("VoicePlanV/Print: missing print course")?;
            let print = course.source_plan_print(&committed_source_xml, &render_final_chord_structural_plan,
                &render_pdf_source_voice_plan, &render_pruned_final_chord_omissions)?;
            receipt.verify_xml("Print", &committed_source_xml, print.heads.iter()
                .map(|head| (head.source as usize, head.bytes.clone())))?;
            eprintln!("VoicePlanV: stage=Print seal={seal:016x} heads={}", print.heads.len());
        } else {
            anyhow::ensure!(committed_source_xml == committed_master_xml, "VoicePlanV/Print: foreign master");
            eprintln!("VoicePlanV: stage=Print seal={seal:016x} same_as_master=true");
        }
    }
    // Keep independent source, master and selected print receipts. Never use
    // renderer feedback or this diagnostic to mint a release decision.
    let source_plan_probe = (|| -> anyhow::Result<_> {
        use etuschlopf::z1::Snapshot;
        anyhow::ensure!(render_xml_selected_for_pdf, "no separate print source selected");
        let (document, heads, _) = source_plan_master.map_err(|e|anyhow::anyhow!("master: {e}"))?;
        anyhow::ensure!(document == committed_master_xml, "master bytes differ");
        let master = Snapshot { xml: &committed_master_xml, heads };
        let (original,_) = frozen_lane.final_chord_structural_plan.z1_original(&initial_render.final_export_xml)?;
        let commit = final_pdf_source_commit.as_ref().context("missing print commit")?;
        anyhow::ensure!(commit.committed_xml() == Some(committed_source_xml.as_str()),"foreign print document");
        let course = source_plan_readback.as_ref().context("missing or ambiguous exact print course")?;
        let print = course.source_plan_print(&committed_source_xml, &render_final_chord_structural_plan,
            &render_pdf_source_voice_plan, &render_pruned_final_chord_omissions)?;
        let source = written_sources.map_err(|why|anyhow::anyhow!("{why:#}"))?;
        if let Ok(checked)=&advance_check {
            let audit = (|| -> anyhow::Result<_> {
                let (m,p)=advance_books()?;
                let endpoint=m.bind(p,&master,&print)?;
                let (labels,covered)=checked.compare_endpoint(&endpoint)?;
                let windows=endpoint.verify(m,p,&master,&print)?;
                let live=checked.verify(m,p,&master,&print);
                let strict=live.is_ok();
                let full=match live {
                    Ok(ref proof)=>format!("{:?}",etuschlopf::z1::audit_origin_advances(
                        &source,&frozen_lane.source_plan_warnings,&original,&master,&print,proof)),
                    Err(why)=>format!("unavailable {why:#}"),
                };
                let extra=etuschlopf::z1::compare_rest_advances(&source,&original,&master,&print,&windows);
                Ok(format!("matched={} voice_changes={labels} changed_sources={covered} strict_match={strict} comparison={extra:?} origin_check={full}",windows[0].len()))
            })().unwrap_or_else(|why|format!("unavailable reason={why:#}"));
            final_chord_obligation_evidence.push_str(&format!("ForwardRecheck: {audit} authority=none\n"));
        }
        let counts = (original.heads.len(), master.heads.len(), print.heads.len());
        let prepared=early_source_plan::prepare(&source,&frozen_lane.source_plan_warnings,original,master,print)?;
        Ok((counts, prepared))
    })();
    for row in [
        // The direct sheet stores the independent second preparation, after
        // exact replay of scene, carrier, arguments and all obligations.
        early_decision.compare_commit(&committed_source_xml,if verified_master_path.is_some() || mixed_candidate {
            sheet.as_ref().map(|s|s.prepared())
        }else{source_plan_probe.as_ref().ok().map(|(_,p)|p)}),
        early_decision.finish(render_xml_selected_for_pdf,Some(&committed_source_xml)),
    ] {
        eprintln!("{row}");
        final_chord_obligation_evidence.push_str(&format!("{row}\n"));
    }
    let label=if let Some(bound)=&sheet {
        let q=bound.prepared();
        let stage=if verified_master_path.is_some(){"DirectSceneCommit"}else{"SourcePlanThree"};
        let line=format!("{stage}: sealed scene_sha256={} transport=native authority=scene",
            crate::sha256::hex(q.snapshot()));
        eprintln!("{line}");
        final_chord_obligation_evidence.push_str(&format!("{line}\n"));
        "SourcePlanCompanion"
    } else {"SourcePlanThree"};
    match source_plan_probe {
        Ok((counts,prepared)) => final_chord_obligation_evidence.push_str(&format!(
            "{label}: heads={counts:?} pages={} paths={} transport=native pending={:?} authority=none\n",
            prepared.scene().pages.len(), prepared.scene().pages.iter().map(|p|p.paths.len()).sum::<usize>(),
            prepared.audit().unverified)),
        Err(_) if verified_master_path.is_some() && sheet.is_some() =>
            final_chord_obligation_evidence.push_str("SourcePlanCompanion: separate=false route=direct authority=none\n"),
        Err(error) => final_chord_obligation_evidence.push_str(&format!(
            "{label}: blocked {error} authority=none\n")),
    }
    // Build the committed-source Joint Plan exactly once. It is the immutable
    // typed plan token shared by the veto-only oracle and the later release stage.
    // This avoids a second planner execution and therefore duplicate planner evidence.
    let (committed_initial_horizontal_layout_plan, renderer_feasibility_basis) =
        build_final_notation_plan(
            &committed_source_xml,
            horizontal_layout_seed,
            FinalNotationPlanEvidenceProjection::AuthoritativeConsole,
        )?;
    // Explicit, read-only replay on isolated bytes. Never selects an alternate plan.
    if std::env::var_os("ETUSCHLOPF_LAYOUT_AUDIT").as_deref()==Some(std::ffi::OsStr::new("1")) {
        let parent=std::env::current_dir()?.join("target/etuschlopf_renderer_feasibility_shadow");
        std::fs::create_dir_all(&parent)?;
        let scratch=LayoutWitnessDir::create(&parent)?;
        let path=scratch.0.join("constraint_candidate.musicxml");
        structural_write_authority::write_renderer_feasibility_shadow_candidate_authorized(&path,&committed_source_xml)?;
        let copy=std::fs::read_to_string(&path)?;
        anyhow::ensure!(copy==committed_source_xml,"Layoutprobe: Quelle verändert");
        let (plan,_)=build_final_notation_plan(&copy,horizontal_layout_seed,FinalNotationPlanEvidenceProjection::RunLocalProbeSilent)?;
        let directives=plan.materialization_directives();
        anyhow::ensure!(directives==committed_initial_horizontal_layout_plan.materialization_directives(),"Layoutprobe: abweichender Plan");
        let (result,receipt)=structural_write_authority::materialize_final_render_notation_with_phrase_projection_authorized(&path,&directives,&[]);
        let post=render::final_pdf_source_commit::discard_shadow_layout_receipt_post(&copy,receipt)?;
        result?;
        anyhow::ensure!(post==std::fs::read_to_string(&path)?,"Layoutprobe: Beleg weicht ab");
        rest_svg_placement::require_layout_rest_identity(&copy,&post)?;
        eprintln!("LayoutReplay: verified=true authority=none");
    }
    if !committed_initial_horizontal_layout_plan.provenance_complete() {
        anyhow::bail!(
            "RendererFeasibilityCommittedSourcePhase: initialer Joint-Plan besitzt unvollstaendige Provenienz"
        );
    }

    if pdf_render_requested {
        anyhow::ensure!(sheet.is_some(), "Satzdruck: keine bestätigte Szene, Druck gesperrt");
    }

    metric_clock = pipeline_stage_timing(
        &source.input_label, "MetricBeamAndFinalNotation/LayoutPlanAndRendererOracle", metric_clock,
    );
    let committed_pdf_source_and_renderer_oracle =
        CommittedPdfSourceAndRendererOracleOutcome {
            sheet,
            committed_master_export,
            render_xml_selected_for_pdf,
            pdf_source_label,
            pdf_render_requested,
            renderer_outcome_expectation: if no_pdf {
                crate::final_report::RendererOutcomeExpectation::NotRequested
            } else if pdf_render_requested {
                crate::final_report::RendererOutcomeExpectation::Observed
            } else {
                crate::final_report::RendererOutcomeExpectation::BlockedBeforeRenderer
            },
            committed_source_xml,
            committed_initial_horizontal_layout_plan,
            renderer_feasibility_basis,
            final_pdf_source_commit,
            final_pdf_chord_structural_plan: render_final_chord_structural_plan.clone(),
            final_pdf_pruned_omissions: render_pruned_final_chord_omissions.clone(),
            render_write_pdf_source_adoption_truth_gate_audit,
            render_write_pdf_source_adoption_truth_gate_blocks_release,
            authorized_writer_entry_boundary_audit,
        };

    let release_evidence = MetricFinalNotationReleaseEvidence {
        repair_loop_invocation_evidence,
        external_feedback_closure_render_write_audit,
        key_signature_enharmonic_spelling_render_write_audit,
        lower_clef_surface_materialization_audit,
        notation_voice_pre_serialization_constraint_audit: {
            let mut audit = initial_render.frozen_sounding_temporal_lane_plan
                .notation_voice_pre_serialization_constraint_audit.clone();
            audit.append_counterfactual_body(&final_chord_obligation_evidence);
            audit
        },
        notation_voice_causal_lane_pressure_audit,
    };

    let _ = pipeline_stage_timing(
        &source.input_label, "MetricBeamAndFinalNotation/ReleaseEvidence", metric_clock,
    );
    Ok(MetricBeamAndFinalNotationStageOutcome {
        release_evidence,
        committed_pdf_source_and_renderer_oracle,
    })
}

include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/structural_write_authority/metric_sovereign_caller_tests.rs"));

#[path = "../structural_write_authority/early_source_plan.rs"]
mod early_source_plan;
struct LayoutWitnessDir(std::path::PathBuf);

impl LayoutWitnessDir {
    fn create(parent: &Path) -> std::io::Result<Self> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let target = parent.join(format!("layout-witness-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir(&target)?;
        Ok(Self(target))
    }
}

impl Drop for LayoutWitnessDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
