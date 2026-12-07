#[derive(Debug)]
struct RenderPdfSourceCandidate {
    active: bool,
    label: &'static str,
}


#[derive(Debug)]
struct RenderPdfSourceEvidenceLedger {
    candidates: Vec<RenderPdfSourceCandidate>,
}

impl RenderPdfSourceEvidenceLedger {
    fn new<const N: usize>(candidates: [(bool, &'static str); N]) -> Self {
        Self {
            candidates: candidates
                .into_iter()
                .map(|(active, label)| RenderPdfSourceCandidate { active, label })
                .collect(),
        }
    }

    fn render_requested(&self) -> bool {
        self.candidates.iter().any(|candidate| candidate.active)
    }

    fn selected_label(&self) -> &'static str {
        self.candidates
            .iter()
            .find(|candidate| candidate.active)
            .map_or("MusicXML", |candidate| candidate.label)
    }
}


#[cfg(test)]
mod render_pdf_source_evidence_ledger_tests {
    use super::RenderPdfSourceEvidenceLedger;

    #[test]
    fn first_active_candidate_owns_the_source_label() {
        let ledger = RenderPdfSourceEvidenceLedger::new([
            (false, "first"),
            (true, "second"),
            (true, "third"),
        ]);
        assert!(ledger.render_requested());
        assert_eq!(ledger.selected_label(), "second");
    }

    #[test]
    fn no_candidate_keeps_master_musicxml() {
        let ledger = RenderPdfSourceEvidenceLedger::new([(false, "render")]);
        assert!(!ledger.render_requested());
        assert_eq!(ledger.selected_label(), "MusicXML");
    }

    #[test]
    fn historical_unlabelled_writer_behavior_remains_explicit() {
        let ledger = RenderPdfSourceEvidenceLedger::new([(true, "MusicXML")]);
        assert!(ledger.render_requested());
        assert_eq!(ledger.selected_label(), "MusicXML");
    }
}

/// The Master export carried from the metric stage to the released-Master
/// adoption: the in-memory export realized from the owners' EXACT scripts
/// (#65 -> #59 -> #60) and their move-only receipts in application order.
#[derive(Debug)]
struct CommittedMasterExport {
    document: String,
    final_chord_projection_input_xml: String,
    final_chord_projection_output_xml: String,
    receipts: master_state_identity::OwnerReceipts,
}

impl CommittedMasterExport {
    /// Realizes the exported document from the #65 output by applying the #59
    /// and #60 EXACT scripts in order; any receipt that does not realize from
    /// its pre state is a fatal sovereignty violation.
    fn realize(
        final_chord_encoding_input: &str,
        final_chord_encoding_output: &str,
        final_chord_encoding_receipt: Option<ExactTransformationReceipt>,
        master_stems: Option<(String, master_state_identity::PreservingTransformationReceipt)>,
        master_export_fifths_receipt: Option<ExactTransformationReceipt>,
        functional_respelling_receipt: Option<ExactTransformationReceipt>,
    ) -> Self {
        let mut receipts = master_state_identity::OwnerReceipts::default();
        receipts.push_exact(final_chord_encoding_receipt);
        let mut document = if let Some((post, receipt)) = master_stems {
            receipt.validate_preserving_transition::<NotationPolishPreservingMint>(
                final_chord_encoding_output, &post,
            ).unwrap_or_else(|_| master_state_identity::master_sovereignty_violation(
                "MasterExport: stem plan lost its FinalChord binding",
            ));
            receipts.push_preserving(Some(receipt));
            post
        } else {
            final_chord_encoding_output.to_string()
        };
        for receipt in [
            master_export_fifths_receipt.as_ref(),
            functional_respelling_receipt.as_ref(),
        ]
        .into_iter()
        .flatten()
        {
            document = receipt.realize_post_document(&document).unwrap_or_else(|| {
                master_state_identity::master_sovereignty_violation(
                    "MasterExport: an EXACT export receipt does not realize from its bound pre state",
                )
            });
        }
        receipts.push_exact(master_export_fifths_receipt);
        receipts.push_exact(functional_respelling_receipt);
        Self {
            document,
            receipts,
            final_chord_projection_input_xml: final_chord_encoding_input.to_string(),
            final_chord_projection_output_xml: final_chord_encoding_output.to_string(),
        }
    }

