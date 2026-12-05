//! Audit-only execution and readback for one qualified external WAV pitch/event sensor candidate.
//!
//! The candidate owns evidence only. Basic Pitch ONNX is executed by a dedicated Rust audit
//! crate. No Python runtime, MIDI transport, CanonicalSourceEvents, staff/hand, phrase, writer
//! or productive source authority is introduced here.

#[cfg(any(windows, test))]
use std::collections::BTreeMap;
#[cfg(any(windows, test))]
use std::fs;
#[cfg(any(windows, test))]
use std::path::{Path, PathBuf};
#[cfg(windows)]
use std::process::Command;
#[cfg(windows)]
use std::time::Instant;

const CONTRACT_SCHEMA: &str = "wav_pitch_sensor_qualification_v1";
const SENSOR_IDENTITY: &str = "SpotifyBasicPitchOnnxRust";
const SENSOR_VERSION: &str = "ICASSP2022-ONNX";
#[cfg(any(windows, test))]
const TOOL_SOURCE_RELATIVE: &str = "tools/wav_pitch_external_sensor_audit";
#[cfg(any(windows, test))]
const TOOL_PACKAGE_FILES: &[&str] = &["Cargo.toml", "BASIC_PITCH_NOTICE.md", "src/main.rs"];
#[cfg(any(windows, test))]
const TOOL_SHARED_FILES: &[(&str, &str)] = &[
    ("src/midi.rs", "src/shared_midi.rs"),
    ("src/source_event.rs", "src/shared_source_event.rs"),
    ("src/source_time.rs", "src/source_time.rs"),
    ("src/notation_time.rs", "src/notation_time.rs"),
    ("src/inferred_performance_timing.rs", "src/inferred_performance_timing.rs"),
    ("src/free_performance_timing.rs", "src/free_performance_timing.rs"),
];
#[cfg(windows)]
const TOOL_TARGET_SOURCE_RELATIVE: &str =
    "target/wav_pitch_external_sensor_audit/rust_tool_src";
#[cfg(windows)]
const TOOL_CARGO_TARGET_RELATIVE: &str = "target/wav_pitch_external_sensor_audit/cargo_target";
#[cfg(windows)]
const TOOL_RUNTIME_RELATIVE: &str = "target/wav_pitch_external_sensor_audit/runtime";
#[cfg(windows)]
const LATEST_KV_RELATIVE: &str = "target/wav_pitch_external_sensor_audit/latest_audit_kv.txt";
#[cfg(windows)]
const AUDIT_ROOT_RELATIVE: &str = "target/wav_pitch_external_sensor_audit";
#[cfg(windows)]
const SENSOR_BUILD_RECEIPT: &str = "SENSOR_BUILD_IDENTITY_V1.txt";
#[cfg(windows)]
const SENSOR_EXE_RELATIVE: &str =
    "target/wav_pitch_external_sensor_audit/cargo_target/release/etuschlopf_wav_pitch_external_sensor_audit.exe";
#[cfg(any(windows, test))]
const MODEL_RELATIVE: &str =
    "target/wav_pitch_external_sensor_audit/runtime/model/basic_pitch_icassp2022_nmp.onnx";
#[cfg(any(windows, test))]
const PIECE_CACHE_IDENTITY_FILE: &str = "EVIDENCE_REUSE_IDENTITY_V1.txt";
#[cfg(any(windows, test))]
const PIECE_CACHE_SCHEMA: &str = "wav_pitch_external_sensor_evidence_reuse_v1";

#[derive(Debug, Clone)]
pub(crate) struct WavPitchExternalSensorBenchmarkAudit {
    pub(crate) observed: bool,
    pub(crate) frozen_projection: Option<String>,
    pub(crate) reason: String,
    pub(crate) contract_schema: String,
    pub(crate) authority: String,
    pub(crate) sensor_identity: String,
    pub(crate) sensor_version: String,
    pub(crate) package_fingerprint_sha256: String,
    pub(crate) model_fingerprint_sha256: String,
    pub(crate) feature_schema: String,
    pub(crate) source_wav_sha256: String,
    pub(crate) source_midi_sha256: String,
    pub(crate) executable_sha256: String,
    pub(crate) freeze_sha256: String,
    pub(crate) sensor_events: usize,
    pub(crate) oracle_events: usize,
    pub(crate) precision_80_permille: u64,
    pub(crate) recall_80_permille: u64,
    pub(crate) f1_80_permille: u64,
    pub(crate) chord_tone_recall_80_permille: u64,
    pub(crate) rearticulation_both_80_permille: u64,
    pub(crate) multiplicity_recall_80_permille: u64,
    pub(crate) bass_recall_80_permille: u64,
    pub(crate) high_recall_80_permille: u64,
    pub(crate) false_sensor_events_80: usize,
    pub(crate) harmonic_explainable_false_80: usize,
    pub(crate) deterministic_repeat: String,
    pub(crate) windows_offline_runtime: String,
    pub(crate) setup_network_used: String,
    pub(crate) original_frame_mapping: String,
    pub(crate) midi_authority: String,
    pub(crate) canonical_source_event_promotion: String,
}

