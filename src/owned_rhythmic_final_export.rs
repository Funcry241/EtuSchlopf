//! Representation of the same received obligation after original owner #65.
//! A forward retains the rest obligation; it is not evidence of its fulfilment.
use super::*;
use super::interior_role::local_voice_transport::{
    ExchangeAnchor, LocalLaneExchange, read_local_lane_exchange,
};
use crate::master_state_identity::FinalChordCourseCapture;
#[path = "owned_rhythmic_origin_image.rs"]
mod origin_image;
use origin_image::OriginImage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum EncodingExecution {
    FinalChord(crate::master_state_identity::MintedIdentity),
    VisibleCopy(crate::master_state_identity::MintedIdentity),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct OriginalEmission {
    execution: EncodingExecution,
    input: (usize, usize),
    ordinal: usize,
}

#[derive(Debug, Clone)]
struct EncodingFragment {
    bytes: Range<usize>,
    // Local slot in the already authenticated emission traversal, never genesis.
    // The path below retains each original owner's actual ordinal separately.
    ordinal: usize,
    original_emissions: Vec<OriginalEmission>,
    interval: Range<i64>,
    correspondence: OriginImage,
    forward: bool,
    rest: bool,
    chord: bool,
    ties: Vec<String>,
}

#[derive(Debug, Clone)]
pub(super) struct EncodedOccurrence {
    pub(super) received: Occurrence,
    fragments: Vec<EncodingFragment>,
    emission_count: usize,
    retained_local_voice: Option<(usize, usize)>,
    lane_exchange: std::result::Result<Option<LocalLaneExchange>, &'static str>,
    original_emissions: Vec<Vec<OriginalEmission>>,
}

impl EncodedOccurrence {
    pub(super) fn complete_ranges(&self) -> impl Iterator<Item = &Range<usize>> {
        self.fragments.iter().map(|fragment| &fragment.bytes)
    }

    pub(super) fn note_ranges(&self) -> impl Iterator<Item = &Range<usize>> {
        self.fragments.iter().filter(|fragment| !fragment.forward).map(|fragment| &fragment.bytes)
    }

    pub(super) fn licensed_local_voice_pieces(&self, voice: usize)
        -> Option<impl Iterator<Item = (Range<i64>, Range<usize>, usize)> + '_> {
        let (original, current) = self.retained_local_voice?;
        (original == voice).then(|| self.fragments.iter().map(move |fragment| {
            (fragment.interval.clone(), fragment.bytes.clone(), current)
        }))
    }

    pub(super) fn local_lane_exchange(&self) -> std::result::Result<Option<&LocalLaneExchange>, &'static str> {
        self.lane_exchange.as_ref().map(Option::as_ref).map_err(|error| *error)
    }

    pub(super) fn local_lane_anchor(&self, execution: crate::master_state_identity::MintedIdentity,
        anchor: &ExchangeAnchor) -> Option<Range<usize>> {
        if self.received.origin.source != Some(anchor.source) {
            return None;
        }
        let emission = OriginalEmission { execution: EncodingExecution::FinalChord(execution),
            input: anchor.input, ordinal: anchor.ordinal };
        let mut occurrences = self.fragments.iter().filter(|fragment| {
            !fragment.forward && fragment.interval == anchor.interval
                && fragment.original_emissions.last() == Some(&emission)
        });
        let note = occurrences.next()?;
        occurrences.next().is_none().then(|| note.bytes.clone())
    }
}

/// Exact received ancestry together with each current physical emission.
/// Emission paths are the actual owner captures, never rebuilt from XML.
pub(crate) struct FinalChordNotationObligations<'a> {
    rows: Vec<FinalChordNotationObligation<'a>>,
}

struct FinalChordNotationObligation<'a> {
    source_origins: ReceivedSourceOrigins,
    received: &'a Occurrence,
    bytes: Range<usize>,
    represented: Range<i64>,
    origin_partition: Range<i64>,
    original_emissions: &'a [OriginalEmission],
    rest: bool,
    forward: bool,
    chord: bool,
}

impl FinalChordNotationObligations<'_> {
    pub(crate) fn append_evidence(&self, out: &mut String) {
        use std::fmt::Write as _;
        let roots = self.rows.iter().map(|row| row.received.creation).collect::<BTreeSet<_>>();
        let rests = self.rows.iter().filter(|row| row.rest && !row.forward).count();
        let cursors = self.rows.iter().filter(|row| row.forward).count();
        let _ = writeln!(out,
            "FinalChordNotationObligations: bound; stage=after_final_chord; roots={}; occurrences={}; rests={rests}; rest_cursors={cursors}; canonical_role_authority=none",
            roots.len(), self.rows.len());
        for row in &self.rows {
            let origin = &row.received.origin;
            let _ = writeln!(out,
                "FinalChordNotationObligation: creation={:?}; root={:?}; course={:?}; source={:?}; course_presentation={:?}; staff={}; bytes={:?}; represented={:?}; origin_partition={:?}; owner_emissions={:?}; rest={}; forward={}; chord={}; authority=received_course_only; source_origins={}",
                row.received.creation, origin.root, origin.course, origin.source,
                origin.presentation, row.received.staff, row.bytes, row.represented,
                row.origin_partition, row.original_emissions, row.rest, row.forward, row.chord, row.source_origins);
        }
    }
}

