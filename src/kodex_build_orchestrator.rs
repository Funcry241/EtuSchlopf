// Exact material identity continuation admission; runtime remains unchanged.
// r1265: coordinate launcher host build-script optimization; complete gates and target profiles unchanged.
// r396 Pin-Eigentuemer-Koordination: WarningDebt-Policy-Foundation erlaubt ausschliesslich die spaetere exakt deklarierte Root-Package-Transition warnings=deny + dead_code=deny -> warnings=warn; r396 selbst behaelt warnings=deny. Kodex-/Policy-/Correctness-Gates bleiben fail-closed; transaktionale Yellow-Quarantaene und Export-Projektion werden erst beim spaeteren Cutover aktiviert. Keine Musik-, Writer-, Repair- oder Recovery-Autoritaet.
// Pin coordination: r212 retires the final legacy FLP launcher hygiene/export classification after the proven WAV/MIDI cutover; no process, observation, recovery, exit or music authority changes.
// Pin coordination: r193 types launcher process/progress transport without changing process, observation, logging or exit authority.
// r119 pin coordination: installed build-owner rename validation resolves transaction backup root_files/Cargo.toml through the existing root-file base contract.
// Shared canonical hashing for the parent-bound read-only cursor transition.
#[path = "build_gate/sha256.rs"]
mod sha256;
#[path = "build_gate/rust_source_scan_primitives.rs"]
mod rust_source_scan_primitives;
#[allow(dead_code)]
#[path = "build_gate/identity_debt_scan.rs"]
mod identity_debt_scan;
#[allow(dead_code)]
#[path = "build_gate/productive_write_path_scan.rs"]
mod productive_write_path_scan;
#[path = "build_gate/destructive_population_freeze_gate.rs"]
mod destructive_population_freeze_gate;
#[path = "build_gate/managed_source_tree_definition.rs"]
mod managed_source_tree_definition;
#[allow(dead_code)]
#[path = "take_change_control.rs"]
mod take_change_control; // Byte-pinned kodex control shared with the bootstrap.
#[allow(dead_code)]
#[path = "build_gate/thirty_surface_batch_scan.rs"]
mod thirty_surface_batch_scan;
#[path = "build_gate/feedback_structuralization_kodex.rs"]
mod feedback_structuralization_kodex;
#[path = "build_gate/kodex_boundary_adversarial_kodex.rs"]
mod kodex_boundary_adversarial_kodex;
#[path = "build_gate/source_integrity_kodex.rs"]
mod source_integrity_kodex;
#[path = "build_gate/recovery_transaction_order_kodex.rs"]
mod recovery_transaction_order_kodex;

const CARGO_TARGET_CACHE_TAG_KODEX_CONTRACT: &str =
    "OwnedCargoTargetCacheTagV3:target|target\\bc|CACHEDIR.TAG|existing=untouched|validation=cargo";
#[path = "build_gate/pinned_policy_kodex.rs"]
mod pinned_policy_kodex;
#[path = "build_gate/inventory_kodex.rs"]
mod inventory_kodex;
#[path = "build_gate/kodex_build_context.rs"]
mod kodex_build_context;
#[path = "build_gate/destructive_carrier_effect_scan.rs"]
mod destructive_carrier_effect_scan; // r1182 read-only effect inventory projection.

// Build-owner path changes are accepted only by the closed byte-identical Cargo build-owner rename contract.
// Rename-reference validation permits pre-existing target-path literals but no non-path text delta.
// Pin-synchronization contract changes coordinate this build owner with the trust anchor before any rename.
// Final rename-reference synchronization is limited to the closed ownership-pin and basename dependencies.
// Cargo package.build rename admission is closed by the exact take-control build-owner contract.
// Build-owner rename capability closure preserves byte-identical writer-call edges only as exact old/new owner pairs.
// Refactor owner relocation admission is limited to byte-identical non-kodex Rust files with one preserved explicit #[path] module identity.
// Exact RefactorOnly writer-function symbol renames are admitted only by a closed one-to-one signature/body/reachability identity proof; changed bodies remain blocked.

use std::{collections::BTreeMap, env, fs, path::Path};

fn main() {
    if let Err(error) = run() {
        panic!("EtuSchlopf architecture build gate failed: {error}");
    }
}


