struct H3OwnerTrialInputs<'a> {
    roles: Option<&'a crate::arrangement::InteriorRoleEpoch>,
    source: &'a source::SourcePlan,
    pdf_source_path: &'a Path,
    horizontal_layout_seed: &'a HorizontalLayoutSeedPlan,
    committed_master_xml: &'a str,
    chord_plan: &'a structural_write_authority::CanonicalFinalChordStructuralPlan,
    omissions: &'a BTreeSet<structural_write_authority::RenderPrunedFinalChordOmissionKey>,
    occurrence: &'a structural_write_authority::FinalPdfSourceOccurrenceContinuation,
    phrase_course: &'a structural_write_authority::ApprovedPhraseOccurrenceCourse,
}

type PageTrialCommit = render::final_pdf_source_commit::FinalPdfSourceCommit;
type PageTrialRenderer = fn(&Path, &Path, &PageTrialCommit) -> render::RenderResult;

struct H3OwnerWinner {
    source: render::MixedOwnerSource,
    layout: FinalNotationOracle,
    print: render::h3_mixed_release::MixedSelection,
}

struct H3OwnerShadow {
    committed: String,
    owner_input: String,
    xml: String,
    layout: FinalNotationOracle,
    preview: render::PhraseSvgPreview,
    proof: Option<render::H3PrintProof>,
}

struct H3ShadowDirectory(std::path::PathBuf);

impl H3ShadowDirectory {
    fn create(parent: &Path) -> std::io::Result<Self> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let target = parent.join(format!("h3-owner-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir(&target)?;
        Ok(Self(target))
    }
}

impl Drop for H3ShadowDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn prove_h3_at_render_owner(
    inputs: H3OwnerTrialInputs<'_>,
    mut prepare_page_trial: impl FnMut(&Path) -> std::io::Result<PageTrialCommit>,
    render_page_trial: &PageTrialRenderer,
) -> Option<H3OwnerWinner> {
    let output_parent = inputs.source.pdf_out.parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new(".")).canonicalize().ok()?;
    let directory = crate::source::technical_work_dir(&output_parent)
        .join("etuschlopf_renderer_feasibility_shadow");
    std::fs::create_dir_all(&directory).ok()?;
    let before_slot = H3ShadowDirectory::create(&directory).ok()?;
    let after_slot = H3ShadowDirectory::create(&directory).ok()?;

    let before = read_h3_owner_shadow(&inputs, &before_slot.0, None, &mut prepare_page_trial, render_page_trial)?;
    let page_spacing = before.layout.page_ceiling_evidence.as_ref().and_then(|e| e.native_spacing.as_ref());
    let print = render::h3_mixed_release::qualify_mixed_print_groups(
        inputs.pdf_source_path, &before.xml, inputs.source, &before.preview,
        page_spacing, before.proof.as_ref(),
    )?;
    let owner_groups = notation::plan_h3_mixed_stems(&before.owner_input)?;
    let groups = print.groups.iter().map(|selected| owner_groups.iter().find(|candidate| {
        selected.print == candidate.print
            && selected.attacks == candidate.attacks
            && selected.bands == candidate.bands
            && selected.incumbent_direction == candidate.incumbent_direction
    })).collect::<Option<Vec<_>>>()?;
    let early_after = notation::draft_h3_mixed_stems(&before.owner_input, &groups)?;
    let source = render::MixedOwnerSource {
        before: before.owner_input, after: early_after, groups: groups.into_iter().cloned().collect(),
    };
    let candidate = read_h3_owner_shadow(&inputs, &after_slot.0, Some(&source), &mut prepare_page_trial, render_page_trial)?;
    let candidate_spacing = candidate.layout.page_ceiling_evidence.as_ref().and_then(|e| e.native_spacing.as_ref());
    if candidate.committed != source.after || candidate.xml != print.xml
        || !print.stage.matches_preview(&candidate.preview)
        || !print.stage.matches_page_spacing(candidate_spacing)
        || !candidate.layout.confirms_staged_print(&candidate.xml, &print.stage)
    {
        eprintln!("ETUSCHLOPF: H3MixedOwnerAdmission: closing layout or renderer drifted; incumbent retained");
        return None;
    }
    Some(H3OwnerWinner { source, layout: candidate.layout, print })
}

