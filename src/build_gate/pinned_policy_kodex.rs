use super::rust_source_scan_primitives::fnv1a64;

pub(super) struct PinnedPolicyKodexInputs<'a> {
    pub(super) scanner_text: &'a str,
    pub(super) baseline_text: &'a str,
    pub(super) feedback_gate_text: &'a str,
    pub(super) feedback_admission_text: &'a str,
    pub(super) kodex_capability_retirements_text: &'a str,
    pub(super) launcher_text: &'a str,
    pub(super) launcher_assistant_export_text: &'a str,
}

pub(super) struct PinnedPolicyFingerprints {
    pub(super) scanner: u64,
    pub(super) baseline: u64,
    pub(super) feedback_gate: u64,
    pub(super) feedback_admission: u64,
}

pub(super) fn validate_pinned_policy_kodex(
    inputs: PinnedPolicyKodexInputs<'_>,
) -> Result<PinnedPolicyFingerprints, String> {
    let PinnedPolicyKodexInputs {
        scanner_text,
        baseline_text,
        feedback_gate_text,
        feedback_admission_text,
        kodex_capability_retirements_text,
        launcher_text,
        launcher_assistant_export_text,
    } = inputs;
    // Whole-byte identity for these Kodex sources is already owned by
    // identity_gate_trust_anchor. This local gate keeps only the fingerprints
    // it actually exports to InventoryKodex plus its own semantic dependency checks.
    let scanner_fingerprint = fnv1a64(scanner_text.as_bytes());
    let baseline_fingerprint = fnv1a64(baseline_text.as_bytes());
    let feedback_gate_fingerprint = fnv1a64(feedback_gate_text.as_bytes());
    let feedback_admission_fingerprint = fnv1a64(feedback_admission_text.as_bytes());

    let retired_assistant_export_archive_retirement = [
        "retire=Sec",
        "urityNegativeCheck|src/bin/etuschlopf_launcher/assistant_export.rs|publish_assistant_export_archive#1|fnv64:3edf8bcc38f35327|reason:assistant_export_transfer_archive_surface_retired",
    ]
    .concat();
    if launcher_text.contains("mod neuro_evidence_export;")
        || launcher_text.contains("neuro_corpus_publish")
        || launcher_text.contains("publish_neuro_evidence_for_successful_")
        || launcher_assistant_export_text.contains("neuro_evidence_export")
        || launcher_assistant_export_text.contains("EtuSchlopfTransfer")
        || launcher_assistant_export_text.contains("ETUSCHLOPF_ASSISTANT_EXPORT_DIR")
        || launcher_assistant_export_text.contains("ASSISTANT_EXPORT_ARCHIVE_DEFAULT_DIR")
        || launcher_assistant_export_text.contains("ASSISTANT_EXPORT_ARCHIVE_DIR_ENV")
        || launcher_assistant_export_text.contains("assistant_export_archive_dir")
        || launcher_assistant_export_text.contains("publish_assistant_export_archive_best_effort")
        || launcher_assistant_export_text.contains("retired_assistant_export_archive_tests")
        || launcher_assistant_export_text.contains("assistant_export_archive_timestamp_token")
        || launcher_assistant_export_text.contains("assistant_export_archive_revision")
        || launcher_assistant_export_text.contains("assistant_export_archive_name")
        || launcher_assistant_export_text.contains("is_managed_assistant_export_archive_name")
        || launcher_assistant_export_text.contains("publish_assistant_export_archive")
        || !kodex_capability_retirements_text
            .contains(retired_assistant_export_archive_retirement.as_str())
        || launcher_text.contains("--neuro-corpus")
    {
        return Err(
            "ASSISTANT EXPORT TRUST-DOMAIN BOUNDARY REGRESSION: retired publication paths must stay absent and the archive retirement evidence must remain pinned."
                .to_string(),
        );
    }
    let renderer_binding_call =
        "bind_corpus_run_renderer_outcome(project_root, &launcher.version, state)?;";
    let all_run_diagnostic_call = "append_run_diagnostic(state, \"all_run\")?;";
    let final_report_rebind_call = "refresh_corpus_run_manifest_report_binding(";
    let renderer_binding_index = launcher_text.find(renderer_binding_call).ok_or_else(|| {
        "CORPUS REPORT FINALIZATION REGRESSION: renderer outcome binding call missing from --all launcher path."
            .to_string()
    })?;
    let all_run_diagnostic_index = launcher_text.find(all_run_diagnostic_call).ok_or_else(|| {
        "CORPUS REPORT FINALIZATION REGRESSION: all-run launcher diagnostic call missing."
            .to_string()
    })?;
    let final_report_rebind_index = launcher_text
        .find(final_report_rebind_call)
        .ok_or_else(|| {
            "CORPUS REPORT FINALIZATION REGRESSION: final corpus report rebind call missing."
                .to_string()
        })?;
    if !(renderer_binding_index < all_run_diagnostic_index
        && all_run_diagnostic_index < final_report_rebind_index
        && launcher_text.contains("program_result.exit_code == 0,")
        && launcher_text.contains("require_valid_manifest: bool")
        && launcher_text.contains("if require_valid_manifest && !validation.valid"))
    {
        return Err(
            "CORPUS REPORT FINALIZATION REGRESSION: renderer binding, launcher diagnostic and final report hash binding are not ordered or fail-closed as pinned."
                .to_string(),
        );
    }

    Ok(PinnedPolicyFingerprints {
        scanner: scanner_fingerprint,
        baseline: baseline_fingerprint,
        feedback_gate: feedback_gate_fingerprint,
        feedback_admission: feedback_admission_fingerprint,
    })
}