type ForwardReadback = BTreeMap<(usize, usize), (Range<i64>, Option<u8>)>;

fn forwards(xml: &str) -> Result<ForwardReadback> {
    let mut result = BTreeMap::new();
    let mut offset = 0_i64;
    let mut context = RhythmContext::default();
    for span in find_measure_spans(xml) {
        let measure = &xml[span.start..span.end];
        context = context.update_from_measure(measure);
        let doc = roxmltree::Document::parse(measure)?;
        let mut cursor = 0_i64;
        for node in doc.root_element().children().filter(roxmltree::Node::is_element) {
            let text = &measure[node.range()];
            let duration = extract_first_i64(text, "duration").unwrap_or(0);
            match node.tag_name().name() {
                "backup" => cursor = cursor.checked_sub(duration).ok_or_else(|| anyhow!("Cursor overflow"))?,
                "forward" => {
                    let end = cursor.checked_add(duration).ok_or_else(|| anyhow!("Cursor overflow"))?;
                    let staff = extract_first_i64(text, "staff").and_then(|staff| u8::try_from(staff).ok());
                    result.insert((span.start + node.range().start, span.start + node.range().end),
                        (offset + cursor..offset + end, staff));
                    cursor = end;
                },
                "note" if !text.contains("<chord") => {
                    cursor = cursor.checked_add(duration).ok_or_else(|| anyhow!("Cursor overflow"))?;
                },
                _ => {},
            }
        }
        offset = offset.checked_add(context.expected_duration()).ok_or_else(|| anyhow!("Domain overflow"))?;
    }
    Ok(result)
}

fn exact_partition(mut spans: Vec<Range<i64>>, original: &Range<i64>) -> Result<()> {
    if original.start == original.end {
        ensure!(spans.len() == 1 && spans[0] == *original,
            "Grace encoding lost or duplicated its original point");
        return Ok(());
    }
    spans.sort_by_key(|range| (range.start, range.end));
    let mut end = original.start;
    for span in spans {
        ensure!(span.start == end && span.end > span.start, "Encoding lost or duplicated origin support");
        end = span.end;
    }
    ensure!(end == original.end, "Encoding extended or lost origin support");
    Ok(())
}

impl OwnedRhythmicContinuation {
    /// Read the original source carried by each received pitched occurrence.
    /// XML locates and validates the already carried occurrence; it creates no identity.
    pub(crate) fn original_joint_source_occurrences(&self, xml: &str)
        -> Result<Vec<(Range<usize>, usize)>> {
        self.require_complete_course_context(xml)?;
        ensure!(self.final_chord_execution.is_none() && self.encoded.is_empty(),
            "Joint reading source input is outside the received course epoch");
        let sources = self.occurrences.iter().filter(|old|
            self.snapshot[old.bytes.clone()].contains("<pitch>"))
            .map(|old| Ok((old.bytes.clone(), old.origin.source
                .ok_or_else(|| anyhow!("Joint pitched occurrence has no carried source"))?)))
            .collect::<Result<Vec<_>>>()?;
        self.validate_original_respelling_sources(&sources)?;
        Ok(sources)
    }

    /// Observe the current complete pitched carriers in received custody.
    /// Both original notes and the fragments emitted by FinalChord qualify.
    pub(crate) fn spelling_master_occurrences(&self, xml: &str)
        -> Result<Vec<(usize, Range<usize>)>> {
        self.validate_binding(xml)?;
        let pitched = physical_inventory(xml)?.into_iter().filter(|note|
            note.text.contains("<pitch>")).map(|note| (note.bytes.start, note.bytes.end))
            .collect::<BTreeSet<_>>();
        let received = self.occurrences.iter().map(|note| (note.origin.source, &note.bytes));
        let encoded = self.encoded.iter().flat_map(|group| group.note_ranges().map(|range|
            (group.received.origin.source, range)));
        let mut bound = BTreeMap::new();
        for (source, bytes) in received.chain(encoded) {
            let key = (bytes.start, bytes.end);
            if !pitched.contains(&key) { continue; }
            let source = source.ok_or_else(|| anyhow!("Master spelling readback lacks original source"))?;
            ensure!(bound.insert(key, source).is_none(), "Master spelling readback has two original bindings");
        }
        ensure!(bound.len() == pitched.len(), "Master spelling readback does not cover every pitched carrier");
        Ok(bound.into_iter().map(|((start, end), source)| (source, start..end)).collect())
    }

