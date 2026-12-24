// Original Render emitter maps carry retained material identities. They never
// mint a SourceEvent or Attack ID, infer one from pitch, or grant a write.
#[derive(Debug, Clone)]
pub(crate) struct JointRestForwardNoteCapture {
    execution: crate::master_state_identity::MintedIdentity,
    before: std::sync::Arc<str>,
    after: std::sync::Arc<str>,
    emissions: Vec<(std::ops::Range<usize>, std::ops::Range<usize>)>,
}
impl JointRestForwardNoteCapture {
    fn seal(_owner: &RenderRow55BlockMint, receipt: &BlockTransformationReceipt,
        before: &str, after: &str,
        emissions: Vec<(std::ops::Range<usize>, std::ops::Range<usize>)>) -> Self {
        Self { execution: *receipt.ssc_bound_origin().0, before: std::sync::Arc::from(before),
            after: std::sync::Arc::from(after), emissions }
    }
    pub(crate) fn binds(&self, receipt: &BlockTransformationReceipt) -> bool {
        self.execution == *receipt.ssc_bound_origin().0
    }
}

impl JointReadingOwnerInput {
    fn continue_bound_ranges(&self, after: &str,
        mut carry: impl FnMut(&JointReadingOwnerHead) -> anyhow::Result<Option<std::ops::Range<usize>>>) -> anyhow::Result<Self> {
        let mut mapped = Vec::with_capacity(self.heads.len());
        for head in &self.heads {
            if let Some(range) = carry(head)? {
                mapped.push((head, range));
            }
        }
        self.continue_mapped_heads(after, mapped)
    }

    fn continue_mapped_heads(&self, after: &str,
        mapped: Vec<(&JointReadingOwnerHead, std::ops::Range<usize>)>) -> anyhow::Result<Self> {
        let notes = parse_atomic_notes(after);
        let fragments = material_fragments_from_xml(after)?;
        anyhow::ensure!(notes.len() == fragments.len(), "Render material topology is incomplete");
        let mut by_range = notes.iter().zip(&fragments).filter(|(note, _)| note.pitch.is_some())
            .map(|(note, fragment)| ((note.note_start, note.note_end), (note, fragment)))
            .collect::<BTreeMap<_, _>>();
        let old_notes = parse_atomic_notes(&self.source).into_iter()
            .map(|note| ((note.note_start, note.note_end), note)).collect::<BTreeMap<_, _>>();
        let document = roxmltree::Document::parse(after)?;
        let mut ordinals = BTreeMap::new();
        for (index, measure) in document.root_element().children().filter(|node| node.has_tag_name("part"))
            .flat_map(|part| part.children().filter(|node| node.has_tag_name("measure"))).enumerate() {
            for note in measure.children().filter(|node| node.has_tag_name("note")) {
                ordinals.insert(note.range().start, index + 1);
            }
        }
        let tonal = derive_carried_tonal_spelling_decision(after, &notes, &self.opening_tonality);
        let mut heads = Vec::with_capacity(mapped.len());
        for (head, range) in mapped {
            let (note, fragment) = by_range.remove(&(range.start, range.end))
                .ok_or_else(|| anyhow!("Original Render head is not exactly one surviving pitched container"))?;
            let old = old_notes.get(&(head.source_span.start, head.source_span.end))
                .and_then(|note| note.pitch.as_ref()).ok_or_else(|| anyhow!("Original Render head lost its source binding"))?;
            let pitch = note.pitch.as_ref().ok_or_else(|| anyhow!("Original Render head was restified"))?;
            anyhow::ensure!(old.midi == pitch.midi, "Original Render head changed sounding pitch");
            anyhow::ensure!(fragment.is_grace == head.grace_host.is_some(),
                "Original Render head changed its received grace role");
            let mut next = head.clone();
            next.source_span = range; next.measure = *ordinals.get(&note.note_start).ok_or_else(|| anyhow!("Render head has no structural measure"))?;
            next.onset = fragment.onset; next.duration = fragment.duration; next.staff = fragment.staff.clone();
            next.visible = fragment.visible; next.continuation = fragment.tie_stop;
            next.diatonic = render_diatonic_position(&pitch.step, pitch.octave)?;
            heads.push(next);
        }
        anyhow::ensure!(by_range.is_empty(), "A Render pitched emission has no carried source identity");
        Ok(Self { source: std::sync::Arc::from(after), heads, groups: Vec::new(),
            opening_tonality: self.opening_tonality.clone(), tonal, unknown_groups: BTreeMap::new() })
    }

    /// Recover the unchanged spelling only for a carried Seed edit still
    /// present in this exact document epoch. The Seed pair follows the head's
    /// original source and attack through each existing emission receipt.
    pub(crate) fn early_diatonic_original_pitches(&self, source: &str)
        -> anyhow::Result<BTreeMap<(usize, usize), Pitch>> {
        anyhow::ensure!(self.binds(source), "Seed spelling readback belongs to another document");
        let mut early_heads = self.heads.iter()
            .filter_map(|head| head.early_diatonic.map(|pitch| (head, pitch))).peekable();
        if early_heads.peek().is_none() {
            return Ok(BTreeMap::new());
        }
        let pitches = parse_atomic_notes(source).into_iter().filter_map(|note|
            note.pitch.map(|pitch| ((note.note_start, note.note_end), pitch))).collect::<BTreeMap<_, _>>();
        let mut originals = BTreeMap::new();
        for (head, early) in early_heads {
            let range = (head.source_span.start, head.source_span.end);
            let pitch = pitches.get(&range).ok_or_else(|| anyhow!("Seed spelling lost its original pitched container"))?;
            if (pitch.step.as_str(), pitch.alter, pitch.octave) != early.target {
                continue;
            }
            let (step, alter, octave) = early.original;
            let original = Pitch::new(step.to_owned(), alter, octave);
            anyhow::ensure!(original.midi == pitch.midi
                && early.original != early.target, "Seed spelling pair disagrees with the carried sounding pitch");
            anyhow::ensure!(originals.insert(range, original).is_none(),
                "Seed spelling readback has more than one original for a pitched container");
        }
        Ok(originals)
    }

