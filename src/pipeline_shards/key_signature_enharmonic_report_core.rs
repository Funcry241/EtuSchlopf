// ---- merged from src/pipeline_shards/part_43.rs ----
// v0.10.1477 FinalSectionTonalKeySignatureFunctionalRespellingCanonicalMasterMirror.
// The historical fixed-position key-signature and global pitch-class writers
// remain retired. The existing writer may change either the opening key signature
// when a score-wide, identity-free editorial selector proves one stable tonal
// frame, or exactly one final-section key signature when the already calibrated
// six-channel segmentation audit yields one unique full-evidence boundary, the
// new profile remains dominant through the tail, and the final bass confirms its
// tonic. It never selects by project name or absolute measure number and remains
// fail-closed on modal, returning, non-saving or competing-key conflicts. Only
// key-diatonic spellings and context-proven raised minor leading tones may be
// respelled; sounding pitch, onset, duration, staff and voice stay
// invariant.

use crate::model::key_spelling::{
    diatonic_spelling as functional_key_diatonic_spelling, natural_pitch_class,
    signature_alter as scorewide_signature_default_alter,
};

#[derive(Debug, Clone)]
struct KeySignatureEnharmonicSpellingRenderWriteAudit {
    source_label: String,
    output_path: String,
    evidence_intake_open: bool,
    structural_scope_bound: bool,
    attempted: bool,
    written: bool,
    selected_profile: String,
    global_profile: String,
    source_fifths: Option<i32>,
    target_fifths: Option<i32>,
    final_bass_pc: Option<i32>,
    accidental_cost_open: usize,
    accidental_cost_target: usize,
    accidental_cost_best: usize,
    accidental_saving_percent: i32,
    selection_reason: String,
    e_flat_before: usize,
    e_flat_after: usize,
    b_flat_before: usize,
    b_flat_after: usize,
    d_sharp_before: usize,
    d_sharp_after: usize,
    a_sharp_before: usize,
    a_sharp_after: usize,
    f_natural_before: usize,
    f_natural_after: usize,
    e_sharp_before: usize,
    e_sharp_after: usize,
    respelling_candidates: usize,
    diatonic_respellings: usize,
    minor_leading_respellings: usize,
    chromatic_passing_respellings: usize,
    augmented_sixth_respellings: usize,
    secondary_dominant_respellings: usize,
    complete_major_third_respellings: usize,
    major_third_decision: Option<RenderMajorThirdDecision>,
    u0: U0RenderTonalTrace,
    diatonic_trace: DiatonicDecisionTrace,
    u1a_witness: Option<U1aC3RenderWitness>,
    master_original_respelling_evidence: String,
    first_visible_pitch_before: String,
    first_visible_pitch_after: String,
    last_visible_pitch_before: String,
    last_visible_pitch_after: String,
    parse_before_ok: bool,
    parse_after_ok: bool,
    backup_forward_before_ok: bool,
    backup_forward_after_ok: bool,
    sounding_stable: bool,
    note_count_before: usize,
    note_count_after: usize,
    visible_pitched_before: usize,
    visible_pitched_after: usize,
    visible_rests_before: usize,
    visible_rests_after: usize,
    final_section_mode: bool,
    final_section_boundary: Option<usize>,
    final_section_end: Option<usize>,
    final_section_tail_notes: usize,
    final_section_chromatic_notes: usize,
    final_section_accidental_before: usize,
    final_section_accidental_after: usize,
    final_section_saving_percent: i32,
    hardcoded_measure_logic: bool,
    render_xml_write: bool,
    music_mutation: bool,
    verdict: String,
}

impl Default for KeySignatureEnharmonicSpellingRenderWriteAudit {
    fn default() -> Self {
        Self {
            source_label: String::new(),
            output_path: String::new(),
            evidence_intake_open: false,
            structural_scope_bound: false,
            attempted: false,
            written: false,
            selected_profile: "none".to_string(),
            global_profile: "unbound".to_string(),
            source_fifths: None,
            target_fifths: None,
            final_bass_pc: None,
            accidental_cost_open: 0,
            accidental_cost_target: 0,
            accidental_cost_best: 0,
            accidental_saving_percent: 0,
            selection_reason: "not_evaluated".to_string(),
            e_flat_before: 0,
            e_flat_after: 0,
            b_flat_before: 0,
            b_flat_after: 0,
            d_sharp_before: 0,
            d_sharp_after: 0,
            a_sharp_before: 0,
            a_sharp_after: 0,
            f_natural_before: 0,
            f_natural_after: 0,
            e_sharp_before: 0,
            e_sharp_after: 0,
            respelling_candidates: 0,
            diatonic_respellings: 0,
            minor_leading_respellings: 0,
            chromatic_passing_respellings: 0,
            augmented_sixth_respellings: 0,
            secondary_dominant_respellings: 0,
            complete_major_third_respellings: 0,
            major_third_decision: None,
            u0: U0RenderTonalTrace::default(),
            diatonic_trace: DiatonicDecisionTrace::default(),
            u1a_witness: None,
            master_original_respelling_evidence: String::new(),
            first_visible_pitch_before: "unbound".to_string(),
            first_visible_pitch_after: "unbound".to_string(),
            last_visible_pitch_before: "unbound".to_string(),
            last_visible_pitch_after: "unbound".to_string(),
            parse_before_ok: false,
            parse_after_ok: false,
            backup_forward_before_ok: false,
            backup_forward_after_ok: false,
            sounding_stable: false,
            note_count_before: 0,
            note_count_after: 0,
            visible_pitched_before: 0,
            visible_pitched_after: 0,
            visible_rests_before: 0,
            visible_rests_after: 0,
            final_section_mode: false,
            final_section_boundary: None,
            final_section_end: None,
            final_section_tail_notes: 0,
            final_section_chromatic_notes: 0,
            final_section_accidental_before: 0,
            final_section_accidental_after: 0,
            final_section_saving_percent: 0,
            hardcoded_measure_logic: false,
            render_xml_write: false,
            music_mutation: false,
            verdict: "scorewide_tonal_key_signature_not_attempted".to_string(),
        }
    }
}

#[derive(Debug, Clone, Default)]
struct U0RenderTonalTrace {
    input_sha256: Option<String>,
    keyed_sha256: Option<String>,
    output_sha256: Option<String>,
    material: Option<&'static str>,
    selection: Option<&'static str>,
    producer_reason: Option<&'static str>,
    veto: Option<&'static str>,
    planned_key_operations: usize,
    receipt_key_operations: usize,
    receipt_note_operations: usize,
    major_third_route_enabled: bool,
    original_receipt: bool,
    adopted: bool,
    unchanged_bytes: bool,
    input_material_heads: usize,
    fragments: Vec<U0RenderTonalFragment>,
    candidates: Vec<U0RenderTonalCandidate>,
}

#[derive(Debug, Clone)]
struct U0RenderTonalFragment {
    original: U0RenderTonalOrigin,
    post: Option<U0RenderTonalHead>,
}

#[derive(Debug, Clone)]
struct U0RenderTonalCandidate {
    keyed_span: std::ops::Range<usize>,
    family: &'static str,
    target: (&'static str, i32, i32),
    original: Option<U0RenderTonalOrigin>,
    original_operation: bool,
    post: Option<U0RenderTonalHead>,
}

#[derive(Debug, Clone)]
struct U0RenderTonalOrigin {
    source_event: usize,
    attack: usize,
    input: U0RenderTonalHead,
}

#[derive(Debug, Clone)]
struct U0RenderTonalHead {
    span: std::ops::Range<usize>,
    staff: String,
    step: String,
    alter: i32,
    octave: i32,
    midi: i32,
}

impl U0RenderTonalHead {
    fn at_range(notes: &[AtomicNote], span: std::ops::Range<usize>) -> Option<Self> {
        let index = notes.binary_search_by_key(&(span.start, span.end), |note| {
            (note.note_start, note.note_end)
        }).ok()?;
        let note = &notes[index];
        let pitch = note.pitch.as_ref()?;
        Some(Self { span, staff: note.staff.clone(), step: pitch.step.clone(),
            alter: pitch.alter, octave: pitch.octave, midi: pitch.midi })
    }

    fn label(&self) -> String {
        format!("{}:{}\t{}\t{}:{}:{}\t{}", self.span.start, self.span.end, self.staff,
            self.step, self.alter, self.octave, self.midi)
    }
}

impl U0RenderTonalTrace {
    fn observe_inputs(&mut self, material: Option<&JointReadingOwnerInput>, notes: &[AtomicNote]) {
        let Some(material) = material else { return; };
        self.input_material_heads = material.heads().len();
        self.fragments = material.heads().iter().filter_map(|head| {
            Some(U0RenderTonalFragment {
                original: U0RenderTonalOrigin {
                    source_event: head.source_event_id.0,
                    attack: head.attack_id.0,
                    input: U0RenderTonalHead::at_range(notes, head.source_span.clone())?,
                },
                post: None,
            })
        }).collect();
    }

    fn observe_candidates(
        &mut self,
        key_step: &crate::arrangement::representation_transport::RepresentationStep,
        material: Option<&JointReadingOwnerInput>,
        before_notes: &[AtomicNote],
        plans: &[FunctionalRespellingPlan],
    ) {
        if plans.is_empty() {
            return;
        }
        let originals = material.and_then(|material| {
            let spans = material.heads().iter().map(|head| head.source_span.clone());
            let keyed_spans = key_step.carry_original_ranges(spans).ok()?;
            Some(keyed_spans.into_iter().zip(material.heads()).map(|(range, head)| {
                ((range.start, range.end), head)
            }).collect::<BTreeMap<_, _>>())
        });
        self.candidates = plans.iter().map(|plan| U0RenderTonalCandidate {
            keyed_span: plan.note_start..plan.note_end,
            family: plan.kind.u0_label(),
            target: (plan.step, plan.alter, plan.octave),
            original: originals.as_ref()
                .and_then(|by_range| by_range.get(&(plan.note_start, plan.note_end)))
                .and_then(|head| Some(U0RenderTonalOrigin {
                    source_event: head.source_event_id.0,
                    attack: head.attack_id.0,
                    input: U0RenderTonalHead::at_range(before_notes, head.source_span.clone())?,
                })),
            original_operation: false,
            post: None,
        }).collect();
    }

    fn observe_original_operations(
        &mut self,
        key_step: &crate::arrangement::representation_transport::RepresentationStep,
        note_step: &crate::arrangement::representation_transport::RepresentationStep,
        after_notes: &[AtomicNote],
    ) {
        self.receipt_key_operations = key_step.original_operations().len();
        self.receipt_note_operations = note_step.original_operations().len();
        let written = note_step.original_operations().iter()
            .map(|(range, _)| (range.start, range.end)).collect::<BTreeSet<_>>();
        for candidate in &mut self.candidates {
            candidate.original_operation = written.contains(&(candidate.keyed_span.start, candidate.keyed_span.end));
        }
        let Ok(keyed_ranges) = key_step.carry_original_ranges(
            self.fragments.iter().map(|fragment| fragment.original.input.span.clone()),
        ) else { return; };
        let Ok(post_ranges) = note_step.carry_original_ranges(keyed_ranges) else { return; };
        for (fragment, range) in self.fragments.iter_mut().zip(post_ranges) {
            fragment.post = U0RenderTonalHead::at_range(after_notes, range);
        }
        let by_original_range = self.fragments.iter().filter_map(|fragment| {
            let span = &fragment.original.input.span;
            fragment.post.as_ref().map(|post| ((span.start, span.end), post))
        }).collect::<BTreeMap<_, _>>();
        for candidate in self.candidates.iter_mut().filter(|candidate| candidate.original_operation) {
            candidate.post = candidate.original.as_ref().and_then(|origin| {
                let span = &origin.input.span;
                by_original_range.get(&(span.start, span.end)).map(|&post| post.clone())
            });
        }
    }
}

fn append_u0_render_tonal_trace(out: &mut String, trace: &U0RenderTonalTrace) {
    if trace.input_sha256.is_none() {
        out.push_str("U0Stage\t#66\tnot_applicable\t?\t?\tnot_applicable\tnot_applicable\n");
        return;
    }
    const UNKNOWN_HEAD: &str = "?\t?\t?\t?";
    out.push_format_args(format_args!(
        "U0Stage\t#66\t{}\t{}\t{}\t{}\t{}\n",
        trace.material.unwrap_or("not_observed"),
        trace.input_sha256.as_deref().unwrap_or("?"),
        trace.output_sha256.as_deref().unwrap_or("?"),
        trace.selection.unwrap_or("not_observed"),
        trace.producer_reason.unwrap_or("not_observed"),
    ));
    out.push_format_args(format_args!(
        "U0Receipt\t#66\t{}\t{}\t{}\t{}\t{}\t{}\n",
        trace.original_receipt, trace.adopted, trace.planned_key_operations,
        trace.receipt_key_operations, trace.receipt_note_operations,
        trace.veto.unwrap_or("none"),
    ));
    let major_third = trace.candidates.iter()
        .filter(|candidate| candidate.family == FunctionalRespellingKind::CompleteMajorThird.u0_label());
    let major_third_selected = major_third.clone().count();
    out.push_format_args(format_args!(
        "U0E1eFreeze\t#66\t{}\t{}\t{}\t{}\t{}\tindividual_veto=unavailable\n",
        trace.keyed_sha256.as_deref().unwrap_or("?"), trace.major_third_route_enabled,
        trace.candidates.len() - major_third_selected, major_third_selected,
        major_third.filter(|candidate| candidate.original_operation).count(),
    ));
    let unchanged = trace.unchanged_bytes;
    let receipt_adopted = trace.original_receipt && trace.adopted;
    let post_head_count = if unchanged {
        trace.fragments.len()
    } else if receipt_adopted {
        trace.fragments.iter().filter(|fragment| fragment.post.is_some()).count()
    } else {
        0
    };
    let fragment_reason = if trace.material != Some("bound") {
        "missing_original_material"
    } else if trace.fragments.len() != trace.input_material_heads {
        "incomplete_input_fragment_binding"
    } else if post_head_count != trace.fragments.len() {
        "missing_adopted_post_fragment"
    } else if unchanged {
        "unchanged_document"
    } else {
        "bound_original_receipt"
    };
    out.push_format_args(format_args!(
        "U0FragmentCount\t#66\t{}\t{}\t{}\t{fragment_reason}\n",
        trace.input_material_heads, trace.fragments.len(), post_head_count,
    ));
    for fragment in &trace.fragments {
        let U0RenderTonalOrigin { source_event, attack, input } = &fragment.original;
        let post = if unchanged {
            Some(input)
        } else {
            fragment.post.as_ref().filter(|_| receipt_adopted)
        };
        let status = match (unchanged, post.is_some()) {
            (true, _) => "identical_input",
            (false, true) => "bound_receipt",
            (false, false) => "unknown",
        };
        let post = post.map_or_else(|| UNKNOWN_HEAD.to_owned(), U0RenderTonalHead::label);
        out.push_format_args(format_args!(
            "U0RenderFragment\t#66\t{source_event}\t{attack}\t{}\t{status}\t{post}\n",
            input.label(),
        ));
    }
    for candidate in &trace.candidates {
        let U0RenderTonalCandidate { keyed_span, family, target: (step, alter, octave), original, original_operation, post } = candidate;
        let origin = original.as_ref().map_or_else(|| format!("unknown\t?\t?\t{UNKNOWN_HEAD}"), |origin| {
            format!("bound\t{}\t{}\t{}", origin.source_event, origin.attack, origin.input.label())
        });
        let post = post.as_ref().filter(|_| trace.original_receipt && trace.adopted)
            .map_or_else(|| UNKNOWN_HEAD.to_owned(), U0RenderTonalHead::label);
        out.push_format_args(format_args!(
            "U0Candidate\t#66\t{family}\t{}:{}\t{step}:{alter}:{octave}\t{origin}\t{original_operation}\t{post}\n",
            keyed_span.start, keyed_span.end,
        ));
    }
}

// Shared pure decision of the existing tonal owner. No write or receipt is
// issued here; the original writer still owns adoption and postconditions.
#[derive(Debug, Clone)]
struct TonalSpellingDecision {
    decision: ScorewideTonalKeySignatureDecision,
    scorewide_scope_bound: bool,
    scorewide_attempted: bool,
    final_section: Option<FinalSectionTonalKeyCandidate>,
    selected_profile: Option<TonalEvidenceProfile>,
    target_fifths: Option<i32>,
    selected_measure: Option<usize>,
}

/// Opening-key decision made on the original Seed spelling and carried by the
/// chosen Seed. The profile keeps its mode even though the generated key tag
/// is a plain signature without a MusicXML mode.
#[derive(Debug, Clone)]
pub(crate) struct SeedOpeningTonality {
    decision: ScorewideTonalKeySignatureDecision,
    diatonic_emission: bool,
}

impl Default for SeedOpeningTonality {
    fn default() -> Self {
        Self {
            decision: ScorewideTonalKeySignatureDecision {
                reason: "seed_opening_not_observed",
                ..ScorewideTonalKeySignatureDecision::default()
            },
            diatonic_emission: false,
        }
    }
}

impl SeedOpeningTonality {
    pub(crate) fn inferred_key(&self) -> Option<(i32, bool)> {
        self.decision.candidate.map(|profile| (profile.fifths, profile.minor))
    }

    pub(crate) fn record_diatonic_emission(&mut self, emitted: bool) {
        self.diatonic_emission = emitted;
    }
}

pub(crate) fn seed_opening_tonality(xml: &str, profile_allowed: bool) -> SeedOpeningTonality {
    let profile_allowed = profile_allowed
        && plain_single_part_opening_key(xml).is_some_and(|(_, fifths)| fifths == 0);
    let notes = parse_atomic_notes(xml);
    SeedOpeningTonality {
        decision: scorewide_tonal_key_signature_decision_with_bass(
            xml,
            &notes,
            scorewide_terminal_pitches,
            profile_allowed,
        ),
        diatonic_emission: false,
    }
}

#[derive(Debug, Clone)]
struct DiatonicDecisionObservation {
    position: Option<i32>,
    decision: &'static str,
}

#[derive(Debug, Clone)]
struct DiatonicDecisionTrace {
    target_fifths: Option<i32>,
    scope: &'static str,
    reason: &'static str,
    observations: BTreeMap<(usize, usize), DiatonicDecisionObservation>,
    verified_seed_outputs: BTreeSet<(usize, usize)>,
    unbound_candidates: usize,
}

impl Default for DiatonicDecisionTrace {
    fn default() -> Self {
        Self {
            target_fifths: None,
            scope: "not_observed",
            reason: "owner_not_reached",
            observations: BTreeMap::new(),
            verified_seed_outputs: BTreeSet::new(),
            unbound_candidates: 0,
        }
    }
}

impl DiatonicDecisionTrace {
    fn for_tonal(tonal: &TonalSpellingDecision) -> Self {
        Self {
            target_fifths: tonal.target_fifths.filter(|_| tonal.scorewide_attempted),
            scope: if tonal.scorewide_attempted { "scorewide_key" } else { "not_applicable" },
            reason: tonal.decision.reason,
            ..Self::default()
        }
    }

    fn record_at_plan_input(
        &mut self,
        key_step: &crate::arrangement::representation_transport::RepresentationStep,
    ) {
        let notes = parse_atomic_notes(key_step.original_documents().0);
        let ranges = notes.iter().filter(|note| note.pitch.is_some())
            .map(|note| note.note_start..note.note_end).collect::<Vec<_>>();
        let mut keyed = std::mem::take(&mut self.observations);
        if let Ok(transported) = key_step.carry_original_ranges(ranges.iter().cloned()) {
            self.observations = ranges.into_iter().zip(transported).filter_map(|(before, after)| {
                let observation = keyed.remove(&(after.start, after.end))?;
                Some(((before.start, before.end), observation))
            }).collect();
        }
        self.unbound_candidates = keyed.len();
    }

    fn record_plan_outcome(&mut self, plan: &FunctionalRespellingPlan, outcome: &'static str) {
        if plan.kind == FunctionalRespellingKind::Diatonic
            && let Some(observation) = self.observations.get_mut(&(plan.note_start, plan.note_end))
        {
            observation.decision = outcome;
        }
    }
}

#[cfg(test)]
fn derive_tonal_spelling_decision(xml: &str, notes: &[AtomicNote]) -> TonalSpellingDecision {
    compose_tonal_spelling_decision(xml, notes, scorewide_tonal_key_signature_decision(xml, notes))
}

fn derive_carried_tonal_spelling_decision(
    xml: &str,
    notes: &[AtomicNote],
    choice: &SeedOpeningTonality,
) -> TonalSpellingDecision {
    let mut decision = choice.decision.clone();
    if let Some(profile) = decision.candidate
        && plain_single_part_opening_key(xml) != decision.opening_measure.map(|measure| (measure, profile.fifths))
    {
        decision.candidate = None;
        decision.reason = "seed_opening_carrier_mismatch";
        return TonalSpellingDecision {
            decision,
            scorewide_scope_bound: false,
            scorewide_attempted: false,
            final_section: None,
            selected_profile: None,
            target_fifths: None,
            selected_measure: None,
        };
    }
    compose_tonal_spelling_decision(xml, notes, decision)
}

fn compose_tonal_spelling_decision(
    xml: &str,
    notes: &[AtomicNote],
    decision: ScorewideTonalKeySignatureDecision,
) -> TonalSpellingDecision {
    let scorewide_target = decision.candidate.map(|profile| profile.fifths);
    let scorewide_scope_bound = decision.candidate.is_some()
        && decision.opening_measure.is_some()
        && decision.source_fifths == Some(0);
    let scorewide_attempted = scorewide_scope_bound
        && scorewide_target.is_some()
        && scorewide_target != decision.source_fifths;
    let final_section = if scorewide_attempted {
        None
    } else {
        final_section_tonal_key_candidate(xml, notes)
    };
    let selected_profile = decision
        .candidate
        .or_else(|| final_section.as_ref().map(|candidate| candidate.profile));
    let target_fifths = selected_profile.map(|profile| profile.fifths);
    let selected_measure = if scorewide_attempted {
        decision.opening_measure
    } else {
        final_section.as_ref().map(|candidate| candidate.boundary_measure)
    };
    TonalSpellingDecision { decision, scorewide_scope_bound, scorewide_attempted, final_section, selected_profile, target_fifths, selected_measure }
}

fn plain_single_part_opening_key(xml: &str) -> Option<(usize, i32)> {
    let document = roxmltree::Document::parse(xml).ok()?;
    let mut parts = document.root_element().children().filter(|node| node.has_tag_name("part"));
    let part = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    let opening = part.children().find(|node| node.has_tag_name("measure"))?;
    let number = opening.attribute("number")?.parse().ok()?;
    let mut keys = opening.children()
        .take_while(|node| !matches!(node.tag_name().name(), "note" | "forward" | "backup"))
        .filter(|node| node.has_tag_name("attributes"))
        .flat_map(|attributes| attributes.children().filter(|node| node.has_tag_name("key")));
    let key = keys.next()?;
    if keys.next().is_some() || key.attributes().len() != 0 {
        return None;
    }
    let mut fields = key.children().filter(roxmltree::Node::is_element);
    let fifths = fields.next().filter(|node| node.has_tag_name("fifths"))?
        .text()?.trim().parse().ok()?;
    fields.next().is_none().then_some((number, fifths))
}

// The selector here owns only spellings in one already bound, traditional
// signature. Existing selection of a new signature keeps its separate route.
fn bound_key_diatonic_plans(
    xml: &str,
    notes: &[AtomicNote],
    material: Option<&JointReadingOwnerInput>,
) -> Option<(Vec<FunctionalRespellingPlan>, i32)> {
    bound_key_spelling_plans(xml, notes, material, false)
}

fn bound_key_render_spelling_plans(
    xml: &str,
    notes: &[AtomicNote],
    material: Option<&JointReadingOwnerInput>,
) -> Option<(Vec<FunctionalRespellingPlan>, i32)> {
    bound_key_spelling_plans(xml, notes, material, true)
}

fn bound_key_spelling_plans(
    xml: &str,
    notes: &[AtomicNote],
    material: Option<&JointReadingOwnerInput>,
    include_complete_major_third: bool,
) -> Option<(Vec<FunctionalRespellingPlan>, i32)> {
    use std::collections::BTreeMap;
    let document = roxmltree::Document::parse(xml).ok()?;
    let parts = document.root_element().children()
        .filter(|node| node.has_tag_name("part")).collect::<Vec<_>>();
    let [part] = parts.as_slice() else { return None; };
    let (fifths, minor) = bound_single_key_signature(*part)?;

    let nodes = part.descendants().filter(|node| node.has_tag_name("note"))
        .map(|node| (node.range().start, node)).collect::<BTreeMap<_, _>>();
    let mut plans = functional_respelling_plans_for_tonal_frame_from_measure(xml, fifths, 0, false, None)
        .into_iter().filter(|plan| !plan.kind.bound_harmonic())
        .map(|plan| (plan.note_start, plan)).collect::<BTreeMap<_, _>>();
    plans.extend(bound_chromatic_passing_plans(notes, &nodes, fifths, None)
        .into_iter().map(|plan| (plan.note_start, plan)));
    let eligible = |plan: &FunctionalRespellingPlan| nodes.get(&plan.note_start).is_some_and(|note|
        note.range().end == plan.note_end && !note.descendants().any(|node|
            node.has_tag_name("accidental-mark") || (node.has_tag_name("accidental")
                && node.attributes().len() != 0)));
    plans.retain(|_, plan| eligible(plan));
    let groups = if !minor {
        insert_bound_harmonic_groups(*part, notes, &nodes, fifths, &mut plans)
    } else {
        Vec::new()
    };
    let material = material.filter(|material| material.binds(xml));
    let original_ranges = material.map(|material|
        material.heads().iter().map(|head| head.source_span.clone()).collect::<Vec<_>>());
    let coherent = coherent_render_respelling_plans(
        notes, &nodes, plans, material.zip(original_ranges.as_deref()), None,
    );
    let mut settled = retain_complete_harmonic_groups(coherent, groups);
    if include_complete_major_third {
        extend_major_third_plans(*part, notes, &nodes, fifths, &mut settled);
    }
    Some((settled, fifths))
}

fn bound_single_key_signature(part: roxmltree::Node<'_, '_>) -> Option<(i32, bool)> {
    let first_measure = part.children().find(|node| node.has_tag_name("measure"))?;
    let keys = part.descendants().filter(|node| node.has_tag_name("key")).collect::<Vec<_>>();
    let [key] = keys.as_slice() else { return None; };
    let first_cursor = first_measure.children().find(|node|
        node.has_tag_name("note") || node.has_tag_name("backup") || node.has_tag_name("forward"));
    if first_cursor.is_some_and(|node| node.range().start < key.range().end)
        || key.attribute("number").is_some()
        || !key.parent().is_some_and(|attributes| attributes.has_tag_name("attributes")
            && attributes.parent() == Some(first_measure))
        || key.children().any(|node| node.is_element() && !matches!(node.tag_name().name(), "fifths" | "mode"))
    {
        return None;
    }
    let fifths_nodes = key.children().filter(|node| node.has_tag_name("fifths")).collect::<Vec<_>>();
    let [fifths] = fifths_nodes.as_slice() else { return None; };
    let fifths = fifths.text()?.trim().parse::<i32>().ok()?;
    let modes = key.children().filter(|node| node.has_tag_name("mode")).collect::<Vec<_>>();
    if !(-7..=7).contains(&fifths) || modes.len() > 1
        || modes.first().is_some_and(|node| !matches!(node.text(), Some("major" | "minor")))
        || fifths == 0 && modes.is_empty()
    {
        return None;
    }
    Some((fifths, modes.first().is_some_and(|node| node.text() == Some("minor"))))
}

fn insert_bound_harmonic_groups(
    part: roxmltree::Node<'_, '_>, notes: &[AtomicNote],
    nodes: &BTreeMap<usize, roxmltree::Node<'_, '_>>, fifths: i32,
    plans: &mut BTreeMap<usize, FunctionalRespellingPlan>,
) -> Vec<Vec<usize>> {
    insert_harmonic_group_plans(bound_harmonic_groups(part, notes, nodes, fifths), nodes, plans)
}

fn extend_major_third_plans(
    part: roxmltree::Node<'_, '_>, notes: &[AtomicNote],
    nodes: &BTreeMap<usize, roxmltree::Node<'_, '_>>, fifths: i32,
    plans: &mut Vec<FunctionalRespellingPlan>,
) {
    let established = plans.iter().map(|plan| (plan.note_start, plan)).collect::<BTreeMap<_, _>>();
    // Each major-third group reads the same independently settled tonal plan.
    let groups = part.children().filter(|node| node.has_tag_name("measure"))
        .flat_map(|measure| {
            // Raw cursor ticks are comparable only under one divisions
            // value across the complete local written clock.
            if measure.children().skip_while(|node| !matches!(node.tag_name().name(), "note" | "backup" | "forward"))
                .any(|node| node.has_tag_name("attributes") && node.children().any(|child| child.has_tag_name("divisions")))
            {
                return Vec::new();
            }
            let range = measure.range();
            let first = notes.partition_point(|note| note.note_start < range.start);
            let last = notes.partition_point(|note| note.note_start < range.end);
            let measure_notes = &notes[first..last];
            complete_major_third_scope_groups(measure_notes, fifths, nodes, &established)
                .into_iter().filter(|group| major_third_group_preserves_chords(
                    measure_notes, &established, group))
                .flatten().collect()
        }).collect::<Vec<_>>();
    plans.extend(groups);
    plans.sort_unstable_by_key(|plan| std::cmp::Reverse(plan.note_start));
}

fn effective_render_spelling<'a>(
    note: &AtomicNote, pitch: &'a Pitch, plans: &BTreeMap<usize, &'a FunctionalRespellingPlan>,
) -> (&'a str, i32, i32) {
    plans.get(&note.note_start).map_or((pitch.step.as_str(), pitch.alter, pitch.octave),
        |plan| (plan.step, plan.alter, plan.octave))
}