    pub(crate) fn validate_original_respelling_sources(&self,
        sources: &[(Range<usize>, usize)]) -> Result<()> {
        self.validate_binding(&self.snapshot)?;
        let expected = self.occurrences.iter().filter(|old|
            self.snapshot[old.bytes.clone()].contains("<pitch>"))
            .map(|old| Ok(((old.bytes.start, old.bytes.end), old.origin.source
                .ok_or_else(|| anyhow!("Original pitched occurrence has no source"))?)))
            .collect::<Result<BTreeMap<_, _>>>()?;
        let mut expected = expected;
        for encoded in &self.encoded {
            for bytes in encoded.note_ranges() {
                if self.snapshot[bytes.clone()].contains("<pitch>") {
                    ensure!(expected.insert((bytes.start, bytes.end), encoded.received.origin.source
                        .ok_or_else(|| anyhow!("Encoded pitched occurrence has no original source"))?).is_none(),
                        "Ambiguous original pitched carrier");
                }
            }
        }
        let actual = sources.iter().map(|(range, source)|
            ((range.start, range.end), *source)).collect::<BTreeMap<_, _>>();
        ensure!(self.final_chord_execution.is_none() && actual.len() == sources.len() && actual == expected,
            "Original canonical binding does not cover the received sources");
        Ok(())
    }