    /// C3 projects the same admissible key-and-spelling edits as the Render owner.
    /// Pitch planning uses the tonal target and the current original note ranges.
    fn project_render_tonal_spelling(&mut self) -> anyhow::Result<()> {
        use crate::arrangement::representation_transport::RepresentationStep;

        anyhow::ensure!(self.tonal.decision.reason != "seed_opening_carrier_mismatch",
            "C3 cannot bind the carried Seed opening tonality to the current Render document");
        let step = RepresentationStep::recorded(&self.source, &self.source, Vec::new());
        let notes = parse_atomic_notes(&self.source);
        let (plans, trace) = if self.tonal.scorewide_attempted || self.tonal.final_section.is_some() {
            let (plans, trace, _notes) = observe_tonal_key_respelling_plans(&step, &self.tonal, Some(self), true)?;
            (plans, Some(trace))
        } else {
            let plans = bound_key_render_spelling_plans(&self.source, &notes, Some(self))
                .map(|(plans, _)| plans.into_iter().filter(|plan|
                    plan.kind == FunctionalRespellingKind::CompleteMajorThird).collect())
                .unwrap_or_default();
            (plans, None)
        };
        let by_range = plans.iter().map(|plan| ((plan.note_start, plan.note_end), plan))
            .collect::<BTreeMap<_, _>>();
        let pitches = notes.into_iter().filter_map(|note|
            note.pitch.map(|pitch| ((note.note_start, note.note_end), pitch)))
            .collect::<BTreeMap<_, _>>();
        for head in &mut self.heads {
            let range = (head.source_span.start, head.source_span.end);
            let original = pitches.get(&range)
                .ok_or_else(|| anyhow!("Render tonal projection lost its original pitched container"))?;
            let (step, octave) = by_range.get(&range)
                .map_or((original.step.as_str(), original.octave), |plan| (plan.step, plan.octave));
            head.diatonic = render_diatonic_position(step, octave)?;
        }
        record_u1a_c3_render_trace(self, trace);
        Ok(())
    }

    pub(crate) fn continue_render_final_chord(&self,
        receipt: &ExactTransformationReceipt, after: &str) -> anyhow::Result<Self> {
        let capture = receipt.final_chord_capture()
            .ok_or_else(|| anyhow!("Missing original Render FinalChord emissions"))?
            .as_ref().map_err(|error| anyhow!("{error}"))?;
        anyhow::ensure!(capture.validate_execution(receipt, &self.source)? == after,
            "FinalChord emissions do not bind the adopted Render document");
        let rows = capture.rows().iter().map(|row|
            ((row.input().start, row.input().end), row.outputs())).collect::<BTreeMap<_, _>>();
        let mut mapped = Vec::new();
        for head in &self.heads {
            let outputs = rows.get(&(head.source_span.start, head.source_span.end))
                .ok_or_else(|| anyhow!("FinalChord pitched source has no original emission"))?;
            for (range, forward) in *outputs {
                anyhow::ensure!(!forward, "FinalChord pitched source continued as a forward");
                mapped.push((head, range.clone()));
            }
        }
        self.continue_mapped_heads(after, mapped)
    }

    pub(crate) fn continue_render_exact(&self, receipt: &ExactTransformationReceipt,
        fragment: Option<(usize, usize)>, after: &str) -> anyhow::Result<Self> {
        let (start, end) = fragment.unwrap_or((0, self.source.len()));
        let original = self.source.get(start..end).ok_or_else(|| anyhow!("Render receipt fragment is out of bounds"))?;
        let readback = receipt.operation_readback(original)?;
        let expected = [&self.source[..start], readback.post_document(), &self.source[end..]].concat();
        anyhow::ensure!(expected == after, "Render exact receipt does not bind its complete transition");
        self.continue_bound_ranges(after, |head| {
            let range = head.source_span.clone();
            if range.end <= start { return Ok(Some(range)); }
            if range.start >= end {
                let mapped = range.start - (end-start) + readback.post_document().len()
                    ..range.end - (end-start) + readback.post_document().len();
                return Ok(Some(mapped));
            }
            anyhow::ensure!(range.start >= start && range.end <= end, "Render exact fragment crosses an original head");
            let local = range.start-start..range.end-start;
            // Only the actual hidden-inner-chord pruning owner carries this
            // explicit omission. No visible source disappears by failed lookup.
            if receipt.minted_by::<RenderRow22ExactMint>() && !head.visible
                && crate::master_state_identity::ssc_exact_edit_spans(receipt).iter()
                    .any(|(a,b,text)| *a == local.start && *b == local.end && text.is_empty()) {
                anyhow::ensure!(self.source[range].contains("<chord"), "Render prune omission is not its original chord member");
                return Ok(None);
            }
            let mapped = readback.carry_range(local)?;
            Ok(Some(start+mapped.start..start+mapped.end))
        })
    }