fn major_third_group_preserves_chords(
    notes: &[AtomicNote], established: &BTreeMap<usize, &FunctionalRespellingPlan>,
    group: &[FunctionalRespellingPlan],
) -> bool {
    let local = group.iter().map(|plan| (plan.note_start, plan)).collect::<BTreeMap<_, _>>();
    group.iter().all(|plan| {
        let Ok(index) = notes.binary_search_by_key(&plan.note_start, |note| note.note_start)
            else { return false; };
        let Some(pitch) = &notes[index].pitch else { return false; };
        let first = notes[..=index].iter().rposition(|note| !note.is_chord).unwrap_or(index);
        let head_count = notes[index + 1..].iter().take_while(|note| note.is_chord).count();
        notes[first..=index + head_count].iter().all(|note| {
            let Some(peer) = note.pitch.as_ref().filter(|peer| peer.midi == pitch.midi)
                else { return true; };
            let spelling = local.get(&note.note_start).map_or_else(
                || effective_render_spelling(note, peer, established),
                |plan| (plan.step, plan.alter, plan.octave));
            spelling == (plan.step, plan.alter, plan.octave)
        })
    })
}

fn complete_major_third_scope_groups(
    notes: &[AtomicNote], fifths: i32,
    nodes: &BTreeMap<usize, roxmltree::Node<'_, '_>>,
    established: &BTreeMap<usize, &FunctionalRespellingPlan>,
) -> Vec<Vec<FunctionalRespellingPlan>> {
    // One wrong third can be part of two indivisible scopes: its sounding
    // chord and the printed staff's measure-wide pitch-class spelling.
    let groups = complete_major_third_groups(notes, fifths, nodes, established).into_iter()
        .filter(|group| group.iter().all(|plan| harmonic_group_has_writable_head(plan, nodes)))
        .collect::<Vec<_>>();
    if groups.is_empty() {
        return Vec::new();
    }
    let scope_by_note = notes.iter().filter(|note| note.visible).filter_map(|note| {
        Some((note.note_start, (note.staff.as_str(), note.pitch.as_ref()?.midi.rem_euclid(12))))
    }).collect::<BTreeMap<_, _>>();
    let mut groups_by_scope = BTreeMap::<_, Vec<usize>>::new();
    for (index, group) in groups.iter().enumerate() {
        for plan in group {
            groups_by_scope.entry(scope_by_note[&plan.note_start]).or_default().push(index);
        }
    }
    let mut seen = BTreeSet::new();
    let mut closed = Vec::new();
    for index in 0..groups.len() {
        if seen.contains(&index) {
            continue;
        }
        let mut pending = vec![index];
        let mut bundle = Vec::new();
        while let Some(next) = pending.pop() {
            if !seen.insert(next) {
                continue;
            }
            for plan in &groups[next] {
                let scope = scope_by_note[&plan.note_start];
                pending.extend(&groups_by_scope[&scope]);
                bundle.push(plan.clone());
            }
        }
        let mut target_by_scope = BTreeMap::new();
        if !bundle.iter().all(|plan| {
            let scope = scope_by_note[&plan.note_start];
            let target = (plan.step, plan.alter);
            target_by_scope.insert(scope, target).is_none_or(|previous| previous == target)
        }) {
            continue;
        }
        let proposed = bundle.iter().map(|plan| plan.note_start).collect::<BTreeSet<_>>();
        if notes.iter().filter(|note| note.visible).all(|note| {
            let Some(pitch) = note.pitch.as_ref() else { return true; };
            let scope = (note.staff.as_str(), pitch.midi.rem_euclid(12));
            let (step, alter, _) = effective_render_spelling(note, pitch, established);
            target_by_scope.get(&scope).is_none_or(|&target|
                (step, alter) == target || proposed.contains(&note.note_start))
        }) {
            closed.push(bundle);
        }
    }
    closed
}

fn harmonic_group_plan_eligible(
    plan: &FunctionalRespellingPlan,
    nodes: &BTreeMap<usize, roxmltree::Node<'_, '_>>,
    established: &BTreeMap<usize, FunctionalRespellingPlan>,
) -> bool {
    !established.contains_key(&plan.note_start)
        && harmonic_group_has_writable_head(plan, nodes)
}

fn harmonic_group_has_writable_head(
    plan: &FunctionalRespellingPlan, nodes: &BTreeMap<usize, roxmltree::Node<'_, '_>>,
) -> bool {
    nodes.get(&plan.note_start).is_some_and(|note| note.range().end == plan.note_end
            && !note.descendants().any(|node| matches!(node.tag_name().name(),
                "tie" | "tied" | "accidental-mark" | "grace")
                || node.has_tag_name("accidental") && node.attributes().len() != 0))
}

fn insert_harmonic_group_plans(
    groups_in_score: Vec<Vec<FunctionalRespellingPlan>>,
    nodes: &BTreeMap<usize, roxmltree::Node<'_, '_>>,
    plans: &mut BTreeMap<usize, FunctionalRespellingPlan>,
) -> Vec<Vec<usize>> {
    let mut groups = Vec::new();
    for group in groups_in_score {
        if group.iter().all(|plan| harmonic_group_plan_eligible(plan, nodes, plans)) {
            groups.push(group.iter().map(|plan| plan.note_start).collect::<Vec<_>>());
            plans.extend(group.into_iter().map(|plan| (plan.note_start, plan)));
        }
    }
    groups
}

fn retain_complete_harmonic_groups(
    mut coherent: Vec<FunctionalRespellingPlan>, groups: Vec<Vec<usize>>,
) -> Vec<FunctionalRespellingPlan> {
    if groups.is_empty() { return coherent; }
    let retained: BTreeSet<_> = coherent.iter().map(|plan| plan.note_start).collect();
    let rejected: BTreeSet<_> = groups.into_iter()
        .filter(|group| !group.iter().all(|start| retained.contains(start)))
        .flatten().collect();
    coherent.retain(|plan| !rejected.contains(&plan.note_start));
    coherent
}

fn bound_harmonic_groups(
    part: roxmltree::Node<'_, '_>, notes: &[AtomicNote],
    nodes: &BTreeMap<usize, roxmltree::Node<'_, '_>>, fifths: i32,
) -> Vec<Vec<FunctionalRespellingPlan>> {
    let measures = part.children().filter(|node| node.has_tag_name("measure"))
        .map(|measure| {
            let range = measure.range();
            let first = notes.partition_point(|note| note.note_start < range.start);
            let last = notes.partition_point(|note| note.note_start < range.end);
            &notes[first..last]
        }).collect::<Vec<_>>();
    measures.windows(2).flat_map(|pair| [
        (fifths != 0).then(|| augmented_sixth_group(pair[0], pair[1], fifths)).flatten(),
        bound_secondary_dominant_group(pair[0], pair[1], nodes, fifths),
    ]).flatten().collect()
}

fn bound_secondary_dominant_group(
    measure: &[AtomicNote], next: &[AtomicNote],
    nodes: &BTreeMap<usize, roxmltree::Node<'_, '_>>, fifths: i32,
) -> Option<Vec<FunctionalRespellingPlan>> {
    const LETTERS: [&str; 7] = ["C", "D", "E", "F", "G", "A", "B"];
    let tonic = (7 * fifths).rem_euclid(12);
    let applied_root = (tonic + 2).rem_euclid(12);
    let target_class = (applied_root + 4).rem_euclid(12);
    let dominant = (tonic + 7).rem_euclid(12);
    let (root_letter, _) = functional_key_diatonic_spelling(fifths, applied_root)?;
    let root_index = LETTERS.iter().position(|&step| step == root_letter)?;
    let third_letter = LETTERS[(root_index + 2) % 7];
    let third_alter = scorewide_signature_default_alter(fifths, third_letter) + 1;
    let (old_letter, old_alter) = functional_key_diatonic_spelling(fifths, dominant)?;
    if third_alter > 1 || functional_key_diatonic_spelling(fifths, target_class).is_some() {
        return None;
    }
    let targets = measure.iter().filter(|note| note.pitch.as_ref().is_some_and(|pitch|
        pitch.midi.rem_euclid(12) == target_class)).collect::<Vec<_>>();
    if targets.len() < 3 { return None; }

    let attacks = measure.iter().filter(|note| note.duration > 0 && note.pitch.is_some())
        .map(|note| note.start).collect::<BTreeSet<_>>();
    let acoustic = |at| sounding_at(measure, at);
    let applied_triad = pitch_mask(&[0, 4, 7]);
    let mut initial = attacks.iter().copied().filter(|&at|
        sounding_mask(&acoustic(at), applied_root) == applied_triad);
    let start = initial.next()?;
    if initial.next().is_some() { return None; }
    let beginning = acoustic(start);
    let (bass, _) = lowest_sounding(&beginning)?;
    if !beginning.iter().any(|(note, pitch)| note.visible
        && pitch.midi.rem_euclid(12) == applied_root
        && functional_key_diatonic_spelling(fifths, pitch.midi) == Some((pitch.step.as_str(), pitch.alter)))
        || !beginning.iter().any(|(note, pitch)| note.visible && note.staff == bass.staff
            && note.start == start && pitch.midi.rem_euclid(12) == target_class)
    {
        return None;
    }

    // The first new bass function closes the applied-dominant segment. A
    // ninth may decorate the continued harmony but cannot establish it.
    let applied = applied_triad | pitch_mask(&[10]);
    let allowed_applied = applied | pitch_mask(&[2]);
    let mut transition = None;
    let mut after_mask = 0;
    let expected_dominant = pitch_mask(&[0, 4, 7, 10]);
    for at in attacks.into_iter().filter(|&at| at >= start) {
        let sounding = acoustic(at);
        let (low, low_pitch) = lowest_sounding(&sounding)?;
        if low.staff != bass.staff { return None; }
        let bass_mask = pitch_mask(&[(low_pitch.midi - applied_root).rem_euclid(12)]);
        if transition.is_none() && bass_mask & applied_triad != 0 {
            if sounding_mask(&sounding, applied_root) & !allowed_applied != 0 { return None; }
        } else {
            let current = sounding_mask(&sounding, dominant);
            if transition.is_none() {
                let established_dominant = pitch_mask(&[0, 4, 10]);
                if low.start != at || low_pitch.midi.rem_euclid(12) != dominant
                    || current & established_dominant != established_dominant
                {
                    return None;
                }
                transition = Some(at);
            }
            if low_pitch.midi.rem_euclid(12) != dominant { return None; }
            after_mask |= current;
        }
    }
    let transition = transition?;
    if after_mask != expected_dominant { return None; }
    let arriving = sounding_at(next, 0);
    let (arriving_bass, arriving_pitch) = lowest_sounding(&arriving)?;
    let arrival_mask = sounding_mask(&arriving, tonic);
    if arriving_bass.staff != bass.staff || arriving_bass.start != 0
        || arriving_pitch.midi.rem_euclid(12) != tonic
        || arrival_mask & pitch_mask(&[0, 4]) != pitch_mask(&[0, 4])
        || arrival_mask & !applied_triad != 0
    {
        return None;
    }

    let first_lower = targets.iter().copied().find(|note| note.staff == bass.staff
        && note.start == start && note.duration > 0)?;
    let low_pitch = first_lower.pitch.as_ref()?.midi;
    let mut low_attacks = BTreeSet::new();
    for &note in &targets {
        let pitch = note.pitch.as_ref()?;
        // A grace head cannot inherit the spelling in this writer. Refuse
        // its whole group so the ordinary notes cannot change in isolation.
        if !note.visible || note.duration <= 0 || note.start < start || note.start >= transition
            || note.tie_start || note.tie_stop
            || pitch.step != old_letter || pitch.alter != old_alter - 1
        {
            return None;
        }
        if note.staff == bass.staff && (pitch.midi != low_pitch
            || note.start.checked_add(note.duration)? > transition || !low_attacks.insert(note.start))
        {
            return None;
        }
    }
    if low_attacks.len() < 2 { return None; }
    for &note in &targets {
        if note.staff == bass.staff { continue; }
        if note.start == start || !low_attacks.contains(&note.start)
            || note.pitch.as_ref()?.midi != low_pitch + 12
            || !secondary_dominant_upper_host(note, measure, nodes, (tonic + 4).rem_euclid(12))
        {
            return None;
        }
    }
    if !targets.iter().any(|note| note.staff != bass.staff) { return None; }

    // Diatonic notes after the change of function keep their pitch and any
    // explicit accidentals. Within the segment another use of either written
    // position would compete with the group.
    if measure.iter().any(|note| note.pitch.as_ref().is_some_and(|pitch|
        pitch.midi.rem_euclid(12) != target_class
            && (pitch.step == old_letter || pitch.step == third_letter)
            && targets.iter().any(|target| target.staff == note.staff
                && target.pitch.as_ref().is_some_and(|written| written.octave == pitch.octave))
            && (note.start < transition || functional_key_diatonic_spelling(fifths, pitch.midi)
                != Some((pitch.step.as_str(), pitch.alter)))))
    {
        return None;
    }
    targets.into_iter().map(|note| {
        let pitch = note.pitch.as_ref()?;
        let octave = functional_respelling_octave(pitch.midi, third_letter, third_alter, pitch.octave)?;
        Some(FunctionalRespellingPlan { note_start: note.note_start, note_end: note.note_end,
            step: third_letter, alter: third_alter, octave, kind: FunctionalRespellingKind::SecondaryDominant })
    }).collect()
}

fn sounding_at(notes: &[AtomicNote], at: i64) -> Vec<(&AtomicNote, &Pitch)> {
    notes.iter().filter(|note| note.duration > 0 && note.start <= at
        && note.start.checked_add(note.duration).is_some_and(|end| at < end))
        .filter_map(|note| note.pitch.as_ref().map(|pitch| (note, pitch))).collect()
}

fn complete_major_third_groups(
    notes: &[AtomicNote], fifths: i32,
    nodes: &BTreeMap<usize, roxmltree::Node<'_, '_>>,
    established: &BTreeMap<usize, &FunctionalRespellingPlan>,
) -> Vec<Vec<FunctionalRespellingPlan>> {
    const LETTERS: [&str; 7] = ["C", "D", "E", "F", "G", "A", "B"];
    let attacks: BTreeSet<_> = notes.iter().filter(|note| note.visible && note.duration > 0
        && note.pitch.as_ref().is_some_and(|pitch| functional_key_diatonic_spelling(fifths, pitch.midi).is_none()))
        .map(|note| note.start).collect();
    attacks.into_iter().filter_map(|at| {
        let sounding = sounding_at(notes, at);
        if sounding.iter().any(|(note, pitch)| !(0..=127).contains(&pitch.midi)
            || nodes.get(&note.note_start).is_none_or(|node| node.range().end != note.note_end
                || node.children().any(|child| child.has_tag_name("grace") || child.has_tag_name("cue"))))
        {
            return None;
        }
        let triad = pitch_mask(&[0, 4, 7]);
        let root = (0..12).find(|&root| sounding_mask(&sounding, root) == triad)?;
        let (root_step, root_alter) = functional_key_diatonic_spelling(fifths, root)?;
        let root_index = LETTERS.iter().position(|&step| step == root_step)?;
        let third = (root + 4).rem_euclid(12);
        if functional_key_diatonic_spelling(fifths, third).is_some() {
            return None;
        }
        let fifth = (root + 7).rem_euclid(12);
        let third_step = LETTERS[(root_index + 2) % 7];
        let fifth_step = LETTERS[(root_index + 4) % 7];
        let chromatic_alter = |pitch_class: i32, step| {
            let alter = (pitch_class - natural_pitch_class(step)? + 6).rem_euclid(12) - 6;
            (-1..=1).contains(&alter).then_some(alter)
        };
        let third_alter = chromatic_alter(third, third_step)?;
        let fifth_alter = chromatic_alter(fifth, fifth_step)?;
        let proves_spelling = |pc, step, alter| {
            sounding.iter().any(|(note, pitch)| note.visible && pitch.midi.rem_euclid(12) == pc)
                && sounding.iter().filter(|(note, pitch)| note.visible && pitch.midi.rem_euclid(12) == pc)
                    .all(|(note, pitch)| {
                        let (written, accidental, _) = effective_render_spelling(note, pitch, established);
                        (written, accidental) == (step, alter)
                    })
        };
        if !proves_spelling(root, root_step, root_alter)
            || !proves_spelling(fifth, fifth_step, fifth_alter)
        {
            return None;
        }
        let group = sounding.iter().filter(|(note, pitch)| {
            let (step, alter, _) = effective_render_spelling(note, pitch, established);
            pitch.midi.rem_euclid(12) == third && (step, alter) != (third_step, third_alter)
        })
            .map(|(note, pitch)| {
                if !note.visible || note.start != at || note.tie_start || note.tie_stop
                    || established.contains_key(&note.note_start)
                {
                    return None;
                }
                let octave = functional_respelling_octave(pitch.midi, third_step, third_alter, pitch.octave)?;
                Some(FunctionalRespellingPlan { note_start: note.note_start, note_end: note.note_end,
                    step: third_step, alter: third_alter, octave, kind: FunctionalRespellingKind::CompleteMajorThird })
            }).collect::<Option<Vec<_>>>()?;
        (!group.is_empty()).then_some(group)
    }).collect()
}

fn lowest_sounding<'a>(sounding: &[(&'a AtomicNote, &'a Pitch)]) -> Option<(&'a AtomicNote, &'a Pitch)> {
    let lowest = sounding.iter().copied().min_by_key(|(_, pitch)| pitch.midi)?;
    (!sounding.iter().any(|(note, pitch)| pitch.midi == lowest.1.midi
        && note.staff != lowest.0.staff)).then_some(lowest)
}

fn pitch_mask(intervals: &[i32]) -> u16 {
    intervals.iter().fold(0, |mask, interval| mask | 1 << interval)
}

fn sounding_mask(sounding: &[(&AtomicNote, &Pitch)], root: i32) -> u16 {
    sounding.iter().fold(0, |mask, (_, pitch)| mask | 1 << (pitch.midi - root).rem_euclid(12))
}

fn secondary_dominant_upper_host(
    note: &AtomicNote, measure: &[AtomicNote], nodes: &BTreeMap<usize, roxmltree::Node<'_, '_>>,
    host_class: i32,
) -> bool {
    let Some(node) = nodes.get(&note.note_start) else { return false; };
    let neighbor = if note.is_chord { node.prev_sibling_element() }
        else { node.next_sibling_element() };
    let Some(neighbor) = neighbor.filter(|neighbor| neighbor.has_tag_name("note")) else { return false; };
    let Ok(index) = measure.binary_search_by_key(&neighbor.range().start, |note| note.note_start)
    else { return false; };
    let host = &measure[index];
    host.visible && !host.tie_stop && host.duration > 0 && host.start == note.start
        && host.staff == note.staff && host.voice == note.voice && host.run == note.run
        && host.pitch.as_ref().is_some_and(|pitch| pitch.midi.rem_euclid(12) == host_class)
        && note.duration == host.duration && note.is_chord != host.is_chord
}

fn augmented_sixth_group(
    measure: &[AtomicNote], next: &[AtomicNote], fifths: i32,
) -> Option<Vec<FunctionalRespellingPlan>> {
    const STEPS: [&str; 7] = ["C", "D", "E", "F", "G", "A", "B"];
    let end = measure.iter().filter_map(|note| note.start.checked_add(note.duration)).max()?;
    let tonic = (7 * fifths).rem_euclid(12);
    // The French sixth resolves outward at the barline to the dominant bass
    // of a tonic six-four. The two complete voicings bind the harmonic reading.
    let mut boundaries = measure.chunk_by(|_, right| right.is_chord).filter_map(|chord| {
        let close = four_attack_chord(chord)?;
        let base = close[0].midi;
        if chord[0].start.checked_add(chord[0].duration) != Some(end)
            || (base + 4).rem_euclid(12) != tonic
            || close.map(|pitch| pitch.midi - base) != [0, 4, 6, 10]
        {
            return None;
        }
        let mut resolutions = next.chunk_by(|_, right| right.is_chord).filter_map(|resolution| {
            let open = four_attack_chord(resolution)?;
            (resolution[0].start == 0 && resolution[0].staff == chord[0].staff
                && resolution[0].voice == chord[0].voice
                && open.map(|pitch| pitch.midi - base) == [-1, 4, 8, 11]
                && open.iter().all(|pitch| functional_key_diatonic_spelling(fifths, pitch.midi)
                    == Some((pitch.step.as_str(), pitch.alter))))
                .then_some(open[3])
        });
        let destination = resolutions.next()?;
        resolutions.next().is_none().then_some((chord, close, destination))
    });
    let (closing, close, destination) = boundaries.next()?;
    if boundaries.next().is_some() { return None; }
    let bass = &closing[0];
    let relative_letter = STEPS.iter().position(|&step| step == close[0].step)?;
    let raised_letter = relative_letter + 5;
    let step = STEPS[raised_letter % 7];
    let octave = close[0].octave.checked_add((raised_letter / 7) as i32)?;
    let pitch = close[3].midi;
    let alter = pitch - (octave + 1) * 12 - natural_pitch_class(step)?;
    if alter != 1 || functional_key_diatonic_spelling(fifths, pitch).is_some() || destination.alter <= -1 {
        return None;
    }
    let initial = measure.iter().filter(|note| note.start == 0 && note.duration > 0)
        .filter_map(|note| note.pitch.as_ref().map(|pitch| (note, pitch))).collect::<Vec<_>>();
    let root_class = (close[0].midi + 6).rem_euclid(12);
    let initial_intervals = initial.iter().map(|(_, head)|
        (head.midi - root_class).rem_euclid(12)).collect::<BTreeSet<_>>();
    let (_, initial_root) = initial.iter().find(|(note, head)| note.staff == bass.staff
        && note.visible && !note.tie_stop && head.midi.rem_euclid(12) == root_class)?;
    let initial_letter = STEPS.iter().position(|&letter| letter == initial_root.step)?;
    if !matches!(initial_intervals.into_iter().collect::<Vec<_>>().as_slice(),
        [0, 4, 7] | [0, 4, 7, 10]) || STEPS[(initial_letter + 2) % 7] != step
        || functional_key_diatonic_spelling(fifths, initial_root.midi)
            != Some((initial_root.step.as_str(), initial_root.alter))
        || initial.iter().any(|(_, head)| head.midi.rem_euclid(12) == root_class
            && (head.step.as_str(), head.alter) != (initial_root.step.as_str(), initial_root.alter))
    {
        return None;
    }

    // Every sounding occurrence of the chromatic class must be one of the
    // uninterrupted low attacks or a phase-aligned octave doubling above it.
    let mut low = Vec::new();
    let mut high = Vec::new();
    for note in measure {
        let Some(current) = note.pitch.as_ref() else { continue; };
        if current.midi.rem_euclid(12) != pitch.rem_euclid(12) { continue; }
        if !note.visible || note.duration <= 0 || note.tie_start || note.tie_stop
            || current.step != destination.step || current.alter != destination.alter - 1
        {
            return None;
        }
        if current.midi == pitch && note.staff == bass.staff && note.voice == bass.voice {
            low.push(note);
        } else if current.midi == pitch + 12 && note.staff != bass.staff {
            high.push(note);
        } else {
            return None;
        }
    }
    low.sort_by_key(|note| note.start);
    high.sort_by_key(|note| note.start);
    let mut low_cursor = 0;
    let mut phase = BTreeSet::from([low_cursor]);
    for note in &low {
        if note.start != low_cursor { return None; }
        low_cursor = note.start.checked_add(note.duration)?;
        phase.insert(low_cursor);
    }
    if low.len() < 2 || high.is_empty() || low_cursor != end { return None; }
    let mut high_cursor = 0;
    for note in &high {
        if note.start < high_cursor || !phase.contains(&note.start) { return None; }
        high_cursor = note.start.checked_add(note.duration)?;
        if !phase.contains(&high_cursor) { return None; }
    }

    // Keep accidental state independent of any unedited spelling at the same
    // written positions, regardless of which voice writes the accidental.
    if measure.iter().any(|note| note.pitch.as_ref().is_some_and(|current|
        current.midi.rem_euclid(12) != pitch.rem_euclid(12)
            && (current.step == destination.step || current.step == step)
            && (current.octave == octave || current.octave == octave + 1)))
    {
        return None;
    }
    low.into_iter().chain(high).map(|note| {
        let current = note.pitch.as_ref()?;
        let octave = functional_respelling_octave(current.midi, step, alter, current.octave)?;
        Some(FunctionalRespellingPlan { note_start: note.note_start, note_end: note.note_end,
            step, alter, octave, kind: FunctionalRespellingKind::AugmentedSixth })
    }).collect()
}