fn read_h3_owner_shadow(
    inputs: &H3OwnerTrialInputs<'_>,
    directory: &Path,
    winner: Option<&render::MixedOwnerSource>,
    prepare_page_trial: &mut impl FnMut(&Path) -> std::io::Result<PageTrialCommit>,
    render_page_trial: &PageTrialRenderer,
) -> Option<H3OwnerShadow> {
    use structural_write_authority::FinalPdfSourceOccurrenceContinuation;
    let input = directory.join("constraint_candidate.render.musicxml");
    let master = directory.join("constraint_candidate.musicxml");
    structural_write_authority::write_renderer_feasibility_shadow_candidate_authorized(
        &master, inputs.committed_master_xml,
    ).ok()?;
    structural_write_authority::write_renderer_feasibility_shadow_candidate_authorized(
        &input, inputs.occurrence.xml(),
    ).ok()?;
    let (((commit, proof), owner_input, role_witness), occurrence) = FinalPdfSourceOccurrenceContinuation::observe_shadow_final_notation(|| {
        render::with_mixed_owner(winner, inputs.roles, || render::capture_h3_render_proof(|| prepare_page_trial(&input)))
    });
    let commit = commit.ok()?;
    let occurrence = occurrence?;
    let owner_input = owner_input?;
    let role_witness = role_witness?;
    let committed = commit.committed_xml()?;
    if occurrence.xml() != committed || role_witness.xml != committed {
        return None;
    }
    if winner.is_none() && notation::plan_h3_mixed_stems(&owner_input).is_none_or(|groups| groups.is_empty()) {
        return None;
    }
    let voice_plan = commit.committed_voice_plan()?;
    let (initial, basis) = build_final_notation_plan(
        committed, inputs.horizontal_layout_seed, FinalNotationPlanEvidenceProjection::RunLocalProbeSilent,
    ).ok()?;
    let layout = run_final_notation_oracle(FinalNotationOracleInputs {
        source: inputs.source, pdf_render_requested: true, render_xml_selected_for_pdf: true,
        committed_master_xml: inputs.committed_master_xml, committed_source_xml: committed,
        final_pdf_source_commit: Some(&commit),
        committed_initial_horizontal_layout_plan: &initial, renderer_feasibility_basis: &basis,
        render_final_chord_structural_plan: inputs.chord_plan,
        render_pdf_source_voice_plan: voice_plan,
        render_pruned_final_chord_omissions: inputs.omissions,
        independent_trial: Some(directory),
    }, render_page_trial);
    let chosen = select_renderer_feasibility_productive_plan(&initial, &layout.outcome, committed).ok()?;
    let mut preview = render::PhraseSvgPreview::default();
    let directives = chosen.materialization_directives();
    let (xml, role_epoch) = crate::registernotation::reader_policy::with_shadow_final_plan(
        committed, &directives, || inputs.phrase_course.preview_final_layout_for_shadow(
            &occurrence, &directives,
            &crate::audit_only::phrase_boundary_evidence::pending_visual_notation_intents(),
            &mut preview, role_witness.roles.as_ref(),
        ),
    ).ok()?.ok()?;
    let xml = rest_svg_placement::preview_rest_height(xml, role_epoch.as_ref(), &mut preview).ok()?;
    Some(H3OwnerShadow { committed: committed.to_owned(), owner_input, proof, xml, layout, preview })
}

struct FinalNotationOracle {
    outcome: RendererFeasibilityOracleOutcome,
    fixed_page_balance_evidence: Option<RendererFixedPageBalanceEvidence>,
    page_ceiling_evidence: Option<RendererPageCeilingEvidence>,
}

impl FinalNotationOracle {
    fn confirms_staged_print(&self, xml: &str, stage: &render::h3_mixed_release::MixedStage) -> bool {
        use crate::audit_only::renderer_system_break_readback::{page_clearance_observation, page_compaction_clearance};
        let pdf = stage.staged_pdf();
        if let Some(balance) = &self.fixed_page_balance_evidence {
            if !stage.matches_page_consumer(&balance.consumer, &balance.shadow_input, &balance.shadow_output) {
                return false;
            }
            let Ok(geometry) = page_clearance_observation(xml, pdf) else { return false };
            if !geometry.systems.iter().map(|system| system.page).eq(balance.selected_system_pages.iter().copied())
                || !fixed_page_balance_final_gain(&balance.before, &geometry, balance.pair)
            {
                return false;
            }
        }
        self.page_ceiling_evidence.as_ref().is_none_or(|ceiling| {
            stage.matches_page_consumer(&ceiling.consumer, &ceiling.shadow_input, &ceiling.shadow_output)
                && if ceiling.native_spacing.is_some() {
                    count_pdf_pages(pdf) == Some(ceiling.pages)
                } else {
                    page_compaction_clearance(xml, pdf).is_ok_and(|geometry| {
                        geometry.geometry.gaps.len() == ceiling.pages && geometry.has_reserve()
                            && same_ordered_page_compaction_systems(&ceiling.before, &geometry.geometry)
                    })
                }
        })
    }
}