    pub(crate) fn continue_render_fragment_exterior(&self, start: usize, end: usize,
        post: &str, after: &str) -> anyhow::Result<Self> {
        let original = self.source.get(start..end).ok_or_else(|| anyhow!("Render block fragment is outside its original source"))?;
        let expected = [&self.source[..start], post, &self.source[end..]].concat();
        anyhow::ensure!(expected == after, "Render fragment changed its exterior");
        self.continue_bound_ranges(after, |head| {
            let range = head.source_span.clone();
            if range.end <= start { return Ok(Some(range)); }
            if range.start >= end {
                return Ok(Some(range.start - original.len() + post.len()..range.end - original.len() + post.len()));
            }
            anyhow::bail!("Render block fragment intersects a carried pitched head")
        })
    }

    pub(crate) fn continue_render_recorded(&self,
        transport: &crate::arrangement::representation_transport::RhythmicRepresentationTransport,
        after: &str) -> anyhow::Result<Self> {
        let ranges = transport.carry(&self.source, after, self.heads.iter().map(|head| head.source_span.clone()).collect())?;
        let mut ranges = ranges.into_iter();
        self.continue_bound_ranges(after, |_| Ok(Some(ranges.next().ok_or_else(|| anyhow!("Incomplete Render journal"))?)))
    }

    fn continue_render_committed_final_layout(
        &self, observation: &crate::master_state_identity::CommittedFinalLayoutObservation,
    ) -> anyhow::Result<Self> {
        let (before, after) = observation.documents();
        anyhow::ensure!(self.binds(before), "Final layout does not continue the original Render material");
        let before_notes = final_layout_note_ranges(before)?;
        let after_notes = final_layout_note_ranges(after)?;
        anyhow::ensure!(before_notes.iter().map(Vec::len).eq(after_notes.iter().map(Vec::len)),
            "Final layout changed the original per-measure note counts");
        // The adopted E007 receipt proved ordered copies of the rhythmic
        // children. Project that relation, including the phrase insertions,
        // onto the still-bound note ranges from its exact predecessor.
        let copies = before_notes.into_iter().flatten().zip(after_notes.into_iter().flatten())
            .collect::<BTreeMap<_, _>>();
        self.continue_bound_ranges(after, |head| {
            let range = copies.get(&(head.source_span.start, head.source_span.end))
                .ok_or_else(|| anyhow!("Final layout lacks the carried Render head"))?;
            Ok(Some(range.0..range.1))
        })
    }

    pub(crate) fn continue_render_respelling(&self,
        transport: &crate::arrangement::representation_transport::RhythmicRepresentationTransport,
        after: &str) -> anyhow::Result<Self> {
        let next = self.continue_render_recorded(transport, after)?;
        let old = parse_atomic_notes(&self.source);
        let new = parse_atomic_notes(after);
        anyhow::ensure!(old.len() == new.len(), "Render respelling changed note coverage");
        let spelling = |pitch: &crate::model::Pitch| (pitch.step.clone(), pitch.alter, pitch.octave);
        let mut post_spellings = BTreeMap::new();
        let mut chord_spellings = BTreeMap::new();
        let mut changed_chord = false;
        let mut conflicting_chord = false;
        for (old, new) in old.iter().zip(&new) {
            if !new.is_chord {
                anyhow::ensure!(!(changed_chord && conflicting_chord),
                    "Render respelling introduced conflicting chord spellings");
                chord_spellings.clear();
                changed_chord = false;
                conflicting_chord = false;
            }
            if let (Some(old), Some(pitch)) = (&old.pitch, &new.pitch) {
                let post = spelling(pitch);
                let changed = spelling(old) != post;
                changed_chord |= changed;
                conflicting_chord |= chord_spellings.insert(pitch.midi, post.clone())
                    .is_some_and(|prior| prior != post);
                post_spellings.insert(new.note_start, (post, changed));
            }
        }
        anyhow::ensure!(!(changed_chord && conflicting_chord),
            "Render respelling introduced conflicting chord spellings");

        // Attack identity was carried by the original emitters. Check its
        // observed spelling without deriving a tie from pitch or adjacency.
        let mut attacks = BTreeMap::new();
        for head in &next.heads {
            let (post, changed) = post_spellings.get(&head.source_span.start)
                .ok_or_else(|| anyhow!("Render respelling lost a carried attack spelling"))?;
            let (first, any_changed, conflicting) =
                attacks.entry(head.attack_id).or_insert((post, false, false));
            *any_changed |= *changed;
            *conflicting |= *first != post;
        }
        anyhow::ensure!(attacks.values().all(|(_, changed, conflict)| !(*changed && *conflict)),
            "Render respelling changed the spelling of only part of an original attack");
        Ok(next)
    }

    pub(crate) fn continue_render_rest_emission(&self, receipt: &BlockTransformationReceipt,
        capture: &JointRestForwardNoteCapture, after: &str) -> anyhow::Result<Self> {
        anyhow::ensure!(capture.binds(receipt) && capture.before.as_ref() == self.source.as_ref()
            && capture.after.as_ref() == after, "Render rest emitter map belongs to another execution");
        let mut mapped = BTreeMap::new();
        for (before, after) in &capture.emissions {
            anyhow::ensure!(mapped.insert((before.start, before.end), after.clone()).is_none(), "Duplicated original Render emission");
        }
        self.continue_bound_ranges(after, |head| Ok(Some(mapped.get(&(head.source_span.start, head.source_span.end))
            .cloned().ok_or_else(|| anyhow!("Original rest emitter did not carry a pitched head"))?)))
    }

    pub(crate) fn continue_render_beam_emission(&self, receipt: &BlockTransformationReceipt,
        capture: &ActualCanonicalBeamCapture, after: &str) -> anyhow::Result<Self> {
        let births = capture.course_carry_births(receipt)?;
        let ranges = births.original_carry_ranges(&self.source, after,
            self.heads.iter().map(|head| head.source_span.clone()).collect())?;
        let mut ranges = ranges.into_iter();
        self.continue_bound_ranges(after, |_| Ok(Some(ranges.next().ok_or_else(|| anyhow!("Incomplete original beam emission"))?)))
    }
}

