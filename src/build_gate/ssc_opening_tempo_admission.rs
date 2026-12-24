//! Parent-compiled admission for the single MIDI opening-tempo cutover.
use super::{WAV_METRONOME_ITEMS, absent, contains_token, fail, item, metadata, read,
    validate_proof_firewall, validate_runtime};
use crate::rust_source_scan_primitives::mask_non_code;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const REFERENCE: &str = "src/reference.rs";
const AUTHORED: &str = "src/pipeline_shards/authored_opening_tempo.rs";
const AUTHORED_SHA: &str = "8ee4104e3aecc3143f16bcf557fbd00de3bf61049b69e150696eae4222ddd14c";
const CAUSAL: &str = "docs/selector_derivation_contract_bound_opening_tempo_midi_clock.md";
const CAUSAL_SHA: &str = "c47288a71dfa9dd0a1a7b629483acd5b80897c97236a82f4ffe70813dbc713d7";
const IMPLEMENTATION: &str =
    "docs/selector_derivation_contract_bound_opening_tempo_midi_clock_implementation.md";
const MANIFEST: &str = "src/build_gate/take_change_class.txt";
const TERM: &str = "OpeningTempoDecision";

// The first cutover binds the changed production files and the exact
// observation test isolation in source modules. Files under tests/ stay
// under the shared Take gates. Later validation pins only the tempo items
// and their callers.
const CUTOVER_FILES: &[(&str, &str, &str)] = &[
    ("src/observation_protocol.rs", "32f6f816e03b25f3ead48baadf7d1bb839ccc972c800b16ecd89297e71ef597b", "f100cd7aa69593afe28a3c4a1d3c6a11a679e1f2a0c675b629f023c2b5d55835"),
    ("src/observation_receiver.rs", "387ce703a4a3c91acee0006228f7eee6c679f6b064c37f7ada38e08b19f7bb0c", "5ee340716d0351fe9a9e4db9d312499a9a7ecbe48c5aac0b07d6ade71b8c6b5c"),
    ("src/observation_transport.rs", "98a26ad03880b0ee2f0fd1e8f2b0de092944ed6fbe94403e199770630523e309", "6c01729f028ab950c539e8b8f8d8f15a872a32eb5068272bc9f9923f4b7ff4c5"),
    ("src/pipeline_shards/composer_recovery_octave_beam_export_tail.rs", "de056327faf22dd2e5b06150756117b2d8e09f3b6eaeda61ae2f34f82f964ab0", "93ac0fc2bbd1ee0d7b3a330f282be46cee6f615e0d7cbe1a447376c7eb13edf5"),
    ("src/pipeline_shards/corpus_fastjump_human_potential_core.rs", "e7f4201b9c359d598b0257ce1a694b78e7948051eda57425c39078349d637de6", "0ac5d57cefcd48885eb7341724dbbc1a080d24876cd2d5795fb579aa36631826"),
    ("src/pipeline_shards/final_report_projection_owner.rs", "9962463f8402d245cf25581b9264779d79a045e2b37f19b7f0de2afa43cb6bff", "564dfbcfd78149cabdc346a4fa3e20c5623c864947f4685363cf74168b758d8f"),
    ("src/pipeline_shards/pipeline_orchestrator_project_setup_stages.rs", "5f168b0a34144f9566f5ac8cb782e992b00fd6d47146a642b52eebcad653c174", "8ce53ee0d2ed7f8a6916d3b2d011bac0f8a34aecf93400e3f0ea8b63429335cf"),
    ("src/pipeline_shards/pipeline_orchestrator_report_compaction.rs", "c0bc8d8e98bb81c8a7945c1c5aebf21bdcef9b9efb026eac66fc0aedf9a8d2b1", "038a9998169867c9d64cb1eb3a1968d67f5e2f62b7d904d675cbcadd0135a3a4"),
    ("src/reference.rs", "f074fde00399724afc85ccc3c423e0bebff9a0bb9d9d5e4cd01fc2bcf00af57e", "2edb41f985a84fd10f047b69ecfbf9abb0ea2c27ffe6ab0c7dd0212bf78008ac"),
];
const TEMPO_ITEMS: &[(&str, &str, &str, u64)] = &[
    ("src/reference.rs", "struct", "WavReference", 0x1dc7655feb7c4dc5),
    ("src/reference.rs", "fn", "inspect_reference_wav", 0xbf539c824a9b3855),
    ("src/reference.rs", "struct", "ReferenceSignature", 0xf989aca5235bf456),
    ("src/reference.rs", "fn", "build_reference_signature", 0xa8eaed8e08411475),
    ("src/reference.rs", "enum", "OpeningTempoDecision", 0x928fd37cd93ec82d),
    ("src/reference.rs", "struct", "TempoMark", 0xb89273461d8d6fa2),
    ("src/reference.rs", "struct", "TempoMeasurement", 0xb1b3026bfbf5c0ed),
    ("src/reference.rs", "impl", "OpeningTempoDecision", 0x5303cb787efa5128),
    ("src/reference.rs", "struct", "TempoAttack", 0xa6e65a3ab0cf3f82),
    ("src/reference.rs", "fn", "regular_attacks", 0x21055ccea15e4252),
    ("src/reference.rs", "fn", "attack_span", 0x74dc830699225e22),
    ("src/reference.rs", "struct", "ClockSpan", 0xd1ad20fbfc511e32),
    ("src/reference.rs", "fn", "midi_clock_span", 0xeb9864bbfab3670b),
    ("src/reference.rs", "fn", "tempo_mark_for_meter", 0xa47d21a3569df076),
    ("src/reference.rs", "fn", "opening_tempo", 0x2bf0febdbbe55706),
    ("src/reference.rs", "fn", "measure_opening_tempo", 0x46180c6a477677f4),
    ("src/pipeline_shards/corpus_fastjump_human_potential_core.rs", "fn", "finish_solver_candidate_from_seed", 0xb3bc203af0f3e6ff),
    ("src/pipeline_shards/pipeline_orchestrator_project_setup_stages.rs", "struct", "MasterNotationAndSalienceStageInputs", 0x8b76d1383e97b683),
    ("src/pipeline_shards/pipeline_orchestrator_project_setup_stages.rs", "fn", "run_master_notation_and_salience_stage", 0x3f46aaa0beb5261c),
    ("src/pipeline_shards/pipeline_orchestrator_report_compaction.rs", "fn", "real_main", 0x03ea8e89e94b1371),
    ("src/pipeline_shards/composer_recovery_octave_beam_export_tail.rs", "fn", "apply_expression_polish", 0xb3640f5570b907cd),
    ("src/pipeline_shards/composer_recovery_octave_beam_export_tail.rs", "enum", "OpeningTempoSurface", 0x6790389b9d567af8),
    ("src/pipeline_shards/composer_recovery_octave_beam_export_tail.rs", "fn", "positive_tempo_rate", 0x509356e14990fe97),
    ("src/pipeline_shards/composer_recovery_octave_beam_export_tail.rs", "fn", "written_tempo_rate", 0x157ba784ff9d1f3d),
    ("src/pipeline_shards/composer_recovery_octave_beam_export_tail.rs", "fn", "legacy_tempo_words", 0x290a271a90ba5db9),
    ("src/pipeline_shards/composer_recovery_octave_beam_export_tail.rs", "fn", "tempo_quarters_per_beat", 0xfbb97d783a61aae1),
    ("src/pipeline_shards/composer_recovery_octave_beam_export_tail.rs", "fn", "read_opening_tempo_surface", 0x6244d6011ca48226),
    ("src/pipeline_shards/composer_recovery_octave_beam_export_tail.rs", "fn", "insert_tempo_words_direction_into_measure", 0xb024c4eb4947f6d5),
];
const TEMPO_USES: &[(&str, &str, usize)] = &[
    ("src/pipeline_shards/composer_recovery_octave_beam_export_tail.rs", "OpeningTempoDecision", 2),
    ("src/pipeline_shards/composer_recovery_octave_beam_export_tail.rs", "TempoMark", 2),
    ("src/pipeline_shards/composer_recovery_octave_beam_export_tail.rs", "opening_tempo", 2),
    ("src/pipeline_shards/composer_recovery_octave_beam_export_tail.rs", "apply_expression_polish", 1),
    ("src/pipeline_shards/composer_recovery_octave_beam_export_tail.rs", "insert_tempo_words_direction_into_measure", 2),
    ("src/pipeline_shards/corpus_fastjump_human_potential_core.rs", "build_reference_signature", 2),
    ("src/pipeline_shards/final_report_projection_owner.rs", "OpeningTempoDecision", 4),
    ("src/pipeline_shards/final_report_projection_owner.rs", "opening_tempo", 1),
    ("src/pipeline_shards/pipeline_orchestrator_project_setup_stages.rs", "opening_tempo", 4),
    ("src/pipeline_shards/pipeline_orchestrator_project_setup_stages.rs", "apply_expression_polish", 1),
    ("src/pipeline_shards/pipeline_orchestrator_report_compaction.rs", "OpeningTempoDecision", 2),
    ("src/pipeline_shards/pipeline_orchestrator_report_compaction.rs", "opening_tempo", 6),
    ("src/pipeline_shards/pipeline_runtime_progress_console_core.rs", "build_reference_signature", 1),
    ("src/reference.rs", "OpeningTempoDecision", 12),
    ("src/reference.rs", "TempoMark", 5),
    ("src/reference.rs", "opening_tempo", 9),
    ("src/reference.rs", "build_reference_signature", 1),
];
const PROTECTED: &[&str] = &[
    "OpeningTempoDecision", "TempoMark", "estimated_bpm", "score_quarter_signature",
    "opening_tempo", "build_reference_signature", "apply_expression_polish",
    "insert_tempo_words_direction_into_measure",
];