pub(crate) fn build_for_report(
    wav: &super::ReportWav<'_>,
) -> Option<WavPitchExternalSensorBenchmarkAudit> {
    let title = wav.title?.trim();
    let wav_path = wav.wav_path?;
    if title.is_empty() || !wav_path.is_file() {
        return None;
    }

    #[cfg(not(windows))]
    {
        Some(not_observed("windows_runtime_required"))
    }

    #[cfg(windows)]
    {
        let benchmark_started = Instant::now();
        let current = std::env::current_dir().ok()?;
        if Path::new(title).file_name() != Some(std::ffi::OsStr::new(title)) {
            return Some(not_observed("sensor_project_label_invalid"));
        }
        let source_wav = match fs::canonicalize(wav_path) {
            Ok(path) => path,
            Err(_) => return Some(not_observed("wav_file_unreadable")),
        };
        let source_midi = match wav.midi_path.and_then(|path| fs::canonicalize(path).ok()) {
            Some(path) => path,
            None => return Some(not_observed("midi_file_unreadable")),
        };
        // The benchmark is rendered while the current result report is still being built.
        // Therefore it must not depend on <title>.result.txt. Reuse the already-qualified
        // WAV-only timing owner in memory. No FLP bytes are opened in this owner.
        let captured = match wav.captured() {
            Ok(captured) => captured,
            Err(reason) => return Some(not_observed(reason)),
        };
        let timing = match wav.pitch_timing() {
            Ok(timing) => timing,
            Err(reason) => return Some(not_observed(reason)),
        };
        let expected_midi_sha256 = match file_sha256(&source_midi) {
            Ok(sha) => sha,
            Err(reason) => return Some(not_observed(reason)),
        };
        let tool_source = current.join(TOOL_SOURCE_RELATIVE);
        if !tool_source.join("Cargo.toml").is_file()
            || !tool_source.join("src/main.rs").is_file()
        {
            return Some(not_observed("rust_onnx_benchmark_source_missing"));
        }

        let target_source = current.join(TOOL_TARGET_SOURCE_RELATIVE);
        let cargo_target = current.join(TOOL_CARGO_TARGET_RELATIVE);
        let runtime = current.join(TOOL_RUNTIME_RELATIVE);
        let audit_root = current.join(AUDIT_ROOT_RELATIVE);
        let piece_output = audit_root.join("pieces").join(title);
        let legacy_venv = runtime.join("venv");
        let legacy_python = audit_root.join("python");
        for directory in [
            &audit_root, &target_source, &cargo_target, &runtime, &piece_output,
            &legacy_venv, &legacy_python,
        ] {
            match fs::canonicalize(directory) {
                Ok(path) if source_wav.starts_with(&path) || source_midi.starts_with(&path) => {
                    return Some(not_observed("sensor_workspace_contains_bound_input"));
                }
                Ok(_) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return Some(not_observed("rust_onnx_target_boundary_unavailable")),
            }
        }
        if fs::create_dir_all(&target_source).is_err()
            || fs::create_dir_all(&cargo_target).is_err()
            || fs::create_dir_all(&runtime).is_err()
        {
            return Some(not_observed("rust_onnx_target_boundary_unavailable"));
        }
        // Build, evidence cache and latest_audit_kv share this workspace across batch workers.
        let Ok(workspace_lock) = fs::OpenOptions::new().read(true).write(true)
            .create(true).truncate(false).open(audit_root.join("sensor_workspace.lock")) else {
            return Some(not_observed("rust_onnx_sensor_workspace_lock_failed"));
        };
        if workspace_lock.lock().is_err() {
            return Some(not_observed("rust_onnx_sensor_workspace_lock_failed"));
        }

        // Retire any earlier Python-sidecar runtime from r157-r161. target/ is explicitly
        // derived state, so this does not mutate the managed source tree.
        let _ = fs::remove_dir_all(legacy_venv);
        let _ = fs::remove_dir_all(legacy_python);

        let executable = current.join(SENSOR_EXE_RELATIVE);
        let (executable_sha256, cargo_bootstrap_mode) = match ensure_sensor_executable(
            &current, &target_source, &executable, &audit_root.join(SENSOR_BUILD_RECEIPT),
            || build_rust_audit_tool(&target_source, &cargo_target),
        ) {
            Ok(result) => result,
            Err(reason) => return Some(not_observed(reason)),
        };
        let provenance = SensorInputProvenance {
            title,
            quarter_frames: timing.quarter_frames,
            wav_sha256: &captured.sha256,
            midi_sha256: &expected_midi_sha256,
            executable_sha256: &executable_sha256,
        };

        if fs::create_dir_all(&piece_output).is_err() {
            return Some(not_observed("rust_onnx_piece_output_unavailable"));
        }
        let latest = current.join(LATEST_KV_RELATIVE);
        let _ = fs::remove_file(&latest);
        let evidence_started = Instant::now();

        if let Some(audit) = try_reuse_piece_evidence(&current, &piece_output, &latest, &provenance) {
            eprintln!(
                "ETUSCHLOPF: EvidenceRuntimeReuse: sensor=BasicPitch cache=hit cache_phase_ms={} total_benchmark_ms={}",
                evidence_started.elapsed().as_millis(),
                benchmark_started.elapsed().as_millis()
            );
            return Some(audit);
        }

        let _ = fs::remove_dir_all(&piece_output);
        if fs::create_dir_all(&piece_output).is_err() {
            return Some(not_observed("rust_onnx_piece_output_unavailable"));
        }
        let status = Command::new(&executable)
            .arg("--root")
            .arg(&current)
            .arg("--project")
            .arg(title)
            .arg("--source-wav")
            .arg(&source_wav)
            .arg("--source-midi")
            .arg(&source_midi)
            .arg("--output")
            .arg(&piece_output)
            .arg("--runtime")
            .arg(&runtime)
            .arg("--quarter-frames")
            .arg(provenance.quarter_frames.to_string())
            .arg("--expected-wav-sha256")
            .arg(provenance.wav_sha256)
            .arg("--expected-midi-sha256")
            .arg(provenance.midi_sha256)
            .arg("--cargo-bootstrap-mode")
            .arg(cargo_bootstrap_mode)
            .status();
        let Ok(status) = status else {
            return Some(not_observed("rust_onnx_sensor_process_start_failed"));
        };
        if !status.success() {
            return Some(not_observed("rust_onnx_sensor_benchmark_process_failed"));
        }
        let audit = read_fresh_piece_evidence(&current, &piece_output, &provenance);
        eprintln!(
            "ETUSCHLOPF: EvidenceRuntimeReuse: sensor=BasicPitch cache=miss cache_phase_ms={} total_benchmark_ms={}",
            evidence_started.elapsed().as_millis(),
            benchmark_started.elapsed().as_millis()
        );
        Some(audit)
    }
}

