//! Internal pipeline namespace.
//!
//! The historical shards and the notation/render/WAV support that consume their private data
//! share one lexical owner. The boundary keeps implementation details out of the crate root without
//! widening them to `pub(crate)`. Its parent dependencies are explicit, and shard order and musical
//! behavior remain unchanged.

use crate::master_state_identity::{
    BlockTransformationReceipt, ExactTransformationReceipt, PreservingTransformationReceipt,
};
use super::final_report::{DraftReport, ProjectionIdentity};
use etuschlopf::{observation, observation_transport};
use super::{
    arrangement, cli, corpus_run_file_evidence,
    corpus_run_project_evidence, feedback_structuralization_gate, master_state_identity, midi_seed,
    identity_debt_inventory, identity_gate_trust_anchor, layout, model, musicxml,
    productive_write_path_inventory, push_kurz_no_direct_write_release_green_closed,
    reference, report, rules, sha256, structural_write_authority,
    validate_corpus_run_manifest, CorpusRunManifest, StaticNamedReportLineV766,
    CORPUS_RUN_MANIFEST_FILE,
};
use super::audit_only::serialized_temporal_replay::{
    observe_serialized_temporal_xml, scan_raw_cursor_xml,
    SerializedTemporalReplayRow as RawCursorInvariantRow,
};

#[path = "notation.rs"]
mod notation;
pub(crate) use notation::{H3BeamBand, H3HookSide, H3MixedGroup, H3PrintDirection, H3PrintGroup};
pub(crate) use notation::{LedgerBoundedLowerStaffClefReadbackPreservingMint, NotationPolishPreservingMint, tied_stem_plan_counts};
#[cfg(test)]
pub(crate) use notation::NotationClefIslandPreservingMint;
#[path = "render.rs"]
mod render;
#[path = "structural_write_authority/rest_svg_placement.rs"]
mod rest_svg_placement;
#[path = "structural_write_authority/phrase_svg_geometry.rs"]
pub(crate) mod svg_notation_geometry;
pub(crate) use render::{PhraseSvgPreview, SameLaneRawSpliceExactMint};
#[path = "persisted_schema_validation.rs"]
mod persisted_schema_validation;

// Reuse the canonical source plan for persisted-byte validation and final output
// presentation. Both only observe the already resolved output paths.
mod source {
    pub(super) use crate::source::SourcePlan;

    pub(super) fn resolve_source_plan(
        raw_input: Option<&std::path::Path>,
        report_out: Option<&std::path::Path>,
        musicxml_out: Option<&std::path::Path>,
        pdf_out: Option<&std::path::Path>,
        explicit_wav: Option<&std::path::Path>,
    ) -> anyhow::Result<SourcePlan> {
        let mut plan = crate::source::resolve_source_plan_with_wav_override(
            raw_input,
            report_out,
            musicxml_out,
            pdf_out,
            explicit_wav,
        )?;
        plan.bind_wav_input(explicit_wav, raw_input)?;
        super::persisted_schema_validation::register_final_artifacts(
            &plan.musicxml_out,
            &plan.render_musicxml_out,
            &plan.pdf_out,
        )
        .map_err(anyhow::Error::msg)?;
        super::PROJECT_OUTPUT_FILES.set(Some(super::ProjectOutputFiles {
            plan: plan.clone(),
            pdf_written: false,
        }));
        Ok(plan)
    }
}
use etuschlopf::console_presentation_contract::{
    resolve_stream_render_policy, ColorPreference, ConsolePreferences, GlyphCapability, GlyphMode,
    GlyphPreference, ProgressMode, ProgressPreference, StreamCapability, StreamDestination,
    StreamRenderPolicy, StyleMode,
};