fn final_layout_note_ranges(xml: &str) -> anyhow::Result<Vec<Vec<(usize, usize)>>> {
    let document = roxmltree::Document::parse(xml)?;
    let mut parts = document.root_element().children().filter(|part| part.has_tag_name("part"));
    let part = parts.next().ok_or_else(|| anyhow!("Missing part in original final layout"))?;
    anyhow::ensure!(parts.next().is_none(), "Final layout has no unique Render part");
    Ok(part.children().filter(|measure| measure.has_tag_name("measure"))
        .map(|measure| measure.children().filter(|node| node.has_tag_name("note"))
            .map(|node| (node.range().start, node.range().end)).collect())
        .collect())
}

fn render_diatonic_position(step: &str, octave: i32) -> anyhow::Result<i32> {
    let offset = match step {
        "C" => 0, "D" => 1, "E" => 2, "F" => 3, "G" => 4, "A" => 5, "B" => 6,
        _ => anyhow::bail!("Unknown Render spelling"),
    };
    octave.checked_mul(7).and_then(|value| value.checked_add(offset))
        .ok_or_else(|| anyhow!("Render spelling overflow"))
}

#[derive(Debug, Clone)]
pub(crate) struct JointRenderCustodyContext {
    pub(crate) material: Result<std::sync::Arc<JointReadingOwnerInput>, String>,
    pub(crate) beams: Option<Result<std::sync::Arc<ActualCanonicalBeamCapture>, String>>,
    recorder: std::sync::Arc<std::sync::Mutex<JointRenderCustodyState>>,
}