pub(crate) fn runtime_present_for_current_project() -> bool {
    #[cfg(not(windows))]
    {
        false
    }
    #[cfg(windows)]
    {
        let Ok(current) = std::env::current_dir() else {
            return false;
        };
        current.join(SENSOR_EXE_RELATIVE).is_file() && current.join(MODEL_RELATIVE).is_file()
    }
}

#[cfg(any(windows, test))]
fn current_sensor_package_fingerprint(root: &Path) -> Result<String, &'static str> {
    sensor_package_fingerprint(sensor_package_files(root).map(|(name, source, _)| (name, source)))
}

#[cfg(any(windows, test))]
fn sensor_package_files(root: &Path) -> impl Iterator<Item = (&'static str, PathBuf, &'static str)> {
    let package_root = root.join(TOOL_SOURCE_RELATIVE);
    TOOL_PACKAGE_FILES.iter().copied()
        .map(move |name| (name, package_root.join(name), name))
        .chain(TOOL_SHARED_FILES.iter().map(|&(name, staged)| (name, root.join(name), staged)))
}

#[cfg(any(windows, test))]
fn sensor_package_fingerprint(files: impl Iterator<Item = (&'static str, PathBuf)>) -> Result<String, &'static str> {
    let mut bytes = Vec::<u8>::new();
    for (name, path) in files {
        let source = fs::read(path).map_err(|_| "sensor_package_source_unreadable")?;
        bytes.extend_from_slice(name.as_bytes());
        bytes.push(0);
        bytes.extend_from_slice(&source);
        bytes.push(0);
    }
    Ok(crate::sha256::hex(&bytes))
}

#[cfg(any(windows, test))]
fn file_sha256(path: &Path) -> Result<String, &'static str> {
    fs::read(path)
        .map(|bytes| crate::sha256::hex(&bytes))
        .map_err(|_| "cache_identity_input_unreadable")
}

#[cfg(any(windows, test))]
#[derive(Clone, Copy)]
struct SensorInputProvenance<'a> {
    title: &'a str,
    quarter_frames: u64,
    wav_sha256: &'a str,
    midi_sha256: &'a str,
    executable_sha256: &'a str,
}