    fn document(&self) -> &str {
        &self.document
    }
}

struct CommittedPdfSourceAndRendererOracleOutcome {
    h3_print_proof: Option<render::H3PrintProof>,
    mixed_print: Option<render::h3_mixed_release::MixedReleasePrint>,
    committed_master_export: CommittedMasterExport,
    render_xml_selected_for_pdf: bool,
    pdf_source_label: &'static str,
    pdf_render_requested: bool,
    renderer_outcome_expectation: crate::final_report::RendererOutcomeExpectation,
    committed_source_xml: String,
    committed_initial_horizontal_layout_plan: HorizontalLayoutPlan,
    renderer_feasibility_basis: GlobalHorizontalPageSystemPlanAudit,
    final_pdf_source_commit: Option<render::final_pdf_source_commit::FinalPdfSourceCommit>,
    final_pdf_chord_structural_plan: structural_write_authority::CanonicalFinalChordStructuralPlan,
    final_pdf_pruned_omissions: std::collections::BTreeSet<structural_write_authority::RenderPrunedFinalChordOmissionKey>,
    renderer_feasibility_oracle_outcome: RendererFeasibilityOracleOutcome,
    fixed_page_balance_evidence: Option<RendererFixedPageBalanceEvidence>,
    page_ceiling_evidence: Option<RendererPageCeilingEvidence>,
    render_write_pdf_source_adoption_truth_gate_audit:
        RenderWritePdfSourceAdoptionTruthGateAudit,
    render_write_pdf_source_adoption_truth_gate_blocks_release: bool,
    authorized_writer_entry_boundary_audit:
        structural_write_authority::AuthorizedWriterEntryBoundaryAudit,
}

struct RenderPdfSourceSelectionStageInputs<'a> {
    render_state: &'a mut structural_write_authority::RenderSovereignState,
    source: &'a source::SourcePlan,
    render_xml_trial_path: &'a Path,
    retained_boundary_roots: &'a BTreeSet<crate::midi_seed::RhythmicCreationIdentity>,
    master_state: &'a mut structural_write_authority::MasterAdoptedState,
    committed_pdf_source_and_renderer_oracle:
        CommittedPdfSourceAndRendererOracleOutcome,
}

struct RendererCoverageProjection {
    expectation: crate::final_report::RendererOutcomeExpectation,
    message: Option<String>,
    engraving_collision_diagnostic: Option<String>,
}

struct RenderPdfSourceSelectionStageOutcome {
    render_xml_selected_for_pdf: bool,
    committed_voice_plan: Option<structural_write_authority::FrozenSerializedVoicePlan>,
    final_serialized_musicxml_temporal_artifact_observation: RawCursorInvariantHardGateAudit,
    pdf_actual_pages: Option<usize>,
    silent_voice_coverage_projection_message: RendererCoverageProjection,
    render_write_pdf_source_adoption_truth_gate_audit:
        RenderWritePdfSourceAdoptionTruthGateAudit,
    render_write_pdf_source_adoption_truth_gate_blocks_release: bool,
    authorized_writer_entry_boundary_audit:
        structural_write_authority::AuthorizedWriterEntryBoundaryAudit,
}

fn read_released_notation_artifact(path: &Path, phase: &str) -> anyhow::Result<String> {
    std::fs::read_to_string(path).with_context(|| format!("{phase}: {}", path.display()))
}