    /// Source/course provenance defines membership; support and MIDI only
    /// verify unique original tie edges within that already bound membership.
    pub(crate) fn original_respelling_components(&self,
        requested: impl Fn(&Range<usize>) -> Result<bool>,
        mut observe: impl FnMut(std::fmt::Arguments<'_>),
    ) -> Result<Vec<Vec<Range<usize>>>> {
        self.validate_binding(&self.snapshot)?;
        let inventory = physical_inventory(&self.snapshot)?.into_iter().map(|note|
            ((note.bytes.start, note.bytes.end), note)).collect::<BTreeMap<_, _>>();
        let mut notes = Vec::new();
        for old in &self.occurrences { notes.push((&old.origin, old.bytes.clone())); }
        for encoded in &self.encoded {
            for bytes in encoded.note_ranges() { notes.push((&encoded.received.origin, bytes.clone())); }
        }
        let mut groups = BTreeMap::<_, Vec<_>>::new();
        for (origin, bytes) in notes {
            let note = inventory.get(&(bytes.start, bytes.end)).ok_or_else(|| anyhow!("Missing original chain note"))?;
            if !note.text.contains("<pitch>") { continue; }
            ensure!(origin.source.is_some() && origin.course.is_some(), "Original chain lacks source/course provenance");
            groups.entry((origin.source, origin.course)).or_default().push(note);
        }
        let mut components = Vec::new();
        for ((source, course), group) in groups {
            let mut visited = BTreeSet::new();
            for root in 0..group.len() {
                if visited.contains(&root) || !requested(&group[root].bytes)? { continue; }
                let mut pending = vec![root];
                let mut component = Vec::new();
                while let Some(index) = pending.pop() {
                    if !visited.insert(index) { continue; }
                    let note = group[index];
                    component.push(note.bytes.clone());
                    let marks = marks_named(&note.text, &["tie"]);
                    observe(format_args!("{source:?}\t{course:?}\t{}:{}\t{}\t{marks:?}",
                        note.interval.start, note.interval.end, note.staff));
                    for (kind, incoming) in [("start", false), ("stop", true)] {
                        if !marks.contains(&format!("tie:Some(\"{kind}\")")) { continue; }
                        let peers = group.iter().enumerate().filter(|(_, peer)| {
                            let expected = if incoming { "start" } else { "stop" };
                            marks_named(&peer.text, &["tie"]).contains(&format!("tie:Some(\"{expected}\")"))
                                && (if incoming { peer.interval.end == note.interval.start }
                                    else { note.interval.end == peer.interval.start })
                                && sounding_midi(&peer.text) == sounding_midi(&note.text)
                        }).map(|(peer, _)| peer).collect::<Vec<_>>();
                        ensure!(peers.len() == 1, "Original chain lacks one unique complete tie edge");
                        pending.push(peers[0]);
                    }
                }
                components.push(component);
            }
        }
        Ok(components)
    }

    pub(super) fn validate_original_respelling_chains(&self,
        receipt: &ExactTransformationReceipt) -> Result<()> {
        ensure!(receipt.minted_by::<crate::pipeline::FunctionalRespellingExactMint>(),
            "Respelling lacks its original owner");
        let readback = receipt.operation_readback(&self.snapshot)?;
        let after = readback.post_document();
        let inventory = physical_inventory(&self.snapshot)?.into_iter().map(|note|
            ((note.bytes.start, note.bytes.end), note)).collect::<BTreeMap<_, _>>();
        let mut notes = Vec::new();
        for old in &self.occurrences {
            notes.push((&old.origin, old.bytes.clone()));
        }
        for encoded in &self.encoded {
            for bytes in encoded.note_ranges() { notes.push((&encoded.received.origin, bytes.clone())); }
        }
        let mut groups = BTreeMap::<_, Vec<_>>::new();
        let mut changed = BTreeSet::new();
        for (origin, bytes) in notes {
            let before = inventory.get(&(bytes.start, bytes.end)).ok_or_else(|| anyhow!("Lost respelling input"))?;
            if !before.text.contains("<pitch>") { continue; }
            let carried = readback.carry_range(bytes)?;
            let post = after.get(carried).ok_or_else(|| anyhow!("Respelling escaped complete note"))?;
            ensure!(same_enharmonic_disposition(&before.text, post), "Respelling changed sounding disposition");
            let key = (origin.source, origin.course);
            if extract_first_text(&before.text, "pitch") != extract_first_text(post, "pitch") {
                ensure!(origin.source.is_some() && origin.course.is_some(), "Respelling lacks original source/course");
                changed.insert(key);
            }
            groups.entry(key).or_default().push((before, post));
        }
        for key in changed {
            let group = &groups[&key];
            for (before, post) in group {
                let marks = marks_named(&before.text, &["tie"]);
                for (kind, incoming) in [("start", false), ("stop", true)] {
                    if !marks.contains(&format!("tie:Some(\"{kind}\")")) { continue; }
                    // Existing source/course provenance establishes the group;
                    // support and MIDI verify its unique original edge only.
                    let peers = group.iter().filter(|(peer, _)| {
                        let expected = if incoming { "start" } else { "stop" };
                        marks_named(&peer.text, &["tie"]).contains(&format!("tie:Some(\"{expected}\")"))
                            && (if incoming { peer.interval.end == before.interval.start }
                                else { before.interval.end == peer.interval.start })
                            && sounding_midi(&peer.text) == sounding_midi(&before.text)
                    }).collect::<Vec<_>>();
                    ensure!(peers.len() == 1, "Respelling lacks one complete original tie chain");
                    ensure!(extract_first_text(post, "pitch") == extract_first_text(peers[0].1, "pitch"),
                        "Respelling changed only part of an original tie chain");
                }
            }
        }
        Ok(())
    }

    pub(super) fn retain_original_visible_copy(next: &mut Self, old: &Occurrence,
        note: &PhysicalOccurrence, original_emission: crate::master_state_identity::MintedIdentity) -> Result<()> {
        let correspondence = original_note_correspondence(old.origin.interval.clone(), note)?;
        let provenance = vec![OriginalEmission { execution: EncodingExecution::VisibleCopy(original_emission),
            input: (old.bytes.start, old.bytes.end), ordinal: 0 }];
        next.encoded.push(EncodedOccurrence { received: old.clone(), emission_count: 1,
            retained_local_voice: None,
            lane_exchange: Ok(None),
            original_emissions: vec![provenance.clone()],
            fragments: vec![EncodingFragment { bytes: note.bytes.clone(), ordinal: 0,
                original_emissions: provenance, interval: note.interval.clone(), correspondence,
                forward: false, rest: false, chord: true, ties: tie_marks(&note.text) }] });
        Ok(())
    }

    pub(super) fn continue_final_chord(&self, receipt: &ExactTransformationReceipt,
        capture: &FinalChordCourseCapture) -> Result<Self> {
        self.validate_binding(&self.snapshot)?;
        ensure!(self.final_chord_execution.is_none(), "FinalChord applied twice to an encoded obligation");
        let after = capture.validate_execution(receipt, &self.snapshot)?;
        let physical = physical_inventory(after)?;
        let before_notes = physical_inventory(&self.snapshot)?;
        let before_physical = before_notes.iter().map(|note|
            ((note.bytes.start, note.bytes.end), note)).collect::<BTreeMap<_, _>>();
        let mut output = physical.iter().map(|note| ((note.bytes.start, note.bytes.end), note))
            .collect::<BTreeMap<_, _>>();
        let mut cursor_output = forwards(after)?;
        let rows = capture.rows().iter().map(|row| ((row.input().start, row.input().end), row))
            .collect::<BTreeMap<_, _>>();
        ensure!(rows.len() == capture.rows().len() && rows.len() == before_physical.len(),
            "Incomplete original FinalChord capture");
        let exchange_output = if rows.values().any(|row| row.written_lane_exchange().is_some()) {
            output.clone()
        } else {
            BTreeMap::new()
        };
        let mut used_rows = BTreeSet::new();
        let mut next = self.clone();
        next.occurrences.clear(); next.encoded.clear();
        let mut roots = Vec::new();
        for old in &self.occurrences {
            roots.push((old, vec![EncodingFragment { bytes: old.bytes.clone(), ordinal: 0,
                original_emissions: Vec::new(), interval: old.origin.interval.clone(),
                correspondence: original_note_correspondence(old.origin.interval.clone(),
                    before_physical.get(&(old.bytes.start, old.bytes.end))
                        .ok_or_else(|| anyhow!("Original input carrier is missing"))?)?,
                forward: false, rest: self.snapshot[old.bytes.clone()].contains("<rest"),
                chord: self.snapshot[old.bytes.clone()].contains("<chord"),
                ties: tie_marks(&self.snapshot[old.bytes.clone()]) }]));
        }
        for encoded in &self.encoded { roots.push((&encoded.received, encoded.fragments.clone())); }
        let readback = receipt.operation_readback(&self.snapshot)?;
        for (old, inputs) in roots {
            let mut fragments = Vec::new();
            let original = inputs.first().filter(|_| inputs.len() == 1)
                .map(|fragment| fragment.bytes.clone());
            let mut licensed_local_successor = None;
            let mut lane_exchange = Ok(None);
            for input in inputs {
                if input.forward {
                    // #65 need not emit a pre-existing cursor. Its actual edit
                    // script must carry this same full original carrier.
                    let bytes = readback.carry_range(input.bytes.clone())?;
                    ensure!(self.snapshot.get(input.bytes.clone()) == after.get(bytes.clone()),
                        "FinalChord changed an existing original cursor");
                    let mut carried = input; carried.bytes = bytes; carried.ordinal = fragments.len();
                    fragments.push(carried); continue;
                }
                let span = (input.bytes.start, input.bytes.end);
                ensure!(used_rows.insert(span), "Original FinalChord occurrence was reused");
                let row = rows.get(&span)
                    .ok_or_else(|| anyhow!("Missing original FinalChord occurrence"))?;
                if original.as_ref() == Some(&input.bytes) {
                    licensed_local_successor = Some(row);
                }
                if row.written_lane_exchange().is_some() {
                    lane_exchange = if original.as_ref() == Some(&input.bytes) && old.origin.source.is_none() {
                        read_local_lane_exchange(row, &rows, &before_physical, &exchange_output)
                            .map(Some).ok_or("Invalid reciprocal #65 proof for original rest")
                    } else {
                        Err("Reciprocal #65 rest proof has a foreign original carrier")
                    };
                }
                let source = before_physical.get(&(input.bytes.start, input.bytes.end))
                    .ok_or_else(|| anyhow!("Missing original input carrier"))?;
                if source.text.contains("<pitch>") {
                    ensure!(row.source().is_some() && row.source() == old.origin.source,
                        "Canonical source is not the received source");
                } else { ensure!(row.source().is_none() && source.text.contains("<rest"), "Invented rest source"); }
                let emitted = read_original_final_chord_row(receipt, row, source, &mut output, &mut cursor_output)?;
                for mut fragment in emitted {
                    if let Some(composed) = input.correspondence.compose(&fragment.correspondence)? {
                        let mut ancestry = input.original_emissions.clone();
                        ancestry.append(&mut fragment.original_emissions);
                        fragment.original_emissions = ancestry;
                        fragment.correspondence = composed;
                        fragment.ordinal = fragments.len();
                        fragments.push(fragment);
                    }
                }
            }
            let original_emissions = fragments.iter().map(|fragment| fragment.original_emissions.clone()).collect();
            let retained_local_voice = if self.initial_custody.local_voice_rests.is_empty() {
                None
            } else {
                original.zip(licensed_local_successor).and_then(|(span, row)| {
                    licensed_final_chord_voice(&self.snapshot[span], after, &fragments,
                        &old.origin.interval, row)
                })
            };
            next.encoded.push(EncodedOccurrence { received: old.clone(), emission_count: fragments.len(),
                retained_local_voice, lane_exchange, original_emissions, fragments });
        }
        ensure!(used_rows.len() == rows.len() && output.is_empty(), "Unexplained FinalChord note or source");
        next.final_chord_execution = Some(*receipt.ssc_bound_origin().0);
        self.require_exact_native_scope(&mut next, receipt, after);
        next.snapshot = Arc::from(after);
        next.validate_binding(after)?;
        Ok(next)
    }

    pub(crate) fn final_chord_notation_obligations(&self, xml: &str)
        -> Result<FinalChordNotationObligations<'_>> {
        self.require_complete_course_context(xml)?;
        let mut rows = Vec::new();
        // A genuine unchanged FinalChord has no emission receipt. Its exact
        // received carriers continue directly under the wrapper's checked epoch.
        for occurrence in &self.occurrences {
            let raw = &self.snapshot[occurrence.bytes.clone()];
            rows.push(FinalChordNotationObligation {
                source_origins: self.received_source_origins(occurrence.creation)?,
                received: occurrence,
                bytes: occurrence.bytes.clone(),
                represented: occurrence.origin.interval.clone(),
                origin_partition: occurrence.origin.interval.clone(),
                original_emissions: &[],
                rest: raw.contains("<rest"),
                forward: false,
                chord: raw.contains("<chord"),
            });
        }
        for encoded in &self.encoded {
            let source_origins = self.received_source_origins(encoded.received.creation)?;
            for fragment in &encoded.fragments {
                rows.push(FinalChordNotationObligation {
                    source_origins: source_origins.clone(),
                    received: &encoded.received,
                    bytes: fragment.bytes.clone(),
                    represented: fragment.interval.clone(),
                    origin_partition: fragment.correspondence.origin.clone(),
                    original_emissions: &fragment.original_emissions,
                    rest: fragment.rest,
                    forward: fragment.forward,
                    chord: fragment.chord,
                });
            }
        }
        Ok(FinalChordNotationObligations { rows })
    }