#[cfg(any(windows, test))]
fn read_fresh_piece_evidence(
    root: &Path,
    piece_output: &Path,
    provenance: &SensorInputProvenance<'_>,
) -> WavPitchExternalSensorBenchmarkAudit {
    let Ok(text) = fs::read_to_string(piece_output.join("audit_kv.txt")) else {
        return not_observed("benchmark_readback_missing");
    };
    let values = parse_kv(&text);
    let mut audit = audit_from_values(&values);
    if !audit.observed {
        return audit;
    }
    if !matches_report(&values, provenance) {
        return not_observed("benchmark_provenance_mismatch");
    }
    let identity = match piece_cache_identity(root, provenance, &audit) {
        Ok(identity) => identity,
        Err(reason) => return not_observed(reason),
    };
    audit.executable_sha256 = provenance.executable_sha256.to_string();
    audit.frozen_projection = read_bound_projection(piece_output, &values);
    if audit.frozen_projection.is_some() {
        let _ = write_piece_cache_identity(piece_output, &identity);
    }
    audit
}

#[cfg(any(windows, test))]
fn try_reuse_piece_evidence(
    root: &Path,
    piece_output: &Path,
    latest: &Path,
    provenance: &SensorInputProvenance<'_>,
) -> Option<WavPitchExternalSensorBenchmarkAudit> {
    let identity_path = piece_output.join(PIECE_CACHE_IDENTITY_FILE);
    let audit_path = piece_output.join("audit_kv.txt");
    let identity_text = fs::read_to_string(&identity_path).ok()?;
    let identity = parse_kv(&identity_text);
    if identity.get("schema").map(String::as_str) != Some(PIECE_CACHE_SCHEMA)
        || identity.get("project").map(String::as_str) != Some(provenance.title)
        || identity.get("source_wav_sha256").map(String::as_str) != Some(provenance.wav_sha256)
        || identity.get("source_midi_sha256").map(String::as_str) != Some(provenance.midi_sha256)
        || identity.get("executable_sha256").map(String::as_str) != Some(provenance.executable_sha256)
        || get_u64(&identity, "quarter_frames") != provenance.quarter_frames
    {
        return None;
    }

    let current_package_sha256 = current_sensor_package_fingerprint(root).ok()?;
    if identity
        .get("package_fingerprint_sha256")
        .map(String::as_str)
        != Some(current_package_sha256.as_str())
    {
        return None;
    }
    let model_path = root.join(MODEL_RELATIVE);
    let current_model_sha256 = file_sha256(&model_path).ok()?;
    if identity.get("model_fingerprint_sha256").map(String::as_str)
        != Some(current_model_sha256.as_str())
    {
        return None;
    }

    let audit_text = fs::read_to_string(&audit_path).ok()?;
    let audit = parse_kv(&audit_text);
    for key in [
        "package_fingerprint_sha256",
        "model_fingerprint_sha256",
        "feature_schema",
        "source_wav_sha256",
        "source_midi_sha256",
        "freeze_sha256",
        "sensor_version",
    ] {
        if identity.get(key) != audit.get(key) {
            return None;
        }
    }
    let mut result = audit_from_values(&audit);
    if !result.observed || !matches_report(&audit, provenance) {
        return None;
    }
    result.executable_sha256 = provenance.executable_sha256.to_string();
    result.frozen_projection = Some(read_bound_projection(
        piece_output, &audit,
    )?);
    fs::write(latest, audit_text.as_bytes()).ok()?;
    Some(result)
}

#[cfg(any(windows, test))]
fn matches_report(
    audit: &BTreeMap<String, String>,
    provenance: &SensorInputProvenance<'_>,
) -> bool {
    audit.get("project").is_some_and(|project| project == provenance.title)
        && audit.get("audio_pulse_quarter_frames").and_then(|frames| frames.parse().ok())
            == Some(provenance.quarter_frames)
        && audit.get("source_wav_sha256").is_some_and(|sha| sha == provenance.wav_sha256)
        && audit.get("source_midi_sha256").is_some_and(|sha| sha == provenance.midi_sha256)
}

#[cfg(any(windows, test))]
fn read_bound_projection(
    piece_output: &Path,
    audit: &BTreeMap<String, String>,
) -> Option<String> {
    let manifest = fs::read_to_string(piece_output.join("sensor_freeze_manifest.txt")).ok()?;
    let fingerprint = crate::sha256::hex(manifest.as_bytes());
    let marker = fs::read_to_string(piece_output.join("SENSOR_OUTPUT_FROZEN.sha256")).ok()?;
    if audit.get("freeze_sha256")? != &fingerprint || marker.trim() != fingerprint {
        return None;
    }
    let freeze = parse_kv(&manifest);
    for key in [
        "contract_schema", "sensor_identity", "sensor_version", "package_fingerprint_sha256",
        "model_fingerprint_sha256", "feature_schema", "source_wav_sha256",
    ] {
        if audit.get(key)? != freeze.get(key)? {
            return None;
        }
    }
    // Hash and return the same bytes; the report never reopens this path.
    let projection = fs::read_to_string(piece_output.join("sensor_events.frozen.txt")).ok()?;
    (freeze.get("frozen_event_projection_sha256")? == &crate::sha256::hex(projection.as_bytes()))
        .then_some(projection)
}