fn four_attack_chord(chord: &[AtomicNote]) -> Option<[&Pitch; 4]> {
    let [first, second, third, fourth] = chord else { return None; };
    let heads = [first, second, third, fourth];
    if first.is_chord || first.duration <= 0 || heads.iter().any(|note|
        !note.visible || note.tie_stop || note.duration != first.duration || note.start != first.start
            || note.staff != first.staff || note.voice != first.voice || note.run != first.run)
    {
        return None;
    }
    let mut pitches = [first.pitch.as_ref()?, second.pitch.as_ref()?, third.pitch.as_ref()?, fourth.pitch.as_ref()?];
    if pitches.iter().any(|pitch| !(0..=127).contains(&pitch.midi)) { return None; }
    pitches.sort_unstable_by_key(|pitch| pitch.midi);
    Some(pitches)
}

fn coherent_render_respelling_plans(
    notes: &[AtomicNote],
    nodes: &BTreeMap<usize, roxmltree::Node<'_, '_>>,
    mut plans: BTreeMap<usize, FunctionalRespellingPlan>,
    original: Option<(&JointReadingOwnerInput, &[std::ops::Range<usize>])>,
    mut trace: Option<&mut DiatonicDecisionTrace>,
) -> Vec<FunctionalRespellingPlan> {
    let tied = |note: &AtomicNote| note.tie_start || note.tie_stop
        || nodes.get(&note.note_start).is_some_and(|node| node.descendants().any(|child| child.has_tag_name("tied")));
    let mut reject = |plans: &mut BTreeMap<usize, FunctionalRespellingPlan>, start, reason| {
        let removed = plans.remove(&start);
        if let (Some(trace), Some(plan)) = (trace.as_deref_mut(), removed.as_ref()) {
            trace.record_plan_outcome(plan, reason);
        }
        removed.is_some()
    };

    let by_range = notes.iter().map(|note| ((note.note_start, note.note_end), note))
        .collect::<BTreeMap<_, _>>();
    let mut chain_by_start = BTreeMap::<usize, Vec<usize>>::new();
    if let Some((material, ranges)) = original.filter(|(material, ranges)|
        material.heads().len() == ranges.len()
        && ranges.iter().all(|range| by_range.contains_key(&(range.start, range.end)))) {
        let mut chains = BTreeMap::<(MaterialSourceEventId, SoundingAttackId), Vec<&AtomicNote>>::new();
        for (head, range) in material.heads().iter().zip(ranges) {
            if let Some(note) = by_range.get(&(range.start, range.end)) {
                chains.entry((head.source_event_id, head.attack_id)).or_default().push(*note);
            }
        }
        for mut chain in chains.into_values().filter(|chain| chain.len() > 1) {
            chain.sort_by_key(|note| (functional_measure_ordinal(note), note.start, note.note_start));
            let wanted = chain.iter().find_map(|note| plans.get(&note.note_start))
                .map(|plan| (plan.step, plan.alter, plan.octave));
            let Some(wanted) = wanted else { continue; };
            if chain.iter().enumerate().all(|(index, note)| {
                note.tie_start == (index + 1 < chain.len()) && note.tie_stop == (index != 0)
                    && note.pitch.as_ref().is_some_and(|pitch| {
                        plans.get(&note.note_start)
                            .map_or((pitch.step.as_str(), pitch.alter, pitch.octave),
                                |plan| (plan.step, plan.alter, plan.octave)) == wanted
                    })
            }) {
                let starts = chain.iter().filter(|note| plans.contains_key(&note.note_start))
                    .map(|note| note.note_start).collect::<Vec<_>>();
                for start in &starts { chain_by_start.insert(*start, starts.clone()); }
            } else {
                for note in chain {
                    reject(&mut plans, note.note_start, "veto_incoherent_tie_chain");
                }
            }
        }
    }
    for note in notes.iter().filter(|note| tied(note)) {
        if !chain_by_start.contains_key(&note.note_start) {
            reject(&mut plans, note.note_start, "veto_unbound_tie_chain");
        }
    }

    // Test same-key spellings by the actual chord containers. Repeat only
    // when removing a conflicted component can expose a further conflict.
    loop {
        let mut refused = BTreeSet::new();
        let mut chord = BTreeMap::new();
        for note in notes {
            if !note.is_chord { chord.clear(); }
            let Some(pitch) = &note.pitch else { continue; };
            let spelling = plans.get(&note.note_start)
                .map_or((pitch.step.as_str(), pitch.alter, pitch.octave),
                    |plan| (plan.step, plan.alter, plan.octave));
            let entries = chord.entry(pitch.midi).or_insert_with(Vec::new);
            if entries.iter().any(|&(_, old)| old != spelling) {
                refused.insert(note.note_start);
                refused.extend(entries.iter().map(|&(start, _)| start));
            }
            entries.push((note.note_start, spelling));
        }
        let mut changed = false;
        for start in refused {
            if let Some(chain) = chain_by_start.get(&start) {
                for member in chain {
                    changed |= reject(&mut plans, *member, "veto_chord_conflict_on_tie_chain");
                }
            }
            changed |= reject(&mut plans, start, "veto_chord_spelling_conflict");
        }
        if !changed { break; }
    }
    plans.into_values().rev().collect()
}

#[cfg(test)]
fn key_change_render_respelling_plans(
    key_step: &crate::arrangement::representation_transport::RepresentationStep,
    material: Option<&JointReadingOwnerInput>,
    plans: Vec<FunctionalRespellingPlan>,
) -> Vec<FunctionalRespellingPlan> {
    let notes = parse_atomic_notes(key_step.original_documents().1);
    coherent_key_change_respelling(key_step, material, &notes, plans, None, None, None)
}

fn coherent_key_change_respelling(
    key_step: &crate::arrangement::representation_transport::RepresentationStep,
    material: Option<&JointReadingOwnerInput>,
    notes: &[AtomicNote],
    plans: Vec<FunctionalRespellingPlan>,
    harmonic_fifths: Option<i32>,
    major_third_fifths: Option<i32>,
    trace: Option<&mut DiatonicDecisionTrace>,
) -> Vec<FunctionalRespellingPlan> {
    let (before, keyed) = key_step.original_documents();
    let Ok(document) = roxmltree::Document::parse(keyed) else { return Vec::new() };
    let nodes = document.descendants().filter(|note| note.has_tag_name("note"))
        .map(|note| (note.range().start, note)).collect();
    let parts = document.root_element().children().filter(|node| node.has_tag_name("part"))
        .collect::<Vec<_>>();
    let mut plans = plans.into_iter().map(|plan| (plan.note_start, plan)).collect();
    let groups = if let (Some(fifths), [part]) = (harmonic_fifths, parts.as_slice())
        && (fifths != 0 || bound_single_key_signature(*part) == Some((0, false)))
    {
        insert_bound_harmonic_groups(*part, notes, &nodes, fifths, &mut plans)
    } else {
        Vec::new()
    };
    let material = material.filter(|material| material.binds(before));
    let ranges = material.and_then(|material| key_step.carry_original_ranges(
        material.heads().iter().map(|head| head.source_span.clone()),
    ).ok());
    let coherent = coherent_render_respelling_plans(notes, &nodes, plans, material.zip(ranges.as_deref()), trace);
    let mut settled = retain_complete_harmonic_groups(coherent, groups);
    if let (Some(fifths), [part]) = (major_third_fifths, parts.as_slice()) {
        extend_major_third_plans(*part, notes, &nodes, fifths, &mut settled);
    }
    settled
}

// The actual positioned heads keep their spans, rhythm and notation roles.
// Existing local families also need the source spelling of seed-owned heads.
fn tonal_planning_notes(
    key_step: &crate::arrangement::representation_transport::RepresentationStep,
    material: Option<&JointReadingOwnerInput>,
) -> anyhow::Result<Vec<AtomicNote>> {
    let (source, keyed) = key_step.original_documents();
    let mut notes = parse_atomic_notes(keyed);
    let Some(material) = material.filter(|material| material.binds(source)) else {
        return Ok(notes);
    };
    let original = material.early_diatonic_original_pitches(source)?;
    if original.is_empty() {
        return Ok(notes);
    }
    let ranges = key_step.carry_original_ranges(original.keys().map(|&(start, end)| start..end))?;
    let mut by_span = ranges.into_iter().zip(original.into_values()).map(|(range, pitch)|
        ((range.start, range.end), pitch)).collect::<BTreeMap<_, _>>();
    for note in &mut notes {
        let Some(original) = by_span.remove(&(note.note_start, note.note_end)) else {
            continue;
        };
        anyhow::ensure!(note.pitch.as_ref().is_some_and(|pitch| pitch.midi == original.midi),
            "Seed diatonic spelling lost its sounding Render identity");
        note.pitch = Some(original);
    }
    anyhow::ensure!(by_span.is_empty(), "Seed diatonic spelling has no current Render head");
    Ok(notes)
}

fn observe_tonal_key_respelling_plans(
    key_step: &crate::arrangement::representation_transport::RepresentationStep,
    tonal: &TonalSpellingDecision,
    material: Option<&JointReadingOwnerInput>,
    include_complete_major_third: bool,
) -> anyhow::Result<(Vec<FunctionalRespellingPlan>, DiatonicDecisionTrace, Vec<AtomicNote>)> {
    let mut trace = DiatonicDecisionTrace::for_tonal(tonal);
    let observed = tonal.scorewide_attempted.then_some(&mut trace);
    let notes = tonal_planning_notes(key_step, material)?;
    let plans = tonal_key_respelling_plans(key_step, tonal, material, &notes, include_complete_major_third, observed);
    if tonal.scorewide_attempted {
        trace.record_at_plan_input(key_step);
    }
    Ok((plans, trace, notes))
}

#[cfg(test)]
fn render_tonal_key_respelling_plans(
    key_step: &crate::arrangement::representation_transport::RepresentationStep,
    tonal: &TonalSpellingDecision,
    material: Option<&JointReadingOwnerInput>,
) -> Vec<FunctionalRespellingPlan> {
    let notes = parse_atomic_notes(key_step.original_documents().1);
    tonal_key_respelling_plans(key_step, tonal, material, &notes, true, None)
}

fn regular_render_tonal_key_respelling_plans(
    key_step: &crate::arrangement::representation_transport::RepresentationStep,
    tonal: &TonalSpellingDecision,
    material: Option<&JointReadingOwnerInput>,
) -> Vec<FunctionalRespellingPlan> {
    let notes = parse_atomic_notes(key_step.original_documents().1);
    tonal_key_respelling_plans(key_step, tonal, material, &notes, false, None)
}

fn tonal_key_respelling_plans(
    key_step: &crate::arrangement::representation_transport::RepresentationStep,
    tonal: &TonalSpellingDecision,
    material: Option<&JointReadingOwnerInput>,
    notes: &[AtomicNote],
    include_complete_major_third: bool,
    mut trace: Option<&mut DiatonicDecisionTrace>,
) -> Vec<FunctionalRespellingPlan> {
    let Some(profile) = tonal.selected_profile
        .filter(|_| tonal.scorewide_attempted || tonal.final_section.is_some())
    else { return Vec::new() };
    let mut plans = functional_respelling_plans_from_notes(
        key_step.original_documents().1, notes, profile.fifths, profile.tonic, profile.minor,
        tonal.final_section.as_ref().map(|section| section.boundary_measure),
        trace.as_deref_mut(),
    );
    // A new plain signature has no explicit minor mode. Its preview cannot
    // borrow the chromatic-figure permission of an existing modal signature.
    plans.retain(|plan| plan.kind != FunctionalRespellingKind::ChromaticPassing
        && !plan.kind.bound_harmonic());
    let harmonic_fifths = (tonal.scorewide_attempted && !profile.minor)
        .then_some(profile.fifths);
    let major_third_fifths = (tonal.scorewide_attempted && include_complete_major_third)
        .then_some(profile.fifths);
    let settled = coherent_key_change_respelling(
        key_step, material, notes, plans, harmonic_fifths, major_third_fifths, trace.as_deref_mut(),
    );
    if let Some(trace) = trace {
        for plan in &settled {
            trace.record_plan_outcome(plan, "selected");
        }
    }
    settled
}

// The initial write scope uses one measure's unambiguous cursor geometry.
fn bound_chromatic_passing_plans(
    notes: &[AtomicNote],
    nodes: &std::collections::BTreeMap<usize, roxmltree::Node<'_, '_>>,
    fifths: i32,
    minor_upper_approach: Option<i32>,
) -> Vec<FunctionalRespellingPlan> {
    use std::collections::BTreeMap;

    let mut lanes = BTreeMap::<_, Vec<_>>::new();
    for (index, note) in notes.iter().enumerate() {
        let Some(node) = nodes.get(&note.note_start) else { continue };
        let Some(measure) = node.parent().filter(|node| node.has_tag_name("measure")) else { continue };
        lanes.entry((measure.range().start, &note.staff, &note.voice))
            .or_default().push((index, note));
    }

    let mut plans = Vec::new();
    for lane in lanes.values_mut() {
        if lane.len() < 3 { continue; }
        let measure = nodes[&lane[0].1.note_start].parent().expect("bound measure");
        if measure.children().skip_while(|node| !matches!(node.tag_name().name(), "note" | "forward" | "backup"))
            .any(|node| node.has_tag_name("attributes") && node.children().any(|child| child.has_tag_name("divisions")))
        {
            continue;
        }

        lane.sort_by_key(|&(_, note)| (note.start, note.note_start));
        let mut earlier_release = 0;
        for (index, window) in lane.windows(3).enumerate() {
            let [(_, left), (_, middle), (_, right)] = window else { continue };
            let prior_release = earlier_release;
            earlier_release = earlier_release.max(left.start.saturating_add(left.duration));
            if left.start < prior_release
                || left.start.checked_add(left.duration) != Some(middle.start)
                || middle.start.checked_add(middle.duration) != Some(right.start)
                || window.iter().any(|&(index, note)| {
                    let node = nodes[&note.note_start];
                    !note.visible || note.duration <= 0 || note.is_chord
                        || notes.get(index + 1).is_some_and(|next| next.is_chord)
                        || node.descendants().any(|child| matches!(child.tag_name().name(),
                            "tie" | "tied" | "grace"))
                })
                || lane.get(index + 3)
                    .is_some_and(|&(_, note)| note.start < right.start.saturating_add(right.duration))
            {
                continue;
            }

            let spelling = if let Some(tonic) = minor_upper_approach {
                minor_upper_approach_spelling(left, middle, right, fifths, tonic)
            } else {
                chromatic_passing_spelling(left, middle, right, fifths)
            };
            let Some((step, alter, octave)) = spelling else { continue };
            plans.push(FunctionalRespellingPlan {
                note_start: middle.note_start,
                note_end: middle.note_end,
                step,
                alter,
                octave,
                kind: FunctionalRespellingKind::ChromaticPassing,
            });
        }
    }
    plans
}

// A chromatic attack reached by leap and resolving downward by a
// semitone to the minor tonic is a lowered second in a flat key.
fn minor_upper_approach_spelling(
    left: &AtomicNote,
    middle: &AtomicNote,
    right: &AtomicNote,
    fifths: i32,
    tonic: i32,
) -> Option<(&'static str, i32, i32)> {
    let (left, middle, right) = (left.pitch.as_ref()?, middle.pitch.as_ref()?, right.pitch.as_ref()?);
    if right.midi.rem_euclid(12) != tonic || middle.midi != right.midi + 1
        || (left.midi - middle.midi).abs() < 3
        || functional_key_diatonic_spelling(fifths, left.midi)
            != Some((left.step.as_str(), left.alter))
        || functional_key_diatonic_spelling(fifths, right.midi)
            != Some((right.step.as_str(), right.alter))
        || functional_key_diatonic_spelling(fifths, middle.midi).is_some()
    {
        return None;
    }
    let (step, natural_alter) = functional_key_diatonic_spelling(fifths, (tonic + 2).rem_euclid(12))?;
    let alter = natural_alter - 1;
    if alter != -1 || (middle.step == step && middle.alter == alter) { return None; }
    let octave = functional_respelling_octave(middle.midi, step, alter, middle.octave)?;
    Some((step, alter, octave))
}

fn bound_minor_upper_approach_plans(
    xml: &str,
    notes: &[AtomicNote],
    fifths: i32,
) -> Vec<FunctionalRespellingPlan> {
    if fifths >= 0 { return Vec::new(); }
    let Ok(document) = roxmltree::Document::parse(xml) else { return Vec::new(); };
    let keys = document.descendants().filter(|node| node.has_tag_name("key")).collect::<Vec<_>>();
    let [key] = keys.as_slice() else { return Vec::new(); };
    if key.attribute("number").is_some()
        || key.children().find(|node| node.has_tag_name("mode")).and_then(|node| node.text()) != Some("minor")
        || key.children().find(|node| node.has_tag_name("fifths"))
            .and_then(|node| node.text()).and_then(|text| text.trim().parse().ok()) != Some(fifths)
    {
        return Vec::new();
    }
    let tonic = (7 * fifths + 9).rem_euclid(12);
    let nodes = document.descendants().filter(|node| node.has_tag_name("note"))
        .map(|node| (node.range().start, node)).collect();
    bound_chromatic_passing_plans(notes, &nodes, fifths, Some(tonic))
}

fn chromatic_passing_spelling(
    left: &AtomicNote,
    middle: &AtomicNote,
    right: &AtomicNote,
    fifths: i32,
) -> Option<(&'static str, i32, i32)> {
    const STEPS: [&str; 7] = ["C", "D", "E", "F", "G", "A", "B"];
    let (left, middle, right) = (left.pitch.as_ref()?, middle.pitch.as_ref()?, right.pitch.as_ref()?);
    let signature_supports = |pitch: &Pitch| {
        functional_key_diatonic_spelling(fifths, pitch.midi)
            == Some((pitch.step.as_str(), pitch.alter))
    };
    if !signature_supports(left) || !signature_supports(right)
        || functional_key_diatonic_spelling(fifths, middle.midi).is_some()
    {
        return None;
    }
    let letter = |pitch: &Pitch| {
        let index = STEPS.iter().position(|&step| step == pitch.step)?;
        Some(i64::from(pitch.octave) * 7 + index as i64)
    };
    let left_letter = letter(left)?;
    let right_letter = letter(right)?;
    let direction = (right_letter - left_letter).signum();
    if (right_letter - left_letter).abs() != 2
        || !(1..=2).contains(&((i64::from(middle.midi) - i64::from(left.midi)) * direction))
        || !(1..=2).contains(&((i64::from(right.midi) - i64::from(middle.midi)) * direction))
    {
        return None;
    }
    let target = left_letter + direction;
    let step = STEPS[target.rem_euclid(7) as usize];
    let octave = i32::try_from(target.div_euclid(7)).ok()?;
    let alter = i64::from(middle.midi) - (i64::from(octave) + 1) * 12
        - i64::from(natural_pitch_class(step)?);
    (step != middle.step && (-1..=1).contains(&alter)).then_some((step, alter as i32, octave))
}