    pub(crate) fn nonphysical_rest_obligation_count(&self) -> usize {
        self.encoded.iter().filter(|encoded| encoded.fragments.iter().any(|fragment| fragment.forward)).count()
    }
    pub(crate) fn reparameterized_obligation_count(&self) -> usize {
        self.encoded.iter().filter(|encoded| encoded.fragments.iter().any(|fragment| fragment.correspondence.origin != fragment.correspondence.image)).count()
    }

    pub(super) fn encoded_note_count(&self) -> usize {
        self.encoded.iter().flat_map(|encoded| &encoded.fragments).filter(|fragment| !fragment.forward).count()
    }

    pub(super) fn validate_encoded(&self, xml: &str,
        physical: &BTreeMap<(usize, usize), &PhysicalOccurrence>, used: &mut BTreeSet<(usize, usize)>,
        identities: &mut BTreeSet<RhythmicCreationIdentity>) -> Result<()> {
        // Borrow the complete readback already made for this exact immutable
        // document in validate_binding. All encoded and forward checks follow.
        let cursors = forwards(xml)?;
        let mut emission_identities = BTreeSet::new();
        for encoded in &self.encoded {
            let old = &encoded.received;
            ensure!(encoded.emission_count == encoded.fragments.len()
                && encoded.fragments.iter().map(|fragment| fragment.ordinal).collect::<BTreeSet<_>>() ==
                    (0..encoded.emission_count).collect(), "Original emission ordinal drift");
            ensure!(encoded.original_emissions == encoded.fragments.iter()
                .map(|fragment| fragment.original_emissions.clone()).collect::<Vec<_>>()
                && encoded.fragments.iter().all(|fragment| !fragment.original_emissions.is_empty()
                    && emission_identities.insert((old.creation, fragment.original_emissions.clone()))),
                "Original emission execution reused or changed");
            ensure!(identities.insert(old.creation) && self.history.get(&old.creation) == Some(&old.origin),
                "Encoded occurrence lost or reused its original ancestry");
            self.validate_received_origin_path(old.creation)?;
            for emission in encoded.original_emissions.iter().flatten() {
                if let EncodingExecution::FinalChord(execution) = emission.execution {
                    ensure!(self.final_chord_execution == Some(execution), "FinalChord execution epoch was reset or substituted");
                }
            }
            let spans = encoded.fragments.iter().map(|fragment| {
                fragment.correspondence.validate()?;
                ensure!(fragment.correspondence.image == fragment.interval, "Partial carrier lacks certified partition");
                Ok(fragment.correspondence.origin.clone())
            }).collect::<Result<Vec<_>>>()?;
            exact_partition(spans, &old.origin.interval)?;
            for fragment in &encoded.fragments {
                ensure!(used.insert((fragment.bytes.start, fragment.bytes.end)), "Duplicate encoded output");
                if fragment.forward {
                    ensure!(cursors.get(&(fragment.bytes.start, fragment.bytes.end)) ==
                        Some(&(fragment.interval.clone(), Some(old.staff))), "Rest obligation cursor drift");
                } else {
                    let note = physical.get(&(fragment.bytes.start, fragment.bytes.end))
                        .ok_or_else(|| anyhow!("Encoded note is no longer an entire note"))?;
                    ensure!(note.interval == fragment.interval && note.staff == old.staff
                        && note.text.contains("<rest") == fragment.rest
                        && note.text.contains("<chord") == fragment.chord
                        && tie_marks(&note.text) == fragment.ties, "Encoded support or disposition drift");
                }
            }
        }
        Ok(())
    }