#[cfg(any(windows, test))]
fn piece_cache_identity(
    root: &Path,
    provenance: &SensorInputProvenance<'_>,
    audit: &WavPitchExternalSensorBenchmarkAudit,
) -> Result<String, &'static str> {
    let current_package_sha256 = current_sensor_package_fingerprint(root)?;
    if current_package_sha256 != audit.package_fingerprint_sha256 {
        return Err("cache_package_identity_mismatch");
    }
    let current_model_sha256 = file_sha256(&root.join(MODEL_RELATIVE))?;
    if current_model_sha256 != audit.model_fingerprint_sha256 {
        return Err("cache_model_identity_mismatch");
    }
    let text = format!(
        concat!(
            "schema={}\n",
            "project={}\n",
            "source_wav_sha256={}\n",
            "source_midi_sha256={}\n",
            "executable_sha256={}\n",
            "quarter_frames={}\n",
            "package_fingerprint_sha256={}\n",
            "model_fingerprint_sha256={}\n",
            "feature_schema={}\n",
            "sensor_version={}\n",
            "freeze_sha256={}\n"
        ),
        PIECE_CACHE_SCHEMA,
        provenance.title,
        provenance.wav_sha256,
        provenance.midi_sha256,
        provenance.executable_sha256,
        provenance.quarter_frames,
        audit.package_fingerprint_sha256,
        audit.model_fingerprint_sha256,
        audit.feature_schema,
        audit.sensor_version,
        audit.freeze_sha256,
    );
    Ok(text)
}

#[cfg(any(windows, test))]
fn write_piece_cache_identity(piece_output: &Path, text: &str) -> Result<(), &'static str> {
    let destination = piece_output.join(PIECE_CACHE_IDENTITY_FILE);
    let partial = piece_output.join(format!("{PIECE_CACHE_IDENTITY_FILE}.partial"));
    fs::write(&partial, text.as_bytes()).map_err(|_| "cache_identity_write_failed")?;
    let _ = fs::remove_file(&destination);
    fs::rename(partial, destination).map_err(|_| "cache_identity_commit_failed")
}

#[cfg(any(windows, test))]
fn ensure_sensor_executable(
    root: &Path,
    target_source: &Path,
    executable: &Path,
    receipt: &Path,
    build: impl FnOnce() -> bool,
) -> Result<(String, &'static str), &'static str> {
    use std::io::{ErrorKind, Write as _};

    let package_sha256 = current_sensor_package_fingerprint(root)?;
    let mut source_changed = false;
    for (_, source, staged) in sensor_package_files(root) {
        source_changed |= sync_file_if_changed(&source, &target_source.join(staged))
            .map_err(|_| "rust_onnx_tool_source_sync_failed")?;
    }
    let staged_fingerprint = || sensor_package_fingerprint(
        sensor_package_files(root).map(|(name, _, staged)| (name, target_source.join(staged))),
    );
    if staged_fingerprint()? != package_sha256 {
        return Err("rust_onnx_sensor_build_source_mismatch");
    }
    let receipt_text = |binary_hash: &str| format!(
        "package_fingerprint_sha256={package_sha256}\nexecutable_sha256={binary_hash}\n"
    );
    if !source_changed
        && let Ok(executable_sha256) = file_sha256(executable)
        && fs::read_to_string(receipt).is_ok_and(|text| text == receipt_text(&executable_sha256))
    {
        return Ok((executable_sha256, "cached_binary_no_cargo_process"));
    }

    // Drop the former receipt before building. Synchronized sources and a remaining EXE
    // cannot attest a successful rebuild, even if a later piece arrives after a failure.
    match fs::remove_file(receipt) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(_) => return Err("rust_onnx_sensor_build_receipt_invalidation_failed"),
    }
    if !build() {
        return Err("rust_onnx_sensor_build_failed");
    }
    let executable_sha256 = file_sha256(executable)
        .map_err(|_| "rust_onnx_sensor_binary_missing_after_build")?;
    if staged_fingerprint()? != package_sha256 || current_sensor_package_fingerprint(root)? != package_sha256 {
        return Err("rust_onnx_sensor_build_source_mismatch");
    }
    // The workspace lock serializes publication. An interrupted write cannot match both digests.
    fs::OpenOptions::new().create_new(true).write(true).open(receipt)
        .and_then(|mut file| {
            file.write_all(receipt_text(&executable_sha256).as_bytes())?;
            file.sync_all()
        })
        .map_err(|_| "rust_onnx_sensor_build_receipt_write_failed")?;
    Ok((executable_sha256, "build_or_dependency_bootstrap_possible"))
}