struct FinalNotationOracleInputs<'a> {
    source: &'a source::SourcePlan,
    pdf_render_requested: bool,
    render_xml_selected_for_pdf: bool,
    committed_master_xml: &'a str,
    committed_source_xml: &'a str,
    final_pdf_source_commit: Option<&'a render::final_pdf_source_commit::FinalPdfSourceCommit>,
    committed_initial_horizontal_layout_plan: &'a HorizontalLayoutPlan,
    renderer_feasibility_basis: &'a GlobalHorizontalPageSystemPlanAudit,
    render_final_chord_structural_plan: &'a structural_write_authority::CanonicalFinalChordStructuralPlan,
    render_pdf_source_voice_plan: &'a structural_write_authority::FrozenSerializedVoicePlan,
    render_pruned_final_chord_omissions: &'a BTreeSet<structural_write_authority::RenderPrunedFinalChordOmissionKey>,
    independent_trial: Option<&'a Path>,
}

fn run_final_notation_oracle(
    inputs: FinalNotationOracleInputs<'_>, render_page_trial: &PageTrialRenderer,
) -> FinalNotationOracle {
    let FinalNotationOracleInputs {
        source, pdf_render_requested, render_xml_selected_for_pdf, committed_master_xml,
        committed_source_xml, final_pdf_source_commit, committed_initial_horizontal_layout_plan,
        renderer_feasibility_basis, render_final_chord_structural_plan, render_pdf_source_voice_plan,
        render_pruned_final_chord_omissions, independent_trial,
    } = inputs;
    let mut fixed_page_balance_evidence: Option<RendererFixedPageBalanceEvidence> = None;
    let mut page_ceiling_evidence = None;
    let outcome = if pdf_render_requested {
        let oracle_result = (|| -> anyhow::Result<RendererFeasibilityOracleOutcome> {
                let source_fingerprint =
                renderer_feasibility_source_fingerprint(committed_source_xml);
            let initial_plan = committed_initial_horizontal_layout_plan.clone();

            let project_root_hint = source
                .pdf_out
                .parent()
                .filter(|path| !path.as_os_str().is_empty())
                .unwrap_or_else(|| std::path::Path::new("."));
            let project_root = std::fs::canonicalize(project_root_hint).with_context(|| {
                "RendererFeasibilityCommittedSourceOracle konnte Projektwurzel nicht kanonisieren"
            })?;
            let shadow_project_slot = source
                .input_label
                .chars()
                .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
                .collect::<String>();
            let ordinary_shadow_dir = crate::source::technical_work_dir(&project_root)
                .join("etuschlopf_renderer_feasibility_shadow")
                .join(if shadow_project_slot.is_empty() {
                    "project".to_string()
                } else {
                    shadow_project_slot
                });
            let shadow_dir = independent_trial.unwrap_or(&ordinary_shadow_dir);
            let shadow_render_musicxml =
                shadow_dir.join("constraint_candidate.render.musicxml");
            let shadow_master_musicxml = shadow_dir.join("constraint_candidate.musicxml");
            let shadow_musicxml = if render_xml_selected_for_pdf {
                shadow_render_musicxml.as_path()
            } else {
                shadow_master_musicxml.as_path()
            };
            let shadow_pdf = shadow_dir.join("constraint_candidate.pdf");

            let mut candidate_plan = initial_plan.clone();
            let mut same_system_incumbent: Option<HorizontalLayoutPlan> = None;
            let mut balance_trial: Option<RendererFixedPageBalanceTrial> = None;
            let mut page_ceiling_trial: Option<RendererPageCeilingTrial> = None;
            let mut fixed_balance_attempted = false;
            let mut page_rejections = RendererPartitionRejections::new(committed_source_xml);
            let mut no_goods = std::collections::BTreeSet::<(usize, usize)>::new();
            for round in 1..=MAX_ORACLE_ROUNDS {
                eprintln!(
                    "ETUSCHLOPF: RendererFeasibilityRound: Project={:?} | Round={} | Phase=begin | SourceFingerprint={:016x} | PlanPageStartsAndSystemLengths={:?} | SystemNoGoods={:?} | RejectedPartitions={:?} | ProjectionOnly=true | Authority=none",
                    source.input_label, round, source_fingerprint,
                    authoritative_page_shape(&candidate_plan).map(|shape| (shape.page_starts, shape.page_system_lengths)), no_goods, page_rejections.partitions,
                );
                if render_xml_selected_for_pdf {
                    structural_write_authority::write_renderer_feasibility_shadow_candidate_authorized(
                        &shadow_master_musicxml,
                        committed_master_xml,
                    )?;
                }

                structural_write_authority::write_renderer_feasibility_shadow_candidate_authorized(
                    shadow_musicxml,
                    committed_source_xml,
                )?;
                let shadow_directives = candidate_plan.materialization_directives();
                let (shadow_layout_result, shadow_layout_receipt) = structural_write_authority::materialize_final_render_notation_with_phrase_projection_authorized(
                    shadow_musicxml, &shadow_directives, &[]);
                let shadow_layout_post = render::final_pdf_source_commit::discard_shadow_layout_receipt_post(
                    committed_source_xml, shadow_layout_receipt)?;
                shadow_layout_result.inspect_err(|_error| {
            crate::master_state_identity::count_render_closure_failure(crate::master_state_identity::RenderClosureMetric::CandidateCoverageFailures); })?;

                let shadow_commit = if render_xml_selected_for_pdf {
                    let committed_source = final_pdf_source_commit.with_context(|| {
                        "RendererFeasibilityCommittedSourceOracle verlor den committed FinalPdfSource-Zustand"
                    })?;
                    render::final_pdf_source_commit::
                        preserve_pdf_source_commit_through_horizontal_layout_authorized(
                            shadow_musicxml,
                            committed_source,
                            committed_source_xml,
                            &shadow_layout_post,
                            render_final_chord_structural_plan,
                            render_pdf_source_voice_plan,
                            render_pruned_final_chord_omissions,
                        )
                        .with_context(|| {
                            "RendererFeasibilityCommittedSourceOracle konnte den bereits bewiesenen FinalPdfSource-Zustand nicht durch HorizontalLayout erhalten"
                        })?
                } else {
                    render::final_pdf_source_commit::bind_committed_master_source_before_renderer_authorized(
                        shadow_musicxml,
                    )
                };
                let shadow_committed_xml = shadow_commit
                    .committed_xml()
                    .with_context(|| {
                        "RendererFeasibilityCommittedSourceOracle konnte committed Shadow-Quelle nicht binden"
                    })?;

                if !candidate_plan.matches_materialized(shadow_committed_xml)? {
                    anyhow::bail!(
                        "RendererFeasibilityCommittedSourceOracle: committed Shadow-Quelle driftet vom Candidate-Plan"
                    );
                }

                let shadow_render = render_page_trial(shadow_musicxml, &shadow_pdf, &shadow_commit);
                eprintln!(
                    "ETUSCHLOPF: RendererFeasibilityRound: Project={:?} | Round={} | Phase=renderer_returned | Status={:?} | Message={:?} | ProjectionOnly=true | Authority=none",
                    source.input_label, round, shadow_render.status, shadow_render.message,
                );
                if let Some(trial) = page_ceiling_trial.take() {
                    use crate::audit_only::renderer_system_break_readback::page_compaction_clearance;
                    let checked = (|| -> anyhow::Result<_> {
                        anyhow::ensure!(matches!(shadow_render.status, RenderStatus::Written)
                            && shadow_render.probe_identity.as_ref() == Some(&trial.consumer),
                            "renderer did not confirm the same rendering environment");
                        let observation = crate::audit_only::renderer_system_break_readback::audit_paths(
                            shadow_musicxml, &shadow_pdf)?;
                        anyhow::ensure!(!observation.drifted(), "renderer did not realize the page partition");
                        let direct = page_compaction_clearance(shadow_committed_xml, &shadow_pdf);
                        let (physical, native_spacing) = if direct.as_ref().is_ok_and(|physical| physical.has_reserve())
                            && render::native_mscx::probe_native_page_compaction(
                                shadow_committed_xml, &trial.consumer, shadow_musicxml, &shadow_pdf, |pdf| {
                                    page_compaction_clearance(shadow_committed_xml, pdf).is_ok_and(|native| {
                                        native.has_reserve()
                                            && same_ordered_page_compaction_systems(&trial.before, &native.geometry)
                                    })
                                })
                        {
                            (direct?, None)
                        } else {
                            let (spacing, proof) = render::native_mscx::probe_native_spaced_page_compaction(
                                shadow_committed_xml, &trial.consumer, shadow_musicxml, &shadow_pdf, trial.profiles,
                            )?;
                            (proof, Some(spacing))
                        };
                        anyhow::ensure!(same_ordered_page_compaction_systems(&trial.before, &physical.geometry),
                            "system membership or printed glyph inventory changed");
                        crate::registernotation::reader_policy::observe_probe(
                            committed_source_xml, shadow_committed_xml, &shadow_directives, &observation.ottava_context);
                        Ok((physical, native_spacing))
                    })();
                    let selected_plan = match checked {
                        Ok((physical, native_spacing)) => {
                            eprintln!("ETUSCHLOPF: RendererPageCeilingTrial: Confirmed | Pages {} -> {} | BetweenSystemsSp {:?} | BetweenStavesSp {:.3}",
                                trial.before.gaps.len(), physical.geometry.gaps.len(),
                                physical.min_inter_system_spatium, physical.min_intra_system_spatium);
                            page_ceiling_evidence = Some(RendererPageCeilingEvidence {
                                pages: physical.geometry.gaps.len(), before: trial.before, consumer: trial.consumer,
                                shadow_input: shadow_musicxml.to_path_buf(), shadow_output: shadow_pdf.clone(),
                                native_spacing,
                            });
                            candidate_plan
                        }
                        Err(error) => {
                            eprintln!("ETUSCHLOPF: RendererPageCeilingTrial: Retained {} pages | Reason {:#}",
                                trial.before.gaps.len(), error);
                            trial.incumbent
                        }
                    };
                    return Ok(RendererFeasibilityOracleOutcome::Confirmed {
                        plan: selected_plan, rounds: round, no_goods, source_fingerprint,
                    });
                }
                if !matches!(shadow_render.status, RenderStatus::Written) {
                    if let Some(trial) = balance_trial.take()
                        && matches!(trial.objective, PageBalanceObjective::AddSystem(_))
                    {
                        return Ok(RendererFeasibilityOracleOutcome::Confirmed {
                            plan: trial.incumbent, rounds: round, no_goods, source_fingerprint,
                        });
                    }
                    anyhow::bail!(
                        "RendererFeasibilityCommittedSourceOracle: Shadow-Renderer nicht GREEN: {}",
                        shadow_render.message
                    );
                }
                let shadow_observation =
                    crate::audit_only::renderer_system_break_readback::audit_paths(
                        shadow_musicxml,
                        &shadow_pdf,
                    ).inspect_err(|error| {
                        eprintln!(
                            "ETUSCHLOPF: RendererFeasibilityRound: Project={:?} | Round={} | Phase=readback_error | Reason={:?} | ProjectionOnly=true | Authority=none",
                            source.input_label, round, error.to_string(),
                        );
                    });
                let shadow_observation = match shadow_observation {
                    Err(_) if balance_trial.as_ref().is_some_and(|trial| matches!(trial.objective, PageBalanceObjective::AddSystem(_))) => {
                        return Ok(RendererFeasibilityOracleOutcome::Confirmed {
                            plan: balance_trial.take().expect("optional balance trial").incumbent,
                            rounds: round, no_goods, source_fingerprint,
                        });
                    }
                    observation => observation?,
                };
                eprintln!(
                    "ETUSCHLOPF: RendererFeasibilityRound: Project={:?} | Round={} | Phase=readback | Observation={:?} | ProjectionOnly=true | Authority=none",
                    source.input_label, round, shadow_observation,
                );

                if same_system_incumbent.is_some()
                    || !page_rejections.partitions.is_empty() || !no_goods.is_empty() {
                    page_rejections.bind(committed_source_xml, shadow_render.probe_identity.as_ref())?;
                    page_rejections.validate_horizontal_context(&initial_plan, &candidate_plan)?;
                }
                if shadow_observation.inserted_system_breaks.is_empty()
                    && shadow_observation.collapsed_system_breaks.is_empty()
                    && shadow_observation.inserted_page_breaks.is_empty()
                    && shadow_observation.collapsed_page_breaks.is_empty()
                {
                    eprintln!(
                        "ETUSCHLOPF: RendererFeasibilityRound: Project={:?} | Round={} | Phase=confirmed | Reason=all_four_boundary_differences_empty | ProjectionOnly=true | Authority=none",
                        source.input_label, round,
                    );
                    if let Some(trial) = balance_trial.take() {
                        let physical = crate::audit_only::renderer_system_break_readback::page_clearance_observation(shadow_committed_xml, &shadow_pdf);
                        let improves = physical.as_ref().is_ok_and(|after| match trial.objective {
                            PageBalanceObjective::PreserveSystems(pair) => fixed_page_balance_improves(&trial.before, after, pair),
                            PageBalanceObjective::AddSystem(page) => extra_system_page_fill_improves(&trial.before, after, page),
                        });
                        eprintln!("ETUSCHLOPF: RendererFixedPageBalance: Phase=trial_observed | Objective={:?} | GeometricGain={} | PhysicalReadback={:?}", trial.objective, improves, physical.as_ref().map(|p| &p.gaps).map_err(|e| e.to_string()));
                        if !improves {
                            if matches!(trial.objective, PageBalanceObjective::PreserveSystems(_)) && round + 1 < MAX_ORACLE_ROUNDS {
                                candidate_plan = trial.incumbent;
                                same_system_incumbent = None;
                                continue;
                            }
                            return Ok(RendererFeasibilityOracleOutcome::Confirmed {
                                plan: trial.incumbent, rounds: round, no_goods, source_fingerprint,
                            });
                        }
                        crate::registernotation::reader_policy::observe_probe(
                            committed_source_xml, shadow_committed_xml, &shadow_directives, &shadow_observation.ottava_context);
                        fixed_page_balance_evidence = Some(RendererFixedPageBalanceEvidence {
                            before: trial.before, pair: trial.objective,
                            consumer: shadow_render.probe_identity.clone().with_context(|| "PageBalance: missing consumer binding")?,
                            source_fingerprint,
                            shadow_input: shadow_musicxml.to_path_buf(),
                            shadow_output: shadow_pdf.clone(),
                            selected_system_pages: physical.as_ref().map(|p|p.systems.iter().map(|s|s.page).collect()).unwrap_or_default(),
                        });
                        return Ok(RendererFeasibilityOracleOutcome::Confirmed {
                            plan: candidate_plan, rounds: round, no_goods, source_fingerprint,
                        });
                    }
                    crate::registernotation::reader_policy::observe_probe(
                        committed_source_xml, shadow_committed_xml, &shadow_directives, &shadow_observation.ottava_context);
                    let confirmed_shape = authoritative_page_shape(&candidate_plan)?;
                    if round < MAX_ORACLE_ROUNDS
                        && let Some(refinement) = build_renderer_same_system_page_candidate(
                            &confirmed_shape.page_system_lengths, renderer_feasibility_basis,
                        )?
                        && !page_rejections.partitions.contains(&refinement.page_system_lengths)
                    {
                        page_rejections.bind(committed_source_xml, shadow_render.probe_identity.as_ref())?;
                        same_system_incumbent = Some(candidate_plan.clone());
                        candidate_plan = promote_renderer_feasibility_constraint_candidate(
                            &initial_plan, &refinement, renderer_feasibility_basis, &no_goods,
                        )?;
                        page_rejections.validate(&candidate_plan)?;
                        eprintln!(
                            "ETUSCHLOPF: RendererSameSystemPageRefinement: Phase=trial_ready | FromPages={} | ToPages={} | SameOrderedSystems=true | SourceBound=true | FreshConsumerConfirmationRequired=true",
                            confirmed_shape.page_starts.len(), refinement.pages(),
                        );
                        continue;
                    }
                    if round < MAX_ORACLE_ROUNDS {
                        let physical = crate::audit_only::renderer_system_break_readback::page_clearance_with_profile_basis(shadow_committed_xml, &shadow_pdf);
                        match physical {
                            Ok(physical) => {
                                let before = &physical.geometry;
                                if let Some(consumer) = shadow_render.probe_identity.as_ref()
                                    && let Some(trial_plan) = build_renderer_page_ceiling_trial(
                                        &candidate_plan, renderer_feasibility_basis, before,
                                    ).unwrap_or_else(|error| {
                                        eprintln!("ETUSCHLOPF: RendererPageCeilingTrial: unavailable | Reason {:#}", error);
                                        None
                                    })
                                {
                                    let profiles = page_ceiling_merge_profiles(&candidate_plan, &trial_plan,
                                        &physical).unwrap_or_default();
                                    page_ceiling_trial = Some(RendererPageCeilingTrial {
                                        incumbent: candidate_plan, before: physical.geometry, consumer: consumer.clone(),
                                        profiles,
                                    });
                                    candidate_plan = trial_plan;
                                    continue;
                                }
                                let fixed_trial = if fixed_balance_attempted {
                                    None
                                } else {
                                    build_renderer_fixed_page_balance_candidate(
                                        &confirmed_shape.page_system_lengths, renderer_feasibility_basis, before, &page_rejections.partitions,
                                    ).map(|(plan, pair)| (plan, PageBalanceObjective::PreserveSystems(pair)))
                                };
                                let next_trial = fixed_trial.or_else(|| {
                                    build_extra_system_page_fill_candidate(
                                        &confirmed_shape.page_system_lengths, renderer_feasibility_basis, before,
                                        &page_rejections.partitions, &no_goods,
                                    ).map(|(plan, page)| (plan, PageBalanceObjective::AddSystem(page)))
                                });
                                if let Some((trial, objective)) = next_trial {
                                    fixed_balance_attempted = true;
                                    page_rejections.bind(committed_source_xml, shadow_render.probe_identity.as_ref())?;
                                    same_system_incumbent = Some(candidate_plan.clone());
                                    balance_trial = Some(RendererFixedPageBalanceTrial { incumbent: candidate_plan.clone(), before: physical.geometry, objective });
                                    candidate_plan = promote_renderer_feasibility_constraint_candidate(&initial_plan, &trial, renderer_feasibility_basis, &no_goods)?;
                                    page_rejections.validate(&candidate_plan)?;
                                    eprintln!("ETUSCHLOPF: RendererFixedPageBalance: Phase=trial_ready | Objective={:?} | SamePageCount={} | FreshPhysicalGainRequired=true", objective, trial.pages());
                                    continue;
                                }
                            }
                            Err(error) => eprintln!("ETUSCHLOPF: RendererFixedPageBalance: Phase=unavailable | Reason={:?} | Selected=confirmed_incumbent", error.to_string()),
                        }
                    }
                    return Ok(RendererFeasibilityOracleOutcome::Confirmed {
                        plan: candidate_plan,
                        rounds: round,
                        no_goods,
                        source_fingerprint,
                    });
                }
                // Keep additive drift in the bound search. System subdivisions
                // exclude the affected intervals and extra pages exclude the
                // submitted partition. The replacement needs fresh confirmation.
                if renderer_feasibility_basis.compact_geometry_planned
                    && !compact_layout_has_additive_nonrealization(&shadow_observation)
                {
                    anyhow::bail!(
                        "Automatic compact layout: renderer did not confirm the planned system and page breaks"
                    );
                }
                if balance_trial.as_ref().is_some_and(|trial| matches!(trial.objective, PageBalanceObjective::AddSystem(_))) {
                    return Ok(RendererFeasibilityOracleOutcome::Confirmed {
                        plan: balance_trial.take().expect("optional balance trial").incumbent,
                        rounds: round, no_goods, source_fingerprint,
                    });
                }
                if !shadow_observation.collapsed_system_breaks.is_empty()
                    || !shadow_observation.collapsed_page_breaks.is_empty()
                {
                    eprintln!(
                        "ETUSCHLOPF: RendererFeasibilityRound: Project={:?} | Round={} | Phase=rejected | Reason=collapsed_boundaries_unsupported | ProjectionOnly=true | Authority=none",
                        source.input_label, round,
                    );
                    anyhow::bail!(
                        "RendererFeasibilityCommittedSourceOracle: unsupported Renderer-Drift; collapsedSystems={:?} insertedPages={:?} collapsedPages={:?}",
                        shadow_observation.collapsed_system_breaks,
                        shadow_observation.inserted_page_breaks,
                        shadow_observation.collapsed_page_breaks,
                    );
                }

                // A complete, bound rejection of the optional page-only trial
                // does not invalidate its already confirmed incumbent. Unknown
                // output, changed consumers and collapsed boundaries still fail
                // above exactly as before; no unconfirmed source is adopted.
                if let Some(confirmed) = same_system_incumbent.take() {
                    eprintln!(
                        "ETUSCHLOPF: RendererSameSystemPageRefinement: Phase=trial_not_realized | Selected=previously_confirmed_incumbent | SameImmutableSource=true | SameBoundConsumer=true",
                    );
                    return Ok(RendererFeasibilityOracleOutcome::Confirmed {
                        plan: confirmed,
                        rounds: round,
                        no_goods,
                        source_fingerprint,
                    });
                }
                let before = no_goods.len();
                let page_before = page_rejections.partitions.len();
                if !shadow_observation.inserted_page_breaks.is_empty() {
                    eprintln!(
                        "ETUSCHLOPF: RendererFeasibilityRound: Project={:?} | Round={} | Phase=rejected | Reason=inserted_pages_exclude_exact_complete_partition | ProjectionOnly=true | Authority=none",
                        source.input_label, round,
                    );
                    page_rejections.bind(committed_source_xml, shadow_render.probe_identity.as_ref())?;
                    page_rejections.record(&candidate_plan, &shadow_observation)?;
                }
                if !shadow_observation.inserted_system_breaks.is_empty() {
                    page_rejections.bind(committed_source_xml, shadow_render.probe_identity.as_ref())?;
                    let ranges = page_rejections.system_ranges(&initial_plan, &candidate_plan, &shadow_observation)?;
                    eprintln!(
                        "ETUSCHLOPF: RendererFeasibilityRound: Project={:?} | Round={} | Phase=rejected | Reason=bound_horizontal_internal_subdivision | SystemRanges={:?} | ProjectionOnly=true | Authority=none",
                        source.input_label, round, ranges,
                    );
                    no_goods.extend(ranges);
                }
                if no_goods.len() == before && page_rejections.partitions.len() == page_before {
                    anyhow::bail!(
                        "RendererFeasibilityCommittedSourceOracle: Renderer-Rejection erzeugt kein neues run-lokales No-Good"
                    );
                }

                let candidate = build_renderer_feasibility_frontier_candidate(
                    &RendererFeasibilityFrontierRequest {
                        measure_demands: &renderer_feasibility_basis.selected_measure_demand_evidence,
                        measure_clearance_edges:
                            &renderer_feasibility_basis.selected_measure_clearance_edge_evidence,
                        feasible_page_counts: &renderer_feasibility_basis.feasible_page_counts,
                        preferred_pages: renderer_feasibility_basis.preferred_pages,
                        accepted_system_capacity: renderer_feasibility_basis.accepted_system_capacity,
                        max_system_measures: renderer_feasibility_basis.max_allowed_system_measures,
                        vertical_max_systems_per_page: renderer_feasibility_basis.vertical_max_systems_per_page,
                        reference_systems: renderer_feasibility_basis.selected_systems,
                        no_goods: &no_goods,
                        rejected_partitions: &page_rejections.partitions,
                    },
                )?;
                candidate_plan = promote_renderer_feasibility_constraint_candidate(
                    &initial_plan,
                    &candidate,
                    renderer_feasibility_basis,
                    &no_goods,
                )?;
                page_rejections.validate(&candidate_plan)?;
                eprintln!(
                    "ETUSCHLOPF: RendererFeasibilityRound: Project={:?} | Round={} | Phase=next_plan_ready | NextPlanPageStartsAndSystemLengths={:?} | SystemNoGoods={:?} | RejectedPartitions={:?} | ProjectionOnly=true | Authority=none",
                    source.input_label, round, authoritative_page_shape(&candidate_plan).map(|shape| (shape.page_starts, shape.page_system_lengths)),
                    no_goods, page_rejections.partitions,
                );
            }
            anyhow::bail!(
                "RendererFeasibilityCommittedSourceOracle: keine Renderer-bestaetigte Joint-Plan-Konvergenz innerhalb von {} Runden",
                MAX_ORACLE_ROUNDS
            )
        })();
        match oracle_result {
            Ok(outcome) => outcome,
            Err(error) => RendererFeasibilityOracleOutcome::Rejected {
                reason: error.to_string().replace(['\r', '\n'], " "),
            },
        }
    } else {
        RendererFeasibilityOracleOutcome::NotRequired
    };

    FinalNotationOracle { outcome, fixed_page_balance_evidence, page_ceiling_evidence }
}
