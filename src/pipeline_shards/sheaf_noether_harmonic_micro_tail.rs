#[derive(Debug, Clone, Default)]
struct TieMergeAccountingAndTrueTransactionalRestCoalesceAudit {
    #[cfg(test)] done_fragment: String,
    pipeline_line: String,
    #[cfg(test)] source_label: String,
    #[cfg(test)] attempted: bool,
    written: bool,
    #[cfg(test)] duplicate_candidates_seen: usize,
    #[cfg(test)] duplicate_attempted: usize,
    #[cfg(test)] duplicate_adopted: usize,
    #[cfg(test)] duplicate_rejected: usize,
    #[cfg(test)] tie_merge_candidates_seen: usize,
    #[cfg(test)] tie_merge_attempted: usize,
    #[cfg(test)] tie_merge_adopted: usize,
    #[cfg(test)] tie_merge_rejected: usize,
    #[cfg(test)] tie_merge_equivalent_contractions: usize,
    #[cfg(test)] retention_neutralized_pitched_delta: usize,
    #[cfg(test)] transactional_rest_coalesce_candidates: usize,
    #[cfg(test)] transactional_rest_coalesce_attempted: usize,
    #[cfg(test)] transactional_rest_coalesce_adopted: usize,
    #[cfg(test)] transactional_rest_coalesce_rejected: usize,
    #[cfg(test)] generic_shadow_rest_candidates: usize,
    #[cfg(test)] generic_shadow_rest_attempted: usize,
    #[cfg(test)] generic_shadow_rest_adopted: usize,
    #[cfg(test)] generic_shadow_rest_rejected: usize,
    #[cfg(test)] visible_pitched_before: usize,
    #[cfg(test)] visible_pitched_after: usize,
    #[cfg(test)] hidden_pitched_before: usize,
    #[cfg(test)] hidden_pitched_after: usize,
    #[cfg(test)] visible_rests_before: usize,
    #[cfg(test)] visible_rests_after: usize,
    #[cfg(test)] sounding_signature_before: u64,
    #[cfg(test)] sounding_signature_after: u64,
    #[cfg(test)] dedup_sounding_signature_before: u64,
    #[cfg(test)] dedup_sounding_signature_after: u64,
    #[cfg(test)] parse_after_ok: bool,
    #[cfg(test)] backup_forward_after_ok: bool,
    #[cfg(test)] raw_cursor_after_ok: bool,
    #[cfg(test)] music_mutation: bool,
    #[cfg(test)] notation_rule_change: bool,
    #[cfg(test)] verdict: String,
    #[cfg(test)] actions: Vec<BehindBarsRuleCheckRestAndTieAction>,
    #[cfg(test)] duplicate_rows_after: Vec<BehindBarsRuleCheckDuplicateStemRow>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RenderXmlAnchorKind {
    None,
    VisiblePitched,
    VisibleRest,
    HiddenPitched,
    HiddenRest,
}
#[derive(Debug, Clone, Default)]
struct RenderXmlScopeAggregate {
    visible_pitched: usize,
    visible_rests: usize,
    hidden_pitched: usize,
    hidden_rests: usize,
    safe_inner: usize,
    risky_rests: usize,
    blocked: usize,
    unknown: usize,
}
#[derive(Debug, Clone, Default)]
struct VisibleLaneCompletenessClassifierPurgeGateAudit {
    source_label: String,
    measures_checked: usize,
    lanes_checked: usize,
    independent_lanes: usize,
    auxiliary_lanes: usize,
    chord_shadow_lanes: usize,
    cross_staff_bookkeeping_lanes: usize,
    mixed_review_lanes: usize,
    complete_lanes: usize,
    incomplete_lanes: usize,
    missing_start: usize,
    missing_internal: usize,
    missing_end: usize,
    forward_masking_rest: usize,
    duplicate_visible_rests: usize,
    cross_beat_merge_blocked: usize,
    raw_time_ok: bool,
    verdict: String,
    done_fragment: String,
    pipeline_line: String,
    rows: Vec<VisibleLaneCompletenessRow>,}
#[derive(Debug, Clone, Default)]
struct VisibleLaneCompletenessRow {
    scope: usize,
    staff: String,
    voice: String,
    duplicates: usize,
    crossbeat_blocked: usize,
    verdict: String,}