fn apply_key_signature_enharmonic_spelling_render_write(
    xml: &str,
    source_label: &str,
    output_path: &Path,
) -> ((String, KeySignatureEnharmonicSpellingRenderWriteAudit), Option<BlockTransformationReceipt>) {
    use crate::arrangement::representation_transport::RepresentationStep;
    
    
    let (mut output, steps) = {
    let (before_events, backup_forward_before_ok) = collect_render_xml_note_events(xml);
    let before_atomic = parse_atomic_notes(xml);
    let before_sounding = render_visible_sounding_signature(&before_events);
    let (first_pitch, last_pitch) = first_last_visible_pitch_labels(&before_atomic);
    let counts_before = enharmonic_spelling_counts(&before_atomic);
    let visible_pitched_before = before_events
        .iter()
        .filter(|event| !event.is_hidden && event.midi.is_some())
        .count();
    let visible_rests_before = before_events
        .iter()
        .filter(|event| !event.is_hidden && event.is_rest)
        .count();
    let carried = carried_render_opening_tonality(xml);
    #[cfg(not(test))]
    let use_seed_owner = true;
    #[cfg(test)]
    let use_seed_owner = carried.is_some();
    let tonal = derive_carried_tonal_spelling_decision(xml, &before_atomic,
        &carried.clone().unwrap_or_default());
    #[cfg(test)]
    let tonal = if use_seed_owner {
        tonal
    } else {
        derive_tonal_spelling_decision(xml, &before_atomic)
    };
    let TonalSpellingDecision { decision, scorewide_scope_bound, scorewide_attempted, final_section, selected_profile, target_fifths, selected_measure } =
        &tonal;
    let selected_profile_label = selected_profile
        .map_or_else(|| "none".to_string(), |profile| profile.name.to_string());
    let key_rewrite = *scorewide_attempted || final_section.is_some();
    let seed_scorewide = use_seed_owner && *scorewide_attempted;
    let write_key = key_rewrite && !seed_scorewide;
    let carrier_green = !use_seed_owner || (carried.is_some()
        && decision.reason != "seed_opening_carrier_mismatch");
    let material = joint_render_custody_context().and_then(|context| context.material.ok())
        .filter(|material| material.binds(xml));
    let u1a_witness = u1a_c3_render_witness(xml, material.as_deref());
    // A local edit needs the existing original-attack binding at adoption.
    let local_scope_bound = material.is_some();
    let bound_spelling = if key_rewrite || !carrier_green { None } else {
        bound_key_spelling_plans(xml, &before_atomic, material.as_deref(), local_scope_bound)
    };
    let bound_scope_available = bound_spelling.is_some();
    let spelling_attempted = bound_spelling.as_ref().is_some_and(|(plans, _)| !plans.is_empty());
    let structural_scope_bound = *scorewide_scope_bound || final_section.is_some() || spelling_attempted;
    let attempted = key_rewrite || spelling_attempted;

    let mut key_edits = Vec::new();
    let keyed = selected_measure.zip(*target_fifths).filter(|_| write_key)
        .inspect(|&(measure, fifths)| {
            key_edits = key_signature_for_measure_edits(xml, measure, fifths);
        })
        .map_or_else(|| xml.to_owned(), |(measure, fifths)|
            rewrite_key_signature_for_measure_plain(xml, measure, fifths));
    let key_step = RepresentationStep::recorded(xml, &keyed,
        key_edits.into_iter().rev().map(|(start, end, text)| (start..end, text)).collect());
    let key_candidate_xml = key_step.original_documents().1;
    let mut diatonic_trace = DiatonicDecisionTrace::for_tonal(&tonal);
    let mut planning_notes = None;
    let mut planning_bound = carrier_green && (!seed_scorewide || material.is_some()
        || !carried.as_ref().is_some_and(|choice| choice.diatonic_emission));
    let planning = if let Some(profile) = selected_profile.filter(|_| key_rewrite) {
        match observe_tonal_key_respelling_plans(&key_step, &tonal, material.as_deref(), local_scope_bound) {
            Ok((plans, trace, notes)) => {
                diatonic_trace = trace;
                planning_notes = Some(notes);
                Some((plans, profile.fifths))
            }
            Err(_) => {
                planning_bound = false;
                None
            }
        }
    } else {
        bound_spelling.filter(|_| spelling_attempted)
    };
    let mut u0 = U0RenderTonalTrace {
        input_sha256: Some(crate::sha256::hex(xml.as_bytes())),
        keyed_sha256: Some(crate::sha256::hex(key_candidate_xml.as_bytes())),
        material: Some(if local_scope_bound { "bound" } else { "unknown" }),
        selection: Some(if *scorewide_attempted {
            "scorewide_key"
        } else if final_section.is_some() {
            "final_section_key"
        } else if bound_scope_available {
            "bound_key"
        } else {
            "unknown"
        }),
        producer_reason: Some(decision.reason),
        planned_key_operations: key_step.original_operations().len(),
        major_third_route_enabled: local_scope_bound && (*scorewide_attempted || bound_scope_available),
        ..U0RenderTonalTrace::default()
    };
    u0.observe_inputs(material.as_deref(), &before_atomic);
    let mut note_edits = Vec::new();
    let (candidate_xml, respelling_stats, major_third_plans) = if let Some((mut plans, fifths)) = planning {
        let major_third_plans = plans.iter().any(|plan| plan.kind == FunctionalRespellingKind::CompleteMajorThird)
            .then(|| (fifths, plans.clone()));
        if seed_scorewide {
            let actual = parse_atomic_notes(key_candidate_xml).into_iter()
                .map(|note| ((note.note_start, note.note_end), note.pitch)).collect::<BTreeMap<_, _>>();
            let carried_spans = planning_notes.iter().flatten().filter_map(|note| {
                let pitch = note.pitch.as_ref()?;
                let span = (note.note_start, note.note_end);
                let actual = actual.get(&span)?.as_ref()?;
                ((pitch.step.as_str(), pitch.alter, pitch.octave)
                    != (actual.step.as_str(), actual.alter, actual.octave)).then_some(span)
            }).collect::<BTreeSet<_>>();
            let planned_spans = plans.iter().filter(|plan| plan.kind == FunctionalRespellingKind::Diatonic)
                .map(|plan| (plan.note_start, plan.note_end)).collect::<BTreeSet<_>>();
            planning_bound &= carried_spans == planned_spans;
            planning_bound &= plans.iter().filter(|plan| plan.kind == FunctionalRespellingKind::Diatonic)
                .all(|plan| {
                    let span = (plan.note_start, plan.note_end);
                    actual.get(&span).and_then(Option::as_ref).is_some_and(|pitch|
                        (pitch.step.as_str(), pitch.alter, pitch.octave) == (plan.step, plan.alter, plan.octave))
                        && key_candidate_xml.get(span.0..span.1).is_some_and(|block|
                            functional_child_block_range(block, "accidental").is_none())
                });
            if planning_bound {
                diatonic_trace.verified_seed_outputs = planned_spans;
            }
            // These heads retain their logical place in the harmonic plan above.
            // Detached or altered targets fail closed at the receiving boundary.
            plans.retain(|plan| plan.kind != FunctionalRespellingKind::Diatonic);
        }
        u0.observe_candidates(&key_step, material.as_deref(), &before_atomic, &plans);
        let (candidate, stats) = functional_enharmonic_candidate_with_edits(
            key_candidate_xml, plans,
            &mut |range, text| note_edits.push((range, text.to_owned())),
        );
        (candidate, stats, major_third_plans)
    } else {
        (key_candidate_xml.to_owned(), FunctionalRespellingStats::default(), None)
    };

    let (after_events, backup_forward_after_ok) = collect_render_xml_note_events(&candidate_xml);
    let after_atomic = parse_atomic_notes(&candidate_xml);
    let after_sounding = render_visible_sounding_signature(&after_events);
    let counts_after = enharmonic_spelling_counts(&after_atomic);
    let (first_pitch_after, last_pitch_after) = first_last_visible_pitch_labels(&after_atomic);
    let visible_pitched_after = after_events
        .iter()
        .filter(|event| !event.is_hidden && event.midi.is_some())
        .count();
    let visible_rests_after = after_events
        .iter()
        .filter(|event| !event.is_hidden && event.is_rest)
        .count();
    let parse_before_ok = parse_musicxml(xml).is_ok();
    let parse_after_ok = parse_musicxml(&candidate_xml).is_ok();
    let sounding_stable = before_sounding == after_sounding;
    let key_written = selected_measure
        .zip(*target_fifths)
        .is_some_and(|(measure, fifths)| key_signature_measure_fifths(&candidate_xml, measure) == Some(fifths));
    let invariant_green = attempted
        && planning_bound
        && parse_before_ok
        && parse_after_ok
        && backup_forward_before_ok
        && backup_forward_after_ok
        && sounding_stable
        && before_atomic.len() == after_atomic.len()
        && visible_pitched_before == visible_pitched_after
        && visible_rests_before == visible_rests_after
        && (key_written || spelling_attempted
            && functional_explicit_key_signatures(xml) == functional_explicit_key_signatures(&candidate_xml));
    let (note_step, major_third_decision) = if invariant_green && candidate_xml != xml {
        note_edits.reverse();
        let step = RepresentationStep::recorded(key_candidate_xml, &candidate_xml, note_edits);
        let adopted = match major_third_plans {
            Some((fifths, plans)) => RenderMajorThirdDecision::from_owner_journal(
                fifths, plans, &step, &after_atomic, planning_notes,
            )
                .ok().filter(|decision| decision.post_targets.len() == respelling_stats.complete_major_third)
                .map(Some),
            None if respelling_stats.complete_major_third == 0 => Some(None),
            None => None,
        };
        match adopted {
            Some(decision) => (Some(step), decision),
            None => (None, None),
        }
    } else {
        (None, None)
    };
    let written = note_step.is_some();
    if let Some(step) = &note_step {
        u0.observe_original_operations(&key_step, step, &after_atomic);
    }
    u0.output_sha256 = if written {
        Some(crate::sha256::hex(candidate_xml.as_bytes()))
    } else {
        u0.input_sha256.clone()
    };
    u0.veto = if !planning_bound {
        Some("seed_diatonic_spelling_unbound")
    } else if written || invariant_green && candidate_xml == xml {
        None
    } else if !attempted {
        Some(if bound_scope_available { "no_selected_operation" } else { "missing_tonal_scope" })
    } else if !invariant_green {
        Some("original_owner_invariants")
    } else {
        Some("original_major_third_journal")
    };
    let render_xml_write = written;
    let final_section_mode = final_section.is_some();
    let verdict = if !planning_bound {
        "seed_diatonic_spelling_unbound"
    } else if written && respelling_stats.secondary_dominant > 0 {
        "bound_secondary_dominant_respelling_render_write_green"
    } else if written && respelling_stats.complete_major_third > 0 {
        "bound_complete_major_third_respelling_render_write_green"
    } else if written && respelling_stats.augmented_sixth > 0 {
        "bound_augmented_sixth_respelling_render_write_green"
    } else if written && respelling_stats.chromatic_passing > 0 {
        "bound_key_chromatic_passing_respelling_render_write_green"
    } else if written && spelling_attempted {
        "bound_key_diatonic_respelling_render_write_green"
    } else if written && final_section_mode {
        "final_section_tonal_key_signature_functional_respelling_render_write_green"
    } else if written {
        "scorewide_tonal_key_signature_functional_respelling_render_write_green"
    } else if invariant_green {
        "tonal_spelling_already_realized"
    } else if attempted {
        "tonal_key_signature_candidate_failed_invariants"
    } else {
        decision.reason
    }
    .to_string();

    let audit = KeySignatureEnharmonicSpellingRenderWriteAudit {
        source_label: source_label.to_string(),
        output_path: output_path.display().to_string(),
        evidence_intake_open: true,
        structural_scope_bound,
        attempted,
        written,
        selected_profile: selected_profile_label,
        global_profile: decision
            .global_profile
            .map_or_else(|| "unbound".to_string(), |profile| profile.name.to_string()),
        source_fifths: decision.source_fifths,
        target_fifths: *target_fifths,
        final_bass_pc: decision.final_bass_pc,
        accidental_cost_open: decision.open_cost,
        accidental_cost_target: decision.target_cost,
        accidental_cost_best: decision.best_cost,
        accidental_saving_percent: decision.saving_percent,
        selection_reason: if spelling_attempted {
            "existing_bound_key_spelling_only".to_string()
        } else if final_section_mode {
            "final_section_full_evidence_tail_green".to_string()
        } else {
            decision.reason.to_string()
        },
        e_flat_before: counts_before.e_flat,
        e_flat_after: counts_after.e_flat,
        b_flat_before: counts_before.b_flat,
        b_flat_after: counts_after.b_flat,
        d_sharp_before: counts_before.d_sharp,
        d_sharp_after: counts_after.d_sharp,
        a_sharp_before: counts_before.a_sharp,
        a_sharp_after: counts_after.a_sharp,
        f_natural_before: counts_before.f_natural,
        f_natural_after: counts_after.f_natural,
        e_sharp_before: counts_before.e_sharp,
        e_sharp_after: counts_after.e_sharp,
        respelling_candidates: respelling_stats.total,
        diatonic_respellings: respelling_stats.diatonic,
        minor_leading_respellings: respelling_stats.minor_leading,
        chromatic_passing_respellings: respelling_stats.chromatic_passing,
        augmented_sixth_respellings: respelling_stats.augmented_sixth,
        secondary_dominant_respellings: respelling_stats.secondary_dominant,
        complete_major_third_respellings: respelling_stats.complete_major_third,
        major_third_decision,
        u0,
        diatonic_trace,
        u1a_witness,
        master_original_respelling_evidence: String::new(),
        first_visible_pitch_before: first_pitch.clone(),
        first_visible_pitch_after: first_pitch_after,
        last_visible_pitch_before: last_pitch,
        last_visible_pitch_after: last_pitch_after,
        parse_before_ok,
        parse_after_ok,
        backup_forward_before_ok,
        backup_forward_after_ok,
        sounding_stable,
        note_count_before: before_atomic.len(),
        note_count_after: after_atomic.len(),
        visible_pitched_before,
        visible_pitched_after,
        visible_rests_before,
        visible_rests_after,
        final_section_mode,
        final_section_boundary: final_section.as_ref().map(|section| section.boundary_measure),
        final_section_end: final_section.as_ref().map(|section| section.end_measure),
        final_section_tail_notes: final_section.as_ref().map_or(0, |section| section.tail_notes),
        final_section_chromatic_notes: final_section.as_ref().map_or(0, |section| section.chromatic_notes),
        final_section_accidental_before: final_section.as_ref().map_or(0, |section| section.accidental_before),
        final_section_accidental_after: final_section.as_ref().map_or(0, |section| section.accidental_after),
        final_section_saving_percent: final_section.as_ref().map_or(0, |section| section.saving_percent),
        hardcoded_measure_logic: false,
        render_xml_write,
        music_mutation: written,
        verdict,
    };

    if let Some(note_step) = note_step {
        let steps = vec![key_step, note_step];
        ((candidate_xml, audit), steps)
    } else {
        ((xml.to_string(), audit), Vec::new())
    }
    };

    let receipt = Some(output.0.as_str()).filter(|post| *post != xml).map(|post| crate::master_state_identity::BlockTransformationReceipt::mint_block_receipt(RenderRow66BlockMint { _private: () }, xml, post, Some((0, xml.len()))).expect("frozen owner changed bytes without receipt"));
    let receipt = receipt.map(|receipt|
        receipt.with_original_respelling(&RenderRow66BlockMint { _private: () }, steps));
    let trace = &mut output.1.u0;
    trace.unchanged_bytes = output.0 == xml;
    trace.original_receipt = receipt.as_ref()
        .and_then(BlockTransformationReceipt::original_render_notes)
        .is_some_and(Result::is_ok);
    if output.1.written && !trace.original_receipt {
        trace.veto = Some("missing_valid_original_receipt");
        trace.receipt_key_operations = 0;
        trace.receipt_note_operations = 0;
        for candidate in &mut trace.candidates {
            candidate.original_operation = false;
            candidate.post = None;
        }
    }
    (output, receipt)
}

fn append_key_signature_enharmonic_spelling_render_write_section(
    out: &mut String,
    audit: &KeySignatureEnharmonicSpellingRenderWriteAudit,
) {
    if audit.augmented_sixth_respellings > 0 {
        out.push_format_args(format_args!("BoundAugmentedSixthRespelling: {}\n",
            audit.augmented_sixth_respellings));
    }
    if audit.secondary_dominant_respellings > 0 {
        out.push_format_args(format_args!("BoundSecondaryDominantRespelling: {}\n",
            audit.secondary_dominant_respellings));
    }
    if audit.complete_major_third_respellings > 0 {
        out.push_format_args(format_args!("BoundCompleteMajorThirdRespelling: {}\n",
            audit.complete_major_third_respellings));
    }
    out.push_static_section_header_v795(
        "\nTONAL-KEY-SIGNATURE-FUNCTIONAL-RESPELLING-CANONICAL-MASTER-MIRROR",
        "------------------------------------------------------------------",
    );
    out.push_format_args(format_args!(
        "Status: v{} literaturgestuetzter, identity-freier Anfangs- oder Finalabschnitts-Vorzeichnungs- und Funktions-Respelling-Write mit kanonischer Spiegelung durch den bestehenden Master-Sink. Ein finaler Wechsel wird nur geschrieben, wenn der vorhandene sechsfaktorielle Segmentierungsbeweis genau eine vollstaendige Grenze liefert, das Tail-Gesamtprofil dieselbe Tonart traegt, der Schlussbass ihre Tonika bestaetigt und die funktionale Schreibweise die Vorzeichenlast tatsaechlich senkt. Tonikalisierungen, Rueckkehr, konkurrierende Ziele und Mehrdeutigkeit bleiben fail-closed.\n",
        env!("CARGO_PKG_VERSION")
    ));
    out.push_format_args(format_args!(
        "Kurz: FinalSectionTonalKeySignatureFunctionalRespellingCanonicalMasterMirror: EvidenceIntakeOpen {}; StructuralScopeBound {}; Attempted {}; Written {}; GlobalProfile {}; SelectedProfile {}; SourceFifths {}; TargetFifths {}; FinalBassPc {}; AccidentalCostOpenTargetBest {}/{}/{}; SavingPercent {}; SelectionReason {}; HardcodedMeasureLogic {}; FunctionalRespelling {}/{}/{}; RenderXmlWrite {}; MusicMutation {}; MasterApply {}.\n",
        yes_no(audit.evidence_intake_open),
        yes_no(audit.structural_scope_bound),
        yes_no(audit.attempted),
        yes_no(audit.written),
        audit.global_profile,
        audit.selected_profile,
        optional_i32_label(audit.source_fifths),
        optional_i32_label(audit.target_fifths),
        optional_i32_label(audit.final_bass_pc),
        audit.accidental_cost_open,
        audit.accidental_cost_target,
        audit.accidental_cost_best,
        audit.accidental_saving_percent,
        audit.selection_reason,
        yes_no(audit.hardcoded_measure_logic),
        audit.respelling_candidates,
        audit.diatonic_respellings,
        audit.minor_leading_respellings,
        yes_no(audit.render_xml_write),
        yes_no(audit.music_mutation),
        yes_no(audit.written),
    ));
    crate::push_static_named_policy_line_v765(
        out,
        "SafetyBoundary",
        " Keine Projekt-, Etueden- oder absolute Taktidentitaet. Der scoreweite Pfad bindet weiterhin nur den ersten realen Measure-Knoten. Der Finalabschnittspfad bindet ausschliesslich die einzige bereits sechsfaktoriell gruene relative Grenzposition; danach muessen alle nicht gehaltenen Gegenkandidaten dieselbe Tonart tragen, das Gesamtprofil des verbleibenden Abschnitts und der Schlussbass muessen sie bestaetigen, und die funktionale Schreibweise muss die Vorzeichenlast senken. Null, Rueckkehr, konkurrierendes Ziel oder Mehrdeutigkeit bedeutet fail-closed.",
    );
    out.push_format_args(format_args!(
        "InvariantEvidence: Source {}; Output {}; Eflat {}->{}; Bflat {}->{}; Dsharp {}->{}; Asharp {}->{}; Fnatural {}->{}; Esharp {}->{}; RespellingTotal {} (diatonisch {}, Moll-Leitton {}, chromatischer Durchgang {}); FirstPitch {}->{}; LastPitch {}->{}; ParseOk {}/{}; BackupForward {}/{}; NoteCount {}/{}; VisiblePitched {}/{}; VisibleRests {}/{}; SoundingStable {}.\n",
        audit.source_label,
        audit.output_path,
        audit.e_flat_before,
        audit.e_flat_after,
        audit.b_flat_before,
        audit.b_flat_after,
        audit.d_sharp_before,
        audit.d_sharp_after,
        audit.a_sharp_before,
        audit.a_sharp_after,
        audit.f_natural_before,
        audit.f_natural_after,
        audit.e_sharp_before,
        audit.e_sharp_after,
        audit.respelling_candidates,
        audit.diatonic_respellings,
        audit.minor_leading_respellings,
        audit.chromatic_passing_respellings,
        audit.first_visible_pitch_before,
        audit.first_visible_pitch_after,
        audit.last_visible_pitch_before,
        audit.last_visible_pitch_after,
        yes_no(audit.parse_before_ok),
        yes_no(audit.parse_after_ok),
        yes_no(audit.backup_forward_before_ok),
        yes_no(audit.backup_forward_after_ok),
        audit.note_count_before,
        audit.note_count_after,
        audit.visible_pitched_before,
        audit.visible_pitched_after,
        audit.visible_rests_before,
        audit.visible_rests_after,
        yes_no(audit.sounding_stable),
    ));
    out.push_format_args(format_args!(
        "FinalSectionEvidence: Mode {}; Boundary {}; TailEnd {}; TailNotes {}; ChromaticNotes {}; AccidentalCost {}->{}; SavingPercent {}; HardcodedMeasureLogic nein.\n",
        yes_no(audit.final_section_mode),
        audit.final_section_boundary.map_or_else(|| "none".to_string(), |value| value.to_string()),
        audit.final_section_end.map_or_else(|| "none".to_string(), |value| value.to_string()),
        audit.final_section_tail_notes,
        audit.final_section_chromatic_notes,
        audit.final_section_accidental_before,
        audit.final_section_accidental_after,
        audit.final_section_saving_percent,
    ));
    out.push_format_args(format_args!("Urteil: {}.\n", audit.verdict));
}

fn optional_i32_label(value: Option<i32>) -> String {
    value
        .map_or_else(|| "none".to_string(), |number| number.to_string())
}

#[derive(Debug, Clone, Copy, Default)]
struct EnharmonicSpellingCounts {
    e_flat: usize,
    b_flat: usize,
    d_sharp: usize,
    a_sharp: usize,
    f_natural: usize,
    e_sharp: usize,
}

fn enharmonic_spelling_counts(notes: &[AtomicNote]) -> EnharmonicSpellingCounts {
    let mut counts = EnharmonicSpellingCounts::default();
    for note in notes.iter().filter(|note| note.pitch.is_some()) {
        let pitch = note.pitch.as_ref().expect("filtered pitch");
        match (pitch.step.as_str(), pitch.alter) {
            ("E", -1) => counts.e_flat += 1,
            ("B", -1) => counts.b_flat += 1,
            ("D", 1) => counts.d_sharp += 1,
            ("A", 1) => counts.a_sharp += 1,
            ("F", 0) => counts.f_natural += 1,
            ("E", 1) => counts.e_sharp += 1,
            _ => {}
        }
    }
    counts
}