pub(super) fn midi_bound_installed(root: &Path) -> Result<bool, String> {
    if !root.join(REFERENCE).is_file() {
        return Ok(false);
    }
    Ok(contains_token(&mask_non_code(&read(root, REFERENCE)?), TERM))
}

pub(super) fn reject_mixed_legacy_scope(sources: &[(String, String)]) -> Result<(), String> {
    absent(sources, &[TERM, "TempoMark"])
}

fn check_items(root: &Path, items: &[(&str, &str, &str, u64)]) -> Result<(), String> {
    for &(path, kind, name, expected) in items {
        let bytes = read(root, path)?;
        let actual = crate::rust_source_scan_primitives::fnv1a64(item(&bytes, kind, name)?.as_bytes());
        let retired_query = name == "real_main" && actual == 0x13406f827352029e;
        if actual != expected && !retired_query {
            return Err(fail(format!("MIDI opening-tempo construction changed: {path}::{name}")));
        }
    }
    Ok(())
}

pub(super) fn validate_midi_bound(
    root: &Path, sources: &[(String, String)], runtime_proven: bool,
) -> Result<(), String> {
    if crate::sha256::hex(read(root, AUTHORED)?.as_bytes()) != AUTHORED_SHA {
        return Err(fail("authored opening tempo construction changed"));
    }
    let unchanged_helpers = WAV_METRONOME_ITEMS.iter().copied().filter(|(path, _, name, _)| {
        *name != "score_quarter_signature"
            && !TEMPO_ITEMS.iter().any(|(changed, _, item, _)| changed == path && item == name)
    }).collect::<Vec<_>>();
    check_items(root, &unchanged_helpers)?;
    check_items(root, TEMPO_ITEMS)?;
    absent(sources, &[
        "estimated_bpm", "score_quarter_signature",
        "apply_wav_truth_binding_clear_tiny_accent_render_write", "WavTruthAccent",
        "mint_articulation_fragment_receipt", "run_salience_weighted_candidate_gate",
        "run_discrete_action_salience_translator", "run_conflict_staff_split_proof_trial",
    ])?;
    let mut actual = BTreeMap::new();
    for (path, source) in sources.iter().filter(|(path, _)| !path.starts_with("tests/")) {
        let masked = mask_non_code(source);
        for &token in PROTECTED {
            let count = masked.split(|c: char| !c.is_alphanumeric() && c != '_')
                .filter(|s| *s == token).count();
            if count > 0 {
                actual.insert((path.as_str(), token), count);
            }
        }
    }
    let expected = TEMPO_USES.iter()
        .map(|&(path, token, count)| ((path, token), count))
        .collect::<BTreeMap<_, _>>();
    if actual != expected {
        return Err(fail("MIDI opening-tempo source/caller scope changed"));
    }
    if !runtime_proven {
        validate_proof_firewall(root)?;
        validate_runtime(root, None)?;
    }
    Ok(())
}