#[derive(Debug, Clone)]
struct BaselineRow {
    owner: String,
    decision: String,
}

fn parse_feedback_observable_sink_allowlist(
    path: &Path,
    text: &str,
) -> Result<BTreeMap<String, String>, String> {
    let mut lines = text.lines();
    if lines.next() != Some("# EtuSchlopf feedback observable sink allowlist v1")
        || lines.next() != Some("path\trole")
    {
        return Err(format!(
            "FEEDBACK OBSERVABLE SINK ALLOWLIST SCHEMA REGRESSION: {} has no exact v1 header.",
            path.display()
        ));
    }

    let mut rows = BTreeMap::new();
    for (line_index, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let Some((sink_path, role)) = line.split_once('\t') else {
            return Err(format!(
                "FEEDBACK OBSERVABLE SINK ALLOWLIST PARSE ERROR: {} line {} has no tab separator.",
                path.display(),
                line_index + 3
            ));
        };
        if sink_path.is_empty()
            || role.is_empty()
            || sink_path.contains('\\')
            || sink_path.starts_with('/')
            || sink_path.contains("..")
        {
            return Err(format!(
                "FEEDBACK OBSERVABLE SINK ALLOWLIST PATH ERROR: {} line {} is not a normalized closed path/role row.",
                path.display(),
                line_index + 3
            ));
        }
        if rows.insert(sink_path.to_string(), role.to_string()).is_some() {
            return Err(format!(
                "FEEDBACK OBSERVABLE SINK ALLOWLIST DUPLICATE: {} contains path {sink_path:?} more than once.",
                path.display()
            ));
        }
    }
    Ok(rows)
}

fn parse_kodex_boundary_adversarial_matrix(
    path: &Path,
    text: &str,
) -> Result<BTreeMap<String, (String, String)>, String> {
    let mut lines = text.lines();
    if lines.next() != Some("# EtuSchlopf kodex boundary adversarial matrix v2")
        || lines.next() != Some("attack_id\tdefense\texpected")
    {
        return Err(format!(
            "KODEX BOUNDARY ADVERSARIAL MATRIX SCHEMA REGRESSION: {} has no exact v2 header.",
            path.display()
        ));
    }
    let mut rows = BTreeMap::new();
    for (line_index, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let mut fields = line.split('\t');
        let attack = fields.next().unwrap_or_default();
        let defense = fields.next().unwrap_or_default();
        let expected = fields.next().unwrap_or_default();
        if attack.is_empty()
            || defense.is_empty()
            || expected != "blocked"
            || fields.next().is_some()
            || !attack
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte == b'_')
            || !defense
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte == b'_')
        {
            return Err(format!(
                "KODEX BOUNDARY ADVERSARIAL MATRIX ROW ERROR: {} line {} is not a normalized closed attack row.",
                path.display(),
                line_index + 3
            ));
        }
        if rows
            .insert(
                attack.to_string(),
                (defense.to_string(), expected.to_string()),
            )
            .is_some()
        {
            return Err(format!(
                "KODEX BOUNDARY ADVERSARIAL MATRIX DUPLICATE: {} contains attack {attack:?} more than once.",
                path.display()
            ));
        }
    }
    Ok(rows)
}

fn read_baseline(path: &Path) -> Result<BTreeMap<String, BaselineRow>, String> {
    let text = fs::read_to_string(path).map_err(|error| error.to_string())?;
    let mut rows = BTreeMap::new();
    for (line_index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let columns: Vec<&str> = line.split('\t').collect();
        if columns.len() != 3 {
            return Err(format!(
                "{}:{} expected 3 tab-separated columns: key, owner, decision",
                path.display(),
                line_index + 1
            ));
        }
        let key = columns[0].trim().to_string();
        if key.is_empty() {
            return Err(format!("{}:{} empty key", path.display(), line_index + 1));
        }
        let row = BaselineRow {
            owner: columns[1].trim().to_string(),
            decision: columns[2].trim().to_string(),
        };
        if rows.insert(key.clone(), row).is_some() {
            return Err(format!(
                "{}:{} duplicate key {key}",
                path.display(),
                line_index + 1
            ));
        }
    }
    Ok(rows)
}