fn run_render_pdf_source_selection_stage(
    inputs: RenderPdfSourceSelectionStageInputs<'_>,
) -> anyhow::Result<RenderPdfSourceSelectionStageOutcome> {
    let RenderPdfSourceSelectionStageInputs {
        render_state,
        source,
        render_xml_trial_path,
        retained_boundary_roots,
        master_state,
        committed_pdf_source_and_renderer_oracle,
    } = inputs;
    let CommittedPdfSourceAndRendererOracleOutcome {
        h3_print_proof,
        mixed_print,
        committed_master_export,
        render_xml_selected_for_pdf,
        pdf_source_label,
        pdf_render_requested,
        renderer_outcome_expectation,
        committed_source_xml,
        committed_initial_horizontal_layout_plan,
        renderer_feasibility_basis,
        mut final_pdf_source_commit,
        final_pdf_chord_structural_plan,
        final_pdf_pruned_omissions,
        renderer_feasibility_oracle_outcome,
        fixed_page_balance_evidence,
        page_ceiling_evidence,
        render_write_pdf_source_adoption_truth_gate_audit,
        render_write_pdf_source_adoption_truth_gate_blocks_release,
        authorized_writer_entry_boundary_audit,
    } = committed_pdf_source_and_renderer_oracle;
    let pdf_source_path: &Path = if render_xml_selected_for_pdf {
        render_xml_trial_path
    } else {
        source.musicxml_out.as_path()
    };
    let master_has_written_roles = pdf_render_requested
        && !render_xml_selected_for_pdf
        && master_state.selected_interior_roles().is_ok_and(|roles| roles.has_written_roles());
    let committed_voice_plan = final_pdf_source_commit
        .as_ref()
        .and_then(|commit| commit.committed_voice_plan().cloned());

    // Final-notation horizontal-layout planning cutover. The committed-source
    // initial plan was built exactly once in the Metric/FinalNotation owner,
    // before the renderer-feasibility oracle. Reuse that typed plan token here
    // instead of recomputing the same Joint-Planner evidence in the release owner.
    let selected_final_notation_xml_before_layout = committed_source_xml;
    let initial_final_horizontal_layout_plan = committed_initial_horizontal_layout_plan;
    if let Some(evidence) = &fixed_page_balance_evidence {
        anyhow::ensure!(evidence.source_fingerprint == renderer_feasibility_source_fingerprint(&selected_final_notation_xml_before_layout),
            "PageBalance: final adoption lost immutable source binding");
    }

    let final_horizontal_layout_plan = select_renderer_feasibility_productive_plan(
        &initial_final_horizontal_layout_plan,
        &renderer_feasibility_oracle_outcome,
        &selected_final_notation_xml_before_layout,
    )?;
    if !final_horizontal_layout_plan.provenance_complete() {
        anyhow::bail!(
            "FinalNotationHorizontalLayoutPlanningCutover: finaler Horizontal-Layout-Plan besitzt unvollstaendige Decision-Provenienz"
        );
    }
    console_progress(
        renderer_feasibility_basis
            .final_selected_plan_demand_binding_projection(&final_horizontal_layout_plan)?,
    );

    let final_horizontal_layout_materialization =
        final_horizontal_layout_plan.materialization_directives();
    // Released-Master adoption: the export events #65 -> #59 -> #60 after the read-only temporal check are
    // committed into the sovereign Master state together with the realized
    // export document. No file is read back as Master state.
    let CommittedMasterExport {
        document: master_export_document,
        receipts: master_export_receipts,
        final_chord_projection_input_xml,
        final_chord_projection_output_xml,
    } = committed_master_export;
    let mut released_master_export_receipts = master_state_identity::OwnerReceipts::default();
    released_master_export_receipts.append(master_export_receipts);
    master_state.adopt_materialized_document(
        master_export_document,
        released_master_export_receipts,
        "ReleasedMaster/FinalExport",
    );
    crate::audit_only::voice_run_collision_origin::observe_final_chord_adoption(
        "ReleasedMasterFinalExportReceiptChainCommitted",
        &final_chord_projection_input_xml,
        &final_chord_projection_output_xml,
        master_state.document(),
    );
    // E007 is the final Master owner (PRESERVING) with an empty phrase-intent
    // list; it calls the E011 sink internally and carries its own verified
    // post bytes in its receipt.
    crate::registernotation::reader_policy::plan_final_document(master_state.document(), &final_horizontal_layout_materialization)?;
    if let Some(document) = render_state.document() {
        crate::registernotation::reader_policy::plan_final_document(document, &final_horizontal_layout_materialization)?;
    }
    let (final_master_layout, final_master_layout_receipt) =
        structural_write_authority::materialize_final_render_notation_with_phrase_projection_authorized(
            &source.musicxml_out,
            &final_horizontal_layout_materialization,
            &[],
        );
    let _ = final_master_layout?;
    master_state.adopt_path_bound_preserving_transition(
        final_master_layout_receipt,
        "ReleasedMaster/FinalLayoutPhrase",
    );
    let mut phrase_preview = render::PhraseSvgPreview::default();
    if render_state.document().is_some() {
        let intents = crate::audit_only::phrase_boundary_evidence::pending_visual_notation_intents();
        if let Some(commit) = final_pdf_source_commit.as_ref() {
            commit.adopt_layout_and_phrase_course(
                render_state, &final_horizontal_layout_materialization, &intents,
                (pdf_render_requested && render_xml_selected_for_pdf).then_some(&mut phrase_preview),
            )?;
        } else {
            structural_write_authority::adopt_final_layout_phrase_projection(
                render_state, &final_horizontal_layout_materialization, &intents,
            )?;
        }
    }

    if pdf_render_requested && render_xml_selected_for_pdf {
        let placed = rest_svg_placement::adopt(
            render_state, &mut phrase_preview,
        )?;
        if placed > 0 {
            console_progress(format!("Pausenhöhen im gemeinsamen Render bestätigt: {placed}"));
        }
    }

    crate::registernotation::reader_policy::observe_master_adoption(master_state);
    crate::registernotation::reader_policy::observe_render_adoption(render_state);

    // E007 may legitimately advance beyond the last #58. Renew the PDF proof
    // only for an actual PDF request, matching its creation in Metric/FinalNotation.
    // Keep source selection and mandatory XML snapshot checks unchanged.
    if pdf_render_requested && render_xml_selected_for_pdf {
        let prior_commit = final_pdf_source_commit.as_ref().with_context(||
            "Release E007 requires the previously committed final PDF source")?;
        let voice_plan = committed_voice_plan.as_ref().with_context(||
            "Release E007 requires the previously committed frozen voice plan")?;
        let renewed_commit = render::final_pdf_source_commit::
            preserve_pdf_source_commit_through_horizontal_layout_authorized(
                render_xml_trial_path,
                prior_commit,
                &selected_final_notation_xml_before_layout,
                render_state.require_document("Release E007 final layout post"),
                &final_pdf_chord_structural_plan,
                voice_plan,
                &final_pdf_pruned_omissions,
            ).with_context(|| "Release E007 PDF source proof continuation")?;
        final_pdf_source_commit = Some(renewed_commit);
    }

    // The Master file is an artifact and integrity witness only: its bytes
    // must equal the sovereign Master document byte for byte.
    let released_master_artifact =
        read_released_notation_artifact(
            &source.musicxml_out,
            "FinalNotationLayoutSnapshotClosure konnte kanonische Master-MusicXML nicht lesen",
        )?;
    master_state.witness_released_artifact(&released_master_artifact);

    // After the single final materialization, freeze the sovereign Master state
    // and the persisted render notation before MuseScore.
    let final_notation_layout_snapshots = FinalNotationLayoutSnapshotSet::capture(
        master_state.clone(),
        render_state.document().map(str::to_owned),
    );
    let selected_final_notation_snapshot = final_notation_layout_snapshots
        .selected(render_xml_selected_for_pdf)
        .cloned()
        .with_context(|| {
            "FinalNotationLayoutSnapshotClosure: Render-Quelle wurde ausgewaehlt, aber kein gebundener finaler Render-Snapshot existiert"
        })?;
    let selected_final_notation_read_before_renderer =
        read_released_notation_artifact(
            pdf_source_path,
            "FinalNotationLayoutSnapshotClosure konnte ausgewaehlte finale Notationsquelle nicht lesen",
        );
    if render_xml_selected_for_pdf {
        master_state_identity::record_render_artifact_read(
            master_state_identity::RenderArtifactReadPurpose::WitnessAgainstSovereignState,
            selected_final_notation_read_before_renderer.as_ref().ok().map(String::as_str),
            render_state.require_document("Release renderer witness"),
            "Release renderer before_renderer",
        );
    }
    let selected_final_notation_xml_before_renderer = selected_final_notation_read_before_renderer?;
    if !selected_final_notation_snapshot.matches_exact(&selected_final_notation_xml_before_renderer) {
        anyhow::bail!(
            "FinalNotationLayoutSnapshotClosure: finale Notationsquelle stimmt unmittelbar nach SnapshotClose nicht ueberein; source={} fingerprint={:016x}",
            if render_xml_selected_for_pdf {
                "render"
            } else {
                "master"
            },
            selected_final_notation_snapshot.fingerprint(),
        );
    }

    if !retained_boundary_roots.is_empty() {
        let selected = if render_xml_selected_for_pdf {
            let root = render_state.require_state_root("VisibleBoundaryRest selected render source");
            render_state
                .interior_roles_for_root(&root)?
                .context("Missing continued visible boundary rests on the Render source")?
                .rest_read_set(&selected_final_notation_xml_before_renderer)?
        } else {
            master_state.selected_interior_roles().map_err(anyhow::Error::msg)?
                .rest_read_set(&selected_final_notation_xml_before_renderer)?
        };
        let present = selected.boundary_carriers().map(|(_, root)| root).collect::<BTreeSet<_>>();
        anyhow::ensure!(
            retained_boundary_roots.is_subset(&present),
            "VisibleBoundaryRest: fehlende Fortsetzung von {} erhaltenen Pausenträgern auf der gewählten Notationsquelle",
            retained_boundary_roots.difference(&present).count(),
        );
    }

    let horizontal_layout_plan_contract = HorizontalLayoutPlanContractProjection::capture(
        &selected_final_notation_xml_before_renderer,
        selected_final_notation_snapshot.fingerprint(),
    )?;
    if !horizontal_layout_plan_contract.matches_snapshot_bound_source(
        &selected_final_notation_xml_before_renderer,
        selected_final_notation_snapshot.fingerprint(),
    )? {
        anyhow::bail!(
            "HorizontalLayoutPlanContractProjection: SnapshotClose konnte nicht exakt in den read-only Planvertrag projiziert werden"
        );
    }
    if !final_horizontal_layout_plan.matches_materialized(
        &selected_final_notation_xml_before_renderer,
    )? {
        anyhow::bail!(
            "FinalNotationHorizontalLayoutPlanningCutover: finaler Decision-Plan weicht von der einmalig materialisierten snapshot-gebundenen Notationsquelle ab"
        );
    }
    if !horizontal_layout_plan_contract.matches_decision_plan(&final_horizontal_layout_plan) {
        anyhow::bail!(
            "FinalNotationHorizontalLayoutPlanningCutover: finaler Decision-Plan stimmt nicht mit dem snapshot-gebundenen Planvertrag ueberein"
        );
    }

    if pdf_render_requested {
        let svg_source = &selected_final_notation_xml_before_renderer;
        let observe_native_binding = |roles: &crate::arrangement::InteriorRoleEpoch, route| {
            match roles.native_rest_binding_report(svg_source, route) {
                Ok(report) if !report.is_empty() => eprint!("{report}"),
                Ok(_) => {}
                Err(reason) => eprintln!("NativeInteriorRestBinding: route={route}; binding=open; reason={reason:#}; projection_only=true"),
            }
        };
        let automatic_rests = if render_xml_selected_for_pdf {
            let root = render_state.require_state_root("FinalAutomaticRestClearance");
            if let Ok(Some(roles)) = render_state.interior_roles_for_root(&root) {
                observe_native_binding(roles, "render");
            }
            render_state.interior_reads_for_root(&root)
        } else if master_has_written_roles {
            if let Ok(roles) = master_state.selected_interior_roles() {
                observe_native_binding(&roles, "master");
            }
            rest_svg_placement::continued_master_rest_reads(master_state, svg_source)
        } else {
            Ok(Default::default())
        };
        // Only already approved r2034 bindings reach this observation.
        match automatic_rests.and_then(|rests| {
            rest_svg_placement::observe_automatic(svg_source, &rests, &mut phrase_preview)
        }) {
            Ok(0) => {}
            Ok(checked) => console_progress(format!(
                "Automatische Pausen im finalen Render bestätigt: {checked}"
            )),
            Err(error) => console_progress(format!(
                "Pausenfreiheit im Schlussrender für r2034-Bindung offen: {error}"
            )),
        }
    }

    let mut pdf_actual_pages: Option<usize> = None;
    let (silent_voice_coverage_projection_message, engraving_collision_diagnostic) = if pdf_render_requested {
        if render_xml_selected_for_pdf {
            console_artifact_line(
                ConsoleArtifactLine::PostRenderXml,
                format!("PDF-Quelle ist Post-Render-XML: {pdf_source_label}"),
            );
            let artifact_progress_started = Instant::now();
            console_artifact_progress(
                ConsoleArtifactLine::PostRenderXml,
                "Post-Render-XML PDF-Quelle",
                1,
                1,
                artifact_progress_started,
            );
        } else {
            console_artifact_line(
                ConsoleArtifactLine::MasterMusicXml,
                format!("PDF-Quelle ist Master-MusicXML: {pdf_source_label}"),
            );
            let artifact_progress_started = Instant::now();
            console_artifact_progress(
                ConsoleArtifactLine::MasterMusicXml,
                "Master-PDF-Quelle",
                1,
                1,
                artifact_progress_started,
            );
        }
        console_artifact_line(
            ConsoleArtifactLine::Pdf,
            format!(
                "PDF-Renderer schreibt {} aus {}",
                source.pdf_out.display(),
                pdf_source_label
            ),
        );
        let artifact_progress_started = Instant::now();
        console_artifact_progress(
            ConsoleArtifactLine::Pdf,
            "PDF schreiben",
            1,
            1,
            artifact_progress_started,
        );
        let final_pdf_source_commit = final_pdf_source_commit.as_ref().with_context(|| {
            "FinalNotationLayoutSnapshotClosure requires the existing final PDF-source commit before rendering"
        })?;
        let h3_active = h3_print_proof.is_some();
        let mixed_stage = if let Some(print) = mixed_print {
            let source_matches = print.xml == selected_final_notation_xml_before_renderer;
            let consumer_matches = print.stage.matches_preview(&phrase_preview);
            let spacing_matches = print.stage.matches_page_spacing(
                page_ceiling_evidence.as_ref().and_then(|e| e.native_spacing.as_ref()),
            );
            anyhow::ensure!(
                source_matches && consumer_matches && spacing_matches,
                "H3: Schlussquelle oder Druckweg weicht vom bestätigten E051-Schattenlauf ab (Quelle {source_matches}, Renderer {consumer_matches}, Seitenabstand {spacing_matches})"
            );
            Some(print.stage)
        } else {
            None
        };
        let render = render::with_h3_release_proof(h3_print_proof, || {
            render_pdf_if_possible(
                pdf_source_path,
                &source.pdf_out,
                final_pdf_source_commit,
                phrase_preview.slur_paint_plan(),
                Some((source, &phrase_preview)),
                page_ceiling_evidence.as_ref().and_then(|evidence| evidence.native_spacing.as_ref()),
                mixed_stage,
            )
        });
        anyhow::ensure!(
            !h3_active
                || matches!(render.status, RenderStatus::Written),
            "H3: der gebundene Druck konnte nicht freigegeben werden: {}", render.message,
        );
        anyhow::ensure!(
            phrase_preview.slur_paint_plan().is_none() || matches!(render.status, RenderStatus::Written),
            "PhraseSlurPaint: renderer did not finish the bound PDF export"
        );
        anyhow::ensure!(phrase_preview.matches_pdf(&render, pdf_source_path, &source.pdf_out),
            "PhraseSlurClearance: final PDF renderer differs from the geometric preview");
        match render.status {
            RenderStatus::Written | RenderStatus::WrittenButNonZeroExit => {
                pdf_actual_pages = count_pdf_pages(&source.pdf_out);
                PROJECT_OUTPUT_FILES.with_borrow_mut(|output| {
                    if let Some(output) = output {
                        output.pdf_written = pdf_actual_pages.is_some();
                    }
                });
            }
            RenderStatus::NoRenderer | RenderStatus::RendererFailed => {}
        };
        if let Some(evidence) = &fixed_page_balance_evidence {
            anyhow::ensure!(render.probe_identity.as_ref().is_some_and(|actual| evidence.consumer.same_consumer_for_bound_paths(
                actual, &evidence.shadow_input, &evidence.shadow_output, pdf_source_path, &source.pdf_out)),
                "PageBalance: final consumer changed after geometric confirmation");
            let final_geometry = crate::audit_only::renderer_system_break_readback::page_clearance_observation(
                &selected_final_notation_xml_before_renderer, &source.pdf_out)?;
            anyhow::ensure!(final_geometry.systems.iter().map(|s|s.page).collect::<Vec<_>>() == evidence.selected_system_pages && fixed_page_balance_final_gain(&evidence.before, &final_geometry, evidence.pair),
                "PageBalance: geometric gain not retained by final consumed representation");
            eprintln!("ETUSCHLOPF: RendererFixedPageBalance: Phase=final_confirmed | SameBoundConsumer=true | PhysicalGainRetained=true");
        }
        if let Some(evidence) = &page_ceiling_evidence {
            anyhow::ensure!(matches!(render.status, RenderStatus::Written)
                && render.probe_identity.as_ref().is_some_and(|actual| evidence.consumer.same_consumer_for_bound_paths(
                    actual, &evidence.shadow_input, &evidence.shadow_output, pdf_source_path, &source.pdf_out)),
                "PageCeiling: final rendering environment differs from the confirmed trial");
            if evidence.native_spacing.is_some() {
                // The native publisher checks the marked and unmarked staged PDF
                // together before exposing either artifact.
                anyhow::ensure!(pdf_actual_pages == Some(evidence.pages), "PageCeiling: native page count changed");
            } else {
                let physical = crate::audit_only::renderer_system_break_readback::page_compaction_clearance(
                    &selected_final_notation_xml_before_renderer, &source.pdf_out)?;
                anyhow::ensure!(physical.geometry.gaps.len() == evidence.pages && physical.has_reserve()
                    && same_ordered_page_compaction_systems(&evidence.before, &physical.geometry),
                    "PageCeiling: the final PDF does not confirm the measured reserve or ordered systems");
                console_progress(format!(
                    "RendererPageCeilingFinal: Pages {} -> {} | BetweenSystemsSp {:?} | BetweenStavesSp {:.3}",
                    evidence.before.gaps.len(), evidence.pages,
                    physical.min_inter_system_spatium, physical.min_intra_system_spatium,
                ));
            }
        }
        let engraving_collision_readback =
            (std::env::var("ETUSCHLOPF_ENGRAVING_COLLISION_AUDIT").as_deref() == Ok("1")).then(|| {
                render::engraving_collision_readback::observe(
                    &selected_final_notation_xml_before_renderer,
                    pdf_source_path,
                    &source.pdf_out,
                    &render,
                    phrase_preview.slur_paint_plan().is_some(),
                )
            });
        (Some(render.message), engraving_collision_readback)
    } else {
        (None, None)
    };

    if pdf_render_requested && crate::registernotation::reader_policy::final_pdf_observation_required(&selected_final_notation_xml_before_renderer) {
        let observed = crate::audit_only::renderer_system_break_readback::audit_paths(pdf_source_path, &source.pdf_out)?;
        crate::registernotation::reader_policy::validate_final_pdf(&selected_final_notation_xml_before_renderer, &observed.ottava_context)?;
    }

    let selected_final_notation_read_after_renderer =
        read_released_notation_artifact(
            pdf_source_path,
            "FinalNotationLayoutSnapshotClosure konnte ausgewaehlte finale Notationsquelle nach Renderer nicht lesen",
        );
    if render_xml_selected_for_pdf {
        master_state_identity::record_render_artifact_read(
            master_state_identity::RenderArtifactReadPurpose::WitnessAgainstSovereignState,
            selected_final_notation_read_after_renderer.as_ref().ok().map(String::as_str),
            render_state.require_document("Release renderer witness"),
            "Release renderer after_renderer",
        );
    }
    let selected_final_notation_xml_after_renderer = selected_final_notation_read_after_renderer?;
    if !selected_final_notation_snapshot.matches_exact(&selected_final_notation_xml_after_renderer) {
        anyhow::bail!(
            "FinalNotationLayoutSnapshotClosure: finale Notationsquelle wurde nach SnapshotClose mutiert; source={} fingerprint={:016x}",
            if render_xml_selected_for_pdf {
                "render"
            } else {
                "master"
            },
            selected_final_notation_snapshot.fingerprint(),
        );
    }

    if !horizontal_layout_plan_contract.matches_snapshot_bound_source(
        &selected_final_notation_xml_after_renderer,
        selected_final_notation_snapshot.fingerprint(),
    )? {
        anyhow::bail!(
            "HorizontalLayoutPlanContractProjection: horizontale Direktiven weichen nach PlanContractClose vom snapshot-gebundenen Vertrag ab"
        );
    }

    // This observation has no release authority. It reads the exact persisted
    // master/render bytes frozen by FinalNotationLayoutSnapshotSet, while the
    // historical raw-cursor release gate remains bound to its existing inputs.
    let final_serialized_musicxml_temporal_artifact_observation =
        build_raw_cursor_invariant_hard_gate_audit(
            final_notation_layout_snapshots
                .released_master_state()
                .document(),
            final_notation_layout_snapshots
                .render
                .as_ref()
                .map(|snapshot| snapshot.xml.as_str()),
        );

    Ok(RenderPdfSourceSelectionStageOutcome {
        render_xml_selected_for_pdf,
        committed_voice_plan,
        final_serialized_musicxml_temporal_artifact_observation,
        pdf_actual_pages,
        silent_voice_coverage_projection_message: RendererCoverageProjection {
            expectation: renderer_outcome_expectation,
            message: silent_voice_coverage_projection_message,
            engraving_collision_diagnostic,
        },
        render_write_pdf_source_adoption_truth_gate_audit,
        render_write_pdf_source_adoption_truth_gate_blocks_release,
        authorized_writer_entry_boundary_audit,
    })
}