    pub(super) fn carry_encoded(&self, next: &mut Self, after: &str,
        carry: &impl Fn(Range<usize>) -> Result<Range<usize>>, respelling: bool) -> Result<()> {
        for encoded in &mut next.encoded {
            for fragment in &mut encoded.fragments {
                let bytes = carry(fragment.bytes.clone())?;
                let before_text = &self.snapshot[fragment.bytes.clone()];
                let after_text = after.get(bytes.clone()).ok_or_else(|| anyhow!("Encoded carry escaped document"))?;
                ensure!(if fragment.forward { before_text == after_text } else {
                    same_pitch_and_disposition(before_text, after_text)
                        || (respelling && super::same_enharmonic_disposition(before_text, after_text))
                }, "Encoded occurrence changed without its original transition");
                if encoded.retained_local_voice.is_some_and(|(_, voice)| {
                    i64::try_from(voice).ok() != extract_first_i64(after_text, "voice")
                        || !is_note_block_visible(after_text)
                }) {
                    encoded.retained_local_voice = None;
                }
                fragment.bytes = bytes;
            }
        }
        Ok(())
    }
}

fn licensed_final_chord_voice(before: &str, after: &str, fragments: &[EncodingFragment],
    supported: &Range<i64>, row: &crate::master_state_identity::FinalChordCourseRow,
) -> Option<(usize, usize)> {
    if row.original_offset() != 0 || !is_note_block_visible(before) || fragments.is_empty() {
        return None;
    }
    if let [fragment] = fragments {
        if fragment.interval != *supported || fragment.ordinal != 0
            || (before.contains("<rest") && row.tied_chain())
        {
            return None;
        }
    } else if before.contains("<rest") || !row.tied_chain() {
        return None;
    }
    let original = usize::try_from(extract_first_i64(before, "voice")?).ok()?;
    let voice = row.local_voice_successor(original)?;
    let successor = i64::try_from(voice).ok()?;
    (voice > 0 && fragments.iter().all(|fragment| {
        !fragment.forward && before.contains("<chord") == fragment.chord
            && after.get(fragment.bytes.clone()).is_some_and(|after_note| {
                extract_first_i64(after_note, "voice") == Some(successor)
                    && is_note_block_visible(after_note)
            })
    })).then_some((original, voice))
}

