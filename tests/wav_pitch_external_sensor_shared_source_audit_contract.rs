use std::fs;

#[test]
fn external_sensor_stages_the_complete_shared_midi_source_contract() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let benchmark = fs::read_to_string(
        root.join("src/audit_only/wav_pitch_external_sensor_benchmark.rs"),
    )
    .expect("wav pitch external sensor benchmark source");
    let tool = fs::read_to_string(root.join("tools/wav_pitch_external_sensor_audit/src/main.rs"))
        .expect("wav pitch external sensor tool source");
    let midi = fs::read_to_string(root.join("src/midi.rs")).expect("productive midi source");
    let source_event =
        fs::read_to_string(root.join("src/source_event.rs")).expect("source event owner");

    assert!(midi.contains("project_source_event_causality"));
    assert!(midi.contains("SourceEventCausalLedger"));
    assert!(source_event.contains("pub(crate) fn project_source_event_causality"));
    assert!(source_event.contains("pub(crate) struct SourceEventCausalLedger"));

    let shared_sources = [
        ("src/midi.rs", "src/shared_midi.rs"),
        ("src/source_event.rs", "src/shared_source_event.rs"),
        ("src/source_time.rs", "src/source_time.rs"),
        ("src/notation_time.rs", "src/notation_time.rs"),
        ("src/inferred_performance_timing.rs", "src/inferred_performance_timing.rs"),
        ("src/free_performance_timing.rs", "src/free_performance_timing.rs"),
    ];
    let shared_file_table = benchmark
        .split_once("const TOOL_SHARED_FILES:")
        .and_then(|(_, definition)| definition.split_once("= &["))
        .and_then(|(_, entries)| entries.split_once("];"))
        .expect("sensor shared source table")
        .0;
    let staged_paths: Vec<_> = shared_file_table.split('"').skip(1).step_by(2).collect();
    let expected_staged_paths: Vec<_> = shared_sources.iter()
        .flat_map(|&(source, staged)| [source, staged])
        .collect();
    assert_eq!(staged_paths, expected_staged_paths);

    let fingerprint_body = tool
        .split_once("fn package_fingerprint(")
        .and_then(|(_, body)| body.split_once("\n}"))
        .expect("sensor package fingerprint")
        .0;
    let fingerprint_paths: Vec<_> = fingerprint_body
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|path| path.starts_with("src/") && path.ends_with(".rs") && *path != "src/main.rs")
        .collect();
    let expected_fingerprint_paths: Vec<_> = shared_sources.iter().map(|&(source, _)| source).collect();
    assert_eq!(fingerprint_paths, expected_fingerprint_paths);

    assert!(tool.contains("#[path = \"shared_source_event.rs\"]\nmod source_event;"));
    assert!(tool.contains("#[path = \"shared_midi.rs\"]\nmod midi;"));
    assert!(!tool.contains("mod source_event {\n    pub(crate) const CANONICAL_DIVISIONS"));
}