#[derive(Debug)]
struct PostRenderAuditAssemblyStageOutcome {
    best: SolverCandidate,
    final_export_xml: String,
    render_musicxml_artifact_for_audit: Option<String>,
    final_render_xml_for_performance_audit: Option<String>,
    visible_lane_completeness_readback_gate_no_mutation:
        VisibleLaneCompletenessClassifierPurgeGateAudit,
    visible_rest_value_readability_audit_no_mutation: RenderXmlVisibleRestReadabilityAudit,
    strict_visible_rest_arithmetic_materializer_blocks: bool,
}

struct PostRenderAuditAssemblyStageInputs<'a> {
    render_xml_trial_path: &'a Path,
    render_state: &'a structural_write_authority::RenderSovereignState,
    final_export_xml: String,
    render_xml_selected_for_pdf: bool,
    pdf_actual_pages: Option<usize>,
    best: SolverCandidate,
}

fn run_post_render_audit_assembly_stage(
    inputs: PostRenderAuditAssemblyStageInputs<'_>,
) -> anyhow::Result<PostRenderAuditAssemblyStageOutcome> {
    let PostRenderAuditAssemblyStageInputs {
        render_xml_trial_path,
        render_state,
        final_export_xml,
        render_xml_selected_for_pdf,
        pdf_actual_pages,
        mut best,
    } = inputs;
    let render_musicxml_artifact_for_audit = render_state.document().map(str::to_owned);
    let mut final_render_xml_for_performance_audit: Option<String> = None;
    if render_xml_selected_for_pdf {
        let render_guard_source = render_musicxml_artifact_for_audit
            .as_ref()
            .cloned()
            .with_context(|| {
                format!(
                    "Konnte Render-MusicXML für ExportGuard nicht lesen: {}",
                    render_xml_trial_path.display()
                )
            })?;
        let _ = validate_musicxml_export_semantics_from_xml(
            render_xml_trial_path,
            &render_guard_source,
        )?;
        final_render_xml_for_performance_audit = Some(render_guard_source);
    }
    let final_render_snapshot_xml = final_render_xml_for_performance_audit
        .as_deref()
        .unwrap_or(&final_export_xml);
    let final_render_snapshot_source_label = if final_render_xml_for_performance_audit.is_some() {
        "finale Render-MusicXML nach allen Writes"
    } else {
        "finale Master-MusicXML ohne Render-XML"
    };
    let visible_lane_completeness_readback_gate_no_mutation =
        build_visible_lane_completeness_readback_gate_no_mutation(
            final_render_snapshot_xml,
            final_render_snapshot_source_label,
        );
    let mut visible_rest_value_readability_audit_no_mutation =
        build_render_xml_visible_rest_readability_audit(
            final_render_snapshot_xml,
            final_render_snapshot_source_label,
        );
    visible_rest_value_readability_audit_no_mutation.done_fragment = format!(
        "VisibleRestValueReadabilityAuditNoMutation: sichtbare Pausenwerte {}; Voice-Scopes {}; fehlende-Pausen-Kandidaten {}; fragmentierte Ketten {}; ganztaktige/Rest-only-Pruefung integriert; WriteAllowed nein; MusicMutation nein",
        visible_rest_value_readability_audit_no_mutation.visible_rests,
        visible_rest_value_readability_audit_no_mutation.checked_voice_scopes,
        visible_rest_value_readability_audit_no_mutation.missing_visible_rest_candidates,
        visible_rest_value_readability_audit_no_mutation.fragmented_chain_candidates
    );
    visible_rest_value_readability_audit_no_mutation.pipeline_line = format!(
        "VisibleRestValueReadabilityAuditNoMutation v{}: finaler audit-only Readback aus {}; sichtbare Pausenwerte {}, sichtbare klingende Noten {}, Voice-Scopes {}, fehlende-Pausen-Kandidaten {} ({} divisions), Restketten {}, fragmentierte Ketten {}, hilfreich zusammenfassbar {}, Rewrite-Kandidaten {}, Klassen [{}], Aktionen [{}]; parse/back-forward {}/{}; Signatur {}; WriteAllowed nein; RenderXmlWrite nein; MusicXmlWrite nein; PdfWrite nein; MasterApply nein; MusicMutation nein; Urteil {}.",
        env!("CARGO_PKG_VERSION"),
        visible_rest_value_readability_audit_no_mutation.source_label,
        visible_rest_value_readability_audit_no_mutation.visible_rests,
        visible_rest_value_readability_audit_no_mutation.visible_pitched,
        visible_rest_value_readability_audit_no_mutation.checked_voice_scopes,
        visible_rest_value_readability_audit_no_mutation.missing_visible_rest_candidates,
        visible_rest_value_readability_audit_no_mutation.missing_rest_duration_total,
        visible_rest_value_readability_audit_no_mutation.total_rest_chains,
        visible_rest_value_readability_audit_no_mutation.fragmented_chain_candidates,
        visible_rest_value_readability_audit_no_mutation.helpful_consolidation_candidates,
        visible_rest_value_readability_audit_no_mutation.rewrite_candidates,
        count_summary(&visible_rest_value_readability_audit_no_mutation.class_counts, 8),
        count_summary(&visible_rest_value_readability_audit_no_mutation.action_counts, 8),
        if visible_rest_value_readability_audit_no_mutation.parse_ok { "ok" } else { "fail" },
        if visible_rest_value_readability_audit_no_mutation.backup_forward_ok { "ok" } else { "fail" },
        visible_rest_value_readability_audit_no_mutation.visible_signature,
        visible_rest_value_readability_audit_no_mutation.verdict
    );
    let strict_visible_rest_arithmetic_materializer_candidate_blocks =
        strict_visible_rest_arithmetic_materializer_blocks_release(
            &visible_rest_value_readability_audit_no_mutation,
        );
    let strict_visible_rest_visible_lane_candidate_blocks = strict_staff_incomplete_blocks_release(
        &visible_lane_completeness_readback_gate_no_mutation,
    );
    let strict_visible_rest_arithmetic_materializer_blocks =
        strict_visible_rest_arithmetic_materializer_candidate_blocks
            && strict_visible_rest_visible_lane_candidate_blocks
            && best.final_result.summary.blockers > 0;
    let voice_fiber_behind_bars_decision_ledger_no_music_mutation =
        build_voice_fiber_behind_bars_decision_ledger_no_music_mutation(
            &best.final_result,
            best.layout_xml(),
            pdf_actual_pages,
        );
    let _ =
        apply_voice_fiber_behind_bars_decision_ledger_to_report(
            &mut best.final_result,
            &voice_fiber_behind_bars_decision_ledger_no_music_mutation,
        );
    Ok(PostRenderAuditAssemblyStageOutcome {
        best,
        final_export_xml,
        render_musicxml_artifact_for_audit,
        final_render_xml_for_performance_audit,
        visible_lane_completeness_readback_gate_no_mutation,
        visible_rest_value_readability_audit_no_mutation,
        strict_visible_rest_arithmetic_materializer_blocks,
    })
}