#[derive(Debug, Clone, Default)]
struct StrictStaffOverfullCoverageNormalizationTrial {
    #[cfg(test)] source_label: String,
    written: bool,
    candidates_seen: usize,
    candidate_attempted: usize,
    candidate_adopted: usize,
    candidate_rejected: usize,
    #[cfg(test)] strict_incomplete_before: usize,
    #[cfg(test)] strict_incomplete_after: usize,
    #[cfg(test)] strict_missing_start_before: usize,
    #[cfg(test)] strict_missing_internal_before: usize,
    #[cfg(test)] strict_missing_end_before: usize,
    #[cfg(test)] strict_missing_start_after: usize,
    #[cfg(test)] strict_missing_internal_after: usize,
    #[cfg(test)] strict_missing_end_after: usize,
    #[cfg(test)] cross_staff_gluing_used_as_release_proof: usize,
    #[cfg(test)] transient_wav_contradictions: usize,
    #[cfg(test)] wav_gate_mode: String,
    #[cfg(test)] visible_pitched_before: usize,
    #[cfg(test)] visible_pitched_after: usize,
    #[cfg(test)] visible_rests_before: usize,
    #[cfg(test)] visible_rests_after: usize,
    #[cfg(test)] hidden_pitched_before: usize,
    #[cfg(test)] hidden_pitched_after: usize,
    #[cfg(test)] hidden_rests_before: usize,
    #[cfg(test)] hidden_rests_after: usize,
    #[cfg(test)] sounding_signature_before: u64,
    #[cfg(test)] sounding_signature_after: u64,
    #[cfg(test)] sounding_signature_stable: bool,
    #[cfg(test)] parse_before_ok: bool,
    #[cfg(test)] parse_after_ok: bool,
    #[cfg(test)] backup_forward_before_ok: bool,
    #[cfg(test)] backup_forward_after_ok: bool,
    #[cfg(test)] raw_cursor_after_ok: bool,
    verdict: String,
    #[cfg(test)] done_fragment: String,
    pipeline_line: String,
    #[cfg(test)] actions: Vec<BehindBarsRuleCheckRestAndTieAction>,
    #[cfg(test)] rows_after: Vec<VisibleLaneCompletenessRow>,
    #[cfg(test)] examples: Vec<String>,
}
#[cfg(test)]
#[derive(Debug, Clone)]
struct StrictStaffVisibleMeasureCandidate {
    score: i64,
    scope: usize,
    staff: String,
    voice: String,
    replacements: Vec<(usize, usize, String)>,
    overlaps_other_staff_pitched_evidence: bool,
    action: BehindBarsRuleCheckRestAndTieAction,
}




#[derive(Debug, Clone)]
struct HiddenChordToneRecoveryCandidate {
    measure: usize,
    staff: usize,
    start_tick: i64,
    duration: i64,
    midi: Option<i32>,
    voice: String,
    pitch_xml: String,
    abs_start: usize,
    abs_end: usize,
    score: i64,
}
#[derive(Debug, Clone)]
struct VisibleChordToneSwapSlot {
    measure: usize,
    staff: usize,
    start_tick: i64,
    duration: i64,
    midi: Option<i32>,
    voice: String,
    note_start: usize,
    note_end: usize,
}

#[derive(Debug, Clone, Default)]
struct EditorialRoleAudit {
    visible_voices: usize,
    editorial_weak_voices: usize,
    rest_heavy_voices: usize,
    hidden_should_sound: usize,
}
#[derive(Debug, Clone, Default)]
struct EditorialRoleMeasureAudit {
    visible_notes: usize,
    hidden_should_sound: usize,
    voices: usize,
    weak_voices: usize,
    rest_heavy_voices: usize,
    verdict: String,
}
#[derive(Debug, Clone, Default)]
struct EditorialVoiceAudit {
    staff: String,
    voice: String,
    note_count: usize,
    rest_count: usize,
    note_duration: i64,
    rest_duration: i64,
    chord_notes: usize,
    midi_min: Option<i32>,
    midi_max: Option<i32>,
    role: String,
    grade: String,
    reason: String,
}
#[derive(Debug, Clone, Default)]
struct EditorialVoiceDecisionStats {checked: usize,
    accepted: usize,
    kept: usize,
    hidden_variants: usize,
    integrated_variants: usize,
    complete_rewrite_variants: usize,
    rejected_freigabe_guard: usize,
    rejected_role_balance: usize,
    rejected_hidden_substance: usize,
    rejected_visible_loss: usize,
    rejected_isolation_guard: usize,
    frozen_baseline_reclassified: usize,
    full_rewrite_acceptance_gate_checked: usize,
    full_rewrite_acceptance_gate_delta_clean: usize,
    full_rewrite_acceptance_gate_final_clean: usize,
    full_rewrite_acceptance_gate_role_better: usize,
    full_rewrite_acceptance_gate_accepted: usize,
    final_clean_normalizer_checked: usize,
    final_clean_normalizer_normalized_clean: usize,
    final_clean_normalizer_would_accept: usize,
    final_clean_normalizer_raw_blockers: usize,
    final_clean_normalizer_raw_warnings: usize,
    final_clean_normalizer_raw_hints: usize,
    final_clean_normalizer_raw_critical: usize,
    final_clean_normalizer_baseline_subtracted: usize,
    final_clean_normalizer_normalized_blockers: usize,
    final_clean_normalizer_normalized_warnings: usize,
    final_clean_normalizer_normalized_hints: usize,
    final_clean_normalizer_normalized_critical: usize,
    final_clean_normalizer_examples: Vec<String>,
    reject_examples: Vec<String>,
    rewrite_trace_examples: Vec<String>,
    rewrite_trace_blocker_rules: BTreeMap<String, usize>,
    rewrite_trace_out_of_scope_rules: BTreeMap<String, usize>,
    rewrite_trace_in_scope_blockers: usize,
    rewrite_trace_out_of_scope_blockers: usize,
    rewrite_trace_delta_new_blockers: usize,
    rewrite_trace_baseline_old_blockers: usize,
    rewrite_trace_scope_mismatch: usize,
    rewrite_trace_underfull: usize,
    rewrite_trace_overfull: usize,
    rewrite_trace_voice_conflict: usize,
    end_weak_voices: usize,
    end_rest_heavy_voices: usize,
    end_visible_notes: usize,
    end_hidden_should_sound: usize,
    post_acceptance_audit_changed_targets: usize,
    post_acceptance_audit_examples: Vec<String>,}