#[derive(Debug, Clone, Copy, Default)]
struct FunctionalRespellingStats {
    total: usize,
    diatonic: usize,
    minor_leading: usize,
    chromatic_passing: usize,
    augmented_sixth: usize,
    secondary_dominant: usize,
    complete_major_third: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FunctionalRespellingPlan {
    note_start: usize,
    note_end: usize,
    step: &'static str,
    alter: i32,
    octave: i32,
    kind: FunctionalRespellingKind,
}

type RenderMajorThirdTarget = (std::ops::Range<usize>, (&'static str, i32, i32));

/// Binds the local decision to the keyed input and the original Row 66 journal.
/// The legacy spellings in this decision have already passed their own checks.
#[derive(Debug, Clone)]
pub(crate) struct RenderMajorThirdDecision {
    keyed_source: std::sync::Arc<str>,
    planning_notes: Option<Vec<AtomicNote>>,
    fifths: i32,
    settled: Vec<FunctionalRespellingPlan>,
    selected: Vec<FunctionalRespellingPlan>,
    post_targets: Vec<RenderMajorThirdTarget>,
}

impl RenderMajorThirdDecision {
    fn from_owner_journal(
        fifths: i32, plans: Vec<FunctionalRespellingPlan>,
        step: &crate::arrangement::representation_transport::RepresentationStep,
        after_notes: &[AtomicNote],
        planning_notes: Option<Vec<AtomicNote>>,
    ) -> anyhow::Result<Self> {
        let (selected, settled): (Vec<_>, Vec<_>) = plans.into_iter().partition(|plan|
            plan.kind == FunctionalRespellingKind::CompleteMajorThird);
        anyhow::ensure!(!selected.is_empty(), "No local major-third selection to bind");
        let source_ranges = selected.iter().map(|plan| plan.note_start..plan.note_end);
        let post_ranges = step.carry_original_ranges(source_ranges)?;
        let journal = step.original_operations().iter()
            .map(|(range, _)| (range.start, range.end)).collect::<BTreeSet<_>>();
        let post_targets = selected.iter().zip(post_ranges).map(|(plan, range)| {
            anyhow::ensure!(journal.contains(&(plan.note_start, plan.note_end)),
                "Selected major third has no original owner edit");
            let target = (plan.step, plan.alter, plan.octave);
            let pitch = after_notes.binary_search_by_key(&(range.start, range.end),
                |note| (note.note_start, note.note_end)).ok().and_then(|index| after_notes[index].pitch.as_ref());
            anyhow::ensure!(pitch.is_some_and(|pitch| (pitch.step.as_str(), pitch.alter, pitch.octave) == target),
                "Original owner journal did not realize the selected major third");
            Ok((range, target))
        }).collect::<anyhow::Result<Vec<_>>>()?;
        Ok(Self { keyed_source: std::sync::Arc::from(step.original_documents().0), planning_notes, fifths,
            settled, selected, post_targets })
    }

    pub(crate) fn post_targets(&self) -> &[RenderMajorThirdTarget] {
        &self.post_targets
    }

    pub(crate) fn verify_selection(&self) -> anyhow::Result<()> {
        let document = roxmltree::Document::parse(&self.keyed_source)?;
        let parts = document.root_element().children().filter(|node| node.has_tag_name("part"))
            .collect::<Vec<_>>();
        let [part] = parts.as_slice() else { anyhow::bail!("Frozen major-third input has no single part"); };
        let notes = self.planning_notes.clone().unwrap_or_else(|| parse_atomic_notes(&self.keyed_source));
        let nodes = part.descendants().filter(|node| node.has_tag_name("note"))
            .map(|node| (node.range().start, node)).collect();
        let mut plans = self.settled.clone();
        extend_major_third_plans(*part, &notes, &nodes, self.fifths, &mut plans);
        anyhow::ensure!(plans.iter().filter(|plan| plan.kind == FunctionalRespellingKind::CompleteMajorThird)
            .eq(&self.selected), "Frozen input does not reproduce the original major-third selection");
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FunctionalRespellingKind {
    Diatonic,
    MinorLeading,
    ChromaticPassing,
    AugmentedSixth,
    SecondaryDominant,
    CompleteMajorThird,
}

impl FunctionalRespellingKind {
    fn u0_label(self) -> &'static str {
        match self {
            Self::Diatonic => "diatonic",
            Self::MinorLeading => "minor_leading",
            Self::ChromaticPassing => "chromatic_passing",
            Self::AugmentedSixth => "augmented_sixth",
            Self::SecondaryDominant => "secondary_dominant",
            Self::CompleteMajorThird => "complete_major_third",
        }
    }

    fn bound_harmonic(self) -> bool {
        matches!(self, Self::AugmentedSixth | Self::SecondaryDominant | Self::CompleteMajorThird)
    }
}

#[cfg(test)]
fn functional_enharmonic_candidate_for_tonal_frame(
    xml: &str,
    fifths: i32,
    tonic: i32,
    minor: bool,
) -> (String, FunctionalRespellingStats) {
    let plans = functional_respelling_plans_for_tonal_frame_from_measure(xml, fifths, tonic, minor, None);
    functional_enharmonic_candidate_from_plans(xml, plans)
}

fn functional_respelling_plans_for_tonal_frame_from_measure(
    xml: &str,
    fifths: i32,
    tonic: i32,
    minor: bool,
    start_measure: Option<usize>,
) -> Vec<FunctionalRespellingPlan> {
    functional_respelling_plans_with_diatonic_observer(xml, fifths, tonic, minor, start_measure, None)
}

fn functional_respelling_plans_with_diatonic_observer(
    xml: &str,
    fifths: i32,
    tonic: i32,
    minor: bool,
    start_measure: Option<usize>,
    trace: Option<&mut DiatonicDecisionTrace>,
) -> Vec<FunctionalRespellingPlan> {
    let notes = parse_atomic_notes(xml);
    functional_respelling_plans_from_notes(xml, &notes, fifths, tonic, minor, start_measure, trace)
}

fn functional_respelling_plans_from_notes(
    xml: &str,
    notes: &[AtomicNote],
    fifths: i32,
    tonic: i32,
    minor: bool,
    start_measure: Option<usize>,
    mut trace: Option<&mut DiatonicDecisionTrace>,
) -> Vec<FunctionalRespellingPlan> {
    let mut plans = Vec::<FunctionalRespellingPlan>::new();

    for note in notes
        .iter()
        .filter(|note| note.pitch.is_some())
        .filter(|note| {
            start_measure
                .is_none_or(|start| functional_measure_ordinal(note) >= start)
        })
    {
        let pitch = note.pitch.as_ref().expect("filtered pitch");
        let pitch_class = pitch.midi.rem_euclid(12);
        let Some((step, alter)) = functional_key_diatonic_spelling(fifths, pitch_class)
        else {
            continue;
        };
        if pitch.step == step && pitch.alter == alter {
            continue;
        }
        let target_octave = functional_respelling_octave(pitch.midi, step, alter, pitch.octave);
        if let Some(trace) = trace.as_deref_mut() {
            trace.observations.insert(
                (note.note_start, note.note_end),
                DiatonicDecisionObservation {
                    position: target_octave.and_then(|octave| render_diatonic_position(step, octave).ok()),
                    decision: if target_octave.is_some() {
                        "candidate_outcome_unavailable"
                    } else {
                        "veto_pitch_octave_not_representable"
                    },
                },
            );
        }
        let Some(octave) = target_octave else {
            continue;
        };
        plans.push(FunctionalRespellingPlan {
            note_start: note.note_start,
            note_end: note.note_end,
            step,
            alter,
            octave,
            kind: FunctionalRespellingKind::Diatonic,
        });
    }

    if minor {
        let leading_pitch_class = (tonic - 1).rem_euclid(12);
        let natural_seventh_pitch_class = (tonic - 2).rem_euclid(12);
        if let Some((leading_step, natural_seventh_alter)) =
            functional_key_diatonic_spelling(fifths, natural_seventh_pitch_class)
        {
            let leading_alter = natural_seventh_alter + 1;
            let dominant_root = (tonic + 7).rem_euclid(12);
            let dominant_fifth = (tonic + 2).rem_euclid(12);
            let mut lanes = std::collections::BTreeMap::<(String, String), Vec<&AtomicNote>>::new();
            for note in notes
                .iter()
                .filter(|note| note.pitch.is_some())
                .filter(|note| {
                    start_measure
                        .is_none_or(|start| functional_measure_ordinal(note) >= start)
                })
            {
                lanes
                    .entry((note.staff.clone(), note.voice.clone()))
                    .or_default()
                    .push(note);
            }
            for lane in lanes.values_mut() {
                lane.sort_by(|left, right| {
                    functional_measure_ordinal(left)
                        .cmp(&functional_measure_ordinal(right))
                        .then_with(|| left.start.cmp(&right.start))
                        .then_with(|| left.note_start.cmp(&right.note_start))
                });
                for (index, note) in lane.iter().enumerate() {
                    let pitch = note.pitch.as_ref().expect("pitched lane note");
                    // A staff/voice lane can be split differently in Master and
                    // Render. Its neighbourhood cannot re-author a tied attack,
                    // nor can it establish the evidence for a double alteration.
                    if note.tie_start || note.tie_stop || leading_alter.abs() > 1
                        || pitch.midi.rem_euclid(12) != leading_pitch_class
                        || (pitch.step == leading_step && pitch.alter == leading_alter)
                    {
                        continue;
                    }
                    if !functional_minor_leading_context_green(
                        lane,
                        index,
                        tonic,
                        dominant_root,
                        leading_pitch_class,
                        dominant_fifth,
                    ) {
                        continue;
                    }
                    let Some(octave) = functional_respelling_octave(
                        pitch.midi,
                        leading_step,
                        leading_alter,
                        pitch.octave,
                    ) else {
                        continue;
                    };
                    plans.push(FunctionalRespellingPlan {
                        note_start: note.note_start,
                        note_end: note.note_end,
                        step: leading_step,
                        alter: leading_alter,
                        octave,
                        kind: FunctionalRespellingKind::MinorLeading,
                    });
                }
            }
        }
    }

    if start_measure.is_none() {
        plans.extend(bound_minor_upper_approach_plans(xml, notes, fifths));
        if !minor && tonic == (7 * fifths).rem_euclid(12)
            && let Ok(document) = roxmltree::Document::parse(xml)
        {
            let parts = document.root_element().children().filter(|node| node.has_tag_name("part"))
                .collect::<Vec<_>>();
            if let [part] = parts.as_slice()
                && (fifths != 0 || bound_single_key_signature(*part) == Some((0, false)))
            {
                let nodes = part.descendants().filter(|note| note.has_tag_name("note"))
                    .map(|note| (note.range().start, note)).collect();
                let mut projected = BTreeMap::new();
                insert_bound_harmonic_groups(*part, notes, &nodes, fifths, &mut projected);
                plans.extend(projected.into_values());
            }
        }
    }

    plans.sort_by(|left, right| {
        right
            .note_start
            .cmp(&left.note_start)
            .then_with(|| right.note_end.cmp(&left.note_end))
    });
    plans.dedup_by_key(|plan| plan.note_start);
    if let Some(trace) = trace {
        for plan in &plans {
            if plan.kind != FunctionalRespellingKind::Diatonic
                && let Some(observation) = trace.observations.get_mut(&(plan.note_start, plan.note_end))
            {
                observation.decision = "veto_other_plan_precedence";
            }
        }
    }
    plans
}

/// The bound edits of the functional respelling planner in application order
/// (start-descending), each `(note_start, note_end, rewritten note block)` in
/// the coordinates of `xml`. This is the planner's own geometry, not a diff.
fn functional_respelling_edits_for_tonal_frame_from_measure(
    xml: &str,
    fifths: i32,
    tonic: i32,
    minor: bool,
    start_measure: Option<usize>,
    bound_plans: Option<&[FunctionalRespellingPlan]>,
) -> Vec<(usize, usize, String)> {
    bound_plans.map(<[FunctionalRespellingPlan]>::to_vec).unwrap_or_else(|| functional_respelling_plans_for_tonal_frame_from_measure(
        xml,
        fifths,
        tonic,
        minor,
        start_measure,
    ))
    .into_iter()
    .filter_map(|plan| {
        let block = xml.get(plan.note_start..plan.note_end)?;
        let rewritten = functional_note_pitch_candidate(block, plan.step, plan.alter, plan.octave);
        (rewritten != block).then_some((plan.note_start, plan.note_end, rewritten))
    })
    .collect()
}

fn functional_enharmonic_candidate_from_plans(
    xml: &str,
    plans: Vec<FunctionalRespellingPlan>,
) -> (String, FunctionalRespellingStats) {
    functional_enharmonic_candidate_with_edits(xml, plans, &mut |_, _| {})
}

fn functional_enharmonic_candidate_with_edits(
    xml: &str,
    plans: Vec<FunctionalRespellingPlan>,
    record_note: &mut impl FnMut(std::ops::Range<usize>, &str),
) -> (String, FunctionalRespellingStats) {
    let mut output = xml.to_string();
    let mut stats = FunctionalRespellingStats::default();
    for plan in plans {
        let Some(block) = output.get(plan.note_start..plan.note_end) else {
            continue;
        };
        let rewritten = functional_note_pitch_candidate(
            block,
            plan.step,
            plan.alter,
            plan.octave,
        );
        if rewritten == block {
            continue;
        }
        record_note(plan.note_start..plan.note_end, &rewritten);
        let mut next_output = String::with_capacity(
            output.len() + rewritten.len().saturating_sub(plan.note_end - plan.note_start),
        );
        next_output.push_str(&output[..plan.note_start]);
        next_output.push_str(&rewritten);
        next_output.push_str(&output[plan.note_end..]);
        output = next_output;
        stats.total = stats.total.saturating_add(1);
        match plan.kind {
            FunctionalRespellingKind::Diatonic => {
                stats.diatonic = stats.diatonic.saturating_add(1)
            }
            FunctionalRespellingKind::MinorLeading => {
                stats.minor_leading = stats.minor_leading.saturating_add(1)
            }
            FunctionalRespellingKind::ChromaticPassing => {
                stats.chromatic_passing = stats.chromatic_passing.saturating_add(1)
            }
            FunctionalRespellingKind::AugmentedSixth => {
                stats.augmented_sixth = stats.augmented_sixth.saturating_add(1)
            }
            FunctionalRespellingKind::SecondaryDominant => {
                stats.secondary_dominant = stats.secondary_dominant.saturating_add(1)
            }
            FunctionalRespellingKind::CompleteMajorThird => {
                stats.complete_major_third = stats.complete_major_third.saturating_add(1)
            }
        }
    }

    (output, stats)
}

fn functional_minor_leading_context_green(
    lane: &[&AtomicNote],
    index: usize,
    tonic: i32,
    dominant_root: i32,
    leading_pitch_class: i32,
    dominant_fifth: i32,
) -> bool {
    let note = lane[index];
    let measure = functional_measure_ordinal(note);
    let adjacent_tonic = index
        .checked_sub(1)
        .and_then(|previous| lane.get(previous).copied())
        .into_iter()
        .chain(lane.get(index + 1).copied())
        .any(|candidate| {
            functional_measure_ordinal(candidate).abs_diff(measure) <= 1
                && candidate
                    .pitch
                    .as_ref()
                    .is_some_and(|pitch| pitch.midi.rem_euclid(12) == tonic)
        });
    if adjacent_tonic {
        return true;
    }

    let lower = index.saturating_sub(9);
    let upper = (index + 10).min(lane.len());
    let mut dominant_present = false;
    let mut leading_present = false;
    let mut fifth_present = false;
    for candidate in &lane[lower..upper] {
        if functional_measure_ordinal(candidate).abs_diff(measure) > 1 {
            continue;
        }
        let Some(pitch) = candidate.pitch.as_ref() else {
            continue;
        };
        let pitch_class = pitch.midi.rem_euclid(12);
        dominant_present |= pitch_class == dominant_root;
        leading_present |= pitch_class == leading_pitch_class;
        fifth_present |= pitch_class == dominant_fifth;
    }
    dominant_present && leading_present && fifth_present
}

fn functional_measure_ordinal(note: &AtomicNote) -> usize {
    note.measure.parse::<usize>().unwrap_or(usize::MAX)
}

fn functional_respelling_octave(
    midi: i32,
    step: &str,
    alter: i32,
    current_octave: i32,
) -> Option<i32> {
    let natural = natural_pitch_class(step)?;
    (current_octave - 1..=current_octave + 1)
        .find(|octave| (octave + 1) * 12 + natural + alter == midi)
}

fn functional_note_pitch_candidate(
    note_block: &str,
    step: &str,
    alter: i32,
    octave: i32,
) -> String {
    let Some((pitch_start, pitch_end)) = functional_child_block_range(note_block, "pitch")
    else {
        return note_block.to_string();
    };
    let pitch = if alter == 0 {
        format!(
            "<pitch><step>{step}</step><octave>{octave}</octave></pitch>"
        )
    } else {
        format!(
            "<pitch><step>{step}</step><alter>{alter}</alter><octave>{octave}</octave></pitch>"
        )
    };
    let mut rewritten = String::with_capacity(
        note_block.len() + pitch.len().saturating_sub(pitch_end - pitch_start),
    );
    rewritten.push_str(&note_block[..pitch_start]);
    rewritten.push_str(&pitch);
    rewritten.push_str(&note_block[pitch_end..]);
    functional_without_all_child_blocks(&rewritten, "accidental")
}

fn functional_without_all_child_blocks(block: &str, tag: &str) -> String {
    let mut output = block.to_string();
    while let Some((start, end)) = functional_child_block_range(&output, tag) {
        let mut next_output = String::with_capacity(output.len().saturating_sub(end - start));
        next_output.push_str(&output[..start]);
        next_output.push_str(&output[end..]);
        output = next_output;
    }
    output
}

fn functional_child_block_range(block: &str, tag: &str) -> Option<(usize, usize)> {
    let open = format!("<{tag}");
    let start = block.find(&open)?;
    let open_end = start + block[start..].find('>')?;
    if block.as_bytes().get(open_end.saturating_sub(1)) == Some(&b'/') {
        return Some((start, open_end + 1));
    }
    let close = format!("</{tag}>");
    let end = open_end + 1 + block[open_end + 1..].find(&close)? + close.len();
    Some((start, end))
}


fn functional_opening_fifths(xml: &str) -> Option<i32> {
    let document = roxmltree::Document::parse(xml).ok()?;
    document
        .descendants()
        .find(|node| node.has_tag_name("fifths"))?
        .text()?
        .trim()
        .parse::<i32>()
        .ok()
}

/// Sealed tonal-frame fact of exactly one Render snapshot: the only Render
/// information #59 and #60 may consume. It is derived once from the bound
/// snapshot bytes and re-derived fail-closed wherever those bytes cross a
/// frozen `&str` boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TonalFrameFact {
    snapshot_fingerprint: u64,
    bound_snapshot: String,
    fifths_vector: Option<Vec<i32>>,
    opening_fifths: Option<i32>,
    explicit_key_vector: Vec<(usize, i32)>,
    scorewide_final_bass: Option<i32>,
    boundary_tail_bass: Option<(usize, Option<i32>)>,
}

impl TonalFrameFact {
    /// Derives the fact from the bound Render snapshot; `None` if the snapshot
    /// is not parseable MusicXML.
    pub(crate) fn derive_from_render_snapshot(render_xml: &str) -> Option<Self> {
        let document = roxmltree::Document::parse(render_xml).ok()?;
        let fifths_vector = document
            .descendants()
            .filter(|node| node.has_tag_name("fifths"))
            .map(|node| node.text()?.trim().parse::<i32>().ok())
            .collect::<Option<Vec<_>>>();
        let explicit_key_vector = functional_explicit_key_signatures(render_xml);
        let render_notes = parse_atomic_notes(render_xml);
        let render_visible = render_notes
            .iter()
            .filter(|note| note.visible && note.pitch.is_some())
            .collect::<Vec<_>>();
        let scorewide_final_bass = scorewide_final_bass_pitch_class(&render_visible);
        let boundary_tail_bass = explicit_key_vector.get(1).map(|(boundary_measure, _)| {
            let render_tail = render_visible
                .iter()
                .copied()
                .filter(|note| functional_measure_ordinal(note) >= *boundary_measure)
                .collect::<Vec<_>>();
            (*boundary_measure, scorewide_final_bass_pitch_class(&render_tail))
        });
        Some(Self {
            snapshot_fingerprint: tonal_frame_snapshot_fingerprint(render_xml),
            bound_snapshot: render_xml.to_string(),
            fifths_vector,
            opening_fifths: functional_opening_fifths(render_xml),
            explicit_key_vector,
            scorewide_final_bass,
            boundary_tail_bass,
        })
    }

    pub(crate) fn bound_snapshot(&self) -> &str {
        &self.bound_snapshot
    }

    pub(crate) fn fifths_vector(&self) -> Option<&[i32]> {
        self.fifths_vector.as_deref()
    }

    fn binds_snapshot(&self, render_xml: &str) -> bool {
        self.snapshot_fingerprint == tonal_frame_snapshot_fingerprint(render_xml)
            && self.bound_snapshot == render_xml
    }
}

fn tonal_frame_snapshot_fingerprint(render_xml: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in render_xml.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

/// Sealed EXACT mint capability of population owner #60.
#[derive(Debug, Clone, Copy)]
pub(crate) struct FunctionalRespellingExactMint {
    _sealed: (),
}

/// Complete original components receive one already chosen tonal spelling.
/// The carrier supplies membership only, never a new tonal decision.
fn original_chain_functional_respelling_plans(
    before: &str, keyed: &str, key_edits: &[crate::master_state_identity::ExactEdit],
    original_chains: &crate::master_state_identity::OriginalFunctionalRespellingChains,
    mut plans: Vec<FunctionalRespellingPlan>, start_measure: Option<usize>,
) -> Result<Vec<FunctionalRespellingPlan>, String> {
    if plans.is_empty() { return Ok(plans); }
    let requested = plans.iter().map(|plan| (plan.note_start, plan.note_end)).collect::<Vec<_>>();
    let components = original_chains.components_through_original_key_operations(before, keyed, key_edits, &requested)
        .map_err(|error| format!("functional master mirror original chains: {error}"))?;
    let notes = parse_atomic_notes(keyed);
    let by_range = notes.iter().map(|note| ((note.note_start, note.note_end), note))
        .collect::<std::collections::BTreeMap<_, _>>();
    let mut planned = plans.iter().map(|plan|
        ((plan.note_start, plan.note_end), plan.clone())).collect::<std::collections::BTreeMap<_, _>>();
    for component in components {
        let chosen = component.iter().filter_map(|range| planned.get(&(range.start, range.end)))
            .cloned().collect::<Vec<_>>();
        let Some(spelling) = chosen.first() else { continue; };
        if chosen.iter().any(|plan| (plan.step, plan.alter, plan.octave)
            != (spelling.step, spelling.alter, spelling.octave)) {
            return Err("functional master mirror conflicting original chain spellings".to_string());
        }
        for range in component {
            let note = by_range.get(&(range.start, range.end))
                .ok_or_else(|| "functional master mirror original chain is not a complete note".to_string())?;
            if start_measure.is_some_and(|start| functional_measure_ordinal(note) < start) {
                return Err("functional master mirror original chain exceeds the authorized tonal scope".to_string());
            }
            let pitch = note.pitch.as_ref().ok_or_else(|| "functional master mirror original chain is not pitched".to_string())?;
            if functional_respelling_octave(pitch.midi, spelling.step, spelling.alter, pitch.octave)
                != Some(spelling.octave) {
                return Err("functional master mirror original chain changed sounding pitch".to_string());
            }
            let mut plan = spelling.clone(); plan.note_start = range.start; plan.note_end = range.end;
            planned.remove(&(range.start, range.end));
            plans.retain(|plan| plan.note_start != range.start);
            plans.push(plan);
        }
    }
    if !planned.is_empty() {
        return Err("functional master mirror planned occurrence lacks original chain membership".to_string());
    }
    let completed = plans.iter().map(|plan| (plan.note_start, plan))
        .collect::<std::collections::BTreeMap<_, _>>();
    let mut chord = Vec::<&AtomicNote>::new();
    let verify_chord = |chord: &[&AtomicNote]| -> Result<(), String> {
        if !chord.iter().any(|note| completed.contains_key(&note.note_start)) { return Ok(()); }
        let mut pitches = std::collections::BTreeMap::new();
        for note in chord {
            let Some(pitch) = &note.pitch else { continue; };
            let spelling = completed.get(&note.note_start).map_or(
                (pitch.step.as_str(), pitch.alter, pitch.octave), |plan| (plan.step, plan.alter, plan.octave));
            if pitches.insert(pitch.midi, spelling).is_some_and(|old| old != spelling) {
                return Err("functional master mirror conflicting same-key chord spellings".to_string());
            }
        }
        Ok(())
    };
    for note in &notes {
        if !note.is_chord || chord.last().is_some_and(|previous|
            previous.measure != note.measure || previous.run != note.run) {
            verify_chord(&chord)?; chord.clear();
        }
        chord.push(note);
    }
    verify_chord(&chord)?;
    plans.sort_by_key(|plan| std::cmp::Reverse(plan.note_start));
    Ok(plans)
}

fn canonical_master_functional_respelling_from_render(
    master_xml: &str,
    render_xml: &str,
    original_chains: &crate::master_state_identity::OriginalFunctionalRespellingChains,
) -> (Result<String, String>, Option<ExactTransformationReceipt>) {
    // The frozen `&str` must be the bound Render snapshot: the fact is derived
    // from exactly these bytes and nothing else of the Render is interpreted.
    let Some(tonal_frame) = TonalFrameFact::derive_from_render_snapshot(render_xml)
        .filter(|fact| fact.binds_snapshot(render_xml))
    else {
        original_chains.observe_original_respelling_veto("render_tonal_frame_unbound");
        return (Err("functional master mirror lost render fifths".to_string()), None);
    };
    let mut edit_script: Option<Vec<crate::master_state_identity::ExactEdit>> = None;
    let mut u0_written_families = Vec::new();
    let mut u0_keyed_sha256 = None;
    let candidate = (|| -> Result<String, String> {
        let render_fifths = tonal_frame
            .opening_fifths
            .ok_or_else(|| "functional master mirror lost render fifths".to_string())?;
        let render_keys = tonal_frame.explicit_key_vector.clone();
        let master_keys = functional_explicit_key_signatures(master_xml);

        let fixed_zero_signature = render_fifths == 0 && render_keys.len() == 1
            && master_keys == render_keys;
        let candidate = if render_fifths != 0 || fixed_zero_signature {
            if functional_opening_fifths(master_xml) != Some(render_fifths) {
                return Err("functional master mirror is not bound to the render key".to_string());
            }
            let relative_minor_tonic = (7 * render_fifths + 9).rem_euclid(12);
            let minor = !fixed_zero_signature
                && tonal_frame.scorewide_final_bass == Some(relative_minor_tonic);
            let major_tonic = (7 * render_fifths).rem_euclid(12);
            let tonic = if minor { relative_minor_tonic } else { major_tonic };
            let mut spelling_plans = if fixed_zero_signature { Vec::new() } else {
                functional_respelling_plans_for_tonal_frame_from_measure(
                    master_xml, render_fifths, tonic, minor, None,
                )
            };
            // The prospective reading projection has no committed key vector.
            // At this sink the same proof must be bound to Master and Render.
            spelling_plans.retain(|plan| !plan.kind.bound_harmonic());
            if master_keys == render_keys
                && let Some((chromatic_candidates, _)) = bound_key_diatonic_plans(
                    master_xml, &parse_atomic_notes(master_xml), None,
                )
            {
                spelling_plans.extend(chromatic_candidates.into_iter().filter(|plan|
                    plan.kind.bound_harmonic() || !fixed_zero_signature
                        && plan.kind == FunctionalRespellingKind::ChromaticPassing));
                // The existing functional plan keeps precedence at a shared note.
                spelling_plans.sort_by_key(|plan| std::cmp::Reverse(plan.note_start));
                spelling_plans.dedup_by_key(|plan| plan.note_start);
            }
            let harmonic_ranges = |plans: &[FunctionalRespellingPlan]| plans.iter()
                .filter(|plan| plan.kind.bound_harmonic())
                .map(|plan| (plan.note_start, plan.note_end)).collect::<BTreeSet<_>>();
            let expected_harmonic_ranges = harmonic_ranges(&spelling_plans);
            let plans = original_chain_functional_respelling_plans(
                master_xml, master_xml, &[], original_chains, spelling_plans, None,
            )?;
            if harmonic_ranges(&plans) != expected_harmonic_ranges {
                return Err("functional master mirror bound harmonic group changed scope".to_string());
            }
            let note_edits = functional_respelling_edits_for_tonal_frame_from_measure(
                master_xml, render_fifths, tonic, minor, None, Some(&plans),
            );
            u0_written_families = u0_original_respelling_families(master_xml, &plans, &note_edits);
            u0_keyed_sha256 = Some(crate::sha256::hex(master_xml.as_bytes()));
            edit_script = Some(crate::master_state_identity::exact_script_from_descending_application(note_edits));
            functional_enharmonic_candidate_from_plans(master_xml, plans).0
        } else if render_keys.len() == 1 {
            return Ok(master_xml.to_string());
        } else {
            let [(opening_measure, 0), (boundary_measure, target_fifths)] = render_keys.as_slice() else {
                return Err("functional final-section master mirror requires exactly one local key change".to_string());
            };
            if *target_fifths == 0
                || !TONAL_EVIDENCE_PROFILES
                    .iter()
                    .any(|profile| profile.fifths == *target_fifths)
                || *boundary_measure <= *opening_measure
                || master_keys.len() != 1
                || master_keys[0] != (*opening_measure, 0)
            {
                return Err("functional final-section master mirror key vector is not tightly bound".to_string());
            }
            let final_bass = match tonal_frame.boundary_tail_bass {
                Some((bound_boundary, final_bass)) if bound_boundary == *boundary_measure => final_bass,
                _ => None,
            }
            .ok_or_else(|| "functional final-section master mirror lost final bass".to_string())?;
            let major_tonic = (7 * *target_fifths).rem_euclid(12);
            let relative_minor_tonic = (major_tonic + 9).rem_euclid(12);
            let (tonic, minor) = if final_bass == major_tonic {
                (major_tonic, false)
            } else if final_bass == relative_minor_tonic {
                (relative_minor_tonic, true)
            } else {
                return Err("functional final-section master mirror final bass rejects target key".to_string());
            };
            let keyed = rewrite_key_signature_for_measure_plain(
                master_xml,
                *boundary_measure,
                *target_fifths,
            );
            let key_edits = key_signature_for_measure_edits(
                master_xml,
                *boundary_measure,
                *target_fifths,
            );
            let original_key_edits = crate::master_state_identity::exact_script_from_descending_application(key_edits.clone());
            let plans = original_chain_functional_respelling_plans(
                master_xml, &keyed, &original_key_edits, original_chains,
                functional_respelling_plans_for_tonal_frame_from_measure(
                    &keyed, *target_fifths, tonic, minor, Some(*boundary_measure)),
                Some(*boundary_measure),
            )?;
            let note_edits = functional_respelling_edits_for_tonal_frame_from_measure(
                &keyed,
                *target_fifths,
                tonic,
                minor,
                Some(*boundary_measure),
                Some(&plans),
            );
            u0_written_families = u0_original_respelling_families(&keyed, &plans, &note_edits);
            u0_keyed_sha256 = Some(crate::sha256::hex(keyed.as_bytes()));
            edit_script = crate::master_state_identity::compose_exact_edit_scripts(
                master_xml,
                crate::master_state_identity::exact_script_from_descending_application(key_edits),
                crate::master_state_identity::exact_script_from_descending_application(note_edits),
            );
            functional_enharmonic_candidate_from_plans(&keyed, plans).0
        };

        parse_musicxml(&candidate)
            .map_err(|error| format!("functional master mirror parse failed: {error}"))?;
        if functional_explicit_key_signatures(&candidate) != render_keys {
            return Err("functional master mirror failed exact key-vector readback".to_string());
        }
        let before = parse_atomic_notes(master_xml);
        let after = parse_atomic_notes(&candidate);
        if before.len() != after.len()
            || before.iter().zip(&after).any(|(left, right)| {
                left.pitch.as_ref().map(|pitch| pitch.midi)
                    != right.pitch.as_ref().map(|pitch| pitch.midi)
                    || left.start != right.start
                    || left.duration != right.duration
                    || left.staff != right.staff
                    || left.voice != right.voice
            })
        {
            return Err("functional master mirror changed a musical invariant".to_string());
        }
        Ok(candidate)
    })();
    let legacy_candidate = match candidate {
        Ok(legacy_candidate) => legacy_candidate,
        Err(error) => {
            original_chains.observe_original_respelling_veto("functional_plan_refused");
            return (Err(error), None);
        }
    };
    if legacy_candidate == master_xml {
        original_chains.observe_original_respelling_families(None, Vec::new());
        return (Ok(legacy_candidate), None);
    }
    // Fail-closed equivalence: the receipt geometry bound at origin must
    // reproduce the legacy algorithm's output byte-exactly.
    let receipt = edit_script.and_then(|edits| {
        ExactTransformationReceipt::mint_exact_receipt(
            FunctionalRespellingExactMint { _sealed: () },
            master_xml,
            &legacy_candidate,
            edits,
        )
    });
    if receipt.is_none() {
        original_chains.observe_original_respelling_veto("exact_geometry_mismatch");
        return (
            Err("functional master mirror EXACT geometry diverges from the legacy respelling algorithm".to_string()),
            None,
        );
    }
    original_chains.observe_original_respelling_families(u0_keyed_sha256, u0_written_families);
    (Ok(legacy_candidate), receipt)
}

type U0MasterRespellingFamily = ((usize, usize), &'static str, [String; 2]);

fn u0_original_respelling_families(
    keyed: &str,
    plans: &[FunctionalRespellingPlan],
    note_edits: &[(usize, usize, String)],
) -> Vec<U0MasterRespellingFamily> {
    let families = plans.iter().map(|plan| {
        ((plan.note_start, plan.note_end), plan.kind.u0_label())
    }).collect::<BTreeMap<_, _>>();
    let written_pitch = |block| parse_pitch_from_note_block(block).map_or_else(|| "?".to_owned(),
        |pitch| format!("{}:{}:{}", pitch.step, pitch.alter, pitch.octave));
    note_edits.iter().filter_map(|(start, end, materialized)| {
        let range = (*start, *end);
        let family = *families.get(&range)?;
        let original = keyed.get(*start..*end)?;
        Some((range, family, [written_pitch(original), written_pitch(materialized)]))
    }).collect()
}

fn first_last_visible_pitch_labels(notes: &[AtomicNote]) -> (String, String) {
    let labels = notes
        .iter()
        .filter(|note| note.visible && note.pitch.is_some())
        .map(|note| note.pitch.as_ref().expect("filtered pitch").label.clone())
        .collect::<Vec<_>>();
    let first = labels
        .first()
        .cloned()
        .unwrap_or_else(|| "unbound".to_string());
    let last = labels
        .last()
        .cloned()
        .unwrap_or_else(|| "unbound".to_string());
    (first, last)
}

fn key_signature_measure_fifths(xml: &str, measure_number: usize) -> Option<i32> {
    let mut scan = 0_usize;
    while let Some((start, end, number)) = find_next_measure_bounds(xml, scan) {
        if number == measure_number {
            let measure = &xml[start..end];
            return extract_first_text_from_fragment(measure, "fifths")
                .and_then(|value| value.trim().parse::<i32>().ok());
        }
        scan = end;
    }
    None
}

fn rewrite_measure_key_signature(measure: &str, target_fifths: i32) -> String {
    let Some((start, end, replacement)) = measure_key_signature_edit(measure, target_fifths) else {
        return measure.to_string();
    };
    format!("{}{}{}", &measure[..start], replacement, &measure[end..])
}

// ---- merged from src/pipeline_shards/key_signature_enharmonic_audit_tail.rs ----
// v0.10.702 KeySignatureEnharmonicAuditTailShardConsolidationNoBehaviorChange.
// Mechanical consolidation of the key-signature/enharmonic audit-only tail.
// Former part_44..part_45 are included below in the same order.

// ---- merged from src/pipeline_shards/part_44.rs ----
// v0.10.602 KeySignatureEnharmonicMapAuditNoMutation.
// Whole-piece key/enharmonic map from the current source score.
// Audit-only: no key signature, pitch spelling, note, staff, voice, onset or
// duration may be changed here.

// r725: obsolete KeySignatureEnharmonicMap audit/profile island retired after r724
// Clippy proved the former observation consumer removal left this island unreachable.
// The active carried-key helper below remains because TonalSegmentation and current tonal evidence consume it.

fn carried_key_signature_fifths(xml: &str, measure: usize) -> Option<i32> {
    let mut last = None;
    for current in 1..=measure {
        if let Some(fifths) = key_signature_measure_fifths(xml, current) {
            last = Some(fifths);
        }
    }
    last
}

// ---- merged from src/pipeline_shards/part_45.rs ----
// r725 RetiredObservationProjectionHarvestClippyClosure:
// The former late KeySignatureEnharmonicSpan writer and its observation-only
// report projection are fully retired. The active score-wide tonal decision,
// spelling authority and TonalSegmentation evidence below remain unchanged.

// v0.10.1477 shared tonal evidence profiles.
// The score-wide opening-signature writer above continues to consume only its
// restricted global-profile/final-bass/notation-cost proof. The segmentation
// analysis remains an audit producer and owns no writer. Its unique six-channel
// full-evidence boundary may now be consumed only by the existing final-section
// writer after a non-returning tail, final-bass and notation-saving readback.
// It still grants no independent respelling or barline authority.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TonalEvidenceProfile {
    name: &'static str,
    fifths: i32,
    tonic: i32,
    minor: bool,
}

/// Read-only projection of the existing score-wide tonal evidence owner.
///
/// This is intentionally not a key-signature decision and grants no writer capability. It only
/// exposes the already computed best/second profile evidence in an identity-free form so audit
/// consumers do not need to duplicate tonal-profile truth.
pub(crate) type ScorewideTonalEvidenceProjection = (&'static str, i32, bool, i64, i64);

pub(crate) fn scorewide_tonal_evidence_projection_from_xml(
    xml: &str,
) -> Option<ScorewideTonalEvidenceProjection> {
    let notes = parse_atomic_notes(xml);
    let visible = notes
        .iter()
        .filter(|note| note.visible && note.pitch.is_some())
        .collect::<Vec<_>>();
    let (profile, best_score, second_score) = tonal_evidence_best_profile_audit(&visible)?;
    Some((
        profile.name,
        profile.tonic,
        profile.minor,
        best_score,
        second_score,
    ))
}

const TONAL_EVIDENCE_PROFILES: [TonalEvidenceProfile; 24] = [
    TonalEvidenceProfile { name: "C-Dur/C-major", fifths: 0, tonic: 0, minor: false },
    TonalEvidenceProfile { name: "G-Dur/G-major", fifths: 1, tonic: 7, minor: false },
    TonalEvidenceProfile { name: "D-Dur/D-major", fifths: 2, tonic: 2, minor: false },
    TonalEvidenceProfile { name: "A-Dur/A-major", fifths: 3, tonic: 9, minor: false },
    TonalEvidenceProfile { name: "E-Dur/E-major", fifths: 4, tonic: 4, minor: false },
    TonalEvidenceProfile { name: "H-Dur/B-major", fifths: 5, tonic: 11, minor: false },
    TonalEvidenceProfile { name: "Fis-Dur/F-sharp-major", fifths: 6, tonic: 6, minor: false },
    TonalEvidenceProfile { name: "Des-Dur/D-flat-major", fifths: -5, tonic: 1, minor: false },
    TonalEvidenceProfile { name: "As-Dur/A-flat-major", fifths: -4, tonic: 8, minor: false },
    TonalEvidenceProfile { name: "Es-Dur/E-flat-major", fifths: -3, tonic: 3, minor: false },
    TonalEvidenceProfile { name: "B-Dur/B-flat-major", fifths: -2, tonic: 10, minor: false },
    TonalEvidenceProfile { name: "F-Dur/F-major", fifths: -1, tonic: 5, minor: false },
    TonalEvidenceProfile { name: "a-Moll/A-minor", fifths: 0, tonic: 9, minor: true },
    TonalEvidenceProfile { name: "e-Moll/E-minor", fifths: 1, tonic: 4, minor: true },
    TonalEvidenceProfile { name: "h-Moll/B-minor", fifths: 2, tonic: 11, minor: true },
    TonalEvidenceProfile { name: "fis-Moll/F-sharp-minor", fifths: 3, tonic: 6, minor: true },
    TonalEvidenceProfile { name: "cis-Moll/C-sharp-minor", fifths: 4, tonic: 1, minor: true },
    TonalEvidenceProfile { name: "gis-Moll/G-sharp-minor", fifths: 5, tonic: 8, minor: true },
    TonalEvidenceProfile { name: "dis-Moll/D-sharp-minor", fifths: 6, tonic: 3, minor: true },
    TonalEvidenceProfile { name: "b-Moll/B-flat-minor", fifths: -5, tonic: 10, minor: true },
    TonalEvidenceProfile { name: "f-Moll/F-minor", fifths: -4, tonic: 5, minor: true },
    TonalEvidenceProfile { name: "c-Moll/C-minor", fifths: -3, tonic: 0, minor: true },
    TonalEvidenceProfile { name: "g-Moll/G-minor", fifths: -2, tonic: 7, minor: true },
    TonalEvidenceProfile { name: "d-Moll/D-minor", fifths: -1, tonic: 2, minor: true },
];


#[derive(Debug, Clone, Default)]
struct ScorewideTonalKeySignatureDecision {
    candidate: Option<TonalEvidenceProfile>,
    global_profile: Option<TonalEvidenceProfile>,
    opening_measure: Option<usize>,
    source_fifths: Option<i32>,
    final_bass_pc: Option<i32>,
    open_cost: usize,
    target_cost: usize,
    best_cost: usize,
    saving_percent: i32,
    reason: &'static str,
}

#[cfg(test)]
fn scorewide_tonal_key_signature_decision(
    xml: &str,
    notes: &[AtomicNote],
) -> ScorewideTonalKeySignatureDecision {
    scorewide_tonal_key_signature_decision_with_bass(xml, notes, |notes| scorewide_final_bass_pitch_class(notes).into_iter().collect(), true)
}

fn scorewide_tonal_key_signature_decision_with_bass(
    xml: &str,
    notes: &[AtomicNote],
    closing_pitches: fn(&[&AtomicNote]) -> Vec<i32>,
    profile_allowed: bool,
) -> ScorewideTonalKeySignatureDecision {
    let opening_measure = tonal_evidence_measure_numbers_audit(xml).first().copied();
    let source_fifths = opening_measure
        .and_then(|measure| key_signature_measure_fifths(xml, measure));
    let visible = notes
        .iter()
        .filter(|note| note.visible && note.pitch.is_some())
        .collect::<Vec<_>>();
    let closing = closing_pitches(&visible);
    let final_bass_pc = closing.iter().min().map(|midi| midi.rem_euclid(12));
    let open_cost = scorewide_signature_accidental_cost(&visible, 0);
    let best_cost = (-5..=6)
        .map(|fifths| scorewide_signature_accidental_cost(&visible, fifths))
        .min()
        .unwrap_or(open_cost);
    let weight_context = tonal_evidence_weight_context_audit(&visible);
    let mut scored = TONAL_EVIDENCE_PROFILES
        .iter()
        .map(|profile| {
            (
                *profile,
                tonal_evidence_profile_score_audit(&visible, *profile, &weight_context),
            )
        })
        .collect::<Vec<_>>();
    scored.sort_by(|left, right| {
        right
            .1
            .cmp(&left.1)
            .then_with(|| left.0.fifths.abs().cmp(&right.0.fifths.abs()))
            .then_with(|| left.0.minor.cmp(&right.0.minor))
    });
    let global = scored.first().copied();
    let global_profile = global.map(|row| row.0);

    let fail = |reason| ScorewideTonalKeySignatureDecision {
        candidate: None,
        global_profile,
        opening_measure,
        source_fifths,
        final_bass_pc,
        open_cost,
        target_cost: 0,
        best_cost,
        saving_percent: 0,
        reason,
    };

    if source_fifths != Some(0) {
        return fail("source_signature_not_open_fail_closed");
    }
    if !profile_allowed {
        return fail("seed_opening_inference_not_authorized");
    }
    if visible.len() < 24 || opening_measure.is_none() || final_bass_pc.is_none() {
        return fail("insufficient_scorewide_tonal_evidence");
    }
    let Some((global_profile_value, global_score)) = global else {
        return fail("global_tonal_profile_unbound");
    };
    let final_tonic = final_bass_pc.expect("checked final bass");
    let candidate_score = |profile: TonalEvidenceProfile| {
        scored
            .iter()
            .find(|row| row.0 == profile)
            .map_or(i64::MIN / 4, |row| row.1)
    };
    let qualifies = |profile: TonalEvidenceProfile| {
        if !profile.minor {
            return major_signature_saves(profile.fifths, open_cost,
                signature_cost(&visible, profile.fifths, true));
        }
        if profile.fifths == 0 || profile.fifths.abs() > 5 {
            return false;
        }
        let target = scorewide_signature_accidental_cost(&visible, profile.fifths);
        let saving_green = open_cost > 0
            && open_cost.saturating_sub(target).saturating_mul(100)
                >= open_cost.saturating_mul(25);
        let near_best_green = target.saturating_mul(100)
            <= best_cost.max(1).saturating_mul(115);
        saving_green && near_best_green
    };

    // A played bass can be released before the upper notes of its last chord.
    // The remaining notes still name the tonic when they hold it and nothing
    // outside its triad.
    let closes = global_profile_value.tonic == final_tonic
        || closing_within_tonic_triad(&closing, global_profile_value);
    let selected = if closes && qualifies(global_profile_value) {
        Some(global_profile_value)
    } else {
        TONAL_EVIDENCE_PROFILES
            .iter()
            .copied()
            .filter(|profile| profile.minor)
            .filter(|profile| profile.tonic == final_tonic)
            .filter(|profile| {
                global_profile_value.tonic
                    == (profile.tonic + 7).rem_euclid(12)
            })
            .filter(|profile| qualifies(*profile))
            .filter(|profile| {
                let score = candidate_score(*profile);
                score > 0
                    && (global_score <= 0
                        || score.saturating_mul(100)
                            >= global_score.saturating_mul(35))
            })
            .max_by(|left, right| {
                candidate_score(*left)
                    .cmp(&candidate_score(*right))
                    .then_with(|| {
                        scorewide_signature_accidental_cost(&visible, right.fifths)
                            .cmp(&scorewide_signature_accidental_cost(&visible, left.fifths))
                    })
            })
    };

    let Some(candidate) = selected else {
        return fail("sectional_modal_or_cost_conflict_fail_closed");
    };
    let target_cost = signature_cost(&visible, candidate.fifths, !candidate.minor);
    let best_cost = if candidate.minor {
        best_cost
    } else {
        (-5..=6).map(|k| signature_cost(&visible, k, true)).min().unwrap_or(open_cost)
    };
    let saving_display = if open_cost == 0 {
        0
    } else {
        open_cost
            .saturating_sub(target_cost)
            .saturating_mul(100)
            .saturating_div(open_cost) as i32
    };
    let reason = if candidate == global_profile_value && candidate.tonic != final_tonic {
        "global_profile_closing_tonic_triad_and_notation_cost_agree"
    } else if candidate == global_profile_value {
        "global_profile_final_bass_and_notation_cost_agree"
    } else {
        "minor_tonic_final_bass_with_dominant_area_saturation_and_notation_cost_agree"
    };

    ScorewideTonalKeySignatureDecision {
        candidate: Some(candidate),
        global_profile,
        opening_measure,
        source_fifths,
        final_bass_pc,
        open_cost,
        target_cost,
        best_cost,
        saving_percent: saving_display,
        reason,
    }
}

/// The closing notes hold the tonic and no pitch class outside its triad.
fn closing_within_tonic_triad(closing: &[i32], profile: TonalEvidenceProfile) -> bool {
    let third = if profile.minor { 3 } else { 4 };
    let degree = |midi: &i32| (midi - profile.tonic).rem_euclid(12);
    closing.iter().any(|midi| degree(midi) == 0)
        && closing.iter().all(|midi| [0, third, 7].contains(&degree(midi)))
}

fn scorewide_final_bass_pitch_class(notes: &[&AtomicNote]) -> Option<i32> {
    let last_measure = notes
        .iter()
        .filter_map(|note| note.measure.parse::<usize>().ok())
        .max()?;
    let final_start = notes
        .iter()
        .filter(|note| note.measure.parse::<usize>().ok() == Some(last_measure))
        .map(|note| note.start)
        .max()?;
    notes
        .iter()
        .filter(|note| note.measure.parse::<usize>().ok() == Some(last_measure))
        .filter(|note| note.start == final_start)
        .filter_map(|note| note.pitch.as_ref())
        .min_by_key(|pitch| pitch.midi)
        .map(|pitch| pitch.midi.rem_euclid(12))
}

fn scorewide_terminal_pitches(notes: &[&AtomicNote]) -> Vec<i32> {
    let release = |note: &AtomicNote| {
        if note.duration <= 0 {
            return None;
        }
        Some((note.measure.parse::<usize>().ok()?, note.start.checked_add(note.duration)?))
    };
    let Some((closing_measure, closing_time)) = notes.iter().copied().filter_map(release).max() else {
        return Vec::new();
    };
    notes.iter().copied()
        .filter(|note| release(note).is_some_and(|(measure, end)|
            measure == closing_measure && note.start < closing_time && closing_time <= end))
        .filter_map(|note| note.pitch.as_ref())
        .map(|pitch| pitch.midi)
        .collect()
}

fn major_signature_saves(fifths: i32, open: usize, target: usize) -> bool {
    fifths != 0 && (-6..=6).contains(&fifths) && target < open
}

fn scorewide_signature_accidental_cost(notes: &[&AtomicNote], fifths: i32) -> usize {
    signature_cost(notes, fifths, false)
}

fn signature_cost(notes: &[&AtomicNote], fifths: i32, diatonic: bool) -> usize {
    let mut ordered = notes.to_vec();
    ordered.sort_by(|left, right| {
        left.measure
            .parse::<usize>()
            .unwrap_or(usize::MAX)
            .cmp(&right.measure.parse::<usize>().unwrap_or(usize::MAX))
            .then_with(|| left.start.cmp(&right.start))
            .then_with(|| left.note_start.cmp(&right.note_start))
    });
    let mut current_measure = None::<usize>;
    let mut state =
        std::collections::BTreeMap::<(String, String, i32), i32>::new();
    let mut cost = 0_usize;
    for note in ordered {
        let Some(pitch) = note.pitch.as_ref() else {
            continue;
        };
        let measure = note.measure.parse::<usize>().unwrap_or(usize::MAX);
        if current_measure != Some(measure) {
            state.clear();
            current_measure = Some(measure);
        }
        let (step, alter, octave) = diatonic.then(||
            crate::model::key_spelling::diatonic_pitch(fifths, pitch.midi)
        ).flatten().unwrap_or((pitch.step.as_str(), pitch.alter, pitch.octave));
        let key = (note.staff.clone(), step.to_owned(), octave);
        let default = scorewide_signature_default_alter(fifths, step);
        let carried = state.get(&key).copied().unwrap_or(default);
        if carried != alter {
            cost = cost.saturating_add(1);
            state.insert(key, alter);
        }
    }
    cost
}

#[derive(Debug, Clone)]
struct FinalSectionTonalKeyCandidate {
    boundary_measure: usize,
    end_measure: usize,
    profile: TonalEvidenceProfile,
    tail_notes: usize,
    chromatic_notes: usize,
    accidental_before: usize,
    accidental_after: usize,
    saving_percent: i32,
}

fn final_section_tonal_key_candidate(
    xml: &str,
    notes: &[AtomicNote],
) -> Option<FinalSectionTonalKeyCandidate> {
    let measures = tonal_evidence_measure_numbers_audit(xml);
    let opening_measure = measures.first().copied()?;
    let end_measure = measures.last().copied()?;
    let explicit_keys = functional_explicit_key_signatures(xml);
    if explicit_keys.len() != 1 || explicit_keys[0] != (opening_measure, 0) {
        return None;
    }

    let audit = tonal_segmentation_evidence_audit_no_mutation(xml);
    let full = audit
        .rows
        .iter()
        .filter(|row| row.evidence_groups_green == 6 && row.source_fifths == Some(0))
        .collect::<Vec<_>>();
    if full.len() != 1 {
        return None;
    }
    let row = full[0];
    if row.candidate.fifths == 0
        || row.boundary_measure <= opening_measure
        || row.boundary_measure >= end_measure
    {
        return None;
    }
    if audit.rows.iter().any(|candidate| {
        candidate.boundary_measure > row.boundary_measure
            && candidate.candidate != row.candidate
            && candidate.verdict != "held_as_tonicization_or_chromatic_colour"
    }) {
        return None;
    }

    let tail = notes
        .iter()
        .filter(|note| note.visible && note.pitch.is_some())
        .filter(|note| functional_measure_ordinal(note) >= row.boundary_measure)
        .collect::<Vec<_>>();
    if tail.is_empty()
        || scorewide_final_bass_pitch_class(&tail) != Some(row.candidate.tonic)
    {
        return None;
    }
    let (tail_best, _, _) = tonal_evidence_best_profile_audit(&tail)?;
    if tail_best != row.candidate {
        return None;
    }

    let accidental_before = scorewide_signature_accidental_cost(&tail, 0);
    let preview_plans = functional_respelling_plans_for_tonal_frame_from_measure(
        xml,
        row.candidate.fifths,
        row.candidate.tonic,
        row.candidate.minor,
        Some(row.boundary_measure),
    );
    let (spelled_xml, _) = functional_enharmonic_candidate_from_plans(xml, preview_plans);
    let spelled_notes = parse_atomic_notes(&spelled_xml);
    let spelled_tail = spelled_notes
        .iter()
        .filter(|note| note.visible && note.pitch.is_some())
        .filter(|note| functional_measure_ordinal(note) >= row.boundary_measure)
        .collect::<Vec<_>>();
    if tail.len() != spelled_tail.len() {
        return None;
    }
    let accidental_after =
        scorewide_signature_accidental_cost(&spelled_tail, row.candidate.fifths);
    if accidental_after >= accidental_before {
        return None;
    }
    let saving = accidental_before.saturating_sub(accidental_after);
    let saving_share = match std::num::NonZeroUsize::new(accidental_before) {
        Some(accidental_before) => ((saving * 100) / accidental_before.get()) as i32,
        None => 0,
    };
    let chromatic_notes = tail
        .iter()
        .filter(|note| {
            note.pitch
                .as_ref()
                .is_some_and(|pitch| {
                        functional_key_diatonic_spelling(
                            row.candidate.fifths,
                            pitch.midi.rem_euclid(12),
                        )
                        .is_none()
                    },
                )
        })
        .count();

    Some(FinalSectionTonalKeyCandidate {
        boundary_measure: row.boundary_measure,
        end_measure,
        profile: row.candidate,
        tail_notes: tail.len(),
        chromatic_notes,
        accidental_before,
        accidental_after,
        saving_percent: saving_share,
    })
}

fn functional_explicit_key_signatures(xml: &str) -> Vec<(usize, i32)> {
    let mut keys = Vec::new();
    let mut scan = 0_usize;
    while let Some((start, end, measure)) = find_next_measure_bounds(xml, scan) {
        if let Some(fifths) = extract_first_text_from_fragment(&xml[start..end], "fifths")
            .and_then(|value| value.trim().parse::<i32>().ok())
        {
            keys.push((measure, fifths));
        }
        scan = end;
    }
    keys
}

#[derive(Debug, Clone)]
struct TonalSegmentationEvidenceRow {
    boundary_measure: usize,
    pre_start_measure: usize,
    post_end_measure: usize,
    source_fifths: Option<i32>,
    candidate: TonalEvidenceProfile,
    lbdm_boundary_score: i32,
    bee_queen_boundary_score: i32,
    tonal_margin: i64,
    stable_measures: usize,
    bass_cadence_score: i32,
    notation_cost_before: i64,
    notation_cost_after: i64,
    hmm_transition_score: i64,
    evidence_groups_green: usize,
    counterevidence: String,
    verdict: &'static str,
}

#[derive(Debug, Clone, Default)]
struct TonalSegmentationEvidenceAudit {
    boundaries_checked: usize,
    key_change_candidates: usize,
    full_evidence_candidates: usize,
    promising_candidates: usize,
    held_candidates: usize,
    rows: Vec<TonalSegmentationEvidenceRow>,
}

fn append_tonal_segmentation_evidence_audit_no_mutation_section(out: &mut String, xml: &str) {
    let audit = tonal_segmentation_evidence_audit_no_mutation(xml);
    out.push_static_section_header_v795(
        "\nTONAL-SEGMENTATION-EVIDENCE-AUDIT-NO-MUTATION",
        "---------------------------------------------------",
    );
    out.push_format_args(format_args!(
        "Status: v{} literaturgestuetzter Audit-only-Tonalitaetsbeweis. Cambouropoulos/LBDM und die Bienenkoenigin liefern nur Grenzkorrelation; Tonartautoritaet verlangt getrennt gewichtete Profil-, Bass-/Kadenz-, Transitions-, Stabilitaets- und Notationskostenbeweise. Dieser Audit schreibt selbst nichts. Nur der bestehende Finalabschnitts-Writer darf genau einen eindeutigen sechsfaktoriellen Endabschnitt nach zusaetzlichem Tail-, Schlussbass- und Notationsreadback konsumieren. Kein Doppelstrichrecht.\n",
        env!("CARGO_PKG_VERSION")
    ));
    out.push_format_args(format_args!(
        "Kurz: TonalSegmentationEvidenceAudit: BoundariesChecked {}; KeyChangeCandidates {}; FullEvidenceCandidates {}; PromisingCandidates {}; HeldCandidates {}; WriterOpen nein; RenderXmlWrite nein; MusicMutation nein; MasterApply nein.\n",
        audit.boundaries_checked,
        audit.key_change_candidates,
        audit.full_evidence_candidates,
        audit.promising_candidates,
        audit.held_candidates,
    ));
    crate::push_static_named_policy_line_v765(
        out,
        "BoundaryMethod",
        " LBDM-artige lokale Diskontinuitaet und Bienenkoenigin-Korrelation aus Fuehrungs-, Dichte- und Atemwechseln. Diese Kanaele lokalisieren nur ein moegliches Gelenk und beweisen keine Tonart.",
    );
    crate::push_static_named_policy_line_v765(
        out,
        "TonalMethod",
        " Alle 24 Dur-/Mollprofile werden ueber sichtbare Noten nach Dauer und metrischer Position gewichtet; Bass-/Kadenzsupport, mehrtaktige Stabilitaet und geringere Vorzeichenlast werden separat bilanziert.",
    );
    crate::push_static_named_policy_line_v765(
        out,
        "TransitionMethod",
        " Chew-inspirierter Quintabstands-Proxy und HMM-artige Wechselstrafe verhindern kurzlebige Tonikalisierungs- und Chromatikwechsel. Dies ist noch keine vollstaendige Spiral-Array- oder Viterbi-Implementierung.",
    );
    crate::push_static_ledger_header_v804(
        out,
        "TonalBoundary",
        "BoundaryM | Window | SourceFifths | Candidate | LBDM | Bee | Margin | Stable | BassCadence | AccidentalCostBeforeAfter | HMM | GreenGroups | Counterevidence | Verdict",
    );
    if audit.rows.is_empty() {
        out.push_str("none | no_identity_free_key_change_candidate | writer_closed\n");
    } else {
        for row in &audit.rows {
            out.push_format_args(format_args!(
                "{} | {}-{} | {} | {}({}) | {} | {} | {} | {} | {} | {}/{} | {} | {} | {} | {}\n",
                row.boundary_measure,
                row.pre_start_measure,
                row.post_end_measure,
                row.source_fifths.map_or_else(|| "unknown".to_string(), |value| value.to_string()),
                row.candidate.name,
                row.candidate.fifths,
                row.lbdm_boundary_score,
                row.bee_queen_boundary_score,
                row.tonal_margin,
                row.stable_measures,
                row.bass_cadence_score,
                row.notation_cost_before,
                row.notation_cost_after,
                row.hmm_transition_score,
                row.evidence_groups_green,
                row.counterevidence,
                row.verdict,
            ));
        }
    }
    crate::push_static_dec_line_v765(
        out,
        " Audit-only. Die Sektion selbst bleibt schreibgeschlossen. Der vorhandene Finalabschnitts-Writer darf nur den einzigen sechsfaktoriellen Kandidaten eines offen begonnenen Scores nach nicht zurueckkehrendem Tail-, Schlussbass- und Vorzeichenersparnis-Readback konsumieren. Vorzeichnung, enharmonische Schreibweise und Doppelstrich bleiben getrennte Entscheidungen.",
    );
}

fn tonal_segmentation_evidence_audit_no_mutation(xml: &str) -> TonalSegmentationEvidenceAudit {
    let notes = parse_atomic_notes(xml);
    let measure_numbers = tonal_evidence_measure_numbers_audit(xml);
    let mut audit = TonalSegmentationEvidenceAudit {
        boundaries_checked: measure_numbers.len().saturating_sub(1),
        ..TonalSegmentationEvidenceAudit::default()
    };
    if measure_numbers.len() < 4 {
        return audit;
    }

    let window_radius = 4_usize;
    for boundary_index in 1..measure_numbers.len() {
        let post_start_measure = measure_numbers[boundary_index];
        let pre_start_index = boundary_index.saturating_sub(window_radius);
        let post_end_index = (boundary_index + window_radius).min(measure_numbers.len());
        let pre_numbers = &measure_numbers[pre_start_index..boundary_index];
        let post_numbers = &measure_numbers[boundary_index..post_end_index];
        if pre_numbers.len() < 2 || post_numbers.len() < 3 {
            continue;
        }
        let pre_notes = tonal_evidence_notes_for_measures_audit(&notes, pre_numbers);
        let post_notes = tonal_evidence_notes_for_measures_audit(&notes, post_numbers);
        if pre_notes.len() < 8 || post_notes.len() < 12 {
            continue;
        }
        let Some((candidate, best_score, second_score)) = tonal_evidence_best_profile_audit(&post_notes) else {
            continue;
        };
        let source_fifths = carried_key_signature_fifths(xml, post_start_measure);
        if source_fifths == Some(candidate.fifths) {
            continue;
        }

        let tonal_margin = best_score.saturating_sub(second_score);
        let lbdm_boundary_score = tonal_evidence_lbdm_boundary_score_audit(&pre_notes, &post_notes);
        let bee_queen_boundary_score = tonal_evidence_bee_queen_boundary_score_audit(&pre_notes, &post_notes);
        let stable_measures = tonal_evidence_stable_measures_audit(&notes, post_numbers, candidate);
        let bass_cadence_score = tonal_evidence_bass_cadence_score_audit(&post_notes, candidate);
        let notation_cost_before = tonal_evidence_source_notation_cost_audit(&post_notes, source_fifths);
        let notation_cost_after = tonal_evidence_notation_cost_audit(&post_notes, candidate);
        let transition_penalty = tonal_evidence_transition_penalty_audit(source_fifths, candidate);
        let hmm_transition_score = tonal_margin.saturating_sub(transition_penalty);
        let notation_saving = notation_cost_before.saturating_sub(notation_cost_after);

        let boundary_green = lbdm_boundary_score >= 2 && bee_queen_boundary_score >= 1;
        let profile_green = tonal_margin >= 48;
        let stability_green = stable_measures >= 3;
        let bass_green = bass_cadence_score >= 2;
        let notation_green = notation_saving >= 24;
        let transition_green = hmm_transition_score >= 24;
        let evidence_groups_green = [
            boundary_green,
            profile_green,
            stability_green,
            bass_green,
            notation_green,
            transition_green,
        ]
        .iter()
        .filter(|green| **green)
        .count();

        let mut counterevidence = Vec::new();
        if !boundary_green { counterevidence.push("boundary_weak"); }
        if !profile_green { counterevidence.push("profile_margin_low"); }
        if !stability_green { counterevidence.push("short_tonicization_risk"); }
        if !bass_green { counterevidence.push("bass_cadence_unconfirmed"); }
        if !notation_green { counterevidence.push("notation_saving_small"); }
        if !transition_green { counterevidence.push("transition_prior_rejects"); }
        let counterevidence = if counterevidence.is_empty() {
            "none_but_corpus_calibration_open".to_string()
        } else {
            counterevidence.join(",")
        };
        let verdict = if evidence_groups_green == 6 {
            "full_evidence_candidate_write_still_closed"
        } else if evidence_groups_green >= 4 {
            "promising_candidate_more_corpus_calibration"
        } else {
            "held_as_tonicization_or_chromatic_colour"
        };

        audit.rows.push(TonalSegmentationEvidenceRow {
            boundary_measure: post_start_measure,
            pre_start_measure: *pre_numbers.first().unwrap_or(&post_start_measure),
            post_end_measure: *post_numbers.last().unwrap_or(&post_start_measure),
            source_fifths,
            candidate,
            lbdm_boundary_score,
            bee_queen_boundary_score,
            tonal_margin,
            stable_measures,
            bass_cadence_score,
            notation_cost_before,
            notation_cost_after,
            hmm_transition_score,
            evidence_groups_green,
            counterevidence,
            verdict,
        });
    }

    audit.rows.sort_by(|left, right| {
        right.evidence_groups_green
            .cmp(&left.evidence_groups_green)
            .then_with(|| right.tonal_margin.cmp(&left.tonal_margin))
            .then_with(|| left.boundary_measure.cmp(&right.boundary_measure))
    });
    audit.key_change_candidates = audit.rows.len();
    audit.full_evidence_candidates = audit.rows.iter().filter(|row| row.evidence_groups_green == 6).count();
    audit.promising_candidates = audit.rows.iter().filter(|row| row.evidence_groups_green >= 4 && row.evidence_groups_green < 6).count();
    audit.held_candidates = audit.rows.len().saturating_sub(audit.full_evidence_candidates + audit.promising_candidates);
    audit
}

fn tonal_evidence_measure_numbers_audit(xml: &str) -> Vec<usize> {
    let mut numbers = Vec::new();
    let mut scan = 0_usize;
    while let Some((_, end, number)) = find_next_measure_bounds(xml, scan) {
        if numbers.last().copied() != Some(number) {
            numbers.push(number);
        }
        scan = end;
    }
    numbers
}

fn tonal_evidence_notes_for_measures_audit<'a>(notes: &'a [AtomicNote], measures: &[usize]) -> Vec<&'a AtomicNote> {
    let wanted = measures.iter().copied().collect::<std::collections::BTreeSet<_>>();
    notes.iter()
        .filter(|note| note.visible && note.pitch.is_some())
        .filter(|note| note.measure.parse::<usize>().ok().is_some_and(|value| wanted.contains(&value)))
        .collect()
}

fn tonal_evidence_best_profile_audit(notes: &[&AtomicNote]) -> Option<(TonalEvidenceProfile, i64, i64)> {
    let weight_context = tonal_evidence_weight_context_audit(notes);
    let mut scored = TONAL_EVIDENCE_PROFILES
        .iter()
        .map(|profile| (*profile, tonal_evidence_profile_score_audit(notes, *profile, &weight_context)))
        .collect::<Vec<_>>();
    scored.sort_by(|left, right| {
        right.1.cmp(&left.1)
            .then_with(|| left.0.fifths.abs().cmp(&right.0.fifths.abs()))
            .then_with(|| left.0.minor.cmp(&right.0.minor))
    });
    let (best_profile, best_score) = scored.first().copied()?;
    let second_score = scored.get(1).map_or(best_score, |row| row.1);
    Some((best_profile, best_score, second_score))
}

fn tonal_evidence_profile_score_audit(
    notes: &[&AtomicNote],
    profile: TonalEvidenceProfile,
    weight_context: &TonalEvidenceWeightContext,
) -> i64 {
    let mut score = 0_i64;
    for note in notes {
        let Some(pitch) = note.pitch.as_ref() else { continue; };
        let pitch_class = pitch.midi.rem_euclid(12);
        let weight = tonal_evidence_note_weight_audit(note, weight_context);
        if tonal_evidence_scale_contains_audit(profile, pitch_class) {
            score += 3 * weight;
        } else {
            score -= 4 * weight;
        }
        if pitch_class == profile.tonic {
            score += 2 * weight;
        } else if pitch_class == (profile.tonic + 7).rem_euclid(12) {
            score += weight;
        }
        if profile.minor && pitch_class == (profile.tonic + 11).rem_euclid(12) {
            score += weight;
        }
    }
    score
}

#[derive(Debug, Clone)]
struct TonalEvidenceWeightContext {
    duration_unit: i64,
    measure_ends: std::collections::BTreeMap<String, i64>,
}

fn tonal_evidence_weight_context_audit(notes: &[&AtomicNote]) -> TonalEvidenceWeightContext {
    let duration_unit = notes
        .iter()
        .map(|note| note.duration)
        .filter(|duration| *duration > 0)
        .fold(0_i64, tonal_evidence_gcd_audit)
        .max(1);
    let mut measure_ends = std::collections::BTreeMap::<String, i64>::new();
    for note in notes {
        let end = note.start.saturating_add(note.duration.max(0));
        let entry = measure_ends.entry(note.measure.clone()).or_insert(0);
        *entry = (*entry).max(end);
    }
    TonalEvidenceWeightContext {
        duration_unit,
        measure_ends,
    }
}

fn tonal_evidence_gcd_audit(mut left: i64, mut right: i64) -> i64 {
    left = left.abs();
    right = right.abs();
    while right != 0 {
        let remainder = left % right;
        left = right;
        right = remainder;
    }
    left
}

fn tonal_evidence_note_weight_audit(
    note: &AtomicNote,
    context: &TonalEvidenceWeightContext,
) -> i64 {
    let duration_weight = note
        .duration
        .max(context.duration_unit)
        .saturating_div(context.duration_unit)
        .clamp(1, 16);
    let measure_end = context
        .measure_ends
        .get(&note.measure)
        .copied()
        .unwrap_or(note.start.saturating_add(note.duration.max(0)))
        .max(1);
    let metric_weight = if note.start == 0 {
        4
    } else if note.start.saturating_mul(2) == measure_end {
        3
    } else if note.start.saturating_mul(4) % measure_end == 0 {
        2
    } else {
        1
    };
    duration_weight.saturating_mul(metric_weight)
}

fn tonal_evidence_scale_contains_audit(profile: TonalEvidenceProfile, pitch_class: i32) -> bool {
    let steps: &[i32] = if profile.minor {
        &[0, 2, 3, 5, 7, 8, 10]
    } else {
        &[0, 2, 4, 5, 7, 9, 11]
    };
    steps.iter().any(|step| (profile.tonic + step).rem_euclid(12) == pitch_class)
}

fn tonal_evidence_lbdm_boundary_score_audit(pre_notes: &[&AtomicNote], post_notes: &[&AtomicNote]) -> i32 {
    let mut score = 0_i32;
    let pre_last = pre_notes.iter().max_by_key(|note| (note.measure.parse::<usize>().unwrap_or(0), note.start));
    let post_first = post_notes.iter().min_by_key(|note| (note.measure.parse::<usize>().unwrap_or(usize::MAX), note.start));
    if let (Some(left), Some(right)) = (pre_last, post_first) {
        if let (Some(left_pitch), Some(right_pitch)) = (left.pitch.as_ref(), right.pitch.as_ref())
            && (left_pitch.midi - right_pitch.midi).abs() >= 5
        {
            score += 1;
        }
        let pre_measure_end = pre_notes.iter()
            .filter(|note| note.measure == left.measure)
            .map(|note| note.start.saturating_add(note.duration.max(0)))
            .max()
            .unwrap_or(left.start.saturating_add(left.duration.max(0)))
            .max(1);
        if left.start.saturating_add(left.duration.max(0)).saturating_mul(4) <= pre_measure_end.saturating_mul(3)
            || right.start.saturating_mul(4) >= pre_measure_end
        {
            score += 1;
        }
    }
    let pre_density = pre_notes.len() as i64;
    let post_density = post_notes.len() as i64;
    if (pre_density - post_density).abs().saturating_mul(2) >= pre_density.min(post_density).max(1) { score += 1; }
    let pre_mean = tonal_evidence_mean_midi_audit(pre_notes);
    let post_mean = tonal_evidence_mean_midi_audit(post_notes);
    if (pre_mean - post_mean).abs() >= 7 { score += 1; }
    score
}

fn tonal_evidence_bee_queen_boundary_score_audit(pre_notes: &[&AtomicNote], post_notes: &[&AtomicNote]) -> i32 {
    let mut score = 0_i32;
    if tonal_evidence_dominant_label_audit(pre_notes, true) != tonal_evidence_dominant_label_audit(post_notes, true) { score += 1; }
    if tonal_evidence_dominant_label_audit(pre_notes, false) != tonal_evidence_dominant_label_audit(post_notes, false) { score += 1; }
    if tonal_evidence_lbdm_boundary_score_audit(pre_notes, post_notes) >= 2 { score += 1; }
    if tonal_evidence_attack_spread_audit(pre_notes) != tonal_evidence_attack_spread_audit(post_notes) { score += 1; }
    score
}

fn tonal_evidence_dominant_label_audit(notes: &[&AtomicNote], staff: bool) -> String {
    let mut counts = std::collections::BTreeMap::<String, i64>::new();
    for note in notes {
        let label = if staff { note.staff.clone() } else { note.voice.clone() };
        *counts.entry(label).or_insert(0) += note.duration.max(1);
    }
    counts.into_iter().max_by(|left, right| left.1.cmp(&right.1).then_with(|| right.0.cmp(&left.0))).map(|row| row.0).unwrap_or_default()
}

fn tonal_evidence_attack_spread_audit(notes: &[&AtomicNote]) -> usize {
    notes.iter().map(|note| (note.measure.clone(), note.start)).collect::<std::collections::BTreeSet<_>>().len()
}

fn tonal_evidence_mean_midi_audit(notes: &[&AtomicNote]) -> i64 {
    let (sum, count) = notes.iter().filter_map(|note| note.pitch.as_ref()).fold(
        (0_i64, 0_i64),
        |(sum, count), pitch| (sum + pitch.midi as i64, count + 1),
    );
    if count == 0 { 0 } else { sum / count }
}

fn tonal_evidence_stable_measures_audit(notes: &[AtomicNote], measures: &[usize], candidate: TonalEvidenceProfile) -> usize {
    let mut stable = 0_usize;
    for measure in measures {
        let local = tonal_evidence_notes_for_measures_audit(notes, std::slice::from_ref(measure));
        let Some((best, _, _)) = tonal_evidence_best_profile_audit(&local) else { break; };
        if best == candidate { stable += 1; } else { break; }
    }
    stable
}

fn tonal_evidence_bass_cadence_score_audit(notes: &[&AtomicNote], candidate: TonalEvidenceProfile) -> i32 {
    let mut by_measure = std::collections::BTreeMap::<usize, Vec<&AtomicNote>>::new();
    for note in notes {
        if let Ok(number) = note.measure.parse::<usize>() {
            by_measure.entry(number).or_default().push(*note);
        }
    }
    let mut score = 0_i32;
    for local in by_measure.values().take(1).chain(by_measure.values().rev().take(1)) {
        if let Some(lowest) = local.iter().filter_map(|note| note.pitch.as_ref()).min_by_key(|pitch| pitch.midi) {
            let pc = lowest.midi.rem_euclid(12);
            if pc == candidate.tonic { score += 2; }
            else if pc == (candidate.tonic + 7).rem_euclid(12) { score += 1; }
        }
        if let Some(last) = local.iter().max_by_key(|note| note.start).and_then(|note| note.pitch.as_ref()) {
            let pc = last.midi.rem_euclid(12);
            if pc == candidate.tonic || pc == (candidate.tonic + 7).rem_euclid(12) {
                score += 1;
            }
        }
    }
    score
}

fn tonal_evidence_notation_cost_audit(notes: &[&AtomicNote], profile: TonalEvidenceProfile) -> i64 {
    let weight_context = tonal_evidence_weight_context_audit(notes);
    notes.iter().map(|note| {
        let Some(pitch) = note.pitch.as_ref() else { return 0; };
        if tonal_evidence_scale_contains_audit(profile, pitch.midi.rem_euclid(12)) {
            0
        } else {
            tonal_evidence_note_weight_audit(note, &weight_context)
        }
    }).sum()
}

fn tonal_evidence_source_notation_cost_audit(notes: &[&AtomicNote], source_fifths: Option<i32>) -> i64 {
    let Some(fifths) = source_fifths else { return 0; };
    TONAL_EVIDENCE_PROFILES.iter()
        .filter(|profile| profile.fifths == fifths)
        .map(|profile| tonal_evidence_notation_cost_audit(notes, *profile))
        .min()
        .unwrap_or(0)
}

fn tonal_evidence_transition_penalty_audit(source_fifths: Option<i32>, candidate: TonalEvidenceProfile) -> i64 {
    let Some(source) = source_fifths else { return 48; };
    let raw = (source - candidate.fifths).abs() as i64;
    let normalized = raw % 12;
    let fifth_distance = normalized.min(12 - normalized);
    let source_has_candidate_mode = TONAL_EVIDENCE_PROFILES
        .iter()
        .any(|profile| profile.fifths == source && profile.minor == candidate.minor);
    let mode_penalty = if source_has_candidate_mode { 0 } else { 12 };
    fifth_distance.saturating_mul(12).saturating_add(mode_penalty)
}


#[cfg(test)]
mod tonal_segmentation_evidence_tests {
    #[test]
    fn major_opening_needs_strict_savings_and_a_supported_signature() {
        assert!(super::major_signature_saves(6, 100, 99));
        assert!(super::major_signature_saves(-1, 100, 99));
        assert!(!super::major_signature_saves(5, 1, 1));
        assert!(!super::major_signature_saves(7, 100, 1));
        assert!(!super::major_signature_saves(0, 100, 1));
    }
    use super::*;

    #[test]
    fn closing_notes_name_the_tonic_without_its_bass() {
        let key = |tonic, minor| *TONAL_EVIDENCE_PROFILES.iter()
            .find(|profile| profile.tonic == tonic && profile.minor == minor).unwrap();
        for tonic in 0..12 {
            for (minor, third) in [(false, 4), (true, 3)] {
                let profile = key(tonic, minor);
                let base = 48 + tonic;
                // Third or fifth lowest, the tonic above it.
                assert!(closing_within_tonic_triad(&[base + third, base + 12], profile));
                assert!(closing_within_tonic_triad(&[base + 7, base + 12], profile));
                // No tonic, a foreign note, the other mode, nothing at all.
                assert!(!closing_within_tonic_triad(&[base + third, base + 7], profile));
                assert!(!closing_within_tonic_triad(&[base + 5, base + 9, base + 12], profile));
                assert!(!closing_within_tonic_triad(&[base, base + 7 - third], profile));
                assert!(!closing_within_tonic_triad(&[], profile));
            }
        }
    }

    #[test]
    fn profiles_cover_twelve_major_and_twelve_minor_tonics() {
        let major_tonics = TONAL_EVIDENCE_PROFILES
            .iter()
            .filter(|profile| !profile.minor)
            .map(|profile| profile.tonic)
            .collect::<std::collections::BTreeSet<_>>();
        let minor_tonics = TONAL_EVIDENCE_PROFILES
            .iter()
            .filter(|profile| profile.minor)
            .map(|profile| profile.tonic)
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(major_tonics.len(), 12);
        assert_eq!(minor_tonics.len(), 12);
    }

    #[test]
    fn nearby_fifth_transition_is_cheaper_than_remote_transition() {
        let nearby = TonalEvidenceProfile {
            name: "nearby",
            fifths: 1,
            tonic: 7,
            minor: false,
        };
        let remote = TonalEvidenceProfile {
            name: "remote",
            fifths: 6,
            tonic: 6,
            minor: false,
        };
        assert!(
            tonal_evidence_transition_penalty_audit(Some(0), nearby)
                < tonal_evidence_transition_penalty_audit(Some(0), remote)
        );
    }

    #[test]
    fn unknown_source_is_penalized_and_never_creates_notation_saving() {
        let candidate = TONAL_EVIDENCE_PROFILES[0];
        assert!(tonal_evidence_transition_penalty_audit(None, candidate) > 0);
        assert_eq!(tonal_evidence_source_notation_cost_audit(&[], None), 0);
    }

    #[test]
    fn tonal_boundary_ledger_is_complete_beyond_thirty_two_candidates() {
        let mut xml = String::from(
            "<score-partwise><part id=\"P1\"><measure number=\"\
1\"><attributes><key><fifths>0</fifths></key></attributes>",
        );
        let motif = "<note><pitch><step>G</step><octave>4</octave></pitch><duration>1</duration><voice>1</voice><staff>1</staff></note>\
                     <note><pitch><step>B</step><octave>4</octave></pitch><duration>1</duration><voice>1</voice><staff>1</staff></note>\
                     <note><pitch><step>D</step><octave>5</octave></pitch><duration>1</duration><voice>1</voice><staff>1</staff></note>\
                     <note><pitch><step>F</step><alter>1</alter><octave>5</octave></pitch><duration>1</duration><voice>1</voice><staff>1</staff></note>";
        xml.push_str(motif);
        xml.push_str("</measure>");
        for measure in 2..=40 {
            xml.push_format_args(format_args!("<measure number=\"{measure}\">"));
            xml.push_str(motif);
            xml.push_str("</measure>");
        }
        xml.push_str("</part></score-partwise>");

        let audit = tonal_segmentation_evidence_audit_no_mutation(&xml);
        assert!(audit.key_change_candidates > 32);
        assert_eq!(audit.rows.len(), audit.key_change_candidates);

        let mut out = String::new();
        append_tonal_segmentation_evidence_audit_no_mutation_section(&mut out, &xml);
        let ledger_rows = out
            .lines()
            .filter(|line| {
                line.ends_with("full_evidence_candidate_write_still_closed")
                    || line.ends_with("promising_candidate_more_corpus_calibration")
                    || line.ends_with("held_as_tonicization_or_chromatic_colour")
            })
            .count();
        assert_eq!(ledger_rows, audit.key_change_candidates);
    }
}

// r725: retired late-span report-projection tests and now-unreachable map/barline helpers removed with the retired projection.


/// The bound key-signature edits of `rewrite_key_signature_for_measure_plain`
/// in application order (start-descending) and pre coordinates: replace an
/// existing `<key>`, insert into an existing `<attributes>`, or insert a new
/// attributes/key block after the measure opening tag.
fn key_signature_for_measure_edits(
    xml: &str,
    measure_number: usize,
    target_fifths: i32,
) -> Vec<(usize, usize, String)> {
    let mut edits = Vec::new();
    let mut scan = 0_usize;
    while let Some((start, end, number)) = find_next_measure_bounds(xml, scan) {
        if number == measure_number
            && let Some((local_start, local_end, replacement)) =
                measure_key_signature_edit(&xml[start..end], target_fifths)
        {
            edits.push((start + local_start, start + local_end, replacement));
        }
        scan = end;
    }
    edits.reverse();
    edits
}

/// Geometry of `rewrite_measure_key_signature` as one edit in measure-local
/// coordinates; `None` where that function leaves the measure unchanged.
fn measure_key_signature_edit(measure: &str, target_fifths: i32) -> Option<(usize, usize, String)> {
    let new_key = format!("        <key><fifths>{target_fifths}</fifths></key>");
    // A later clef change has its own cursor position. Only a leading
    // attribute block can carry a key selected for the whole measure.
    let doc=roxmltree::Document::parse(measure).ok()?;
    let root=doc.root_element();
    let mut leading=None;
    let mut moved=false;
    let mut print_end=None;
    for child in root.children().filter(roxmltree::Node::is_element) {
        match child.tag_name().name() {
            "note"|"forward"|"backup"=>moved=true,
            "print" if !moved=>print_end=Some(child.range().end),
            "attributes"=>{
                let mut keys=child.children().filter(|n|n.has_tag_name("key"));
                if let Some(key)=keys.next(){
                    if moved || keys.next().is_some() || key.attribute("number").is_some(){return None}
                    return Some((key.range().start,key.range().end,new_key));
                }
                if !moved && leading.is_none(){leading=Some(child)}
            }
            _=>{}
        }
    }
    if let Some(attr)=leading {
        let insert=attr.children().filter(roxmltree::Node::is_element)
            .find(|node| !matches!(node.tag_name().name(),"footnote"|"level"|"divisions"))
            .map(|node|node.range().start)
            .or_else(||measure[attr.range()].rfind("</attributes>").map(|i|attr.range().start+i))?;
        return Some((insert,insert,format!("\n{new_key}")));
    }
    let insert_at=print_end.unwrap_or(measure.find('>')?+1);
    Some((
        insert_at,
        insert_at,
        format!("\n      <attributes>\n{new_key}\n      </attributes>"),
    ))
}

fn rewrite_key_signature_for_measure_plain(
    xml: &str,
    measure_number: usize,
    target_fifths: i32,
) -> String {
    let mut out = String::with_capacity(xml.len() + 128);
    let mut last = 0_usize;
    let mut scan = 0_usize;
    while let Some((start, end, number)) = find_next_measure_bounds(xml, scan) {
        out.push_str(&xml[last..start]);
        let measure = &xml[start..end];
        if number == measure_number {
            out.push_str(&rewrite_measure_key_signature(measure, target_fifths));
        } else {
            out.push_str(measure);
        }
        last = end;
        scan = end;
    }
    out.push_str(&xml[last..]);
    out
}



// ---- v0.10.713 former piano_voice_corpus_endpoint_tail.rs ----

// v0.10.709 PianoVoiceCorpusEndpointTailShardConsolidationNoBehaviorChange.
// Mechanical consolidation of the PianoVoice/BehindBars wait tail and the late corpus/endpoint trace tail.
// Former piano_voice_behind_bars_wait_tail.rs and corpus_endpoint_trace_tail.rs are included below in the same order.

// ---- merged from src/pipeline_shards/corpus_endpoint_trace_tail.rs ----
// v0.10.701 CorpusEndpointTraceTailShardConsolidationNoBehaviorChange.
// Mechanical consolidation of the late corpus/endpoint/staccato-report/voice-trace/WAV-onset tail.
// Former part_55..part_59 are included below in the same order.

// ---- merged from src/pipeline_shards/part_55.rs ----
// v0.10.627 Part06CorpusObservationTailShardNoBehaviorChange.
// Mechanical tail relief for corpus observation helpers previously at the end of part_06.rs.

fn observe_project_result(path: PathBuf, text: &str) -> CorpusProjectObservation {
    let file_name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("Projekt.result.txt");
    let mut project = file_name
        .strip_suffix(".result.txt")
        .unwrap_or(file_name)
        .to_string();
    for line in text.lines().take(20) {
        if let Some(value) = line.strip_prefix("Partitur:") {
            let value = value.trim();
            if !value.is_empty() {
                project = value.to_string();
            }
        }
    }
    let (blockers, warnings, hints) = parse_bwh_line(text).unwrap_or((0, 0, 0));
    let result_version = text
        .lines()
        .take(24)
        .find_map(|line| line.trim().strip_prefix("Werkzeug: etuschlopf "))
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    CorpusProjectObservation {
        project,
        report_path: path,
        result_version,
        result_ok: text.lines().any(|line| line.trim() == "Ergebnis: OK"),
        blockers,
        warnings,
        hints,
        retention_percent: parse_canonical_source_retention_percent(text),
        final_validator_clean: (blockers == 0 && warnings == 0)
            || text.contains("FinalValidator 0/0/0/0")
            || text.contains("Final B/W/H/K=0/0/0/0")
            || text.contains("finaler Validator B0 W0 H0 K0"),
        outputs_complete: None,
        execution_outcome_observed: None,
        tonal_boundaries_checked: parse_tonal_segmentation_summary_value(text, "BoundariesChecked")
            .unwrap_or(0),
    }
}







fn parse_tonal_segmentation_summary_value(text: &str, label: &str) -> Option<usize> {
    let line = text.lines().find(|line| line.contains("Kurz: TonalSegmentationEvidenceAudit:"))?;
    let marker = format!("{label} ");
    let tail = line.split_once(&marker)?.1;
    let digits = tail.chars().take_while(|ch| ch.is_ascii_digit()).collect::<String>();
    digits.parse::<usize>().ok()
}







fn missing_expected_projects(
    expected_projects: &[String],
    observations: &[CorpusProjectObservation],
) -> Vec<String> {
    expected_projects
        .iter()
        .filter(|expected| {
            !observations
                .iter()
                .any(|observation| observation.project == expected.as_str())
        })
        .cloned()
        .collect()
}

fn join_project_list(values: &[String]) -> String {
    values.join(", ")
}

// ---- merged from src/pipeline_shards/part_56.rs ----
// v0.10.627 Part16NotationEndpointTailShardNoBehaviorChange.
// Mechanical tail relief for notation endpoint cleanup helpers previously at the end of legacy part_16.rs (now composer_recovery_octave_beam_export_tail.rs).

#[derive(Debug, Clone)]
struct NotationEndpointTag {
    type_attr: String,
    number: String,
    abs_start: usize,
    abs_end: usize,
}

#[derive(Debug, Clone)]
struct NotationEndpointNote {
    visible: bool,
    rest: bool,
    staff: String,
    voice: String,
    pitch_midi: Option<i32>,
    slurs: Vec<NotationEndpointTag>,
    ties: Vec<NotationEndpointTag>,
}

#[path = "timed_tie_endpoints.rs"]
mod timed_tie_endpoints;

fn remove_orphan_slur_and_tie_endpoints(
    xml: &mut String,
) -> ((usize, usize), master_state_identity::OwnerReceipts) {
    let notes = collect_notation_endpoint_notes(xml);
    if notes.is_empty() {
        return ((0, 0), master_state_identity::OwnerReceipts::default());
    }
    // Exact extrema of this owner's immutable visible/non-rest observations.
    // Strict ordinal comparisons preserve the existing global slur pairing.
    let mut first_slur_start = BTreeMap::<&str, usize>::new();
    let mut last_slur_stop = BTreeMap::<&str, usize>::new();
    for (ordinal, note) in notes.iter().enumerate() {
        if !note.visible || note.rest { continue; }
        for tag in &note.slurs {
            match tag.type_attr.as_str() {
                "start" => { first_slur_start.entry(tag.number.as_str()).or_insert(ordinal); }
                "stop" => { last_slur_stop.insert(tag.number.as_str(), ordinal); }
                _ => {}
            }
        }
    }
    let mut remove_slur_ranges: Vec<(usize, usize)> = Vec::new();
    for (idx, note) in notes.iter().enumerate() {
        for tag in &note.slurs {
            if !note.visible || note.rest {
                remove_slur_ranges.push((tag.abs_start, tag.abs_end));
                continue;
            }
            match tag.type_attr.as_str() {
                "start" => {
                    let has_stop = last_slur_stop.get(tag.number.as_str()).is_some_and(|stop| *stop > idx);
                    if !has_stop {
                        remove_slur_ranges.push((tag.abs_start, tag.abs_end));
                    }
                }
                "stop" => {
                    let has_start = first_slur_start.get(tag.number.as_str()).is_some_and(|start| *start < idx);
                    if !has_start {
                        remove_slur_ranges.push((tag.abs_start, tag.abs_end));
                    }
                }
                _ => remove_slur_ranges.push((tag.abs_start, tag.abs_end)),
            }
        }
    }

    let remove_tie_ranges = timed_tie_endpoints::orphan_ranges(xml, &notes);
    let slur_count = remove_slur_ranges.len();
    let tie_count = remove_tie_ranges.len();
    let mut all = remove_slur_ranges;
    all.extend(remove_tie_ranges);
    let mut receipts = master_state_identity::OwnerReceipts::default();
    receipts.push_exact(remove_xml_ranges(xml, &all));
    receipts.push_exact(remove_empty_notations_blocks(xml).1);
    ((slur_count, tie_count), receipts)
}

// ---- merged from src/pipeline_shards/part_57.rs ----
// v0.10.627 Part12StaccatoReportTailShardNoBehaviorChange.
// Mechanical tail relief for the final staccato report helper now owned by the Noether/register/articulation readback tail.


// ---- merged from src/pipeline_shards/part_59.rs ----
// v0.10.635 WavOnsetOrderTruthAuditNoMutation.
// Coarse report-only bridge from notated onsets to WAV transient positions.

#[cfg(test)]
mod functional_respelling_exact_receipt_tests {
    use super::*;

    fn note(step: &str, alter: i32, octave: i32) -> String {
        let alter = if alter == 0 { String::new() } else { format!("<alter>{alter}</alter>") };
        format!(
            "<note><pitch><step>{step}</step>{alter}<octave>{octave}</octave></pitch><duration>1</duration><voice>1</voice><type>quarter</type><staff>1</staff></note>"
        )
    }

    fn part(id: &str, measures: &[String]) -> String {
        let body = measures
            .iter()
            .enumerate()
            .map(|(index, measure)| format!("<measure number=\"{}\">{measure}</measure>", index + 1))
            .collect::<String>();
        format!("<part id=\"{id}\">{body}</part>")
    }

    fn score(parts: &[String]) -> String {
        let list = parts
            .iter()
            .enumerate()
            .map(|(index, _)| format!("<score-part id=\"P{}\"><part-name>Piano</part-name></score-part>", index + 1))
            .collect::<String>();
        format!(
            "<?xml version=\"1.0\"?><score-partwise version=\"4.0\"><part-list>{list}</part-list>{}</score-partwise>",
            parts.concat()
        )
    }

    fn opening(fifths: i32) -> String {
        format!("<attributes><divisions>1</divisions><key><fifths>{fifths}</fifths></key><time><beats>4</beats><beat-type>4</beat-type></time></attributes>")
    }

    fn respelling_receipt(master: &str, post: &str, edits: Vec<crate::master_state_identity::ExactEdit>) -> bool {
        ExactTransformationReceipt::mint_exact_receipt(
            FunctionalRespellingExactMint { _sealed: () },
            master,
            post,
            edits,
        )
        .is_some_and(|receipt| {
            receipt.descriptor_row() == 60
                && receipt.realize_post_document(master).as_deref() == Some(post)
        })
    }

    #[test]
    fn key_signature_edit_covers_all_three_cases() {
        let boundary = usize::from(u8::MAX) % 7;
        let new_key = "        <key><fifths>2</fifths></key>";
        let cases = [
            // existing <key>: replace
            (
                "<attributes><divisions>1</divisions><key><fifths>0</fifths></key></attributes><note/>".to_string(),
                format!("<attributes><divisions>1</divisions>{new_key}</attributes><note/>"),
            ),
            // <attributes> without key: insert before </attributes>
            (
                "<attributes><divisions>1</divisions></attributes><note/>".to_string(),
                format!("<attributes><divisions>1</divisions>\n{new_key}</attributes><note/>"),
            ),
            // no <attributes>: insert a new attributes/key block after the opening tag
            (
                "<note/><note/>".to_string(),
                format!("\n      <attributes>\n{new_key}\n      </attributes><note/><note/>"),
            ),
        ];
        for (body, expected_body) in cases {
            let measure = format!("<measure number=\"{boundary}\">{body}</measure>");
            let expected = format!("<measure number=\"{boundary}\">{expected_body}</measure>");
            let (start, end, replacement) = measure_key_signature_edit(&measure, 2).expect("edit");
            let applied = format!("{}{}{}", &measure[..start], replacement, &measure[end..]);
            assert_eq!(applied, expected);
        }
        // An unterminated key binds no edit.
        let unterminated = format!(
            "<measure number=\"{boundary}\"><attributes><key><fifths>0</fifths></attributes></measure>"
        );
        assert!(measure_key_signature_edit(&unterminated, 2).is_none());
        // Every part's boundary measure receives its own edit, start-descending.
        let two_parts = score(&[
            part("P1", &[opening(0), "<note/>".to_string(), "<note/>".to_string()]),
            part("P2", &[opening(0), "<note/>".to_string(), "<note/>".to_string()]),
        ]);
        let edits = key_signature_for_measure_edits(&two_parts, 3, 2);
        assert_eq!(edits.len(), 2);
        assert!(edits[0].0 > edits[1].0);
    }

    #[test]
    fn inserted_key_respects_bound_xsd_order_and_original_exact_receipt() {
        let validator = schemaschlopf::compile_bound_instance_validator(
            schemaschlopf::MUSICXML40_SCHEMA_DIR,
        ).expect("bound MusicXML 4.0 schema");
        let cases = [
            "<clef><sign>F</sign><line>4</line></clef>",
            "<time><beats>4</beats><beat-type>4</beat-type></time>",
            "<staves>2</staves><clef number=\"2\"><sign>G</sign><line>2</line></clef>",
            "<part-symbol>brace</part-symbol><instruments>2</instruments>",
            "<staff-details><staff-lines>5</staff-lines></staff-details>",
            "<transpose><diatonic>0</diatonic><chromatic>0</chromatic></transpose>",
            "<measure-style><multiple-rest>2</multiple-rest></measure-style>",
        ];
        for tail in cases {
            let prefix = "<footnote>Bound editorial text</footnote><level>proof</level><divisions>1</divisions><!-- <clef> is only a comment -->";
            let attributes = format!("<attributes>{prefix}{tail}</attributes>");
            let input = score(&[part("P1", &[format!("{attributes}{}", note("C", 0, 4))])]);
            validator.validate_bytes(input.as_bytes()).expect("valid original");
            let invalid = input.replace("</attributes>", "<key><fifths>2</fifths></key></attributes>");
            assert!(validator.validate_bytes(invalid.as_bytes()).is_err(), "old append must fail: {tail}");
            let edits = key_signature_for_measure_edits(&input, 1, 2);
            let [(start, end, replacement)] = edits.as_slice() else { panic!("one local insertion") };
            assert_eq!(start, end);
            let output = format!("{}{}{}", &input[..*start], replacement, &input[*end..]);
            validator.validate_bytes(output.as_bytes()).expect("schema-ordered key insertion");
            assert!(output.contains(&format!("{prefix}\n        <key><fifths>2</fifths></key>{tail}")));
            assert_eq!(output.replace(replacement, ""), input, "all original bytes preserved");
            assert!(respelling_receipt(&input, &output,
                crate::master_state_identity::exact_script_from_descending_application(edits)));
        }
    }

    #[test]
    fn tonal_boundary_precedes_later_clef_and_keeps_print_and_comments() {
        for cursor in ["<note/>","<forward><duration>3</duration></forward>"] {
            let tail="<attributes><clef><sign>F</sign><line>4</line></clef></attributes>";
            let original=format!("<measure><print/><!-- <attributes/> -->{cursor}{tail}</measure>");
            let (start,end,edit)=measure_key_signature_edit(&original,-2).unwrap();
            let result=format!("{}{}{}",&original[..start],edit,&original[end..]);
            assert!(result.find("<print/>")<result.find("<key>"));
            assert!(result.find("<key>")<result.find(cursor));
            assert!(result.contains(tail));
            assert_eq!(result.matches("<key>").count(),1);
            let late=original.replace("<clef>","<key><fifths>1</fifths></key><clef>");
            assert!(measure_key_signature_edit(&late,-2).is_none());
        }
    }

    #[test]
    fn key_insertion_is_local_under_relocation_and_independent_duplication() {
        let body = format!("<attributes><clef><sign>F</sign><line>4</line></clef></attributes>{}", note("D", 0, 3));
        for boundary in [7, 41] {
            let measure = format!("<measure number=\"{boundary}\">{body}</measure>");
            let (start, end, replacement) = measure_key_signature_edit(&measure, -3).expect("local edit");
            assert_eq!(start, end);
            let local = format!("{}{}{}", &measure[..start], replacement, &measure[end..]);
            let input = format!("<score-partwise><part id=\"A\">{measure}</part><part id=\"B\">{measure}</part></score-partwise>");
            let edits = key_signature_for_measure_edits(&input, boundary, -3);
            assert_eq!(edits.len(), 2);
            let mut output = input.clone();
            for (start, end, replacement) in &edits {
                output = format!("{}{}{}", &output[..*start], replacement, &output[*end..]);
            }
            assert_eq!(output, format!("<score-partwise><part id=\"A\">{local}</part><part id=\"B\">{local}</part></score-partwise>"));
            assert!(respelling_receipt(&input, &output,
                crate::master_state_identity::exact_script_from_descending_application(edits)));
        }
        assert!(measure_key_signature_edit("<measure><attributes><clef></attributes></measure>", 2).is_none());
    }

    #[test]
    fn scorewide_respelling_geometry_reproduces_the_legacy_candidate() {
        let master_part = |id: &str| {
            part(id, &[format!("{}{}{}{}{}", opening(2), note("D", 0, 4), note("G", -1, 4), note("D", -1, 5), note("D", 0, 3))])
        };
        let master = score(&[master_part("P1"), master_part("P2")]);
        let legacy = functional_enharmonic_candidate_for_tonal_frame(&master, 2, 2, false).0;
        assert_ne!(legacy, master);
        assert_eq!(legacy.matches("<step>F</step><alter>1</alter>").count(), 2);
        assert_eq!(legacy.matches("<step>C</step><alter>1</alter>").count(), 2);
        let edits = crate::master_state_identity::exact_script_from_descending_application(
            functional_respelling_edits_for_tonal_frame_from_measure(&master, 2, 2, false, None, None),
        );
        assert_eq!(edits.len(), 4);
        assert!(respelling_receipt(&master, &legacy, edits.clone()));
        // Manipulated geometry is refused.
        let mut manipulated = edits;
        manipulated.pop();
        assert!(!respelling_receipt(&master, &legacy, manipulated));
        // Already functional spelling: no edit, no receipt.
        assert!(functional_respelling_edits_for_tonal_frame_from_measure(&legacy, 2, 2, false, None, None).is_empty());
    }

    #[test]
    fn diatonic_observation_preserves_selection_and_binds_an_original_tie_veto() {
        use crate::arrangement::representation_transport::RepresentationStep;

        let tied = note("D", -1, 5).replace("<voice>", "<tie type=\"start\"/><voice>");
        let notes = format!("{}{tied}{}", note("G", -1, 4), note("D", 0, 3));
        let original_key = opening(-1);
        let observed_key = opening(2);
        let input = score(&[part("P1", &[format!("{original_key}{notes}")])]);
        let keyed = score(&[part("P1", &[format!("{observed_key}{notes}")])]);
        let start = input.find(&original_key).expect("synthetic key span");
        let step = RepresentationStep::recorded(&input, &keyed, vec![
            (start..start + original_key.len(), observed_key),
        ]);
        let unobserved = key_change_render_respelling_plans(
            &step, None, functional_respelling_plans_for_tonal_frame_from_measure(
                &keyed, 2, 2, false, None,
            ),
        );
        let mut trace = DiatonicDecisionTrace::default();
        let plans = functional_respelling_plans_with_diatonic_observer(
            &keyed, 2, 2, false, None, Some(&mut trace),
        );
        let notes = parse_atomic_notes(step.original_documents().1);
        let selected = coherent_key_change_respelling(&step, None, &notes, plans, None, None, Some(&mut trace));
        assert_eq!(selected, unobserved);
        assert_eq!(selected.len(), 1);
        trace.record_plan_outcome(&selected[0], "selected");
        trace.record_at_plan_input(&step);
        let notes = parse_atomic_notes(&input);
        let observation = |index: usize| {
            trace.observations.get(&(notes[index].note_start, notes[index].note_end))
        };
        assert_eq!(observation(0).expect("bound candidate").decision, "selected");
        assert_eq!(observation(1).expect("bound candidate").decision, "veto_unbound_tie_chain");
        assert!(observation(2).is_none());
        assert_eq!(trace.unbound_candidates, 0);
    }

    #[test]
    fn final_section_key_and_respelling_edits_compose_into_one_script() {
        for boundary_body in [String::new(), "<attributes><divisions>1</divisions></attributes>".to_string()] {
            let master = score(&[part(
                "P1",
                &[
                    format!("{}{}", opening(0), note("C", 0, 4)),
                    note("E", 0, 4),
                    format!("{boundary_body}{}{}", note("G", -1, 4), note("D", 0, 3)),
                ],
            )]);
            let key_edits = key_signature_for_measure_edits(&master, 3, 2);
            assert_eq!(key_edits.len(), 1);
            let (start, end, replacement) = key_edits[0].clone();
            let keyed = format!("{}{}{}", &master[..start], replacement, &master[end..]);
            assert_eq!(functional_explicit_key_signatures(&keyed), vec![(1, 0), (3, 2)]);
            let plans = functional_respelling_plans_for_tonal_frame_from_measure(&keyed, 2, 2, false, Some(3));
            let legacy = functional_enharmonic_candidate_from_plans(&keyed, plans).0;
            assert!(legacy.contains("<step>F</step><alter>1</alter>"));
            let composed = crate::master_state_identity::compose_exact_edit_scripts(
                &master,
                crate::master_state_identity::exact_script_from_descending_application(key_edits),
                crate::master_state_identity::exact_script_from_descending_application(
                    functional_respelling_edits_for_tonal_frame_from_measure(&keyed, 2, 2, false, Some(3), None),
                ),
            )
            .expect("composable");
            assert!(respelling_receipt(&master, &legacy, composed));
        }
    }

    #[test]
    fn render_respelling_carries_original_beam_members_and_refuses_changed_support() {
        use crate::arrangement::representation_transport::{RepresentationStep, RhythmicRepresentationTransport};

        let input = actual_beam_owner_capture_tests::input().replace(
            "<step>F</step><octave>5</octave>",
            "<step>G</step><alter>-1</alter><octave>5</octave>",
        );
        let (before, _, capture) = actual_beam_owner_capture_tests::execute(&input);
        let mut edits = Vec::new();
        let plans = functional_respelling_plans_for_tonal_frame_from_measure(&before, 2, 2, false, None);
        let (after, stats) = functional_enharmonic_candidate_with_edits(
            &before, plans, &mut |range, text| edits.push((range, text.to_owned())),
        );
        assert_eq!(stats.total, 1);
        let transport = |after: &str, edits| {
            let owner = RenderRow66BlockMint { _private: () };
            let receipt = BlockTransformationReceipt::mint_block_receipt(
                RenderRow66BlockMint { _private: () }, &before, after, Some((0, before.len())),
            ).unwrap();
            RhythmicRepresentationTransport::render_respelling(
                &owner, &receipt, vec![
                    RepresentationStep::recorded(&before, &before, Vec::new()),
                    RepresentationStep::recorded(&before, after, edits),
                ],
            )
        };
        let journal = transport(&after, edits.clone()).unwrap();
        let carried = capture.carry_respelling(&journal).unwrap();
        let states = |rows: &[(std::ops::Range<usize>, ActualBeamLevels)]| {
            rows.iter().map(|(_, levels)| levels.clone()).collect::<Vec<_>>()
        };
        assert_eq!(states(capture.occurrences(&before).unwrap()), states(carried.occurrences(&after).unwrap()));
        assert!(capture.carry_recorded(&journal).is_err());

        let (range, replacement) = edits.pop().unwrap();
        for changed in [
            replacement.replace("<alter>1</alter>", ""),
            replacement.replace("<duration>24", "<duration>25"),
            partial_beat_strip_beam_tags(&replacement),
        ] {
            assert_ne!(changed, replacement);
            let invalid = [&before[..range.start], &changed, &before[range.end..]].concat();
            assert!(transport(&invalid, vec![(range.clone(), changed)]).is_err());
        }
    }

    #[test]
    fn tonal_frame_fact_binds_exactly_its_snapshot() {
        let render = score(&[part("P1", &[format!("{}{}", opening(2), note("D", 0, 3))])]);
        let fact = TonalFrameFact::derive_from_render_snapshot(&render).expect("fact");
        assert!(fact.binds_snapshot(&render));
        assert!(!fact.binds_snapshot(&render.replace("<fifths>2", "<fifths>3")));
        assert_eq!(fact.fifths_vector(), Some(&[2][..]));
        assert_eq!(fact.opening_fifths, Some(2));
        assert_eq!(fact.scorewide_final_bass, Some(2));
        assert_eq!(fact.boundary_tail_bass, None);
        assert_eq!(TonalFrameFact::derive_from_render_snapshot(&render), Some(fact));
        assert!(TonalFrameFact::derive_from_render_snapshot("<broken").is_none());
        let sectioned = score(&[part(
            "P1",
            &[
                format!("{}{}", opening(0), note("C", 0, 4)),
                format!("<attributes><key><fifths>2</fifths></key></attributes>{}", note("D", 0, 3)),
            ],
        )]);
        let sectioned_fact = TonalFrameFact::derive_from_render_snapshot(&sectioned).expect("fact");
        assert_eq!(sectioned_fact.explicit_key_vector, vec![(1, 0), (2, 2)]);
        assert_eq!(sectioned_fact.boundary_tail_bass, Some((2, Some(2))));
    }
}

pub(crate) struct RenderRow66BlockMint { _private: () }

#[cfg(test)]
#[path = "../../tests/unit/final_respelling_course_continuation.rs"]
mod original_respelling_course_tests;

#[cfg(test)]
#[path = "../../tests/unit/original_complete_tie_chain_respelling.rs"]
mod original_complete_chain_tests;

#[cfg(test)]
#[path = "../../tests/unit/bound_key_spelling.rs"]
mod bound_key_spelling_tests;

#[cfg(test)]
#[path = "../../tests/unit/bound_augmented_sixth_spelling.rs"]
mod bound_augmented_sixth_spelling_tests;

#[cfg(test)]
#[path = "../../tests/unit/bound_secondary_dominant_spelling.rs"]
mod bound_secondary_dominant_spelling_tests;
#[cfg(test)]
mod local_major_third_owner_tests {
    use super::*;

    fn head(step: &str, alter: i32, octave: u8, chord: bool, annotation: &str) -> String {
        let attachment = if chord { "<chord/>" } else { "" };
        let accidental = if alter == 0 { String::new() } else { format!("<alter>{alter}</alter>") };
        format!("<note>{attachment}<pitch><step>{step}</step>{accidental}<octave>{octave}</octave></pitch><duration>4</duration>{annotation}<voice>1</voice><type>quarter</type><staff>1</staff></note>")
    }

    fn score(fifths: i32, bodies: &[String]) -> String {
        let mut xml = "<score-partwise version=\"4.0\"><part-list><score-part id=\"P1\"><part-name>Piano</part-name></score-part></part-list><part id=\"P1\">".to_string();
        for (index, body) in bodies.iter().enumerate() {
            let key = if index == 0 {
                format!("<attributes><divisions>4</divisions><key><fifths>{fifths}</fifths><mode>major</mode></key><time><beats>4</beats><beat-type>4</beat-type></time></attributes>")
            } else { String::new() };
            xml.push_str(&format!("<measure number=\"{}\">{key}{body}</measure>", 7 + index * 19));
        }
        xml.push_str("</part></score-partwise>");
        xml
    }

    fn e1e_planned_spellings(xml: &str) -> Vec<(&'static str, i32, i32)> {
        let notes = parse_atomic_notes(xml);
        let (plans, _) = bound_key_render_spelling_plans(xml, &notes, None).expect("bound synthetic key");
        plans.into_iter().filter(|plan| plan.kind == FunctionalRespellingKind::CompleteMajorThird)
            .map(|plan| (plan.step, plan.alter, plan.octave)).collect()
    }

    #[test]
    fn full_chord_binds_the_third_in_inversion_transposition_and_independent_measures() {
        let inverted = |third| format!("{}{third}{}", head("F", 1, 3, false, ""), head("B", 0, 4, true, ""));
        let wrong = inverted(head("E", -1, 4, true, ""));
        assert_eq!(e1e_planned_spellings(&score(2, &[wrong.clone(), wrong])), [("D", 1, 4); 2]);
        let established = inverted(head("D", 1, 4, true, ""));
        assert!(e1e_planned_spellings(&score(2, &[established.clone(), established])).is_empty());

        let transposed = score(-3, &[format!("{}{}{}", head("G", 0, 4, false, ""), head("C", -1, 5, true, ""), head("D", 0, 5, true, ""))]);
        assert_eq!(e1e_planned_spellings(&transposed), [("B", 0, 4)]);
    }

    #[test]
    fn full_chord_does_not_justify_unproved_members_of_the_written_conflict_group() {
        let root = head("B", 0, 3, false, "");
        let third = head("E", -1, 4, true, "");
        let fifth = head("F", 1, 4, true, "");
        let blocked = score(2, &[format!("{root}{third}{fifth}{}", head("E", -1, 5, false, ""))]);
        assert!(e1e_planned_spellings(&blocked).is_empty());
        let held_target = score(2, &[format!("{root}{third}{fifth}{}", head("D", 1, 5, false, "<tie type=\"start\"/>"))]);
        assert_eq!(e1e_planned_spellings(&held_target), [("D", 1, 4)]);
    }

    #[test]
    fn lane_neighbours_cannot_reinterpret_an_already_bound_attack() {
        let xml = score(3, &[format!("{}{}{}{}",
            head("F", 1, 4, false, ""), head("F", 0, 4, false, "<tie type=\"start\"/>"),
            head("F", 0, 4, false, "<tie type=\"stop\"/>"), head("F", 1, 4, false, ""))]);
        let notes = parse_atomic_notes(&xml);
        assert!(notes[1].tie_start && notes[2].tie_stop);
        let plans = functional_respelling_plans_from_notes(&xml, &notes, 3, 6, true, None, None);
        assert!(!plans.iter().any(|p| p.kind == FunctionalRespellingKind::MinorLeading));
    }

    #[test]
    fn independently_settled_leading_tone_can_witness_the_major_third_group() {
        let body = format!("{}{}{}{}",
            head("C", 1, 4, false, ""), head("F", 0, 4, true, ""),
            head("G", 1, 4, true, ""), head("F", 0, 5, false, "<tie type=\"start\"/>"));
        let xml = score(3, &[body]);
        let notes = parse_atomic_notes(&xml);
        let document = roxmltree::Document::parse(&xml).unwrap();
        let part = document.root_element().children().find(|node| node.has_tag_name("part")).unwrap();
        let nodes = part.descendants().filter(|node| node.has_tag_name("note"))
            .map(|node| (node.range().start, node)).collect();
        let tied = &notes[3];
        let leading = FunctionalRespellingPlan { note_start: tied.note_start, note_end: tied.note_end,
            step: "E", alter: 1, octave: 5, kind: FunctionalRespellingKind::MinorLeading };
        let mut unbound = Vec::new();
        extend_major_third_plans(part, &notes, &nodes, 3, &mut unbound);
        assert!(unbound.is_empty());

        let mut complete = vec![leading.clone()];
        extend_major_third_plans(part, &notes, &nodes, 3, &mut complete);
        assert_eq!(complete.iter().map(|plan| (plan.note_start, plan.kind, plan.step, plan.alter, plan.octave))
            .collect::<Vec<_>>(), [
                (tied.note_start, FunctionalRespellingKind::MinorLeading, "E", 1, 5),
                (notes[1].note_start, FunctionalRespellingKind::CompleteMajorThird, "E", 1, 4),
            ]);

        let mut conflicting = vec![FunctionalRespellingPlan { step: "F", alter: 0, ..leading }];
        extend_major_third_plans(part, &notes, &nodes, 3, &mut conflicting);
        assert_eq!(conflicting.len(), 1);
        assert_eq!(conflicting[0].kind, FunctionalRespellingKind::MinorLeading);
    }

    #[test]
    fn major_third_readback_does_not_reopen_the_local_decision() {
        use crate::arrangement::representation_transport::RepresentationStep;

        let score_with_third = |step, alter| score(0, &[format!(
            "{}<note><chord/><pitch><step>{step}</step><alter>{alter}</alter><octave>4</octave></pitch><duration>8</duration><voice>1</voice><type>half</type><staff>1</staff></note>{}{}{}",
            head("D", 0, 4, false, ""), head("A", 0, 4, true, ""),
            head("B", 0, 3, false, ""), head("E", -1, 4, true, ""),
        )]);
        let before = score_with_third("G", -1);
        let after = score_with_third("F", 1);
        let before_notes = parse_atomic_notes(&before);
        let after_notes = parse_atomic_notes(&after);
        let (plans, fifths) = bound_key_render_spelling_plans(&before, &before_notes, None).unwrap();
        let [plan] = plans.as_slice() else { panic!("expected the independent D-major third"); };
        assert_eq!((plan.note_start, plan.step, plan.alter), (before_notes[1].note_start, "F", 1));
        let before_range = plan.note_start..plan.note_end;
        let after_range = after_notes[1].note_start..after_notes[1].note_end;
        let step = RepresentationStep::recorded(&before, &after,
            vec![(before_range, after[after_range.clone()].to_owned())]);
        let decision = RenderMajorThirdDecision::from_owner_journal(fifths, plans, &step, &after_notes, None).unwrap();
        assert_eq!(decision.post_targets(), &[(after_range, ("F", 1, 4))]);
        decision.verify_selection().unwrap();

        let (new_plans, _) = bound_key_render_spelling_plans(&after, &after_notes, None).unwrap();
        let [new_plan] = new_plans.as_slice() else { panic!("expected solitary new candidate"); };
        assert_eq!((new_plan.note_start, new_plan.step, new_plan.alter), (after_notes[4].note_start, "D", 1));
    }

    #[test]
    fn incomplete_overlapping_or_protected_evidence_keeps_the_current_letter() {
        let root = head("B", 0, 3, false, "");
        let third = head("E", -1, 4, true, "");
        let fifth = head("F", 1, 4, true, "");
        for body in [
            format!("{root}{third}"),
            format!("{root}{third}{}", head("A", 0, 4, true, "")),
            format!("{root}{}{fifth}", head("E", -1, 4, true, "<tie type=\"start\"/>")),
        ] {
            let original = score(2, &[body]);
            assert!(e1e_planned_spellings(&original).is_empty());
        }
        let at_release = score(2, &[format!("{root}{}{}", head("E", -1, 4, false, ""), fifth)]);
        assert!(e1e_planned_spellings(&at_release).is_empty());
        let non_diatonic_root = score(6, &[format!("{}{}{}", head("F", 0, 3, false, ""), head("G", 2, 4, true, ""), head("C", 0, 5, true, ""))]);
        assert!(e1e_planned_spellings(&non_diatonic_root).is_empty());
    }
}