/// Validate a complete original row before composing it with any original
/// root pieces. All source membership comes from the sealed original capture.
fn read_original_final_chord_row(
    receipt: &ExactTransformationReceipt,
    row: &crate::master_state_identity::FinalChordCourseRow,
    source: &PhysicalOccurrence,
    output: &mut BTreeMap<(usize, usize), &PhysicalOccurrence>,
    cursors: &mut ForwardReadback,
) -> Result<Vec<EncodingFragment>> {
    let old_text = &source.text;
    let licensed_target = licensed_lane_target(row, old_text);
    let mut fragments = Vec::new();
    ensure!(row.outputs().len() == row.emission_ordinals().len(), "Missing original emission ordinals");
    ensure!(row.emission_ordinals().iter().copied().collect::<BTreeSet<_>>() ==
        (0..row.outputs().len()).collect(), "Original emission ordinal coverage drift");
    for ((bytes, is_forward), ordinal) in row.outputs().iter().zip(row.emission_ordinals()) {
        let (interval, rest, chord, ties) = if *is_forward {
            ensure!(old_text.contains("<rest") && !row.tied_chain() && !row.auxiliary(),
                "A pitched obligation became a cursor");
            let (interval, staff) = cursors.remove(&(bytes.start, bytes.end))
                .ok_or_else(|| anyhow!("Original rest cursor is not an entire forward"))?;
            ensure!(staff == Some(source.staff), "Rest cursor changed original presentation");
            (interval, true, false, Vec::new())
        } else {
            let note = output.remove(&(bytes.start, bytes.end))
                .ok_or_else(|| anyhow!("FinalChord emission is not one unique full note"))?;
            ensure!(licensed_target.is_none_or(|voice| extract_first_i64(&note.text, "voice") == Some(voice)),
                "FinalChord left its authorized written voice");
            ensure!(note.staff == source.staff
                && extract_first_text(old_text, "pitch") == extract_first_text(&note.text, "pitch")
                && old_text.contains("<rest") == note.text.contains("<rest")
                && old_text.contains("<grace") == note.text.contains("<grace"),
                "FinalChord changed source pitch or presentation");
            if !row.tied_chain() {
                ensure!(retains_tie_marks(tie_marks(old_text), tie_marks(&note.text),
                    licensed_target.is_some()),
                    "FinalChord changed outer ties");
                ensure!(old_text.contains("<chord") == note.text.contains("<chord")
                    || (row.auxiliary() && old_text.contains("<chord") && !note.text.contains("<chord")),
                    "Chord encoding lacks its original canonical decision");
            }
            (note.interval.clone(), note.text.contains("<rest"), note.text.contains("<chord"), tie_marks(&note.text))
        };
        fragments.push(EncodingFragment { bytes: bytes.clone(), ordinal: *ordinal,
            original_emissions: vec![OriginalEmission { execution: EncodingExecution::FinalChord(*receipt.ssc_bound_origin().0),
                input: (row.input().start, row.input().end), ordinal: *ordinal }],
            correspondence: if old_text.contains("<grace") && !old_text.contains("<duration>") {
                ensure!(row.source().is_some() && !*is_forward && interval.start == interval.end,
                    "Grace emission lost original source or point support");
                OriginImage::grace_point(interval.start.checked_add(row.original_offset())
                    .ok_or_else(|| anyhow!("Grace origin overflow"))?, interval.start)
            } else { OriginImage::translated(interval.clone(), row.original_offset())? }, interval,
            forward: *is_forward, rest, chord, ties });
    }
    exact_partition(fragments.iter().map(|fragment| fragment.correspondence.origin.clone()).collect(), &source.interval)?;
    if row.tied_chain() {
        ensure!(old_text.contains("<pitch>") && !old_text.contains("<grace"), "Invalid tied source");
        fragments.sort_by_key(|fragment| fragment.interval.start);
        for (index, fragment) in fragments.iter().enumerate() {
            let mut expected = Vec::new();
            let outer = tie_marks(old_text);
            for name in ["tie", "tied"] {
                if index > 0 || outer.contains(&format!("{name}:Some(\"stop\")")) {
                    expected.push(format!("{name}:Some(\"stop\")"));
                }
                if index + 1 < fragments.len() || outer.contains(&format!("{name}:Some(\"start\")")) {
                    expected.push(format!("{name}:Some(\"start\")"));
                }
            }
            let mut actual = fragment.ties.clone();
            expected.sort();
            actual.sort();
            ensure!(!fragment.forward && fragment.chord == old_text.contains("<chord")
                && retains_tie_marks(expected, actual, licensed_target.is_some()),
                "Tied encoding lost an inner or outer endpoint");
        }
    }
    Ok(fragments)
}