#[derive(Debug, Clone, Default)]
struct EditorialVoiceDecisionTarget {
    measure: String,
    staff: String,
    voice: String,
    target_voice: Option<String>,
    grade: String,
    note_count: usize,
    rest_count: usize,
    note_ranges: Vec<(usize, usize)>,
    rest_ranges: Vec<(usize, usize)>,
}










#[derive(Debug, Clone, Default)]
struct CondensationPitchAnchor {
    midi: i32,
    step: String,
    alter: i32,
    octave: i32,
}
#[derive(Debug, Clone, Default)]
struct WavFunctionGapStaffMeasureStats {
    staff1_visible_pitched: usize,
    staff2_visible_pitched: usize,
    staff2_visible_rests: usize,
    staff2_hidden_pitched: usize,
}

















#[derive(Debug, Clone, Default)]
struct ConsensusGestureProbeStats {checked_cells: usize,
    variants_checked: usize,
    accepted: bool,
    accepted_notes: usize,
    start_visible_notes: usize,
    end_visible_notes: usize,
    rejected_blocker: usize,
    rejected_warning: usize,
    rejected_hint: usize,
    rejected_critical: usize,
    rejected_not_improved: usize,
    rejected_parse: usize,
    accepted_name: Option<String>,
    accepted_iteration: Option<usize>,
    accepted_details: Vec<String>,
    rejected_rule_hist: BTreeMap<String, usize>,
    han02_repair_variants_checked: usize,
    han02_repair_accepted: bool,
    han02_repair_details: Vec<String>,
    broken_gesture_variants_checked: usize,
    broken_gesture_accepted: bool,
    broken_gesture_details: Vec<String>,
    gauss_gesture_variants_checked: usize,
    gauss_gesture_accepted: bool,
    gauss_gesture_details: Vec<String>,
    gauss_gesture_best_residual: i64,
    gauss_input_fit_points: usize,
    gauss_candidate_raw: usize,
    gauss_candidate_after_topology: usize,
    gauss_candidate_after_rhythm: usize,
    gauss_candidate_after_hand: usize,
    gauss_candidate_after_godel: usize,
    gauss_reject_records: Vec<GaussGestureRejectRecord>,
    gauss_chain_variants_checked: usize,
    gauss_chain_accepted: bool,
    gauss_chain_best_name: Option<String>,
    gauss_chain_best_gain: i64,
    gauss_chain_best_residual: i64,
    gauss_chain_details: Vec<String>,
    gauss_chain_reject_records: Vec<GaussGestureRejectRecord>,
    hybrid_acceptance_ledger: bool,
    hybrid_profile_name: Option<String>,
    hybrid_gauss_chain_net_notes: usize,
    hybrid_broken_gesture_net_notes: usize,
    hybrid_final_visible_gain: usize,
    hybrid_anchor_detail_lines: usize,
    hybrid_neighbor_detail_lines: usize,
    gauss_tail_chain_variants_checked: usize,
    gauss_tail_chain_accepted: bool,
    gauss_tail_chain_name: Option<String>,
    gauss_tail_chain_net_notes: usize,
    gauss_tail_chain_details: Vec<String>,
    economy_constrained_tail_search: bool,
    economy_constrained_tail_checked: usize,
    economy_constrained_tail_floor_gain: usize,
    economy_constrained_tail_best_gain: usize,
    economy_constrained_tail_best_residual: i64,
    economy_constrained_tail_accepted: bool,
    economy_tail_residual_reduction: bool,
    economy_tail_residual_before: i64,
    economy_tail_residual_after: i64,
    economy_tail_residual_savings: i64,
    economy_tail_residual_strategy: String,
    examples: Vec<String>,
}
#[derive(Debug, Clone, Default)]
struct GaussGestureRejectRecord {
    candidate_name: String,
    measure: usize,
    half: usize,
    take: usize,
    residual: i64,
    visible_gain: i64,
    validator_blockers: usize,
    validator_warnings: usize,
    validator_hints: usize,
    validator_critical: usize,
    godel_certified: bool,
}