pub(super) fn validate_transition(parent: &Path, child: &Path, class: &str) -> Result<bool, String> {
    let before = midi_bound_installed(parent)?;
    let after = midi_bound_installed(child)?;
    if before && !after {
        return Err(fail("MIDI opening tempo cannot return to WAV-duration authority"));
    }
    if before || !after {
        return Ok(false);
    }
    if class != "GovernedChange"
        || metadata(parent, "revision")? != "r2113"
        || metadata(parent, "name")? != "SscK2GovernanceRevisionKodex"
        || metadata(parent, "change_class")? != "KodexOnly"
        || metadata(child, "parent_revision")? != "r2113"
        || metadata(child, "name")? != "Eroeffnungstempo"
    {
        return Err(fail("MIDI opening tempo requires the bound r2113 GovernedChange successor"));
    }
    for root in [parent, child] {
        if crate::sha256::hex(read(root, CAUSAL)?.as_bytes()) != CAUSAL_SHA {
            return Err(fail("opening-tempo causal definition differs from its accepted bytes"));
        }
    }
    for &(path, old, new) in CUTOVER_FILES {
        for (root, expected) in [(parent, old), (child, new)] {
            if crate::sha256::hex(read(root, path)?.as_bytes()) != expected {
                return Err(fail(format!("MIDI opening-tempo cutover bytes differ: {path}")));
            }
        }
    }
    let manifest = read(child, MANIFEST)?;
    if !manifest.lines().any(|line| line == "music_effect=declared|Die Eröffnungstempomarke folgt den gebundenen MIDI-Anschlägen und der notierten Zählzeit.") {
        return Err(fail("MIDI opening-tempo music effect is not declared"));
    }
    let paths = manifest.lines().filter_map(|line| {
        let (_, path_and_digest) = line.strip_prefix("change=")?.split_once('|')?;
        path_and_digest.split_once('|').map(|(path, _)| path)
    }).filter(|path| !path.starts_with("tests/")).collect::<BTreeSet<_>>();
    let allowed = CUTOVER_FILES.iter().map(|(path, _, _)| *path)
        .chain(["ZIP_KIND.txt", IMPLEMENTATION]).collect::<BTreeSet<_>>();
    if paths != allowed {
        return Err(fail("MIDI opening-tempo cutover change set differs"));
    }
    Ok(true)
}