fn licensed_lane_target(row: &crate::master_state_identity::FinalChordCourseRow, before: &str) -> Option<i64> {
    row.source()?;
    let original = usize::try_from(extract_first_i64(before, "voice")?).ok()?;
    let next = row.local_voice_successor(original)?;
    (next != original).then_some(i64::try_from(next).ok()?)
}

fn retains_tie_marks(mut expected: Vec<String>, mut actual: Vec<String>, display_cleanup: bool) -> bool {
    if !display_cleanup {
        return actual == expected;
    }
    expected.retain(|mark| !mark.starts_with("tied:") || actual.contains(mark));
    expected.sort();
    actual.sort();
    actual == expected
}

#[cfg(test)]
#[path = "../tests/unit/final_export_course_continuation.rs"]
mod tests;

// Physical inventory proves that zero-duration notes are actual grace notes;
// original source membership is authenticated by the enclosing owner capture.
fn original_note_correspondence(origin: Range<i64>, note: &PhysicalOccurrence) -> Result<OriginImage> {
    if note.text.contains("<grace") && !note.text.contains("<duration>") {
        ensure!(origin.start == origin.end && note.interval.start == note.interval.end,
            "Grace carrier changed original point support");
        Ok(OriginImage::grace_point(origin.start, note.interval.start))
    } else { OriginImage::new(origin, note.interval.clone()) }
}

#[cfg(test)]
#[path = "../tests/unit/owned_rhythmic_readback_reuse.rs"]
mod readback_reuse_tests;


#[cfg(test)]
#[path = "../tests/unit/final_chord_notation_obligations.rs"]
mod notation_obligation_tests;

impl OwnedRhythmicContinuation {
    /// Observe carried identities only. No fallback from pitch, order or voice.
    pub(crate) fn source_plan_master_heads(
        &self,
        received: &Self,
        original: &etuschlopf::z1::Snapshot<'_>,
    ) -> Result<Vec<etuschlopf::z1::HeadReceipt>> {
        ensure!(
            Arc::ptr_eq(&self.initial_custody, &received.initial_custody),
            "foreign source course"
        );
        let before = received.original_joint_source_occurrences(original.xml)?;
        let mut input = BTreeMap::new();
        for head in &original.heads {
            ensure!(
                input
                    .insert((head.bytes.start, head.bytes.end), head)
                    .is_none(),
                "duplicate original range"
            );
        }
        let mut by_creation = BTreeMap::new();
        let physical = received
            .occurrences
            .iter()
            .map(|o| ((o.bytes.start, o.bytes.end), o.creation))
            .collect::<BTreeMap<_, _>>();
        for (range, source) in before {
            let key = (range.start, range.end);
            let id = physical
                .get(&key)
                .ok_or_else(|| anyhow!("missing original creation"))?;
            let head = input
                .remove(&key)
                .ok_or_else(|| anyhow!("missing canonical origin"))?;
            ensure!(
                head.source == source as u64 && by_creation.insert(*id, head).is_none(),
                "foreign source or repeated creation"
            );
        }
        ensure!(input.is_empty(), "unconsumed original range");
        let mut current = self
            .spelling_master_occurrences(self.document())?
            .into_iter()
            .map(|(src, r)| ((r.start, r.end), src))
            .collect::<BTreeMap<_, _>>();
        let mut heads = Vec::new();
        let mut seen = BTreeSet::new();
        let mut carry = |old: &Occurrence, bytes: &Range<usize>, part: usize| -> Result<()> {
            let Some(source) = current.remove(&(bytes.start, bytes.end)) else {
                ensure!(
                    !by_creation.contains_key(&old.creation),
                    "pitched origin lost"
                );
                return Ok(());
            };
            let h = by_creation
                .get(&old.creation)
                .ok_or_else(|| anyhow!("foreign master creation"))?;
            ensure!(
                h.source == source as u64 && seen.insert((old.creation, part)),
                "master source or emission mismatch"
            );
            heads.push(etuschlopf::z1::HeadReceipt {
                bytes: bytes.clone(),
                part,
                ..(**h).clone()
            });
            Ok(())
        };
        for o in &self.occurrences {
            carry(o, &o.bytes, 0)?;
        }
        for g in &self.encoded {
            for piece in &g.fragments {
                carry(&g.received, &piece.bytes, piece.ordinal)?;
            }
        }
        ensure!(
            current.is_empty() && by_creation.keys().all(|id| seen.contains(&(*id, 0))),
            "incomplete original/master coverage"
        );
        heads.sort_unstable_by_key(|h| h.bytes.start);
        Ok(heads)
    }
}