#[cfg(any(windows, test))]
fn sync_file_if_changed(source: &Path, destination: &Path) -> std::io::Result<bool> {
    let incoming = fs::read(source)?;
    if destination.is_file() && fs::read(destination)? == incoming {
        return Ok(false);
    }
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(destination, incoming)?;
    Ok(true)
}

#[cfg(windows)]
fn build_rust_audit_tool(target_source: &Path, cargo_target: &Path) -> bool {
    let manifest = target_source.join("Cargo.toml");
    let lock = target_source.join("Cargo.lock");
    let mut command = Command::new("cargo");
    command
        .arg("build")
        .arg("--quiet")
        .arg("--release")
        .arg("--manifest-path")
        .arg(&manifest)
        .env("CARGO_TARGET_DIR", cargo_target)
        .env("CARGO_INCREMENTAL", "0");
    if lock.is_file() {
        command.arg("--locked");
    }
    matches!(command.status(), Ok(status) if status.success())
}

fn not_observed(reason: &str) -> WavPitchExternalSensorBenchmarkAudit {
    WavPitchExternalSensorBenchmarkAudit {
        observed: false,
        frozen_projection: None,
        reason: reason.to_string(),
        contract_schema: CONTRACT_SCHEMA.to_string(),
        authority: "evidence_only".to_string(),
        sensor_identity: SENSOR_IDENTITY.to_string(),
        sensor_version: SENSOR_VERSION.to_string(),
        package_fingerprint_sha256: "none".to_string(),
        model_fingerprint_sha256: "none".to_string(),
        feature_schema: "none".to_string(),
        source_wav_sha256: "none".to_string(),
        source_midi_sha256: "none".to_string(),
        executable_sha256: "none".to_string(),
        freeze_sha256: "none".to_string(),
        sensor_events: 0,
        oracle_events: 0,
        precision_80_permille: 0,
        recall_80_permille: 0,
        f1_80_permille: 0,
        chord_tone_recall_80_permille: 0,
        rearticulation_both_80_permille: 0,
        multiplicity_recall_80_permille: 0,
        bass_recall_80_permille: 0,
        high_recall_80_permille: 0,
        false_sensor_events_80: 0,
        harmonic_explainable_false_80: 0,
        deterministic_repeat: "not_probed".to_string(),
        windows_offline_runtime: "not_qualified".to_string(),
        setup_network_used: "unknown".to_string(),
        original_frame_mapping: "none".to_string(),
        midi_authority: "none_evaluation_only_post_freeze".to_string(),
        canonical_source_event_promotion: "none".to_string(),
    }
}

#[cfg(any(windows, test))]
fn audit_from_values(values: &BTreeMap<String, String>) -> WavPitchExternalSensorBenchmarkAudit {
    if values.get("status").map(String::as_str) != Some("observed") {
        return not_observed("benchmark_readback_status_not_observed");
    }
    if values.get("contract_schema").map(String::as_str) != Some(CONTRACT_SCHEMA)
        || values.get("sensor_identity").map(String::as_str) != Some(SENSOR_IDENTITY)
        || values.get("sensor_version").map(String::as_str) != Some(SENSOR_VERSION)
    {
        return not_observed("benchmark_provenance_mismatch");
    }

    WavPitchExternalSensorBenchmarkAudit {
        observed: true,
        frozen_projection: None,
        reason: "external_sensor_piece_evidence_observed".to_string(),
        contract_schema: get(values, "contract_schema"),
        authority: get(values, "authority"),
        sensor_identity: get(values, "sensor_identity"),
        sensor_version: get(values, "sensor_version"),
        package_fingerprint_sha256: get(values, "package_fingerprint_sha256"),
        model_fingerprint_sha256: get(values, "model_fingerprint_sha256"),
        feature_schema: get(values, "feature_schema"),
        source_wav_sha256: get(values, "source_wav_sha256"),
        source_midi_sha256: get(values, "source_midi_sha256"),
        executable_sha256: "none".to_string(),
        freeze_sha256: get(values, "freeze_sha256"),
        sensor_events: get_usize(values, "sensor_events"),
        oracle_events: get_usize(values, "oracle_events"),
        precision_80_permille: get_u64(values, "precision_80_permille"),
        recall_80_permille: get_u64(values, "recall_80_permille"),
        f1_80_permille: get_u64(values, "f1_80_permille"),
        chord_tone_recall_80_permille: get_u64(values, "chord_tone_recall_80_permille"),
        rearticulation_both_80_permille: get_u64(values, "rearticulation_both_80_permille"),
        multiplicity_recall_80_permille: get_u64(values, "multiplicity_recall_80_permille"),
        bass_recall_80_permille: get_u64(values, "bass_recall_80_permille"),
        high_recall_80_permille: get_u64(values, "high_recall_80_permille"),
        false_sensor_events_80: get_usize(values, "false_sensor_events_80"),
        harmonic_explainable_false_80: get_usize(values, "harmonic_explainable_false_80"),
        deterministic_repeat: get(values, "deterministic_repeat"),
        windows_offline_runtime: get(values, "windows_offline_runtime"),
        setup_network_used: get(values, "setup_network_used"),
        original_frame_mapping: get(values, "original_frame_mapping"),
        midi_authority: get(values, "midi_authority"),
        canonical_source_event_promotion: get(values, "canonical_source_event_promotion"),
    }
}