type CommittedMajorThirdTargets =
    BTreeMap<(MaterialSourceEventId, SoundingAttackId), (&'static str, i32, i32)>;

#[derive(Debug)]
struct CommittedRenderMajorThird {
    decision: RenderMajorThirdDecision,
    targets: CommittedMajorThirdTargets,
    final_layout_material: Option<std::sync::Arc<JointReadingOwnerInput>>,
}

#[derive(Debug)]
struct InitialMasterBeamSafetyInput {
    source: std::sync::Arc<str>,
    material: Result<std::sync::Arc<JointReadingOwnerInput>, String>,
}

#[derive(Debug)]
struct JointRenderCustodyState {
    source: String,
    opening_tonality: SeedOpeningTonality,
    material: Result<std::sync::Arc<JointReadingOwnerInput>, String>,
    master_beam_safety: Option<InitialMasterBeamSafetyInput>,
    beams: Option<Result<std::sync::Arc<ActualCanonicalBeamCapture>, String>>,
    major_third: Option<CommittedRenderMajorThird>,
    final_layout_material: Option<std::sync::Arc<JointReadingOwnerInput>>,
    u1a_c3: Option<std::sync::Arc<U1aC3RenderTrace>>,
}
#[derive(Debug, Clone)]
pub(crate) struct JointReadingRenderCustody(std::sync::Arc<std::sync::Mutex<JointRenderCustodyState>>);
thread_local! {
    static JOINT_RENDER_CUSTODY: std::cell::RefCell<Option<JointReadingRenderCustody>> = const { std::cell::RefCell::new(None) };
}
fn reset_joint_render_custody() {
    JOINT_RENDER_CUSTODY.with(|slot| *slot.borrow_mut() = None);
}
fn begin_joint_reading_render_custody(candidate: &SolverCandidate) -> JointReadingRenderCustody {
    crate::master_state_identity::print_cursor::begin();
    let material = original_joint_render_material(candidate).map(std::sync::Arc::new);
    let opening_tonality = candidate.midi_seed_stats.rhythmic_courses.opening_tonality().clone();
    // The Master remains at this fork input until its initial beam polish.
    // Every Render source has its own continuation through the existing receipts.
    let master_beam_safety = opening_tonality.diatonic_emission.then(|| InitialMasterBeamSafetyInput {
        source: material.as_ref().map_or_else(
            |_| std::sync::Arc::from(candidate.layout_xml()), |input| input.source.clone()),
        material: material.clone(),
    });
    let state = std::sync::Arc::new(std::sync::Mutex::new(JointRenderCustodyState {
        source: candidate.layout_xml().to_owned(),
        opening_tonality,
        material,
        master_beam_safety,
        beams: None,
        major_third: None,
        final_layout_material: None,
        u1a_c3: None,
    }));
    let custody = JointReadingRenderCustody(state);
    JOINT_RENDER_CUSTODY.with(|slot| *slot.borrow_mut() = Some(custody.clone()));
    custody
}

pub(crate) fn carried_beam_safety_pitch_geometry(source: &str)
    -> anyhow::Result<BTreeMap<usize, crate::clef_readability_observation::ClefPitchObservation>>
{
    let material = JOINT_RENDER_CUSTODY.with(|slot| {
        let slot = slot.borrow();
        let Some(custody) = slot.as_ref() else { return Ok(None); };
        let state = custody.0.lock().unwrap_or_else(|error| error.into_inner());
        let Some(master) = &state.master_beam_safety else { return Ok(None); };
        let material = if state.source == source {
            &state.material
        } else if master.source.as_ref() == source {
            &master.material
        } else {
            anyhow::bail!("Beam-safety clef readback has no exact Master or Render input");
        };
        material.as_ref().map(|input| Some(input.clone()))
            .map_err(|reason| anyhow!("Beam-safety clef readback has no original pitch custody: {reason}"))
    })?;
    let Some(material) = material else { return Ok(BTreeMap::new()); };
    material.early_diatonic_original_pitches(source)?.into_iter().map(|((start, _), pitch)| {
        let position = crate::clef_readability_observation::observe_written_pitch(&pitch.step, i64::from(pitch.octave))
            .ok_or_else(|| anyhow!("Seed source has no original written clef position"))?;
        Ok((start, position))
    }).collect()
}

/// Moving a pitched unit across a cursor placeholder is a permutation.
/// E057 owns that permutation in FinalChord, but its preserving receipt
/// cannot transport a second, already adopted Render attack map.
pub(crate) fn render_requires_original_attack_order() -> bool {
    joint_reading_course_active() || JOINT_RENDER_CUSTODY.with(|slot| {
        let slot = slot.borrow();
        slot.as_ref().is_some_and(|custody| {
            let state = custody.0.lock().unwrap_or_else(|error| error.into_inner());
            state.major_third.is_some()
        })
    })
}

pub(crate) fn joint_render_custody_context() -> Option<JointRenderCustodyContext> {
    JOINT_RENDER_CUSTODY.with(|slot| {
        let recorder = slot.borrow().as_ref()?.0.clone();
        let state = recorder.lock().unwrap_or_else(|error| error.into_inner());
        Some(JointRenderCustodyContext { material: state.material.clone(), beams: state.beams.clone(), recorder: recorder.clone() })
    })
}

fn carried_render_opening_tonality(source: &str) -> Option<SeedOpeningTonality> {
    JOINT_RENDER_CUSTODY.with(|slot| {
        let slot = slot.borrow();
        let custody = slot.as_ref()?;
        let state = custody.0.lock().unwrap_or_else(|error| error.into_inner());
        (state.source == source).then(|| state.opening_tonality.clone())
    })
}

#[derive(Debug, Clone)]
struct U1aC3RenderWitness {
    early: std::sync::Arc<U1aC3RenderTrace>,
    late: Option<Vec<U1aLateFragment>>,
}

#[derive(Debug)]
struct U1aC3RenderTrace {
    source_sha256: String,
    tonal: Option<DiatonicDecisionTrace>,
    heads: Vec<U1aC3Fragment>,
}

#[derive(Debug)]
struct U1aC3Fragment {
    source_event: usize,
    attack: usize,
    span: std::ops::Range<usize>,
    position: i32,
}

#[derive(Debug, Clone)]
struct U1aLateFragment {
    source_event: usize,
    attack: usize,
    span: std::ops::Range<usize>,
    early_span: Option<std::ops::Range<usize>>,
}

fn record_u1a_c3_render_trace(
    input: &JointReadingOwnerInput,
    tonal: Option<DiatonicDecisionTrace>,
) {
    JOINT_RENDER_CUSTODY.with(|slot| {
        let slot = slot.borrow();
        let Some(custody) = slot.as_ref() else { return; };
        let mut state = custody.0.lock().unwrap_or_else(|error| error.into_inner());
        if state.u1a_c3.is_some() || !input.binds(&state.source) {
            return;
        }
        let Ok(material) = &mut state.material else { return; };
        if !material.binds(&input.source) || material.heads.len() != input.heads.len() {
            return;
        }
        // C3 projected a clone of this exact material. Pair cloned heads only
        // after checking the original identity and full note span on both sides.
        if !material.heads.iter().zip(&input.heads).all(|(stored, projected)| {
            stored.source_span == projected.source_span
                && stored.source_event_id == projected.source_event_id
                && stored.attack_id == projected.attack_id
        }) {
            return;
        }
        let heads = input.heads.iter().map(|head| U1aC3Fragment {
            source_event: head.source_event_id.0,
            attack: head.attack_id.0,
            span: head.source_span.clone(),
            position: head.diatonic,
        }).collect();
        for head in &mut std::sync::Arc::make_mut(material).heads {
            head.u1a_c3_span = Some(head.source_span.clone());
        }
        state.u1a_c3 = Some(std::sync::Arc::new(U1aC3RenderTrace {
            source_sha256: crate::sha256::hex(input.source.as_bytes()),
            tonal,
            heads,
        }));
    });
}

fn u1a_c3_render_witness(
    source: &str,
    material: Option<&JointReadingOwnerInput>,
) -> Option<U1aC3RenderWitness> {
    JOINT_RENDER_CUSTODY.with(|slot| {
        let slot = slot.borrow();
        let custody = slot.as_ref()?;
        let state = custody.0.lock().unwrap_or_else(|error| error.into_inner());
        let early = state.u1a_c3.clone()?;
        let late = material.filter(|material| {
            state.source == source && material.binds(source)
                && state.material.as_ref().is_ok_and(|stored| std::ptr::eq(*material, stored.as_ref()))
        })
            .map(|material| material.heads.iter().map(|head| U1aLateFragment {
                source_event: head.source_event_id.0,
                attack: head.attack_id.0,
                span: head.source_span.clone(),
                early_span: head.u1a_c3_span.clone(),
            }).collect());
        Some(U1aC3RenderWitness { early, late })
    })
}

#[derive(Debug)]
struct U0RenderFinalFragment {
    span: std::ops::Range<usize>,
    measure: usize,
    onset: i64,
    duration: i64,
    staff: String,
    visible: bool,
    step: String,
    alter: i32,
    octave: i32,
}

fn u0_final_render_fragment_snapshot(
    source: &str,
) -> Option<BTreeMap<(usize, usize), Vec<U0RenderFinalFragment>>> {
    let context = joint_render_custody_context()?;
    let state = context.recorder.lock().unwrap_or_else(|error| error.into_inner());
    let material = state.final_layout_material.as_deref()?;
    if state.source != source || !material.binds(source) {
        return None;
    }
    render_fragment_snapshot(source, material)
}

fn u1a_final_render_fragment_snapshot(
    source: &str,
) -> Option<BTreeMap<(usize, usize), Vec<U0RenderFinalFragment>>> {
    let context = joint_render_custody_context()?;
    let state = context.recorder.lock().unwrap_or_else(|error| error.into_inner());
    let material = state.bound_major_third_material(source).ok()?;
    render_fragment_snapshot(source, material)
}

fn render_fragment_snapshot(
    source: &str,
    material: &JointReadingOwnerInput,
) -> Option<BTreeMap<(usize, usize), Vec<U0RenderFinalFragment>>> {
    let notes = parse_atomic_notes(source).into_iter().filter_map(|note| {
        note.pitch.map(|pitch| ((note.note_start, note.note_end), pitch))
    }).collect::<BTreeMap<_, _>>();
    let mut fragments = BTreeMap::<_, Vec<_>>::new();
    for head in material.heads() {
        let pitch = notes.get(&(head.source_span.start, head.source_span.end))?;
        fragments.entry((head.source_event_id.0, head.attack_id.0)).or_default()
            .push(U0RenderFinalFragment {
                span: head.source_span.clone(),
                measure: head.measure,
                onset: head.onset,
                duration: head.duration,
                staff: head.staff.clone(),
                visible: head.visible,
                step: pitch.step.clone(),
                alter: pitch.alter,
                octave: pitch.octave,
            });
    }
    Some(fragments)
}

pub(crate) fn observe_committed_joint_render_custody(context: JointRenderCustodyContext, source: &str,
    material: Option<Result<std::sync::Arc<JointReadingOwnerInput>, String>>,
    beams: Option<Result<std::sync::Arc<ActualCanonicalBeamCapture>, String>>) {
    let mut state = context.recorder.lock().unwrap_or_else(|error| error.into_inner());
    let material = material.unwrap_or_else(|| Err("Missing original Render material context".into()));
    // The report reads the original E007 commit and its actual Render predecessor.
    // It does not contribute material to any writer or later lineage decision.
    let final_layout_material = state.material.as_ref().ok().and_then(|previous| {
        let observation = crate::master_state_identity::committed_final_layout_observation(
            source, crate::ssc_evidence_proof::SscAdoptionDomain::Render)?;
        if observation.documents() != (state.source.as_str(), source) {
            return None;
        }
        previous.continue_render_committed_final_layout(&observation).ok().map(std::sync::Arc::new)
    });
    if material.is_err()
        && let Some(major_third) = &mut state.major_third
        && let Some(carried) = &final_layout_material
    {
        major_third.final_layout_material = Some(carried.clone());
    }
    if final_layout_material.is_some() || state.source != source {
        state.final_layout_material = final_layout_material;
    }
    state.source = source.to_owned();
    state.material = material
        .and_then(|input| if input.binds(source) { Ok(input) } else { Err("Committed Render material does not bind actual sovereign bytes".into()) });
    state.beams = beams;
}

fn record_committed_render_major_third(
    decision: RenderMajorThirdDecision,
    source: &str,
) -> anyhow::Result<()> {
    if decision.post_targets().is_empty() {
        return Ok(());
    }
    let context = joint_render_custody_context()
        .ok_or_else(|| anyhow!("Missing adopted Render custody for respelling"))?;
    let mut state = context.recorder.lock().unwrap_or_else(|error| error.into_inner());
    anyhow::ensure!(state.major_third.is_none(),
        "Render major-third decision was adopted twice");
    let material = state.bound_major_third_material(source)?;
    let identities = material.heads().iter()
        .map(|head| {
            let range = (head.source_span.start, head.source_span.end);
            (range, (head.source_event_id, head.attack_id))
        })
        .collect::<BTreeMap<_, _>>();
    let mut targets = BTreeMap::new();
    for (range, target) in decision.post_targets() {
        let identity = identities.get(&(range.start, range.end))
            .ok_or_else(|| anyhow!("Adopted major-third target has no original Render attack"))?;
        anyhow::ensure!(targets.insert(*identity, *target).is_none_or(|previous| previous == *target),
            "Adopted Render major-third targets disagree for one attack");
    }
    verify_render_major_third_targets(material, source, &targets)?;
    state.major_third = Some(CommittedRenderMajorThird { decision, targets, final_layout_material: None });
    Ok(())
}

fn verify_committed_render_major_third(path: &std::path::Path) -> anyhow::Result<()> {
    let Some(context) = joint_render_custody_context() else { return Ok(()); };
    let state = context.recorder.lock().unwrap_or_else(|error| error.into_inner());
    let Some(major_third) = &state.major_third else { return Ok(()); };
    let source = std::fs::read_to_string(path)?;
    major_third.decision.verify_selection()?;
    let material = state.bound_major_third_material(&source)?;
    verify_render_major_third_targets(material, &source, &major_third.targets)?;
    println!("C3MajorThirdReadback: adopted attacks {}; independently reproduced and verified",
        major_third.targets.len());
    Ok(())
}

impl JointRenderCustodyState {
    fn bound_major_third_material(&self, source: &str) -> anyhow::Result<&JointReadingOwnerInput> {
        anyhow::ensure!(self.source == source,
            "Major-third readback does not use the committed Render document");
        if let Some(carried) = self.major_third.as_ref()
            .and_then(|committed| committed.final_layout_material.as_deref())
            .filter(|carried| carried.binds(source))
        {
            return Ok(carried);
        }
        let material = self.material.as_ref()
            .map_err(|error| anyhow!("Render major-third attack continuation: {error}"))?;
        anyhow::ensure!(material.binds(source),
            "Major-third attack binding belongs to another Render document");
        Ok(material)
    }
}

fn verify_render_major_third_targets(
    material: &JointReadingOwnerInput,
    source: &str,
    targets: &CommittedMajorThirdTargets,
) -> anyhow::Result<()> {
    let notes = parse_atomic_notes(source).into_iter()
        .filter_map(|note| note.pitch.map(|pitch| ((note.note_start, note.note_end), pitch)))
        .collect::<BTreeMap<_, _>>();
    let mut observed = BTreeSet::new();
    for head in material.heads() {
        let identity = (head.source_event_id, head.attack_id);
        let Some(target) = targets.get(&identity) else { continue; };
        let pitch = notes.get(&(head.source_span.start, head.source_span.end))
            .ok_or_else(|| anyhow!("Adopted major third has no carried pitched occurrence"))?;
        anyhow::ensure!((pitch.step.as_str(), pitch.alter, pitch.octave) == *target,
            "A carried Render attack differs from its adopted major-third spelling");
        observed.insert(identity);
    }
    anyhow::ensure!(observed.len() == targets.len(), "An adopted Render major-third attack was lost");
    Ok(())
}

#[cfg(test)]
pub(crate) fn assert_final_render_report_tracks_committed_layout(
    xml: &str,
    layout: impl FnOnce() -> String,
) {
    let notes = parse_atomic_notes(xml);
    let [note] = notes.as_slice() else { panic!("expected one synthetic note") };
    let pitch = note.pitch.as_ref().expect("expected a pitched note");
    let opening_tonality = SeedOpeningTonality::default();
    let material = JointReadingOwnerInput {
        source: std::sync::Arc::from(xml),
        heads: vec![JointReadingOwnerHead {
            source_event_id: MaterialSourceEventId(8),
            attack_id: SoundingAttackId(13),
            grace_host: None,
            measure: 1,
            onset: note.start,
            duration: note.duration,
            staff: note.staff.clone(),
            visible: true,
            diatonic: render_diatonic_position(&pitch.step, pitch.octave).unwrap(),
            continuation: false,
            source_span: note.note_start..note.note_end,
            early_diatonic: None,
            u1a_c3_span: None,
        }],
        groups: Vec::new(),
        tonal: derive_carried_tonal_spelling_decision(xml, &notes, &opening_tonality),
        opening_tonality: opening_tonality.clone(),
        unknown_groups: BTreeMap::new(),
    };
    let custody = JointReadingRenderCustody(std::sync::Arc::new(std::sync::Mutex::new(
        JointRenderCustodyState {
            source: xml.to_owned(),
            opening_tonality,
            material: Ok(std::sync::Arc::new(material)),
            master_beam_safety: None,
            beams: None,
            major_third: None,
            final_layout_material: None,
            u1a_c3: None,
        },
    )));
    JOINT_RENDER_CUSTODY.with(|slot| *slot.borrow_mut() = Some(custody));
    assert!(u0_final_render_fragment_snapshot(xml).is_none());
    assert!(u1a_final_render_fragment_snapshot(xml).is_some());

    let post = layout();
    assert_ne!(post, xml);
    let fragments = u0_final_render_fragment_snapshot(&post).expect("exact layout proof");
    let [head] = &fragments[&(8, 13)][..] else {
        panic!("expected exactly one continued original head");
    };
    assert_eq!(
        (head.step.as_str(), head.alter, head.octave),
        (pitch.step.as_str(), pitch.alter, pitch.octave),
    );
    assert_eq!(head.measure, 1, "structural position of the sole measure");
    assert!(u0_final_render_fragment_snapshot(&format!("{post}<!--different bytes-->")).is_none());
    observe_committed_joint_render_custody(
        joint_render_custody_context().unwrap(), &post, None, None,
    );
    assert!(u0_final_render_fragment_snapshot(&post).is_some());
    reset_joint_render_custody();
}

#[cfg(test)]
mod committed_major_third_custody_tests {
    use super::*;

    #[test]
    fn seed_spelling_follows_the_original_head_and_its_current_target() {
        for (first_label, leading_bars) in [(7, 0), (103, 2)] {
            assert_seed_spelling_readback(first_label, leading_bars);
        }
    }

    fn assert_seed_spelling_readback(first_label: usize, leading_bars: usize) {
        let note_xml = "<note><pitch><step>E</step><alter>1</alter><octave>5</octave></pitch><duration>1</duration></note>";
        let target_label = first_label + leading_bars;
        let prefix = (first_label..target_label).map(|label|
            format!("<measure number=\"{label}\"><note><rest/><duration>2</duration></note></measure>")
        ).collect::<String>();
        let xml = format!("<score-partwise><part id=\"P1\">{prefix}<measure number=\"{target_label}\">{note_xml}{note_xml}</measure></part></score-partwise>");
        let notes = parse_atomic_notes(&xml);
        let opening_tonality = SeedOpeningTonality::default();
        let heads = notes.iter().filter(|note| note.pitch.is_some()).enumerate().map(|(index, note)| JointReadingOwnerHead {
            source_event_id: MaterialSourceEventId(index),
            attack_id: SoundingAttackId(index),
            grace_host: None,
            measure: leading_bars + 1,
            onset: note.start,
            duration: note.duration,
            staff: note.staff.clone(),
            visible: true,
            diatonic: 37,
            continuation: false,
            source_span: note.note_start..note.note_end,
            early_diatonic: (index == 0).then_some(EarlyDiatonicSpellings {
                original: ("F", 0, 5), target: ("E", 1, 5),
            }),
            u1a_c3_span: None,
        }).collect();
        let material = JointReadingOwnerInput {
            source: std::sync::Arc::from(xml.as_str()),
            heads,
            groups: Vec::new(),
            tonal: derive_carried_tonal_spelling_decision(&xml, &notes, &opening_tonality),
            opening_tonality,
            unknown_groups: BTreeMap::new(),
        };
        let continued = |after: &str| {
            let pitched = parse_atomic_notes(after).into_iter().filter(|note| note.pitch.is_some());
            let mapped = material.heads.iter().zip(pitched)
                .map(|(head, note)| (head, note.note_start..note.note_end)).collect();
            material.continue_mapped_heads(after, mapped).unwrap()
        };
        let shifted = xml.replace("<measure number", "\n<measure number");
        assert!(material.early_diatonic_original_pitches(&shifted).is_err());
        let shifted_material = continued(&shifted);
        assert_eq!(shifted_material.heads[0].measure, leading_bars + 1);
        let first = &shifted_material.heads[0].source_span;
        let originals = shifted_material.early_diatonic_original_pitches(&shifted).unwrap();
        assert_eq!(originals.len(), 1);
        let pitch = &originals[&(first.start, first.end)];
        assert_eq!((pitch.step.as_str(), pitch.alter, pitch.octave), ("F", 0, 5));

        let respelled = shifted.replacen("<step>E</step><alter>1</alter>", "<step>F</step>", 1);
        assert!(continued(&respelled).early_diatonic_original_pitches(&respelled).unwrap().is_empty());
    }

    #[test]
    fn adopted_spelling_follows_attack_identity_and_all_its_occurrences() {
        let xml = concat!(
            "<score-partwise><part id=\"P1\"><measure>",
            "<note><pitch><step>E</step><alter>1</alter><octave>5</octave></pitch><duration>1</duration></note>",
            "<note><pitch><step>F</step><octave>5</octave></pitch><duration>1</duration></note>",
            "<note><pitch><step>E</step><alter>1</alter><octave>5</octave></pitch><duration>1</duration></note>",
            "</measure></part></score-partwise>",
        );
        let notes = parse_atomic_notes(xml);
        let head = |note: &AtomicNote, identity, continuation| JointReadingOwnerHead {
            source_event_id: MaterialSourceEventId(identity),
            attack_id: SoundingAttackId(identity),
            grace_host: None,
            measure: 1,
            onset: note.start,
            duration: note.duration,
            staff: note.staff.clone(),
            visible: true,
            diatonic: 37,
            continuation,
            source_span: note.note_start..note.note_end,
            early_diatonic: None,
            u1a_c3_span: None,
        };
        let mut material = JointReadingOwnerInput {
            source: std::sync::Arc::from(xml),
            heads: vec![head(&notes[0], 10, false), head(&notes[2], 10, true)],
            groups: Vec::new(),
            opening_tonality: SeedOpeningTonality::default(),
            tonal: derive_tonal_spelling_decision(xml, &notes),
            unknown_groups: BTreeMap::new(),
        };
        let targets = BTreeMap::from([
            ((MaterialSourceEventId(10), SoundingAttackId(10)), ("E", 1, 5)),
        ]);
        verify_render_major_third_targets(&material, xml, &targets).expect("both fragments keep Eis");

        material.heads[1] = head(&notes[1], 10, true);
        let error = verify_render_major_third_targets(&material, xml, &targets).unwrap_err();
        assert!(error.to_string().contains("differs from its adopted major-third spelling"));

        material.heads = vec![head(&notes[2], 20, false)];
        let error = verify_render_major_third_targets(&material, xml, &targets).unwrap_err();
        assert!(error.to_string().contains("major-third attack was lost"));
    }
}

impl JointReadingRenderCustody {
    fn observe_handoff(&self, stage: &str, sovereign_source: Option<&str>) {
        let Some(source) = sovereign_source else {
            eprintln!("RenderBeamCustodyHandoff: stage={stage}; status=unavailable; reason=no_render_document");
            return;
        };
        {
            let state = self.0.lock().unwrap_or_else(|error| error.into_inner());
            if let Some(Ok(beams)) = &state.beams {
                beams.observe_original_bridge_edges(source, stage);
            }
        }
        match self.input(source) {
            Ok(input) => {
                let groups = input.groups().iter()
                    .filter(|group| group.kind == JointReadingGroupKind::PrimaryBeam)
                    .count();
                eprintln!("RenderBeamCustodyHandoff: stage={stage}; status=bound; primary_groups={groups}");
            }
            Err(error) => {
                eprintln!("RenderBeamCustodyHandoff: stage={stage}; status=unavailable; reason={error:#}");
            }
        }
    }

    fn input(&self, sovereign_source: &str) -> anyhow::Result<JointReadingOwnerInput> {
        let state = self.0.lock().unwrap_or_else(|error| error.into_inner());
        anyhow::ensure!(state.source == sovereign_source, "Render custody does not bind the actual sovereign root");
        let mut input = state.material.as_ref().map_err(|error| anyhow!("{error}"))?.as_ref().clone();
        anyhow::ensure!(input.binds(sovereign_source), "Render material belongs to another epoch");
        let beams = state.beams.as_ref().ok_or_else(|| anyhow!("Render E053 producer has not executed"))?
            .as_ref().map_err(|error| anyhow!("Render group custody: {error}"))?;
        input.bind_original_groups(beams)?;
        Ok(input)
    }
}