fn run() -> Result<(), String> {
    managed_source_tree_definition::validate_root_project_file_roles()?;
    println!("cargo:rerun-if-env-changed=ETUSCHLOPF_TAKE_FROM");
    println!("cargo:rerun-if-env-changed=ETUSCHLOPF_TAKE_CHANGE_CLASS");
    println!("cargo:rerun-if-env-changed=ETUSCHLOPF_LOW_RAM");
    println!("cargo:rerun-if-env-changed=CARGO_ENCODED_RUSTFLAGS");
    println!(
        "cargo:rerun-if-changed=src/build_gate/dead_code_suppression_debt_ceiling.tsv"
    );

    let manifest_dir = kodex_build_context::manifest_dir()?;
    let validated_ssc = std::thread::scope(|scope| {
        let validate_music_identity = || {
            take_change_control::validate_productive_music_identity_provenance_tree(&manifest_dir)
        };
        let music_identity_worker = if env::var("ETUSCHLOPF_LOW_RAM").as_deref() == Ok("1") {
            None
        } else {
            std::thread::Builder::new()
                .spawn_scoped(scope, validate_music_identity)
                .ok()
        };

        let initial_checks = (|| {
            let validated_ssc =
                take_change_control::ssc_evidence_proof_shadow_permit_kodex::validate_current_tree(
                    &manifest_dir,
                )?;
            let dead_code_suppression_count =
                take_change_control::validate_dead_code_detection_integrity_installed(&manifest_dir)?;
            println!(
                "cargo:rustc-env=ETUSCHLOPF_DEAD_CODE_SUPPRESSION_DEBT_CURRENT={dead_code_suppression_count}"
            );
            println!("cargo:rustc-env=ETUSCHLOPF_DEAD_CODE_DETECTION_INTEGRITY_GREEN=1");
            println!("cargo:rustc-env=ETUSCHLOPF_WARNING_FREE_FOUNDATION_GREEN=1");
            println!("cargo:rustc-env=ETUSCHLOPF_WARNING_DEBT_POLICY_FOUNDATION_GREEN=1");
            Ok::<_, String>(validated_ssc)
        })();

        // Keep the original diagnostic order even if the worker finishes first.
        let music_identity = music_identity_worker.map(|worker| worker.join());
        let validated_ssc = initial_checks?;
        match music_identity {
            Some(result) => result.unwrap_or_else(|panic| std::panic::resume_unwind(panic))?,
            None => validate_music_identity()?,
        }
        Ok::<_, String>(validated_ssc)
    })?;
    println!("cargo:rustc-env=ETUSCHLOPF_PRODUCTIVE_MUSIC_IDENTITY_PROVENANCE_FIREWALL_GREEN=1");

    let context = kodex_build_context::KodexBuildContext::load(manifest_dir)?;

    let pinned_policy =
        pinned_policy_kodex::validate_pinned_policy_kodex(
            pinned_policy_kodex::PinnedPolicyKodexInputs {
                scanner_text: &context.scanner_text,
                baseline_text: &context.baseline_text,
                feedback_gate_text: &context.feedback_gate_text,
                feedback_admission_text: &context.feedback_admission_text,
                kodex_capability_retirements_text:
                    &context.kodex_capability_retirements_text,
                launcher_text: &context.launcher_text,
                launcher_assistant_export_text: &context.launcher_assistant_export_text,
            },
        )?;

    source_integrity_kodex::validate_source_integrity_kodex(
        source_integrity_kodex::SourceIntegrityInputs {
            scanner_text: &context.scanner_text,
            productive_write_path_scanner_text: &context.productive_write_path_scanner_text,
            semantic_capability_text: &context.semantic_capability_text,
            take_change_control_text: &context.take_change_control_text,
            identity_debt_inventory_text: &context.identity_debt_inventory_text,
            productive_write_path_inventory_text: &context.productive_write_path_inventory_text,
            global_identity_debt_inventory_test_text:
                &context.global_identity_debt_inventory_test_text,
            take_bootstrap_text: &context.take_bootstrap_text,
            rust_source_scan_primitives_text: &context.rust_source_scan_primitives_text,
            rust_source_fact_primitives_text: &context.rust_source_fact_primitives_text,
            rust_source_scan_primitives_contract_text:
                &context.rust_source_scan_primitives_contract_text,
            identity_gate_trust_anchor_text: &context.identity_gate_trust_anchor_text,
            launcher_text: &context.launcher_text,
            kodex_gate_core_ownership_text: &context.kodex_gate_core_ownership_text,
            multi_revision_evasion_text: &context.multi_revision_evasion_text,
            shared_sha256_text: &context.shared_sha256_text,
            public_artifact_recovery_text: &context.public_artifact_recovery_text,
        },
    )?;

    recovery_transaction_order_kodex::validate_recovery_transaction_order_kodex(
        recovery_transaction_order_kodex::RecoveryTransactionOrderInputs {
            public_artifact_recovery_text: &context.public_artifact_recovery_text,
            formal_green_contract_text: &context.formal_green_contract_text,
            run_cmd_text: &context.run_cmd_text,
            take_bootstrap_text: &context.take_bootstrap_text,
            take_change_control_text: &context.take_change_control_text,
            semantic_capability_text: &context.semantic_capability_text,
            launcher_text: &context.launcher_text,
            launcher_build_control_text: &context.launcher_build_control_text,
            launcher_assistant_export_text: &context.launcher_assistant_export_text,
            cargo_target_cache_tag_kodex_contract: CARGO_TARGET_CACHE_TAG_KODEX_CONTRACT,
        },
    )?;

    let cargo_version =
        kodex_build_context::read_cargo_version_for_gate(&context.manifest_dir.join("Cargo.toml"))?;
    let take_from_env = env::var("ETUSCHLOPF_TAKE_FROM").ok();
    let take_summary = take_change_control::validate_installed_manifest(
        &context.manifest_dir,
        &cargo_version,
        take_from_env.as_deref(),
    )?;
    if let Ok(runtime_class) = env::var("ETUSCHLOPF_TAKE_CHANGE_CLASS")
        && runtime_class != take_summary.change_class.as_str()
    {
        return Err(format!(
            "TAKE CHANGE CLASS ENV MISMATCH: bootstrap={runtime_class}, installed={}",
            take_summary.change_class.as_str()
        ));
    }
    println!(
        "cargo:rustc-env=ETUSCHLOPF_TAKE_CHANGE_CLASS={}",
        take_summary.change_class.as_str()
    );
    println!(
        "cargo:rustc-env=ETUSCHLOPF_TAKE_CHANGE_FROM={}",
        take_summary.from_version
    );
    println!(
        "cargo:rustc-env=ETUSCHLOPF_TAKE_CHANGE_TO={}",
        take_summary.to_version
    );
    println!(
        "cargo:rustc-env=ETUSCHLOPF_TAKE_DECLARED_CHANGES={}",
        take_summary.declared_change_count
    );
    println!(
        "cargo:rustc-env=ETUSCHLOPF_TAKE_KODEX_CHANGES={}",
        take_summary.kodex_change_count
    );
    println!(
        "cargo:rustc-env=ETUSCHLOPF_TAKE_AUDIT_CHANGES={}",
        take_summary.audit_change_count
    );
    println!(
        "cargo:rustc-env=ETUSCHLOPF_TAKE_MUSIC_SENSITIVE_CHANGES={}",
        take_summary.music_sensitive_change_count
    );
    println!(
        "cargo:rustc-env=ETUSCHLOPF_TAKE_SEMANTIC_ADDED={}",
        take_summary.semantic_added_count
    );
    println!(
        "cargo:rustc-env=ETUSCHLOPF_TAKE_SEMANTIC_MODIFIED={}",
        take_summary.semantic_modified_count
    );
    println!(
        "cargo:rustc-env=ETUSCHLOPF_TAKE_SEMANTIC_REMOVED={}",
        take_summary.semantic_removed_count
    );
    println!(
        "cargo:rustc-env=ETUSCHLOPF_TAKE_SEMANTIC_KODEX={}",
        take_summary.semantic_kodex_count
    );
    println!(
        "cargo:rustc-env=ETUSCHLOPF_TAKE_SEMANTIC_AUDIT={}",
        take_summary.semantic_audit_count
    );
    println!(
        "cargo:rustc-env=ETUSCHLOPF_TAKE_SEMANTIC_MUSIC={}",
        take_summary.semantic_music_count
    );
    println!(
        "cargo:rustc-env=ETUSCHLOPF_TAKE_SEMANTIC_WRITER_FAMILY={}",
        take_summary.semantic_writer_family_count
    );
    println!(
        "cargo:rustc-env=ETUSCHLOPF_TAKE_SEMANTIC_CALIBRATION={}",
        take_summary.semantic_calibration_count
    );
    println!(
        "cargo:rustc-env=ETUSCHLOPF_TAKE_SEMANTIC_UNKNOWN={}",
        take_summary.semantic_unknown_count
    );

    let observed_sink_paths =
        feedback_structuralization_kodex::validate_feedback_structuralization_boundary(
            &context.source_root,
            &context.feedback_gate_path,
            &context.feedback_gate_text,
            &context.feedback_admission_path,
            &context.feedback_admission_text,
            &context.feedback_observable_sink_allowlist_path,
            &context.feedback_observable_sink_allowlist_text,
        )?;

    let adversarial_blocked =
        kodex_boundary_adversarial_kodex::validate_kodex_boundary_adversarial_completion(
            kodex_boundary_adversarial_kodex::KodexBoundaryAdversarialInputs {
                observed_sink_paths: &observed_sink_paths,
                source_root: &context.source_root,
                kodex_gate_core_source_root: &context.kodex_gate_core_source_root,
                feedback_gate_text: &context.feedback_gate_text,
                feedback_transport_text: &context.feedback_transport_text,
                feedback_observable_sink_allowlist_path:
                    &context.feedback_observable_sink_allowlist_path,
                feedback_observable_sink_allowlist_text:
                    &context.feedback_observable_sink_allowlist_text,
                semantic_capability_text: &context.semantic_capability_text,
                take_change_control_text: &context.take_change_control_text,
                take_bootstrap_text: &context.take_bootstrap_text,
                identity_gate_trust_anchor_text: &context.identity_gate_trust_anchor_text,
                matrix_path: &context.kodex_boundary_adversarial_matrix_path,
                matrix_text: &context.kodex_boundary_adversarial_matrix_text,
            },
        )?;
    println!(
        "cargo:rustc-env=ETUSCHLOPF_KODEX_ADVERSARIAL_TOTAL={adversarial_blocked}"
    );
    println!(
        "cargo:rustc-env=ETUSCHLOPF_KODEX_ADVERSARIAL_BLOCKED={adversarial_blocked}"
    );
    println!("cargo:rustc-env=ETUSCHLOPF_KODEX_FREEZE_READY=1");

    inventory_kodex::validate_and_emit_inventory_kodex(
        inventory_kodex::InventoryKodexInputs {
            validated_ssc: &validated_ssc,
            manifest_dir: &context.manifest_dir,
            source_root: &context.source_root,
            kodex_gate_core_source_root: &context.kodex_gate_core_source_root,
            baseline_path: &context.baseline_path,
            write_bypass_baseline_path: &context.write_bypass_baseline_path,
            thirty_surface_batch_manifest_path: &context.thirty_surface_batch_manifest_path,
            scanner_fingerprint: pinned_policy.scanner,
            baseline_fingerprint: pinned_policy.baseline,
            feedback_gate_fingerprint: pinned_policy.feedback_gate,
            feedback_admission_fingerprint: pinned_policy.feedback_admission,
        },
    )?;

    let effect_inventory = destructive_carrier_effect_scan::observe_effect_inventory_roots(
        &context.manifest_dir,
        &[&context.source_root],
    )
    .map_err(|error| format!("DESTRUCTIVE CARRIER EFFECT INVENTORY SCAN FAILED: {error}"))?;
    let effect_out_dir = std::path::PathBuf::from(env::var("OUT_DIR").map_err(|error| error.to_string())?);
    let effect_generated_path = effect_out_dir.join("destructive_carrier_effect_inventory_generated.rs");
    fs::write(
        &effect_generated_path,
        destructive_carrier_effect_scan::effect_inventory_generated_source(&effect_inventory),
    )
    .map_err(|error| error.to_string())?;
    println!(
        "cargo:rustc-env=ETUSCHLOPF_DESTRUCTIVE_CARRIER_EFFECT_INVENTORY_RS={}",
        effect_generated_path.display()
    );

    Ok(())
}