fn released_output_files(source: &source::SourcePlan, pdf_written: bool) -> String {
    use std::fmt::Write as _;

    let mut files = String::new();
    let pdf = pdf_written.then_some(source.pdf_out.as_path());
    let native = pdf
        .filter(|_| render::native_mscx::owned_previous_native(source).is_some())
        .map(|path| path.with_extension("mscx"));
    for (role, path) in [
        ("Druck", pdf),
        ("Editierbare Druckquelle", native.as_deref()),
        ("Satzfassung für Austausch", Some(source.render_musicxml_out.as_path())),
    ] {
        if let Some(path) = path.filter(|path| path.is_file()) {
            let _ = writeln!(files, "  {role}: {}", path.display());
        }
    }
    let mut details = String::new();
    for (role, path) in [("Master", &source.musicxml_out), ("Ergebnisbericht", &source.report_out)] {
        if path.is_file() {
            let _ = writeln!(details, "    {role}: {}", path.display());
        }
    }
    if !details.is_empty() {
        let _ = write!(files, "  Details\n{details}");
    }
    if files.is_empty() {
        return files;
    }
    format!("Ausgabedateien für {}\n{files}", source.input_label)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PipelineExit {
    Success,
    Failure(u8),
}

impl PipelineExit {
    fn from_process_code(code: i32) -> Self {
        match u8::try_from(code) {
            Ok(0) => Self::Success,
            Ok(code) => Self::Failure(code),
            Err(_) => Self::Failure(1),
        }
    }

    fn into_exit_code(self) -> std::process::ExitCode {
        match self {
            Self::Success => std::process::ExitCode::SUCCESS,
            Self::Failure(code) => std::process::ExitCode::from(code),
        }
    }
}

struct ProjectOutputFiles {
    plan: source::SourcePlan,
    pdf_written: bool,
}

thread_local! {
    static PROJECT_OUTPUT_FILES: std::cell::RefCell<Option<ProjectOutputFiles>> =
        const { std::cell::RefCell::new(None) };
}

pub(super) fn run() -> std::process::ExitCode {
    let _c3_failure_evidence = crate::audit_only::c3_diagnostics::FailureEvidenceGuard;
    match real_main() {
        Ok(code) => {
            if code == 0 {
                let gate_was_already_evaluated =
                    persisted_schema_validation::final_gate_evaluated();
                match persisted_schema_validation::validate_registered_final_artifacts() {
                    Ok(Some(summary)) if !gate_was_already_evaluated => {
                        println!("ETUSCHLOPF: [XSD-GATE   ] {summary}");
                    }
                    Ok(Some(_)) => {}
                    Ok(None) => {}
                    Err(error) => {
                        eprintln!("ETUSCHLOPF: FEHLER");
                        eprintln!("{error}");
                        return std::process::ExitCode::FAILURE;
                    }
                }
            }
            if code == 0 && let Some((master,render))=persisted_schema_validation::registered_final_artifact_paths()
                && let Err(error)=validate_joint_reading_final_artifacts(&master,&render) {
                eprintln!("C3FinalReadback: FAIL; {error:#}");
                return std::process::ExitCode::FAILURE;
            }
            if let Some(output) = PROJECT_OUTPUT_FILES.take()
                && code == 0
            {
                use std::io::Write as _;
                let files = released_output_files(&output.plan, output.pdf_written);
                // The launcher logs child stderr, and the batch replays the project log.
                let _ = std::io::stderr().lock().write_all(files.as_bytes());
            }
            PipelineExit::from_process_code(code).into_exit_code()
        }
        Err(error) => {
            eprintln!("ETUSCHLOPF: FEHLER");
            eprintln!("{error:#}");
            std::process::ExitCode::FAILURE
        }
    }
}

include!("pipeline_shards/pipeline_runtime_progress_console_core.rs");
include!("pipeline_shards/candidate_material_lineage_spine_core.rs");
include!("pipeline_shards/joint_reading_owner_input.rs");
use crate::structural_write_authority::clef_surface_materialization::joint_reading_transaction::{apply_joint_reading_course, JointReadingCandidate,
    PreparedJointOctaveWrite, PreparedJointReadingCourse};
include!("pipeline_shards/joint_reading_render_custody.rs");
include!("pipeline_shards/joint_reading_owner_course.rs");
use etuschlopf::joint_reading_course as c3_course;
#[path = "pipeline_shards/joint_reading_c3_adapter.rs"]
mod c3_adapter;
include!("pipeline_shards/pipeline_foundation_runtime_passorder_tail.rs");
include!("pipeline_shards/sheaf_noether_harmonic_micro_tail.rs");
include!("pipeline_shards/sheaf_noether_projection_core.rs");
include!("pipeline_shards/render_write_pdf_source_adoption_truth_gate.rs");
include!("pipeline_shards/pipeline_orchestrator_report_compaction.rs");
include!("pipeline_shards/report_compaction_summary_extract_core.rs");
include!("pipeline_shards/voice_fiber_human_pdf_decision_core.rs");
include!("pipeline_shards/staff_voice_rest_glyph_topology_tail.rs");
include!("pipeline_shards/retention_composer_limit_core.rs");
include!("pipeline_shards/rest_glyph_retention_batch_corpus_tail.rs");
include!("pipeline_shards/corpus_fastjump_human_potential_core.rs");
include!("pipeline_shards/corpus_fastjump_human_potential_repair_tail.rs");
include!("pipeline_shards/staff_voice_atomic_move_patch_core.rs");
include!("pipeline_shards/staff_voice_move_restify_atomic_patch_tail.rs");
include!("pipeline_shards/render_hidden_material_prune_core.rs");
include!("pipeline_shards/render_polish_hidden_rest_readability_tail.rs");
include!("pipeline_shards/strict_staff_local_release_core.rs");
include!("pipeline_shards/strict_staff_beat_local_rest_observation_core.rs");
include!("pipeline_shards/strict_staff_same_pitch_planning_core.rs");
include!("pipeline_shards/strict_staff_rest_lane_planning_core.rs");
include!("pipeline_shards/strict_staff_visible_lane_rest_rewrite_tail.rs");
include!("pipeline_shards/lower_staff_register_feedback_gate_core.rs");
include!("pipeline_shards/noether_register_articulation_readback_tail.rs");
include!("pipeline_shards/human_pdf_pianistic_quality_core.rs");
include!("pipeline_shards/human_pdf_pianistic_cross_staff_ledger_tail.rs");
include!("pipeline_shards/cross_staff_editorial_voice_math_gate_tail.rs");
include!("pipeline_shards/hidden_chord_math_reduction_core.rs");
#[path = "pipeline_shards/coincidence_occupancy.rs"]
mod coincidence_occupancy;
include!("pipeline_shards/gesture_placement_occupancy.rs");
include!("pipeline_shards/hidden_chord_reduction_texture_rebuild_tail.rs");
include!("pipeline_shards/composer_recovery_hand_cause_core.rs");
include!("pipeline_shards/composer_metric_beam_observation_core.rs");
include!("pipeline_shards/composer_beat_scoped_rest_completion_planning_core.rs");
include!("pipeline_shards/composer_metric_beam_planning_core.rs");
include!("pipeline_shards/composer_metric_rest_continuation_plan.rs");
include!("pipeline_shards/actual_beam_capture_core.rs");
include!("pipeline_shards/composer_beam_candidate_materialization_core.rs");
include!("pipeline_shards/composer_recovery_octave_beam_export_tail.rs");
include!("pipeline_shards/partial_beat_post_rest_triple_beam_final_repair.rs");
include!("pipeline_shards/lower_dual_edge_beat_beam_continuity_repair.rs");
include!("pipeline_shards/notation_endpoint_layout_core.rs");
include!("pipeline_shards/notation_endpoint_clef_layout_playability_tail.rs");
include!("pipeline_shards/audio_salience_discrete_translator_core.rs");
include!("pipeline_shards/audio_salience_discrete_action_conflict_gate_tail.rs");
include!("pipeline_shards/report_hygiene_cursor_localbest_trace_tail.rs");
include!("pipeline_shards/phrase_slur_register_octave_accent_stem_human_pdf_tail.rs");
include!("pipeline_shards/report_key_signature_piano_voice_corpus_tail.rs");
include!("pipeline_shards/key_signature_enharmonic_report_core.rs");

#[cfg(test)]
mod tests {
    use super::PipelineExit;

    #[test]
    fn process_codes_are_normalized_at_the_binary_boundary() {
        assert_eq!(PipelineExit::from_process_code(0), PipelineExit::Success);
        assert_eq!(PipelineExit::from_process_code(1), PipelineExit::Failure(1));
        assert_eq!(PipelineExit::from_process_code(255), PipelineExit::Failure(255));
        assert_eq!(PipelineExit::from_process_code(-1), PipelineExit::Failure(1));
        assert_eq!(PipelineExit::from_process_code(256), PipelineExit::Failure(1));
    }
}

#[cfg(test)]
#[path = "../tests/unit/ottava_reader_owner_chain.rs"]
mod ottava_reader_owner_chain_tests;