#[cfg(any(windows, test))]
fn parse_kv(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.trim().to_string(), value.trim().to_string()))
        .collect()
}

#[cfg(any(windows, test))]
fn get(values: &BTreeMap<String, String>, key: &str) -> String {
    values
        .get(key)
        .cloned()
        .unwrap_or_else(|| "missing".to_string())
}

#[cfg(any(windows, test))]
fn get_u64(values: &BTreeMap<String, String>, key: &str) -> u64 {
    values
        .get(key)
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0)
}

#[cfg(any(windows, test))]
fn get_usize(values: &BTreeMap<String, String>, key: &str) -> usize {
    values
        .get(key)
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_and_reused_sensor_projections_belong_to_one_recording() {
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("report_sensor_evidence_{nonce}"));
        let piece = root.join("piece");
        fs::create_dir_all(&piece).unwrap();
        for name in ["Cargo.toml", "BASIC_PITCH_NOTICE.md", "src/main.rs"] {
            let path = root.join(TOOL_SOURCE_RELATIVE).join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, name).unwrap();
        }
        for name in [
            "src/midi.rs", "src/source_event.rs", "src/source_time.rs", "src/notation_time.rs",
            "src/inferred_performance_timing.rs", "src/free_performance_timing.rs", MODEL_RELATIVE,
            "synthetic.mid", "bound-source.midi",
        ] {
            let path = root.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, name).unwrap();
        }
        let recording = crate::sha256::hex(b"one synthetic recording");
        let midi_path = root.join("bound-source.midi");
        let midi_sha256 = file_sha256(&midi_path).unwrap();
        let executable_sha256 = crate::sha256::hex(b"synthetic helper executable");
        let inputs = SensorInputProvenance {
            title: "synthetic",
            quarter_frames: 31,
            wav_sha256: &recording,
            midi_sha256: &midi_sha256,
            executable_sha256: &executable_sha256,
        };
        let package = current_sensor_package_fingerprint(&root).unwrap();
        let model = file_sha256(&root.join(MODEL_RELATIVE)).unwrap();
        let projection = "schema=basic_pitch_rust_event_projection_v1\n0|60|1|2|0|1|2\n";
        let projection_hash = crate::sha256::hex(projection.as_bytes());
        let provenance = format!(
            "contract_schema={CONTRACT_SCHEMA}\nsensor_identity={SENSOR_IDENTITY}\nsensor_version={SENSOR_VERSION}\npackage_fingerprint_sha256={package}\nmodel_fingerprint_sha256={model}\nfeature_schema=synthetic\nsource_wav_sha256={recording}\n"
        );
        let manifest = format!("{provenance}frozen_event_projection_sha256={projection_hash}\n");
        let freeze = crate::sha256::hex(manifest.as_bytes());
        fs::write(piece.join("sensor_freeze_manifest.txt"), manifest).unwrap();
        fs::write(piece.join("SENSOR_OUTPUT_FROZEN.sha256"), &freeze).unwrap();
        let path = piece.join("sensor_events.frozen.txt");
        fs::write(&path, projection).unwrap();
        fs::write(piece.join("audit_kv.txt"), format!(
            "status=observed\nproject=synthetic\naudio_pulse_quarter_frames=31\n{provenance}source_midi_sha256={midi_sha256}\nfreeze_sha256={freeze}\n"
        )).unwrap();
        let latest = root.join("latest_audit_kv.txt");
        fs::write(&latest, "status=another_project").unwrap();
        let fresh = read_fresh_piece_evidence(&root, &piece, &inputs);
        assert!(fresh.observed);
        assert_eq!(fresh.frozen_projection.as_deref(), Some(projection));
        let warm = |wav_sha256: &str, quarter_frames| {
            let current_midi_sha256 = file_sha256(&midi_path).unwrap();
            try_reuse_piece_evidence(&root, &piece, &latest, &SensorInputProvenance {
                wav_sha256, quarter_frames, midi_sha256: &current_midi_sha256, ..inputs
            })
        };
        let hit = warm(&recording, 31).unwrap();
        assert_eq!(hit.frozen_projection, fresh.frozen_projection);
        assert_eq!(fresh.executable_sha256, executable_sha256);
        assert_eq!(hit.source_midi_sha256, midi_sha256);
        assert!(try_reuse_piece_evidence(&root, &piece, &latest, &SensorInputProvenance {
            executable_sha256: "different", ..inputs
        }).is_none());
        let wrong = read_fresh_piece_evidence(&root, &piece, &SensorInputProvenance {
            wav_sha256: "different", ..inputs
        });
        assert!(!wrong.observed);
        assert_eq!(wrong.reason, "benchmark_provenance_mismatch");
        assert!(wrong.frozen_projection.is_none());
        assert!(warm("different", 31).is_none());
        assert!(warm(&recording, 30).is_none());
        fs::write(&path, "other bytes").unwrap();
        assert!(warm(&recording, 31).is_none());
        let own_audit = read_fresh_piece_evidence(&root, &piece, &inputs);
        assert!(own_audit.observed);
        assert!(own_audit.frozen_projection.is_none());
        assert_eq!(hit.frozen_projection.as_deref(), Some(projection));
        fs::write(&path, projection).unwrap();
        fs::write(root.join("synthetic.mid"), "changed").unwrap();
        assert!(warm(&recording, 31).is_some());
        fs::write(&midi_path, "changed").unwrap();
        assert!(warm(&recording, 31).is_none());
        let wrong_midi = read_fresh_piece_evidence(&root, &piece, &SensorInputProvenance {
            midi_sha256: "different", ..inputs
        });
        assert_eq!(wrong_midi.reason, "benchmark_provenance_mismatch");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn failed_sensor_build_cannot_reuse_previous_executable_for_next_piece() {
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("report_sensor_build_{nonce}"));
        for (name, source, _) in sensor_package_files(&root) {
            fs::create_dir_all(source.parent().unwrap()).unwrap();
            fs::write(source, name).unwrap();
        }
        let stage = root.join("stage");
        let executable = root.join("sensor.exe");
        let receipt = root.join("sensor_build_receipt.txt");
        let build = |bytes: &[u8]| fs::write(&executable, bytes).is_ok();
        let (initial, _) = ensure_sensor_executable(&root, &stage, &executable, &receipt, || build(b"first executable")).unwrap();
        assert_eq!(fs::read(stage.join("src/free_performance_timing.rs")).unwrap(), b"src/free_performance_timing.rs");
        assert!(receipt.is_file());
        let timing = root.join("src/free_performance_timing.rs");
        let original = fs::read(&timing).unwrap();
        fs::write(&timing, "updated dependency").unwrap();
        assert_eq!(ensure_sensor_executable(&root, &stage, &executable, &receipt, || false), Err("rust_onnx_sensor_build_failed"));
        assert!(!receipt.exists());
        assert_eq!(file_sha256(&executable).unwrap(), initial);
        assert_eq!(ensure_sensor_executable(&root, &stage, &executable, &receipt, || false), Err("rust_onnx_sensor_build_failed"));
        fs::write(timing, original).unwrap();
        let (rebuilt, _) = ensure_sensor_executable(&root, &stage, &executable, &receipt, || build(b"rebuilt executable")).unwrap();
        assert_ne!(rebuilt, initial);
        assert_eq!(ensure_sensor_executable(&root, &stage, &executable, &receipt, || panic!("current executable should be reused")),
            Ok((rebuilt, "cached_binary_no_cargo_process")));
        fs::write(&executable, "replacement executable with wrong hash").unwrap();
        assert_eq!(ensure_sensor_executable(&root, &stage, &executable, &receipt, || false), Err("rust_onnx_sensor_build_failed"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn kv_readback_preserves_rust_evidence_only_authority() {
        let text = concat!(
            "status=observed\n",
            "contract_schema=wav_pitch_sensor_qualification_v1\n",
            "authority=evidence_only\n",
            "sensor_identity=SpotifyBasicPitchOnnxRust\n",
            "sensor_version=ICASSP2022-ONNX\n",
            "precision_80_permille=930\n",
        );
        let values = parse_kv(text);
        assert_eq!(
            values.get("authority").map(String::as_str),
            Some("evidence_only")
        );
        assert_eq!(get_u64(&values, "precision_80_permille"), 930);
    }

    #[test]
    fn missing_runtime_has_no_midi_or_productive_sensor_authority() {
        let audit = not_observed("test");
        assert!(!audit.observed);
        assert_eq!(audit.midi_authority, "none_evaluation_only_post_freeze");
        assert_eq!(audit.canonical_source_event_promotion, "none");
    }
}
