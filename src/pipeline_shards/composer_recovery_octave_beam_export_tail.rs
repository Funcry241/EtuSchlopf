
/// Result of the octave notation policy: the BLOCK #50 receipts of its bound
/// measure replacements, in application order.
#[derive(Debug)]
struct OctaveNotationPolish {
    block_receipts: master_state_identity::OwnerReceipts,
}

#[derive(Debug)]
struct LowerStaffClefPolish {
    done_fragment: String,
    /// BLOCK #49 receipts of the measure replacements, in application order.
    block_receipts: master_state_identity::RecordedClefReceipts,
    rhythmic_transport: anyhow::Result<crate::arrangement::representation_transport::RhythmicRepresentationTransport>,
}

fn count_existing_lower_staff_clef_switches(xml: &str) -> usize {
    xml.matches("<clef number=\"2\">").count()
}

fn find_next_measure_bounds(xml: &str, from: usize) -> Option<(usize, usize, usize)> {
    let marker = "<measure number=\"";
    let start = from + xml[from..].find(marker)?;
    let number_start = start + marker.len();
    let number_end = number_start + xml[number_start..].find('"')?;
    let measure_number = xml[number_start..number_end].trim().parse::<usize>().ok()?;
    let close_rel = xml[start..].find("</measure>")?;
    Some((start, start + close_rel + "</measure>".len(), measure_number))
}

const LOWER_STAFF_TREBLE_CLEF_FROM_MIDI: i32 = 69; // eingestrichenes a / A4

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum RegisternotationsGrenzart {
    Stop,
    Continue,
    Start,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct RegisternotationsRichtung {
    teil: String,
    takt_ordinal: usize,
    system: String,
    einsatz: i64,
    art: RegisternotationsGrenzart,
    darstellung: crate::registernotation::RegisternotationsDarstellung,
    linie: usize,
    origin: Option<String>,
}

fn apply_octave_notation_policy(xml: &mut String) -> OctaveNotationPolish {
    let _detail = crate::audit_only::performance_timings::ScopedCallTiming::current("OctaveNotationPolicy", "");
    (|| -> anyhow::Result<OctaveNotationPolish> {
        if xml.contains("<octave-shift") {
            anyhow::bail!(
                "RegisternotationsSichtmaterialisierung: Vor-K00-Quelle enthaelt bereits produktive Oktavrichtungen"
            );
        }

        {
            let (preview, lower_loco) = match take_register_preview_geometry(xml) {
                Ok(preview) => preview,
                Err(error) => {
                    eprintln!("JointRegisterPreviewGeometry: original spelling unavailable: {error:#}; physical preview retained");
                    (None, false)
                }
            };
            let written_geometry = preview.as_deref().unwrap_or(xml);
            let input = JointRegisterPreviewInput::with_geometry(xml, written_geometry);
            crate::registernotation::vergleiche_gebundene_lesekurse_mit_schreibsicht(
                xml,
                written_geometry,
                lower_loco,
                |proposal, limit| input.evaluate_comparison(proposal, limit),
            ).map_err(|error| anyhow!("GemeinsamerLesekurs: {error}"))?;
        }

        let auftrag = crate::registernotation::sichtmaterialisierungsauftrag()
            .map_err(|fehler| anyhow!("RegisternotationsSichtmaterialisierung: {fehler}"))?;
        let erwartete_sichtlinien = auftrag
            .semantische_plaene
            .saturating_sub(auftrag.kontaktfusionen)
            .saturating_sub(auftrag.stille_bruecken);
        if erwartete_sichtlinien != auftrag.plaene.len() {
            anyhow::bail!(
                "RegisternotationsSichtmaterialisierung: Sichtzustandspfad ist nicht geschlossen"
            );
        }
        let sichtwiederholungen = auftrag
            .plaene
            .iter()
            .map(|plan| plan.sichtwiederholungen.len())
            .sum::<usize>();
        if sichtwiederholungen != auftrag.stille_bruecken {
            anyhow::bail!(
                "RegisternotationsSichtmaterialisierung: stille Bruecken und Continue-Cues weichen ab"
            );
        }
        let mut richtungen = registernotationsrichtungen_aus_sichtauftrag(xml, &auftrag.plaene)?;
        let births = richtungen.iter().map(|r| crate::registernotation::reader_policy::Birth {
            part: r.teil.clone(), staff: r.system.clone(), slot: r.takt_ordinal, onset: r.einsatz,
            kind: match r.art { RegisternotationsGrenzart::Stop => "stop", RegisternotationsGrenzart::Continue => "continue",
                RegisternotationsGrenzart::Start => match r.darstellung {
                    crate::registernotation::RegisternotationsDarstellung::Achtvb | crate::registernotation::RegisternotationsDarstellung::Fuenfzehnmb => "up", _ => "down" } }.to_owned(),
            display: r.darstellung, line: r.linie,
        }).collect::<Vec<_>>();
        let origins = crate::registernotation::reader_policy::issue_origins(&auftrag, &births);
        for (direction, origin) in richtungen.iter_mut().zip(origins) {direction.origin=Some(origin);}

        let vorher = xml.clone();
        let mut nach_takt = BTreeMap::<(String, usize), Vec<RegisternotationsRichtung>>::new();
        for richtung in &richtungen {
            nach_takt
                .entry((richtung.teil.clone(), richtung.takt_ordinal))
                .or_default()
                .push(richtung.clone());
        }

        let dokument = roxmltree::Document::parse(xml)
            .map_err(|fehler| anyhow!("RegisternotationsSichtmaterialisierung: XML ungueltig: {fehler}"))?;
        let mut edits = Vec::<(usize, usize, String, crate::arrangement::representation_transport::RepresentationStep)>::new();
        let mut gefundene_takte = BTreeSet::<(String, usize)>::new();
        for teil in dokument
            .root_element()
            .children()
            .filter(|knoten| knoten.is_element() && knoten.tag_name().name() == "part")
        {
            let teilkennung = teil
                .attribute("id")
                .ok_or_else(|| anyhow!("RegisternotationsSichtmaterialisierung: Teilkennung fehlt"))?
                .to_string();
            for (takt_index, takt) in teil
                .children()
                .filter(|knoten| knoten.is_element() && knoten.tag_name().name() == "measure")
                .enumerate()
            {
                let takt_ordinal = takt_index.saturating_add(1);
                // Die gedruckte MusicXML-Taktkennung bleibt ausschliesslich als
                // diagnostischer FeedbackIdentityChannel erhalten. Die produktive
                // Registernotationsentscheidung ist nur an den strukturellen
                // Taktordinal und die bewiesenen Ereignisanker gebunden.
                let measure_number = takt.attribute("number").unwrap_or("?");
                let schluessel = (teilkennung.clone(), takt_ordinal);
                let Some(taktrichtungen) = nach_takt.get(&schluessel) else {
                    continue;
                };
                let bereich = takt.range();
                let original = xml
                    .get(bereich.clone())
                    .ok_or_else(|| anyhow!("RegisternotationsSichtmaterialisierung: Taktbereich ungueltig"))?;
                if original.contains("<octave-shift") {
                    anyhow::bail!(
                        "RegisternotationsSichtmaterialisierung: konkurrierende Oktavrichtung in Teil {} Takt {} (Ordinal {})",
                        teilkennung,
                        measure_number,
                        takt_ordinal
                    );
                }
                let (ersatz, journal) = registernotationsrichtungen_in_takt(original, taktrichtungen)?;
                if ersatz == original {
                    anyhow::bail!(
                        "RegisternotationsSichtmaterialisierung: Materialisierung erzeugte keinen Taktunterschied in Teil {} Takt {} (Ordinal {})",
                        teilkennung,
                        measure_number,
                        takt_ordinal
                    );
                }
                edits.push((bereich.start, bereich.end, ersatz, journal));
                gefundene_takte.insert(schluessel);
            }
        }
        drop(dokument);

        if gefundene_takte.len() != nach_takt.len()
            || nach_takt.keys().any(|schluessel| !gefundene_takte.contains(schluessel))
        {
            anyhow::bail!(
                "RegisternotationsSichtmaterialisierung: mindestens eine Sichtlinie verweist auf keinen gebundenen Takt"
            );
        }

        edits.sort_by_key(|links| std::cmp::Reverse(links.0));
        let mut block_receipts = master_state_identity::OwnerReceipts::default();
        for (start, end, ersatz, journal) in edits {
            let before = xml.clone();
            let (replaced, receipt) =
                crate::structural_write_authority::replace_bound_octave_measure_authorized(
                    xml.as_str(),
                    start,
                    end,
                    ersatz,
                );
            *xml = replaced.ok_or_else(|| {
                anyhow!(
                    "RegisternotationsSichtmaterialisierung: StructuralWriteAuthority lehnte gebundenen Oktavtakt ab"
                )
            })?;
            block_receipts.push_octave_block_with_transport(receipt,
                journal.enclosed(&before, xml, start..end));
        }

        pruefe_registernotationsmaterialisierung(&vorher, xml, &richtungen)?;

        crate::registernotation::beobachte_materialisierung(
            crate::registernotation::RegisternotationsMaterialisierungsZeugnis {
                semantische_plaene: auftrag.semantische_plaene,
                sichtlinien: auftrag.plaene.len(),
                starts: auftrag.plaene.len(),
                continues: richtungen
                    .iter()
                    .filter(|richtung| richtung.art == RegisternotationsGrenzart::Continue)
                    .count(),
                stops: auftrag.plaene.len(),
                semantischer_plan_fingerabdruck: auftrag.semantischer_plan_fingerabdruck,
                sicht_fingerabdruck: auftrag.sicht_fingerabdruck,
            },
            richtungen.iter()
                .filter(|richtung| richtung.art == RegisternotationsGrenzart::Continue)
                .map(|richtung| crate::registernotation::OttavaCarrier {
                    part: richtung.teil.clone(),
                    staff: richtung.system.clone(),
                    measure: richtung.takt_ordinal,
                    onset: richtung.einsatz,
                    display: richtung.darstellung,
                    line: richtung.linie,
                })
                .collect(),
        )
        .map_err(|fehler| anyhow!("RegisternotationsSichtmaterialisierung: {fehler}"))?;

        crate::registernotation::reader_policy::confirm_materialization(xml)?;
        Ok(OctaveNotationPolish { block_receipts })
    })()
    .unwrap_or_else(|fehler| {
        panic!("RegisternotationsSichtmaterialisierung fehlgeschlagen: {fehler}")
    })
}

enum RegisterPreviewCustody {
    Selected {
        original: std::sync::Arc<crate::arrangement::OwnedRhythmicContinuation>,
        seed: Option<std::sync::Arc<crate::midi_seed::SeedDiatonicSpellings>>,
    },
    Received {
        original: crate::arrangement::OwnedRhythmicContinuation,
        seed: Option<std::sync::Arc<crate::midi_seed::SeedDiatonicSpellings>>,
        document: *const u8,
    },
}

thread_local! {
    static REGISTER_PREVIEW_CUSTODY: std::cell::RefCell<Option<RegisterPreviewCustody>> = const { std::cell::RefCell::new(None) };
}

fn begin_register_preview_custody(
    original: Option<&std::sync::Arc<crate::arrangement::OwnedRhythmicContinuation>>,
    seed: Option<std::sync::Arc<crate::midi_seed::SeedDiatonicSpellings>>,
) {
    // Source coverage remains available even when no early respelling was needed.
    REGISTER_PREVIEW_CUSTODY.replace(original.map(|original| {
        RegisterPreviewCustody::Selected { original: original.clone(), seed }
    }));
}

/// Observe the selected custody as the actual additive receipts carry it.
/// The observer supplies no authority and does not continue the receipts again.
pub(crate) fn continue_register_preview_custody(
    before: &crate::arrangement::OwnedRhythmicContinuation,
    after: &crate::arrangement::OwnedRhythmicContinuation,
    document: &str,
) {
    REGISTER_PREVIEW_CUSTODY.with_borrow_mut(|custody| {
        if let Some(RegisterPreviewCustody::Selected { original, seed }) = custody.as_ref()
            && std::ptr::eq(original.as_ref(), before)
        {
            *custody = Some(RegisterPreviewCustody::Received {
                original: after.clone(),
                seed: seed.clone(),
                document: document.as_ptr(),
            });
        }
    });
}

fn take_register_preview_geometry(xml: &str) -> anyhow::Result<(Option<String>,bool)> {
    match REGISTER_PREVIEW_CUSTODY.take() {
        Some(RegisterPreviewCustody::Received { original, seed, document }) => {
            anyhow::ensure!(document == xml.as_ptr(), "Register preview belongs to another document");
            let origins = original.original_joint_source_occurrences(xml)?;
            let lower = c3_adapter::constant_loco(xml, "2", Some(&origins)).is_some();
            let preview = match seed {
                Some(seed) => original_register_preview_geometry(xml, origins, &seed)?,
                None => None,
            };
            Ok((preview, lower))
        }
        Some(RegisterPreviewCustody::Selected { .. }) => {
            anyhow::bail!("Register preview has no received additive custody")
        }
        None => Ok((None, false)),
    }
}

/// A read-only pitch view for the complete-course cost calculation. The
/// source remains the received Master document and still owns every write.
fn original_register_preview_geometry(
    source: &str,
    origins: Vec<(std::ops::Range<usize>, usize)>,
    seed: &crate::midi_seed::SeedDiatonicSpellings,
) -> anyhow::Result<Option<String>> {
    let document = roxmltree::Document::parse(source)?;
    let by_range = document.descendants().filter(|note| {
        note.has_tag_name("note") && note.parent().is_some_and(|parent| parent.has_tag_name("measure"))
    }).map(|note| ((note.range().start, note.range().end), note)).collect::<BTreeMap<_, _>>();
    let mut replacements = BTreeMap::new();
    for (span, ordinal) in origins {
        if seed.early_diatonic_spelling(ordinal).is_none() { continue; }
        let note = by_range.get(&(span.start, span.end))
            .context("Register preview lost an exact original note container")?;
        let pitch = note.children().find(|child| child.has_tag_name("pitch"))
            .context("Register preview origin is no longer pitched")?;
        let field = |name| pitch.children().find(|child| child.has_tag_name(name))
            .and_then(|child| child.text()).map(str::trim);
        let current = (
            field("step").context("Register preview pitch has no written step")?,
            field("alter").unwrap_or("0").parse::<i32>()?,
            field("octave").context("Register preview pitch has no octave")?.parse::<i32>()?,
        );
        let Some((step, alter, octave)) = seed.original_diatonic_pitch_for_written(ordinal, current)
            else { continue; };
        let replacement = if alter == 0 {
            format!("<pitch><step>{step}</step><octave>{octave}</octave></pitch>")
        } else {
            format!("<pitch><step>{step}</step><alter>{alter}</alter><octave>{octave}</octave></pitch>")
        };
        let range = pitch.range();
        anyhow::ensure!(replacements.insert((range.start, range.end), replacement).is_none(),
            "Register preview has two originals for one written pitch");
    }
    if replacements.is_empty() { return Ok(None); }
    let mut fragments = Vec::with_capacity(2 * replacements.len() + 1);
    let mut previous = 0;
    for (&(start, end), pitch) in &replacements {
        anyhow::ensure!(previous <= start && start < end, "Register preview pitch spans overlap");
        fragments.push(source.get(previous..start).context("Register preview lost its source boundary")?);
        fragments.push(pitch.as_str());
        previous = end;
    }
    fragments.push(source.get(previous..).context("Register preview lost its final boundary")?);
    Ok(Some(fragments.concat()))
}

// This context borrows one immutable original input for one comparison only.
// Lazy parsing preserves the old callback's error/UNKNOWN boundary, including
// comparisons that never invoke the callback. Exact results stay inside this
// one immutable input epoch; no generic callback or productive write is cached.
struct JointRegisterPreviewInput<'a> {
    source: &'a str,
    geometry: &'a str,
    document: std::cell::OnceCell<Result<roxmltree::Document<'a>, String>>,
    intervals: std::cell::OnceCell<PreviewMeasureIndex<'a>>,
    costs: std::cell::RefCell<JointRegisterPreviewMemo>,
}
impl<'a> JointRegisterPreviewInput<'a> {
    #[cfg(test)]
    fn new(source: &'a str) -> Self {
        Self::with_geometry(source, source)
    }
    fn with_geometry(source: &'a str, geometry: &'a str) -> Self {
        Self { source, geometry, document: std::cell::OnceCell::new(), intervals: std::cell::OnceCell::new(),
            costs: std::cell::RefCell::new(JointRegisterPreviewMemo::new(4096, 16 * 1024 * 1024)) }
    }
    fn document(&self) -> anyhow::Result<&roxmltree::Document<'a>> {
        self.document.get_or_init(|| roxmltree::Document::parse(self.geometry).map_err(|error| {
            format!("RegisternotationsSichtmaterialisierung: Dokumentordnung nicht lesbar: {error}")
        })).as_ref().map_err(|error| anyhow!("{error}"))
    }
    #[cfg(test)]
    fn evaluate(&self, proposal: &JointRegisterPreviewProposal) -> Option<JointRegisterPreviewCosts> {
        self.evaluate_comparison(proposal, None)
    }
    fn evaluate_comparison(
        &self, proposal: &JointRegisterPreviewProposal, limit: Option<(&str, i64)>,
    ) -> Option<JointRegisterPreviewCosts> {
        {
            let mut memo = self.costs.borrow_mut();
            memo.requests += 1;
            if let Some(result) = memo.lookup(proposal, limit) {
                memo.hits += 1;
                return result;
            }
        }
        let result = measure_register_course_preview(self, proposal, limit).ok();
        let mut memo = self.costs.borrow_mut();
        memo.remember(proposal, &result);
        match result? {
            JointLowerCourseMeasurement::Measured(costs) => Some(costs),
            JointLowerCourseMeasurement::CannotImprove { .. } => {
                memo.skipped_readbacks += 1;
                None
            }
        }
    }
}
// Each position is relative to one immutable source. The first part of a
// given ID supplies the intervals, exactly as in the writer's linear search.
struct PreviewMeasureIndex<'a> {
    source: &'a str,
    parts: BTreeMap<String, Vec<PreviewMeasureAnchors>>,
}

struct PreviewMeasureAnchors {
    range: std::ops::Range<usize>,
    anchors: std::cell::OnceCell<Result<Vec<RegisternotationsTonanker>, String>>,
}

impl PreviewMeasureAnchors {
    fn anchors(&self, source: &str) -> anyhow::Result<&[RegisternotationsTonanker]> {
        self.anchors.get_or_init(|| {
            registernotations_tonanker(&source[self.range.clone()]).map_err(|error| error.to_string())
        }).as_deref().map_err(|error| anyhow!("{error}"))
    }
}

impl<'a> PreviewMeasureIndex<'a> {
    fn new(source: &'a str, document: &roxmltree::Document<'_>) -> Self {
        let mut index = Self { source, parts: BTreeMap::new() };
        for part in document.root_element().children().filter(|node| node.has_tag_name("part")) {
            if let Some(id) = part.attribute("id") {
                index.parts.entry(id.to_owned()).or_insert_with(|| {
                    part.children().filter(|node| node.has_tag_name("measure"))
                        .map(|node| PreviewMeasureAnchors {
                            range: node.range(),
                            anchors: std::cell::OnceCell::new(),
                        }).collect()
                });
            }
        }
        index
    }

    fn interval(
        &self,
        plan: &crate::registernotation::RegisternotationsMaterialisierungsPlan,
    ) -> anyhow::Result<(usize, usize)> {
        let measures = self.parts.get(&plan.teil).ok_or_else(|| anyhow!(
            "RegisternotationsSichtmaterialisierung: Teil {} fuer Dokumentordnung fehlt", plan.teil
        ))?;
        let start = measures.get(plan.beginn_takt_ordinal.saturating_sub(1)).ok_or_else(|| anyhow!(
            "RegisternotationsSichtmaterialisierung: Starttaktordinal {} fehlt", plan.beginn_takt_ordinal
        ))?;
        let stop = measures.get(plan.ende_takt_ordinal.saturating_sub(1)).ok_or_else(|| anyhow!(
            "RegisternotationsSichtmaterialisierung: Stoptaktordinal {} fehlt", plan.ende_takt_ordinal
        ))?;

        // Decode both measures before validating either boundary: a malformed
        // stop measure precedes a missing start anchor in the original lookup.
        let starts = start.anchors(self.source)?;
        let stops = stop.anchors(self.source)?;
        let start_candidates = starts.iter().filter(|anchor|
            anchor.system == plan.system && anchor.beginn == plan.beginn_einsatz
        );
        if !start_candidates.clone().any(|anchor| anchor.sichtbar) {
            anyhow::bail!("RegisternotationsSichtmaterialisierung: kein sichtbarer Dokument-Startanker fuer System {} bei {}",
                plan.system, plan.beginn_einsatz);
        }
        let stop_candidates = stops.iter().filter(|anchor|
            anchor.system == plan.system && anchor.ende == plan.ende_einsatz
        );
        if !stop_candidates.clone().any(|anchor| anchor.sichtbar) {
            anyhow::bail!("RegisternotationsSichtmaterialisierung: kein sichtbarer Dokument-Stopanker fuer System {} bei {}",
                plan.system, plan.ende_einsatz);
        }
        // A visible member qualifies the group. All matching members, even
        // hidden ones, contribute to its earliest start and latest stop.
        let first = start.range.start + start_candidates.map(|anchor| anchor.bereich.start).min()
            .ok_or_else(|| anyhow!("RegisternotationsSichtmaterialisierung: Dokument-Startanker fehlt"))?;
        let last = stop.range.start + stop_candidates.map(|anchor| anchor.bereich.end).max()
            .ok_or_else(|| anyhow!("RegisternotationsSichtmaterialisierung: Dokument-Stopanker fehlt"))?;
        Ok((first.min(last), first.max(last)))
    }
}

impl Drop for JointRegisterPreviewInput<'_> {
    fn drop(&mut self) {
        let memo = self.costs.get_mut();
        if memo.requests != 0 {
            eprintln!("JointRegisterPreviewMemo: InputSha256 {}; Requests {}; Hits {}; Evaluated {}; Entries {}; RetainedPayloadBytes {}; CapacityBypasses {}; SkippedLosingReadbacks {}; MusicalDecision none.",
                crate::sha256::hex(self.source.as_bytes()), memo.requests, memo.hits, memo.requests - memo.hits, memo.entries,
                memo.payload_bytes, memo.capacity_bypasses, memo.skipped_readbacks);
        }
    }
}

use crate::registernotation::JointLowerCourseMeasurement;
type JointRegisterPreviewCosts = BTreeMap<String, crate::registernotation::JointLowerCourseCost>;
type JointRegisterPreviewProposal = crate::registernotation::RegisternotationsSichtmaterialisierungsauftrag;

struct JointRegisterPreviewMemo {
    // Fingerprints only locate a bucket. Every hit requires full proposal Eq,
    // including plans, repeats, both fingerprints and all metadata.
    buckets: BTreeMap<String, Vec<(JointRegisterPreviewProposal, Option<JointLowerCourseMeasurement>)>>,
    entry_limit: usize,
    payload_limit: usize,
    entries: usize,
    payload_bytes: usize,
    requests: usize,
    hits: usize,
    capacity_bypasses: usize,
    skipped_readbacks: usize,
}
impl JointRegisterPreviewMemo {
    fn new(entry_limit: usize, payload_limit: usize) -> Self {
        Self { buckets: BTreeMap::new(), entry_limit, payload_limit,
            entries: 0, payload_bytes: 0, requests: 0, hits: 0, capacity_bypasses: 0, skipped_readbacks: 0 }
    }
    // A bound answers only the same part with a threshold it still cannot beat.
    fn lookup(&self, proposal: &JointRegisterPreviewProposal, limit: Option<(&str, i64)>)
        -> Option<Option<JointRegisterPreviewCosts>> {
        self.buckets.get(&proposal.sicht_fingerabdruck)?.iter()
            .filter(|(saved, _)| saved == proposal)
            .find_map(|(_, result)| match result {
                None => Some(None),
                Some(JointLowerCourseMeasurement::Measured(costs)) => Some(Some(costs.clone())),
                Some(JointLowerCourseMeasurement::CannotImprove { part, total }) =>
                    limit.filter(|(target, bound)| *target == part && total >= bound).map(|_| None),
            })
    }
    fn remember(&mut self, proposal: &JointRegisterPreviewProposal, result: &Option<JointLowerCourseMeasurement>) {
        let bytes = Self::payload(proposal, result);
        if self.entries >= self.entry_limit || bytes > self.payload_limit.saturating_sub(self.payload_bytes) {
            self.capacity_bypasses += 1;
            return;
        }
        self.buckets.entry(proposal.sicht_fingerabdruck.clone()).or_default()
            .push((proposal.clone(), result.clone()));
        self.entries += 1;
        self.payload_bytes += bytes;
    }
    // Retained logical payload, not an allocator/RSS measurement. The separate
    // entry bound also limits tree, bucket and allocator overhead. Limits only
    // disable storage without changing the comparison.
    fn payload(proposal: &JointRegisterPreviewProposal, result: &Option<JointLowerCourseMeasurement>) -> usize {
        let mut bytes = std::mem::size_of::<JointRegisterPreviewProposal>()
            .saturating_add(std::mem::size_of::<Option<JointLowerCourseMeasurement>>())
            .saturating_add(proposal.semantischer_plan_fingerabdruck.len())
            .saturating_add(proposal.sicht_fingerabdruck.len().saturating_mul(2));
        for plan in &proposal.plaene {
            bytes = bytes.saturating_add(std::mem::size_of_val(plan))
                .saturating_add(plan.teil.len()).saturating_add(plan.system.len())
                .saturating_add(plan.sichtwiederholungen.len().saturating_mul(
                    std::mem::size_of::<crate::registernotation::RegisternotationsSichtwiederholung>()));
        }
        if let Some(JointLowerCourseMeasurement::CannotImprove { part, .. }) = result {
            bytes = bytes.saturating_add(part.len());
        }
        if let Some(JointLowerCourseMeasurement::Measured(costs)) = result {
            for (part, cost) in costs {
                bytes = bytes.saturating_add(std::mem::size_of_val(part))
                    .saturating_add(part.len()).saturating_add(std::mem::size_of_val(cost));
            }
        }
        bytes
    }
}

#[cfg(test)]
fn gemeinsame_registerkurs_gegenrechnung(
    input: &JointRegisterPreviewInput<'_>,
    proposal: &crate::registernotation::RegisternotationsSichtmaterialisierungsauftrag,
) -> anyhow::Result<BTreeMap<String, crate::registernotation::JointLowerCourseCost>> {
    let JointLowerCourseMeasurement::Measured(costs) = measure_register_course_preview(input, proposal, None)?
        else { unreachable!("unbounded preview"); };
    Ok(costs)
}

/// Immutable comparison; a losing bound confers no adoption or write authority.
fn measure_register_course_preview(
    input: &JointRegisterPreviewInput<'_>,
    proposal: &JointRegisterPreviewProposal,
    limit: Option<(&str, i64)>,
) -> anyhow::Result<JointLowerCourseMeasurement> {
    let source = input.geometry;
    let document = input.document()?;
    let directions = registernotationsrichtungen_aus_intervallen(&proposal.plaene, |plan| {
        input.intervals.get_or_init(|| PreviewMeasureIndex::new(source, document)).interval(plan)
    })?;
    let mut fragments = Vec::new();
    let mut previous = 0;
    for part in document.root_element().children().filter(|n| n.has_tag_name("part")) {
        let id = part.attribute("id").ok_or_else(|| anyhow!("joint course part identity missing"))?;
        for (index, measure) in part.children().filter(|n| n.has_tag_name("measure")).enumerate() {
            let range = measure.range();
            let local = directions.iter().filter(|d| d.teil == id && d.takt_ordinal == index + 1).cloned().collect::<Vec<_>>();
            let original = &source[range.clone()];
            let octave = if local.is_empty() { original.to_owned() }
                else { registernotationsrichtungen_in_takt(original, &local)?.0 };
            fragments.push(source[previous..range.start].to_owned());
            fragments.push(octave);
            previous = range.end;
        }
    }
    fragments.push(source[previous..].to_owned());
    let octave_preview = fragments.concat();
    let mut state = LowerStaffClefState::Bass;
    let mut scan = 0;
    let mut previous = 0;
    let mut prepared = Vec::new();
    // Match the next original owner's measure traversal and carried state too.
    while let Some((start, end, _)) = find_next_measure_bounds(&octave_preview, scan) {
        let measure = lower_staff_clef_measure(&octave_preview[start..end], state);
        state = measure.state;
        prepared.push(octave_preview[previous..start].to_owned());
        prepared.push(measure.xml);
        previous = end;
        scan = end;
    }
    prepared.push(octave_preview[previous..].to_owned());
    Ok(crate::structural_write_authority::RustigClefSurfaceDecision::measure_joint_lower_course(&prepared.concat(), limit))
}

fn registernotationsrichtungen_aus_sichtauftrag(
    xml: &str,
    plaene: &[crate::registernotation::RegisternotationsMaterialisierungsPlan],
) -> anyhow::Result<Vec<RegisternotationsRichtung>> {
    let dokument = roxmltree::Document::parse(xml).map_err(|fehler| {
        anyhow!(
            "RegisternotationsSichtmaterialisierung: Dokumentordnung nicht lesbar: {fehler}"
        )
    })?;
    registernotationsrichtungen_im_dokument(xml, &dokument, plaene)
}

fn registernotationsrichtungen_im_dokument(
    xml: &str,
    dokument: &roxmltree::Document<'_>,
    plaene: &[crate::registernotation::RegisternotationsMaterialisierungsPlan],
) -> anyhow::Result<Vec<RegisternotationsRichtung>> {
    registernotationsrichtungen_aus_intervallen(plaene, |plan| {
        registernotations_dokumentintervall(xml, dokument, plan)
    })
}

fn registernotationsrichtungen_aus_intervallen(
    plaene: &[crate::registernotation::RegisternotationsMaterialisierungsPlan],
    intervall: impl Fn(&crate::registernotation::RegisternotationsMaterialisierungsPlan)
        -> anyhow::Result<(usize, usize)>,
) -> anyhow::Result<Vec<RegisternotationsRichtung>> {
    let mut nach_teil = BTreeMap::<
        String,
        Vec<(
            &crate::registernotation::RegisternotationsMaterialisierungsPlan,
            usize,
            usize,
        )>,
    >::new();
    for plan in plaene {
        let (erste_grenze, zweite_grenze) = intervall(plan)?;
        nach_teil
            .entry(plan.teil.clone())
            .or_default()
            .push((plan, erste_grenze, zweite_grenze));
    }

    let mut richtungen = Vec::with_capacity(plaene.len().saturating_mul(2));
    for (_teil, mut teilplaene) in nach_teil {
        teilplaene.sort_by_key(|(plan, erste_grenze, zweite_grenze)| {
            (
                *erste_grenze,
                *zweite_grenze,
                plan.system.clone(),
                plan.darstellung,
            )
        });
        let mut aktiv = Vec::<(usize, usize)>::new();
        let mut belegungen = Vec::<(usize, usize, usize)>::new();
        for (plan, erste_grenze, zweite_grenze) in teilplaene {
            aktiv.retain(|(dokumentende, _linie)| *dokumentende > erste_grenze);
            let belegt = aktiv
                .iter()
                .map(|(_dokumentende, linie)| *linie)
                .collect::<BTreeSet<_>>();
            let linie = (1_usize..=16)
                .find(|nummer| !belegt.contains(nummer))
                .ok_or_else(|| {
                    anyhow!(
                        "RegisternotationsSichtmaterialisierung: mehr als 16 in MusicXML-Dokumentordnung ueberlappende Oktavlinien"
                    )
                })?;
            aktiv.push((zweite_grenze, linie));
            belegungen.push((erste_grenze, zweite_grenze, linie));

            richtungen.push(RegisternotationsRichtung {
                teil: plan.teil.clone(),
                takt_ordinal: plan.beginn_takt_ordinal,
                system: plan.system.clone(),
                einsatz: plan.beginn_einsatz,
                art: RegisternotationsGrenzart::Start,
                darstellung: plan.darstellung,
                linie,
                origin: None,
            });
            for wiederholung in &plan.sichtwiederholungen {
                richtungen.push(RegisternotationsRichtung {
                    teil: plan.teil.clone(),
                    takt_ordinal: wiederholung.takt_ordinal,
                    system: plan.system.clone(),
                    einsatz: wiederholung.einsatz,
                    art: RegisternotationsGrenzart::Continue,
                    darstellung: plan.darstellung,
                    linie,
                    origin: None,
                });
            }
            richtungen.push(RegisternotationsRichtung {
                teil: plan.teil.clone(),
                takt_ordinal: plan.ende_takt_ordinal,
                system: plan.system.clone(),
                einsatz: plan.ende_einsatz,
                art: RegisternotationsGrenzart::Stop,
                darstellung: plan.darstellung,
                linie,
                origin: None,
            });
        }
        for links in 0..belegungen.len() {
            for rechts in links.saturating_add(1)..belegungen.len() {
                let (links_von, links_bis, links_linie) = belegungen[links];
                let (rechts_von, rechts_bis, rechts_linie) = belegungen[rechts];
                if links_linie == rechts_linie
                    && links_von < rechts_bis
                    && rechts_von < links_bis
                {
                    anyhow::bail!(
                        "RegisternotationsSichtmaterialisierung: Liniennummer kollidiert in MusicXML-Dokumentordnung"
                    );
                }
            }
        }
    }
    richtungen.sort();
    Ok(richtungen)
}

fn registernotations_dokumentintervall(
    xml: &str,
    dokument: &roxmltree::Document<'_>,
    plan: &crate::registernotation::RegisternotationsMaterialisierungsPlan,
) -> anyhow::Result<(usize, usize)> {
    let teil = dokument
        .root_element()
        .children()
        .find(|knoten| {
            knoten.is_element()
                && knoten.tag_name().name() == "part"
                && knoten.attribute("id") == Some(plan.teil.as_str())
        })
        .ok_or_else(|| {
            anyhow!(
                "RegisternotationsSichtmaterialisierung: Teil {} fuer Dokumentordnung fehlt",
                plan.teil
            )
        })?;
    let takte = teil
        .children()
        .filter(|knoten| knoten.is_element() && knoten.tag_name().name() == "measure")
        .collect::<Vec<_>>();
    let starttakt = takte
        .get(plan.beginn_takt_ordinal.saturating_sub(1))
        .copied()
        .ok_or_else(|| {
            anyhow!(
                "RegisternotationsSichtmaterialisierung: Starttaktordinal {} fehlt",
                plan.beginn_takt_ordinal
            )
        })?;
    let stoptakt = takte
        .get(plan.ende_takt_ordinal.saturating_sub(1))
        .copied()
        .ok_or_else(|| {
            anyhow!(
                "RegisternotationsSichtmaterialisierung: Stoptaktordinal {} fehlt",
                plan.ende_takt_ordinal
            )
        })?;

    let startbereich = starttakt.range();
    let stopbereich = stoptakt.range();
    let startanker = registernotations_tonanker(&xml[startbereich.clone()])?;
    let stopanker = if startbereich == stopbereich {
        startanker.clone()
    } else {
        registernotations_tonanker(&xml[stopbereich.clone()])?
    };

    let startkandidaten = startanker
        .iter()
        .filter(|anker| {
            anker.system == plan.system && anker.beginn == plan.beginn_einsatz
        })
        .collect::<Vec<_>>();
    if startkandidaten.is_empty() || !startkandidaten.iter().any(|anker| anker.sichtbar) {
        anyhow::bail!(
            "RegisternotationsSichtmaterialisierung: kein sichtbarer Dokument-Startanker fuer System {} bei {}",
            plan.system,
            plan.beginn_einsatz
        );
    }
    let stopkandidaten = stopanker
        .iter()
        .filter(|anker| anker.system == plan.system && anker.ende == plan.ende_einsatz)
        .collect::<Vec<_>>();
    if stopkandidaten.is_empty() || !stopkandidaten.iter().any(|anker| anker.sichtbar) {
        anyhow::bail!(
            "RegisternotationsSichtmaterialisierung: kein sichtbarer Dokument-Stopanker fuer System {} bei {}",
            plan.system,
            plan.ende_einsatz
        );
    }

    let startposition = startbereich.start
        + startkandidaten
            .iter()
            .map(|anker| anker.bereich.start)
            .min()
            .ok_or_else(|| {
                anyhow!("RegisternotationsSichtmaterialisierung: Dokument-Startanker fehlt")
            })?;
    let stopposition = stopbereich.start
        + stopkandidaten
            .iter()
            .map(|anker| anker.bereich.end)
            .max()
            .ok_or_else(|| {
                anyhow!("RegisternotationsSichtmaterialisierung: Dokument-Stopanker fehlt")
            })?;
    Ok((
        startposition.min(stopposition),
        startposition.max(stopposition),
    ))
}

#[derive(Debug, Clone)]
struct RegisternotationsTonanker {
    system: String,
    beginn: i64,
    ende: i64,
    bereich: std::ops::Range<usize>,
    sichtbar: bool,
}

fn registernotationsrichtungen_in_takt(
    takt: &str,
    richtungen: &[RegisternotationsRichtung],
) -> anyhow::Result<(String, crate::arrangement::representation_transport::RepresentationStep)> {
    register_directions_at_anchors(takt, richtungen, false)
}

fn register_directions_at_anchors(
    takt: &str,
    richtungen: &[RegisternotationsRichtung],
    joint: bool,
) -> anyhow::Result<(String, crate::arrangement::representation_transport::RepresentationStep)> {
    let anker = registernotations_tonanker(takt)?;
    let mut einfuegungen = BTreeMap::<usize, Vec<&RegisternotationsRichtung>>::new();

    for richtung in richtungen {
        if richtung.einsatz < 0 {
            anyhow::bail!(
                "RegisternotationsSichtmaterialisierung: negativer Ereignisanker"
            );
        }
        let kandidaten = anker
            .iter()
            .filter(|anker| anker.system == richtung.system)
            .filter(|anker| match richtung.art {
                RegisternotationsGrenzart::Start | RegisternotationsGrenzart::Continue => {
                    anker.beginn == richtung.einsatz
                }
                RegisternotationsGrenzart::Stop => anker.ende == richtung.einsatz,
            })
            .collect::<Vec<_>>();
        if kandidaten.is_empty() || !kandidaten.iter().any(|anker| anker.sichtbar) {
            anyhow::bail!(
                "RegisternotationsSichtmaterialisierung: kein sichtbarer Tonanker fuer System {} bei {}",
                richtung.system,
                richtung.einsatz
            );
        }
        let position = match richtung.art {
            RegisternotationsGrenzart::Start | RegisternotationsGrenzart::Continue => kandidaten
                .iter()
                .map(|anker| anker.bereich.start)
                .min()
                .ok_or_else(|| anyhow!("RegisternotationsSichtmaterialisierung: Start-/Continue-Anker fehlt"))?,
            RegisternotationsGrenzart::Stop => kandidaten
                .iter()
                .map(|anker| anker.bereich.end)
                .max()
                .ok_or_else(|| anyhow!("RegisternotationsSichtmaterialisierung: Stopanker fehlt"))?,
        };
        // A later XML lane can end at the very same time at which the
        // first one starts. Put the stop before that attack, never after
        // the next octave start. The original end proof remains mandatory.
        let position = if joint && richtung.art == RegisternotationsGrenzart::Stop {
            anker.iter().filter(|a| a.system == richtung.system && a.beginn == richtung.einsatz)
                .map(|a| a.bereich.start).min().map_or(position, |at| at.min(position))
        } else { position };
        einfuegungen.entry(position).or_default().push(richtung);
    }

    let zusaetzlich = richtungen.len().saturating_mul(128);
    let mut ersatz = String::with_capacity(takt.len().saturating_add(zusaetzlich));
    let mut operations = Vec::new();
    let mut letzter = 0usize;
    for (position, mut an_position) in einfuegungen {
        if position < letzter || position > takt.len() {
            anyhow::bail!(
                "RegisternotationsSichtmaterialisierung: ungueltige Dokumentanker-Reihenfolge"
            );
        }
        an_position.sort_by_key(|richtung| {
            (
                richtung.art,
                richtung.linie,
                richtung.system.clone(),
                richtung.darstellung,
            )
        });
        ersatz.push_str(&takt[letzter..position]);
        for richtung in an_position {
            let text = registernotationsrichtung_xml(richtung)?;
            ersatz.push_str(&text);
            operations.push((position..position, text));
        }
        letzter = position;
    }
    ersatz.push_str(&takt[letzter..]);
    let journal = crate::arrangement::representation_transport::RepresentationStep::recorded(takt, &ersatz, operations);
    Ok((ersatz, journal))
}

/// Original octave-owner anchors, before any receipt is minted. The exact
/// same anchor grouping is used by `registernotationsrichtungen_in_takt`.
struct JointOctaveWriterAnchor {
    staff: String,
    measure: usize,
    onset: i64,
    position: usize,
    kind: RegisternotationsGrenzart,
}
fn observe_joint_octave_anchors(source: &str) -> anyhow::Result<Vec<JointOctaveWriterAnchor>> {
    let document = roxmltree::Document::parse(source)?;
    let mut result = Vec::new();
    for part in document.root_element().children().filter(|node| node.has_tag_name("part")) {
        for (index,measure) in part.children().filter(|node| node.has_tag_name("measure")).enumerate() {
            let range = measure.range();
            for anchor in registernotations_tonanker(&source[range.clone()])?.into_iter().filter(|anchor| anchor.sichtbar) {
                result.push(JointOctaveWriterAnchor { staff: anchor.system.clone(), measure: index+1, onset: anchor.beginn,
                    position: range.start + anchor.bereich.start, kind: RegisternotationsGrenzart::Start });
                result.push(JointOctaveWriterAnchor { staff: anchor.system, measure: index+1, onset: anchor.ende,
                    position: range.start + anchor.bereich.end, kind: RegisternotationsGrenzart::Stop });
            }
        }
    }
    Ok(result)
}

fn registernotations_tonanker(takt: &str) -> anyhow::Result<Vec<RegisternotationsTonanker>> {
    let dokument = roxmltree::Document::parse(takt).map_err(|fehler| {
        anyhow!(
            "RegisternotationsSichtmaterialisierung: Takt fuer Ereignisanker ungueltig: {fehler}"
        )
    })?;
    let wurzel = dokument.root_element();
    if wurzel.tag_name().name() != "measure" {
        anyhow::bail!(
            "RegisternotationsSichtmaterialisierung: Ereignisanker ist kein MusicXML-Takt"
        );
    }

    let mut gruppen = Vec::<RegisternotationsTonanker>::new();
    let mut aktuell = None::<RegisternotationsTonanker>;
    let mut cursor = 0_i64;
    let mut letzter_notenbeginn = None::<i64>;

    let flush = |aktuell: &mut Option<RegisternotationsTonanker>,
                 gruppen: &mut Vec<RegisternotationsTonanker>| {
        if let Some(gruppe) = aktuell.take() {
            gruppen.push(gruppe);
        }
    };

    for kind in wurzel.children().filter(|knoten| knoten.is_element()) {
        match kind.tag_name().name() {
            "note" => {
                let akkordton = kind
                    .children()
                    .any(|knoten| knoten.is_element() && knoten.tag_name().name() == "chord");
                let vorschlag = kind
                    .children()
                    .any(|knoten| knoten.is_element() && knoten.tag_name().name() == "grace");
                let hat_tonhoehe = kind
                    .children()
                    .any(|knoten| knoten.is_element() && knoten.tag_name().name() == "pitch");
                let system = kind
                    .children()
                    .find(|knoten| knoten.is_element() && knoten.tag_name().name() == "staff")
                    .and_then(|knoten| knoten.text())
                    .unwrap_or("1")
                    .trim()
                    .to_string();
                let sichtbar = hat_tonhoehe
                    && !kind
                        .attribute("print-object")
                        .is_some_and(|wert| wert.trim().eq_ignore_ascii_case("no"));
                let dauer = xml_kind_dauer(kind);
                let onset = if akkordton {
                    letzter_notenbeginn.unwrap_or(cursor)
                } else {
                    cursor
                };

                if !akkordton {
                    flush(&mut aktuell, &mut gruppen);
                    letzter_notenbeginn = Some(onset);
                    if hat_tonhoehe {
                        aktuell = Some(RegisternotationsTonanker {
                            system,
                            beginn: onset,
                            ende: cursor.saturating_add(dauer),
                            bereich: kind.range(),
                            sichtbar,
                        });
                    }
                    if !vorschlag {
                        cursor = cursor.saturating_add(dauer);
                    }
                } else if hat_tonhoehe {
                    if let Some(gruppe) = aktuell.as_mut()
                        && gruppe.system == system
                        && gruppe.beginn == onset
                    {
                        gruppe.bereich.end = kind.range().end;
                        gruppe.sichtbar |= sichtbar;
                        gruppe.ende = cursor;
                    } else {
                        flush(&mut aktuell, &mut gruppen);
                        aktuell = Some(RegisternotationsTonanker {
                            system,
                            beginn: onset,
                            ende: cursor,
                            bereich: kind.range(),
                            sichtbar,
                        });
                    }
                }
            }
            "backup" => {
                flush(&mut aktuell, &mut gruppen);
                cursor = cursor.saturating_sub(xml_kind_dauer(kind));
                letzter_notenbeginn = None;
            }
            "forward" => {
                flush(&mut aktuell, &mut gruppen);
                cursor = cursor.saturating_add(xml_kind_dauer(kind));
                letzter_notenbeginn = None;
            }
            _ => {
                flush(&mut aktuell, &mut gruppen);
            }
        }
    }
    flush(&mut aktuell, &mut gruppen);
    Ok(gruppen)
}

fn registernotationsrichtung_xml(
    richtung: &RegisternotationsRichtung,
) -> anyhow::Result<String> {
    let (art, groesse) = match (richtung.art, richtung.darstellung) {
        (
            RegisternotationsGrenzart::Start,
            crate::registernotation::RegisternotationsDarstellung::Achtva,
        ) => ("down", 8),
        (
            RegisternotationsGrenzart::Start,
            crate::registernotation::RegisternotationsDarstellung::Fuenfzehnma,
        ) => ("down", 15),
        (
            RegisternotationsGrenzart::Start,
            crate::registernotation::RegisternotationsDarstellung::Achtvb,
        ) => ("up", 8),
        (
            RegisternotationsGrenzart::Start,
            crate::registernotation::RegisternotationsDarstellung::Fuenfzehnmb,
        ) => ("up", 15),
        (RegisternotationsGrenzart::Continue, darstellung) => {
            ("continue", darstellung.groesse())
        }
        (RegisternotationsGrenzart::Stop, darstellung) => ("stop", darstellung.groesse()),
        (_, crate::registernotation::RegisternotationsDarstellung::Keine) => {
            anyhow::bail!(
                "RegisternotationsSichtmaterialisierung: Darstellung Keine darf nicht materialisiert werden"
            );
        }
    };
    if richtung.linie == 0 || richtung.linie > 16 {
        anyhow::bail!(
            "RegisternotationsSichtmaterialisierung: ungueltige Ueberlappungsidentitaet"
        );
    }
    let placement = match richtung.darstellung {
        crate::registernotation::RegisternotationsDarstellung::Achtvb
        | crate::registernotation::RegisternotationsDarstellung::Fuenfzehnmb => "below",
        crate::registernotation::RegisternotationsDarstellung::Achtva
        | crate::registernotation::RegisternotationsDarstellung::Fuenfzehnma => "above",
        crate::registernotation::RegisternotationsDarstellung::Keine => {
            anyhow::bail!(
                "RegisternotationsSichtmaterialisierung: Darstellung Keine besitzt keine Sichtseite"
            );
        }
    };
    let sichtcue = if richtung.art == RegisternotationsGrenzart::Continue {
        format!(
            "<direction-type><words font-style=\"italic\">{}</words></direction-type>",
            richtung.darstellung.bezeichnung()
        )
    } else {
        String::new()
    };
    let origin = richtung.origin.as_ref().map(|id|format!("<!--{id}-->")).unwrap_or_default();
    Ok(format!(
        "<direction placement=\"{}\">{}{}<direction-type><octave-shift type=\"{}\" size=\"{}\" number=\"{}\"/></direction-type><staff>{}</staff></direction>",
        placement, origin, sichtcue, art, groesse, richtung.linie, richtung.system
    ))
}

fn beobachte_registernotationsrichtungen(source: &str) -> anyhow::Result<(Vec<RegisternotationsRichtung>, Vec<std::ops::Range<usize>>)> {
    let dokument = roxmltree::Document::parse(source).map_err(|fehler| {
        anyhow!("RegisternotationsSichtmaterialisierung: materialisiertes XML ungueltig: {fehler}")
    })?;
    let mut beobachtet = Vec::<RegisternotationsRichtung>::new();
    let mut richtungsbereiche = Vec::<std::ops::Range<usize>>::new();

    for teil in dokument
        .root_element()
        .children()
        .filter(|knoten| knoten.is_element() && knoten.tag_name().name() == "part")
    {
        let teilkennung = teil
            .attribute("id")
            .ok_or_else(|| anyhow!("RegisternotationsSichtmaterialisierung: Teilkennung fehlt"))?
            .to_string();
        for (takt_index, takt) in teil
            .children()
            .filter(|knoten| knoten.is_element() && knoten.tag_name().name() == "measure")
            .enumerate()
        {
            let takt_ordinal = takt_index.saturating_add(1);
            let mut zeit = 0_i64;
            let mut letzter_notenbeginn = None::<i64>;
            for kind in takt.children().filter(|knoten| knoten.is_element()) {
                match kind.tag_name().name() {
                    "note" => {
                        let akkordton = kind
                            .children()
                            .any(|knoten| knoten.is_element() && knoten.tag_name().name() == "chord");
                        let onset = if akkordton {
                            letzter_notenbeginn.unwrap_or(zeit)
                        } else {
                            zeit
                        };
                        if !akkordton {
                            letzter_notenbeginn = Some(onset);
                            let ist_vorschlag = kind
                                .children()
                                .any(|knoten| knoten.is_element() && knoten.tag_name().name() == "grace");
                            if !ist_vorschlag {
                                zeit = zeit.saturating_add(xml_kind_dauer(kind));
                            }
                        }
                    }
                    "backup" => {
                        zeit = zeit.saturating_sub(xml_kind_dauer(kind));
                        letzter_notenbeginn = None;
                    }
                    "forward" => {
                        zeit = zeit.saturating_add(xml_kind_dauer(kind));
                        letzter_notenbeginn = None;
                    }
                    "direction" => {
                        letzter_notenbeginn = None;
                        let oktav = kind.descendants().find(|knoten| {
                            knoten.is_element() && knoten.tag_name().name() == "octave-shift"
                        });
                        let Some(oktav) = oktav else {
                            continue;
                        };
                        let system = kind
                            .children()
                            .find(|knoten| knoten.is_element() && knoten.tag_name().name() == "staff")
                            .and_then(|knoten| knoten.text())
                            .unwrap_or("1")
                            .trim()
                            .to_string();
                        if kind.children().any(|knoten| {
                            knoten.is_element() && knoten.tag_name().name() == "offset"
                        }) {
                            anyhow::bail!(
                                "RegisternotationsSichtmaterialisierung: Ereignisanker darf keinen Offset tragen"
                            );
                        }
                        if oktav.attribute("default-y").is_some() {
                            anyhow::bail!(
                                "RegisternotationsSichtmaterialisierung: Sichtzielbild darf kein default-y vorentscheiden"
                            );
                        }
                        let art_text = oktav.attribute("type").unwrap_or_default();
                        let groesse = oktav
                            .attribute("size")
                            .and_then(|text| text.parse::<i32>().ok())
                            .unwrap_or(8);
                        let linie = oktav
                            .attribute("number")
                            .and_then(|text| text.parse::<usize>().ok())
                            .filter(|nummer| (1..=16).contains(nummer))
                            .ok_or_else(|| {
                                anyhow!(
                                    "RegisternotationsSichtmaterialisierung: ungueltige Linienidentitaet"
                                )
                            })?;
                        let placement = kind.attribute("placement").unwrap_or("above");
                        let art = match art_text {
                            "stop" => RegisternotationsGrenzart::Stop,
                            "continue" => RegisternotationsGrenzart::Continue,
                            _ => RegisternotationsGrenzart::Start,
                        };
                        let darstellung = match (art, art_text, groesse, placement) {
                            (RegisternotationsGrenzart::Start, "down", 8, "above") => {
                                crate::registernotation::RegisternotationsDarstellung::Achtva
                            }
                            (RegisternotationsGrenzart::Start, "down", 15, "above") => {
                                crate::registernotation::RegisternotationsDarstellung::Fuenfzehnma
                            }
                            (RegisternotationsGrenzart::Start, "up", 8, "below") => {
                                crate::registernotation::RegisternotationsDarstellung::Achtvb
                            }
                            (RegisternotationsGrenzart::Start, "up", 15, "below") => {
                                crate::registernotation::RegisternotationsDarstellung::Fuenfzehnmb
                            }
                            (RegisternotationsGrenzart::Continue, "continue", 8, "above")
                            | (RegisternotationsGrenzart::Stop, _, 8, "above") => {
                                crate::registernotation::RegisternotationsDarstellung::Achtva
                            }
                            (RegisternotationsGrenzart::Continue, "continue", 15, "above")
                            | (RegisternotationsGrenzart::Stop, _, 15, "above") => {
                                crate::registernotation::RegisternotationsDarstellung::Fuenfzehnma
                            }
                            (RegisternotationsGrenzart::Continue, "continue", 8, "below")
                            | (RegisternotationsGrenzart::Stop, _, 8, "below") => {
                                crate::registernotation::RegisternotationsDarstellung::Achtvb
                            }
                            (RegisternotationsGrenzart::Continue, "continue", 15, "below")
                            | (RegisternotationsGrenzart::Stop, _, 15, "below") => {
                                crate::registernotation::RegisternotationsDarstellung::Fuenfzehnmb
                            }
                            _ => {
                                anyhow::bail!(
                                    "RegisternotationsSichtmaterialisierung: unbekannte Oktavrichtung"
                                );
                            }
                        };
                        let sichtcue_texte = kind
                            .descendants()
                            .filter(|knoten| {
                                knoten.is_element() && knoten.tag_name().name() == "words"
                            })
                            .filter_map(|knoten| knoten.text())
                            .map(str::trim)
                            .filter(|text| !text.is_empty())
                            .collect::<Vec<_>>();
                        if art == RegisternotationsGrenzart::Continue {
                            if sichtcue_texte.len() != 1
                                || sichtcue_texte.first().copied()
                                    != Some(darstellung.bezeichnung())
                            {
                                anyhow::bail!(
                                    "RegisternotationsSichtmaterialisierung: Continue besitzt keinen exakt passenden sichtbaren Ottava-Re-Cue"
                                );
                            }
                        } else if !sichtcue_texte.is_empty() {
                            anyhow::bail!(
                                "RegisternotationsSichtmaterialisierung: Start/Stop darf keinen zusaetzlichen Re-Cue-Text tragen"
                            );
                        }
                        beobachtet.push(RegisternotationsRichtung {
                            teil: teilkennung.clone(),
                            takt_ordinal,
                            system,
                            einsatz: zeit,
                            art,
                            darstellung,
                            linie,
                            origin: crate::registernotation::reader_policy::carried_origin(kind).map(str::to_owned),
                        });
                        richtungsbereiche.push(kind.range());
                    }
                    _ => {}
                }
            }
        }
    }
    drop(dokument);


    Ok((beobachtet, richtungsbereiche))
}

fn pruefe_registernotationsmaterialisierung(
    vorher: &str,
    nachher: &str,
    erwartet: &[RegisternotationsRichtung],
) -> anyhow::Result<()> {
    let (mut beobachtet, mut richtungsbereiche) = beobachte_registernotationsrichtungen(nachher)?;

    let mut erwartet = erwartet.to_vec();
    erwartet.sort();
    beobachtet.sort();
    if beobachtet != erwartet {
        anyhow::bail!(
            "RegisternotationsSichtmaterialisierung: materialisierte Oktavgrenzen weichen vom bewiesenen Sichtzielbild ab"
        );
    }

    richtungsbereiche.sort_by_key(|bereich| bereich.start);
    let mut ohne_oktavrichtungen = String::with_capacity(vorher.len());
    let mut letzter = 0usize;
    for bereich in richtungsbereiche {
        if bereich.start < letzter || bereich.end > nachher.len() {
            anyhow::bail!(
                "RegisternotationsSichtmaterialisierung: Oktavrichtungsbereiche ueberlappen oder sind ungueltig"
            );
        }
        ohne_oktavrichtungen.push_str(&nachher[letzter..bereich.start]);
        letzter = bereich.end;
    }
    ohne_oktavrichtungen.push_str(&nachher[letzter..]);
    if ohne_oktavrichtungen != vorher {
        anyhow::bail!(
            "RegisternotationsSichtmaterialisierung: ausserhalb der Oktavrichtungen wurde XML veraendert"
        );
    }
    Ok(())
}

fn xml_kind_dauer(kind: roxmltree::Node<'_, '_>) -> i64 {
    kind.children()
        .find(|knoten| knoten.is_element() && knoten.tag_name().name() == "duration")
        .and_then(|knoten| knoten.text())
        .and_then(|text| text.trim().parse::<i64>().ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod registernotations_besitzumschaltung_tests {
    use super::*;


    fn richtung(
        einsatz: i64,
        art: RegisternotationsGrenzart,
        darstellung: crate::registernotation::RegisternotationsDarstellung,
    ) -> RegisternotationsRichtung {
        RegisternotationsRichtung {
            teil: "P1".to_string(),
            takt_ordinal: 1,
            system: "1".to_string(),
            einsatz,
            art,
            darstellung,
            linie: 1,
            origin: None,
        }
    }

    #[test]
    fn materialisierung_aendert_ausschliesslich_oktavrichtungen() {
        let takt = "<measure number=\"\
1\"><attributes><divisions>24</divisions></attributes><note><pitch><step>C</step><octave>6</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note></measure>";
        let erwartet = vec![
            richtung(
                0,
                RegisternotationsGrenzart::Start,
                crate::registernotation::RegisternotationsDarstellung::Achtva,
            ),
            richtung(
                24,
                RegisternotationsGrenzart::Stop,
                crate::registernotation::RegisternotationsDarstellung::Achtva,
            ),
        ];
        let (ersetzt, _) =
            registernotationsrichtungen_in_takt(takt, &erwartet).expect("materialisierung");
        let vorher = format!(
            "<score-partwise><part id=\"P1\">{takt}</part></score-partwise>"
        );
        let nachher = format!(
            "<score-partwise><part id=\"P1\">{ersetzt}</part></score-partwise>"
        );
        pruefe_registernotationsmaterialisierung(&vorher, &nachher, &erwartet)
            .expect("exakte planmaterialisierung");
        assert!(!ersetzt.contains("<offset>"));
        assert!(!ersetzt.contains("default-y="));
        assert!(ersetzt.find("<direction").unwrap() > ersetzt.find("</attributes>").unwrap());
    }

    #[test]
    fn joint_octave_stop_precedes_simultaneous_attack_in_an_earlier_lane() {
        let takt = r#"<measure><attributes><divisions>24</divisions></attributes>
        <note><pitch><step>C</step><octave>6</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note>
        <note><pitch><step>D</step><octave>6</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note>
        <backup><duration>48</duration></backup>
        <note><pitch><step>G</step><octave>5</octave></pitch><duration>24</duration><voice>3</voice><staff>1</staff></note></measure>"#;
        let directions = [
            richtung(24, RegisternotationsGrenzart::Start, crate::registernotation::RegisternotationsDarstellung::Achtvb),
            richtung(24, RegisternotationsGrenzart::Stop, crate::registernotation::RegisternotationsDarstellung::Achtva),
        ];
        let (post, _) = register_directions_at_anchors(takt, &directions, true).unwrap();
        let stop = post.find("type=\"stop\"").unwrap();
        let start = post.find("type=\"up\"").unwrap();
        assert!(stop < start && start < post.find("<step>D").unwrap());
    }

    #[test]
    fn gemeinsamer_grenzzeitpunkt_schliesst_vor_neuem_start() {
        let takt = "<measure number=\"\
1\"><attributes><divisions>24</divisions></attributes><note><pitch><step>C</step><octave>6</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note><note><pitch><step>D</step><octave>6</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note></measure>";
        let richtungen = vec![
            richtung(
                24,
                RegisternotationsGrenzart::Start,
                crate::registernotation::RegisternotationsDarstellung::Achtvb,
            ),
            richtung(
                24,
                RegisternotationsGrenzart::Stop,
                crate::registernotation::RegisternotationsDarstellung::Achtva,
            ),
        ];
        let (ersetzt, _) =
            registernotationsrichtungen_in_takt(takt, &richtungen).expect("materialisierung");
        let stop = ersetzt.find("type=\"stop\"").expect("stop");
        let start = ersetzt.find("type=\"up\"").expect("start");
        assert!(stop < start);
    }

    #[test]
    fn stille_bruecke_materialisiert_continue_ohne_scope_neustart() {
        let takt = "<measure number=\"\
1\"><attributes><divisions>24</divisions></attributes><note><pitch><step>C</step><octave>6</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note><forward><duration>24</duration></forward><note><pitch><step>D</step><octave>6</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note></measure>";
        let erwartet = vec![
            richtung(
                0,
                RegisternotationsGrenzart::Start,
                crate::registernotation::RegisternotationsDarstellung::Achtva,
            ),
            richtung(
                48,
                RegisternotationsGrenzart::Continue,
                crate::registernotation::RegisternotationsDarstellung::Achtva,
            ),
            richtung(
                72,
                RegisternotationsGrenzart::Stop,
                crate::registernotation::RegisternotationsDarstellung::Achtva,
            ),
        ];
        let (ersetzt, _) =
            registernotationsrichtungen_in_takt(takt, &erwartet).expect("materialisierung");
        assert_eq!(ersetzt.matches("type=\"down\"").count(), 1);
        assert_eq!(ersetzt.matches("type=\"continue\"").count(), 1);
        assert_eq!(ersetzt.matches("type=\"stop\"").count(), 1);
        assert_eq!(ersetzt.matches("<octave-shift").count(), 3);
        assert_eq!(ersetzt.matches("number=\"1\"/>").count(), 3);
        assert_eq!(
            ersetzt.matches("<words font-style=\"italic\">8va</words>").count(),
            1
        );
        let vorher = format!(
            "<score-partwise><part id=\"P1\">{takt}</part></score-partwise>"
        );
        let nachher = format!(
            "<score-partwise><part id=\"P1\">{ersetzt}</part></score-partwise>"
        );
        pruefe_registernotationsmaterialisierung(&vorher, &nachher, &erwartet)
            .expect("continue muss denselben Scope in gleicher Linienidentitaet bestaetigen");
    }

    #[test]
    fn continue_sichtcue_folgt_exakt_der_registerdarstellung() {
        let faelle = [
            (
                crate::registernotation::RegisternotationsDarstellung::Achtva,
                "8va",
            ),
            (
                crate::registernotation::RegisternotationsDarstellung::Fuenfzehnma,
                "15ma",
            ),
            (
                crate::registernotation::RegisternotationsDarstellung::Achtvb,
                "8vb",
            ),
            (
                crate::registernotation::RegisternotationsDarstellung::Fuenfzehnmb,
                "15mb",
            ),
        ];
        for (darstellung, text) in faelle {
            let xml = registernotationsrichtung_xml(&richtung(
                0,
                RegisternotationsGrenzart::Continue,
                darstellung,
            ))
            .expect("Continue-Re-Cue");
            assert!(xml.contains(&format!(
                "<words font-style=\"italic\">{text}</words>"
            )));
            assert!(xml.contains("type=\"continue\""));
        }
    }

    #[test]
    fn continue_ohne_sichtbaren_recue_wird_fail_closed_abgewiesen() {
        let takt = "<measure number=\"\
1\"><attributes><divisions>24</divisions></attributes><note><pitch><step>C</step><octave>6</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note><forward><duration>24</duration></forward><note><pitch><step>D</step><octave>6</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note></measure>";
        let erwartet = vec![
            richtung(
                0,
                RegisternotationsGrenzart::Start,
                crate::registernotation::RegisternotationsDarstellung::Achtva,
            ),
            richtung(
                48,
                RegisternotationsGrenzart::Continue,
                crate::registernotation::RegisternotationsDarstellung::Achtva,
            ),
            richtung(
                72,
                RegisternotationsGrenzart::Stop,
                crate::registernotation::RegisternotationsDarstellung::Achtva,
            ),
        ];
        let (ersetzt, _) = registernotationsrichtungen_in_takt(takt, &erwartet)
            .expect("Materialisierung mit sichtbarem Re-Cue");
        let ohne_recue = ersetzt.replace(
            "<direction-type><words font-style=\"italic\">8va</words></direction-type>",
            "",
        );
        let vorher = format!(
            "<score-partwise><part id=\"P1\">{takt}</part></score-partwise>"
        );
        let nachher = format!(
            "<score-partwise><part id=\"P1\">{ohne_recue}</part></score-partwise>"
        );
        let fehler = pruefe_registernotationsmaterialisierung(&vorher, &nachher, &erwartet)
            .expect_err("unsichtbarer Continue darf nicht als sichtbarer Re-Cue gelten");
        assert!(fehler
            .to_string()
            .contains("keinen exakt passenden sichtbaren Ottava-Re-Cue"));
    }

    #[test]
    fn sichtauftrag_bindet_continue_an_dieselbe_linienidentitaet() {
        let xml = "<score-partwise><part id=\"P1\"><measure number=\"\
1\"><attributes><divisions>24</divisions></attributes><note><pitch><step>C</step><octave>6</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note><forward><duration>24</duration></forward><note><pitch><step>D</step><octave>6</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note></measure></part></score-partwise>";
        let plaene = vec![crate::registernotation::RegisternotationsMaterialisierungsPlan {
            teil: "P1".to_string(),
            beginn_takt_ordinal: 1,
            ende_takt_ordinal: 1,
            system: "1".to_string(),
            beginn_einsatz: 0,
            ende_einsatz: 72,
            darstellung: crate::registernotation::RegisternotationsDarstellung::Achtva,
            sichtwiederholungen: vec![
                crate::registernotation::RegisternotationsSichtwiederholung {
                    takt_ordinal: 1,
                    einsatz: 48,
                },
            ],
        }];
        let richtungen = registernotationsrichtungen_aus_sichtauftrag(xml, &plaene)
            .expect("Sichtauftrag mit Continue-Cue");
        assert_eq!(richtungen.len(), 3);
        assert_eq!(richtungen[0].art, RegisternotationsGrenzart::Start);
        assert_eq!(richtungen[1].art, RegisternotationsGrenzart::Continue);
        assert_eq!(richtungen[1].einsatz, 48);
        assert_eq!(richtungen[2].art, RegisternotationsGrenzart::Stop);
        assert_eq!(richtungen[0].linie, richtungen[1].linie);
        assert_eq!(richtungen[1].linie, richtungen[2].linie);
    }

    #[test]
    fn continue_am_taktanfang_bleibt_im_fortbestehenden_scope() {
        let xml = "<score-partwise><part id=\"P1\"><measure number=\"\
1\"><attributes><divisions>24</divisions></attributes><note><pitch><step>C</step><octave>6</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note></measure><measure number=\"\
2\"><note><pitch><step>D</step><octave>6</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note></measure></part></score-partwise>";
        let plaene = vec![crate::registernotation::RegisternotationsMaterialisierungsPlan {
            teil: "P1".to_string(),
            beginn_takt_ordinal: 1,
            ende_takt_ordinal: 2,
            system: "1".to_string(),
            beginn_einsatz: 0,
            ende_einsatz: 24,
            darstellung: crate::registernotation::RegisternotationsDarstellung::Achtva,
            sichtwiederholungen: vec![
                crate::registernotation::RegisternotationsSichtwiederholung {
                    takt_ordinal: 2,
                    einsatz: 0,
                },
            ],
        }];
        let richtungen = registernotationsrichtungen_aus_sichtauftrag(xml, &plaene)
            .expect("taktuebergreifender Sichtauftrag mit Continue-Cue");
        let continue_richtung = richtungen
            .iter()
            .find(|richtung| richtung.art == RegisternotationsGrenzart::Continue)
            .expect("Continue-Cue");
        assert_eq!(continue_richtung.takt_ordinal, 2);
        assert_eq!(continue_richtung.einsatz, 0);
        assert_eq!(continue_richtung.linie, richtungen[0].linie);
        assert_eq!(continue_richtung.linie, richtungen[2].linie);
    }

    #[test]
    fn mittige_attributes_verschieben_den_registernotations_zeitnullpunkt_nicht() {
        let takt = "<measure number=\"\
30\"><note><pitch><step>C</step><octave>5</octave></pitch><duration>192</duration><voice>1</voice><staff>1</staff></note><attributes><clef number=\"1\"><sign>G</sign><line>2</line></clef></attributes><note><pitch><step>D</step><octave>5</octave></pitch><duration>192</duration><voice>1</voice><staff>1</staff></note></measure>";
        let erwartet = vec![
            richtung(
                0,
                RegisternotationsGrenzart::Start,
                crate::registernotation::RegisternotationsDarstellung::Achtva,
            ),
            richtung(
                384,
                RegisternotationsGrenzart::Stop,
                crate::registernotation::RegisternotationsDarstellung::Achtva,
            ),
        ];
        let (ersetzt, _) =
            registernotationsrichtungen_in_takt(takt, &erwartet).expect("materialisierung");
        let erste_note = ersetzt.find("<note>").expect("erste note");
        let oktavrichtung = ersetzt.find("<direction placement=\"above\">").expect("oktavrichtung");
        let mittige_attributes = ersetzt.find("<attributes>").expect("mittige attributes");
        assert!(oktavrichtung < erste_note);
        assert!(erste_note < mittige_attributes);

        let vorher = format!(
            "<score-partwise><part id=\"P1\">{takt}</part></score-partwise>"
        );
        let nachher = format!(
            "<score-partwise><part id=\"P1\">{ersetzt}</part></score-partwise>"
        );
        pruefe_registernotationsmaterialisierung(&vorher, &nachher, &erwartet)
            .expect("mittige attributes duerfen den Richtungszeitnullpunkt nicht verschieben");
    }


    #[test]
    fn liniennummer_entsteht_aus_ueberlappung_und_nicht_aus_systemnummer() {
        let plaene = vec![
            crate::registernotation::RegisternotationsMaterialisierungsPlan {
                teil: "P1".to_string(),
                beginn_takt_ordinal: 1,
                ende_takt_ordinal: 2,
                system: "1".to_string(),
                beginn_einsatz: 0,
                ende_einsatz: 96,
                darstellung: crate::registernotation::RegisternotationsDarstellung::Achtva,
                sichtwiederholungen: Vec::new(),
            },
            crate::registernotation::RegisternotationsMaterialisierungsPlan {
                teil: "P1".to_string(),
                beginn_takt_ordinal: 1,
                ende_takt_ordinal: 1,
                system: "2".to_string(),
                beginn_einsatz: 48,
                ende_einsatz: 144,
                darstellung: crate::registernotation::RegisternotationsDarstellung::Achtvb,
                sichtwiederholungen: Vec::new(),
            },
        ];
        let xml = "<score-partwise><part id=\"P1\"><measure number=\"\
1\"><note><pitch><step>C</step><octave>6</octave></pitch><duration>96</duration><voice>1</voice><staff>1</staff></note><backup><duration>96</duration></backup><forward><duration>48</duration></forward><note><pitch><step>C</step><octave>3</octave></pitch><duration>96</duration><voice>2</voice><staff>2</staff></note></measure><measure number=\"\
2\"><note><pitch><step>D</step><octave>6</octave></pitch><duration>96</duration><voice>1</voice><staff>1</staff></note></measure></part></score-partwise>";
        let richtungen =
            registernotationsrichtungen_aus_sichtauftrag(xml, &plaene).expect("linienplanung");
        let starts = richtungen
            .iter()
            .filter(|richtung| richtung.art == RegisternotationsGrenzart::Start)
            .collect::<Vec<_>>();
        assert_eq!(starts.len(), 2);
        assert_eq!(starts[0].linie, 1);
        assert_eq!(starts[1].linie, 2);
    }

    #[test]
    fn nicht_ueberlappende_sichtlinien_duerfen_nummer_wiederverwenden() {
        let plaene = vec![
            crate::registernotation::RegisternotationsMaterialisierungsPlan {
                teil: "P1".to_string(),
                beginn_takt_ordinal: 1,
                ende_takt_ordinal: 1,
                system: "1".to_string(),
                beginn_einsatz: 0,
                ende_einsatz: 24,
                darstellung: crate::registernotation::RegisternotationsDarstellung::Achtva,
                sichtwiederholungen: Vec::new(),
            },
            crate::registernotation::RegisternotationsMaterialisierungsPlan {
                teil: "P1".to_string(),
                beginn_takt_ordinal: 1,
                ende_takt_ordinal: 1,
                system: "2".to_string(),
                beginn_einsatz: 24,
                ende_einsatz: 48,
                darstellung: crate::registernotation::RegisternotationsDarstellung::Achtvb,
                sichtwiederholungen: Vec::new(),
            },
        ];
        let xml = "<score-partwise><part id=\"P1\"><measure number=\"\
1\"><note><pitch><step>C</step><octave>6</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note><backup><duration>24</duration></backup><forward><duration>24</duration></forward><note><pitch><step>C</step><octave>3</octave></pitch><duration>24</duration><voice>2</voice><staff>2</staff></note></measure></part></score-partwise>";
        let richtungen =
            registernotationsrichtungen_aus_sichtauftrag(xml, &plaene).expect("linienplanung");
        let starts = richtungen
            .iter()
            .filter(|richtung| richtung.art == RegisternotationsGrenzart::Start)
            .collect::<Vec<_>>();
        assert_eq!(starts.len(), 2);
        assert_eq!(starts[0].linie, 1);
        assert_eq!(starts[1].linie, 1);
    }

    #[test]
    fn dokumentordnung_schuetzt_zeitlich_getrennte_polyphone_linien_vor_identitaetskollision() {
        let plaene = vec![
            crate::registernotation::RegisternotationsMaterialisierungsPlan {
                teil: "P1".to_string(),
                beginn_takt_ordinal: 1,
                ende_takt_ordinal: 3,
                system: "1".to_string(),
                beginn_einsatz: 120,
                ende_einsatz: 240,
                darstellung: crate::registernotation::RegisternotationsDarstellung::Achtva,
                sichtwiederholungen: Vec::new(),
            },
            crate::registernotation::RegisternotationsMaterialisierungsPlan {
                teil: "P1".to_string(),
                beginn_takt_ordinal: 1,
                ende_takt_ordinal: 1,
                system: "2".to_string(),
                beginn_einsatz: 72,
                ende_einsatz: 96,
                darstellung: crate::registernotation::RegisternotationsDarstellung::Achtva,
                sichtwiederholungen: Vec::new(),
            },
        ];
        let xml = "<score-partwise><part id=\"P1\"><measure number=\"\
1\"><forward><duration>120</duration></forward><note><pitch><step>C</step><octave>6</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note><backup><duration>144</duration></backup><forward><duration>72</duration></forward><note><pitch><step>C</step><octave>5</octave></pitch><duration>24</duration><voice>2</voice><staff>2</staff></note></measure><measure number=\"\
2\"><note><rest/><duration>24</duration><voice>1</voice><staff>1</staff></note></measure><measure number=\"\
3\"><forward><duration>216</duration></forward><note><pitch><step>D</step><octave>6</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note></measure></part></score-partwise>";
        let richtungen =
            registernotationsrichtungen_aus_sichtauftrag(xml, &plaene).expect("linienplanung");
        let starts = richtungen
            .iter()
            .filter(|richtung| richtung.art == RegisternotationsGrenzart::Start)
            .collect::<Vec<_>>();
        assert_eq!(starts.len(), 2);
        assert_eq!(starts[0].linie, 1);
        assert_eq!(starts[1].linie, 2);
    }

    #[test]
    fn untere_oktavlinie_wird_ohne_offset_und_default_y_unten_projiziert() {
        let richtung = RegisternotationsRichtung {
            teil: "P1".to_string(),
            takt_ordinal: 1,
            system: "2".to_string(),
            einsatz: 0,
            art: RegisternotationsGrenzart::Start,
            darstellung: crate::registernotation::RegisternotationsDarstellung::Achtvb,
            linie: 1,
            origin: None,
        };
        let xml = registernotationsrichtung_xml(&richtung).expect("richtung");
        assert!(xml.contains("placement=\"below\""));
        assert!(xml.contains("number=\"1\""));
        assert!(!xml.contains("<offset>"));
        assert!(!xml.contains("default-y="));
    }

    #[test]
    fn unbekannte_oktavdarstellung_wird_nicht_materialisiert() {
        let richtung = richtung(
            0,
            RegisternotationsGrenzart::Start,
            crate::registernotation::RegisternotationsDarstellung::Keine,
        );
        assert!(registernotationsrichtung_xml(&richtung).is_err());
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LowerStaffClefState {
    Bass,
    Treble,
}
fn apply_lower_staff_clef_readability_policy(xml: &mut String) -> LowerStaffClefPolish {
    let _detail = crate::audit_only::performance_timings::ScopedCallTiming::current("LowerStaffClefReadability", "");
    use crate::arrangement::representation_transport::{RepresentationStep, RhythmicRepresentationTransport};
    let input = xml.clone();
    let mut steps = Vec::new();
    let mut state = LowerStaffClefState::Bass;
    let mut total_switches = 0_usize;
    let mut total_high_notes = 0_usize;
    let mut measures = Vec::new();
    let mut block_receipts = Vec::new();
    let mut scan = 0_usize;
    while let Some((start, end, measure_number)) = find_next_measure_bounds(xml, scan) {
        let original = xml[start..end].to_string();
        let LowerStaffClefMeasure { xml: updated, switches, high_notes, state: new_state, insertions } =
            lower_staff_clef_measure(&original, state);
        state = new_state;
        if switches > 0 || updated != original {
            let before = xml.clone();
            let (replaced, receipt) =
                crate::structural_write_authority::replace_bound_clef_measure_authorized(
                    xml.as_str(),
                    start,
                    end,
                    updated.clone(),
                );
            *xml = replaced.expect("clef measure capability must match the selected source range");
            steps.push(RepresentationStep::recorded(&before, xml,
                insertions.into_iter().map(|(range, text)|
                    (start + range.start..start + range.end, text)).collect()));
            block_receipts.extend(receipt);
            measures.push(measure_number);
            total_switches += switches;
            total_high_notes += high_notes;
            scan = start + updated.len();
        } else {
            total_high_notes += high_notes;
            scan = end;
        }
    }
    if steps.is_empty() {
        steps.push(RepresentationStep::recorded(&input, xml, Vec::new()));
    }
    let rhythmic_transport = RhythmicRepresentationTransport::clef_readability(steps, &block_receipts);
    if total_switches == 0 {
        let existing_switches = count_existing_lower_staff_clef_switches(xml);
        return LowerStaffClefPolish {
            done_fragment: if existing_switches > 0 {
                format!(
                    "Basssystem-Schlüsselwechsel final vorhanden: {existing_switches} Schlüsselangabe(n)"
                )
            } else {
                "Basssystem-Schlüsselwechsel nicht nötig".to_string()
            },
            block_receipts: master_state_identity::RecordedClefReceipts::new(block_receipts, &rhythmic_transport),
            rhythmic_transport,
        };
    }
    let _ = (measures, total_high_notes);
    LowerStaffClefPolish {
        done_fragment: format!(
            "unteres System: {total_switches} temporäre Violinschlüssel-Wechsel ab A4 gesetzt"
        ),
        block_receipts: master_state_identity::RecordedClefReceipts::new(block_receipts, &rhythmic_transport),
        rhythmic_transport,
    }
}
/// Pure preparation helper; the existing BLOCK owner commits the result.
struct LowerStaffClefMeasure {
    xml: String,
    switches: usize,
    high_notes: usize,
    state: LowerStaffClefState,
    insertions: Vec<(std::ops::Range<usize>, String)>,
}
fn lower_staff_clef_measure(measure: &str, mut state: LowerStaffClefState) -> LowerStaffClefMeasure {
    let mut insertions = Vec::new();
    let mut out = String::with_capacity(measure.len() + 256);
    let mut last = 0_usize;
    let mut scan = 0_usize;
    let mut switches = 0_usize;
    let mut high_notes = 0_usize;
    while scan < measure.len() {
        let next_note = measure[scan..].find("<note").map(|rel| scan + rel);
        let next_attr = measure[scan..].find("<attributes").map(|rel| scan + rel);
        match (next_attr, next_note) {
            (Some(attr_start), Some(note_start)) if attr_start < note_start => {
                let Some(close_rel) = measure[attr_start..].find("</attributes>") else { break; };
                let attr_end = attr_start + close_rel + "</attributes>".len();
                out.push_str(&measure[last..attr_start]);
                let attr = &measure[attr_start..attr_end];
                state = lower_staff_clef_state_after_attributes(attr, state);
                out.push_str(attr);
                last = attr_end;
                scan = attr_end;
            }
            (Some(attr_start), None) => {
                let Some(close_rel) = measure[attr_start..].find("</attributes>") else { break; };
                let attr_end = attr_start + close_rel + "</attributes>".len();
                out.push_str(&measure[last..attr_start]);
                let attr = &measure[attr_start..attr_end];
                state = lower_staff_clef_state_after_attributes(attr, state);
                out.push_str(attr);
                last = attr_end;
                scan = attr_end;
            }
            (_, Some(note_start)) => {
                let Some(close_rel) = measure[note_start..].find("</note>") else { break; };
                let note_end = note_start + close_rel + "</note>".len();
                let note = &measure[note_start..note_end];
                out.push_str(&measure[last..note_start]);
                let note_staff = extract_first_text_from_fragment(note, "staff").unwrap_or_else(|| "1".to_string());
                if note_staff.trim() == "2" && !note.contains("<rest") && note.contains("<pitch>")
                    && let Some(midi) = midi_from_note_fragment(note) {
                        let wanted = if midi >= LOWER_STAFF_TREBLE_CLEF_FROM_MIDI {
                            high_notes += 1;
                            LowerStaffClefState::Treble
                        } else {
                            LowerStaffClefState::Bass
                        };
                        // The document cursor is already at the end of the
                        // principal note before a chord member. This local
                        // prelude has no authority to open a second clef there.
                        // Leave group decisions to the timed clef planner.
                        if wanted != state && !note.contains("<chord") {
                            let attributes = lower_staff_clef_attributes(wanted);
                            insertions.push((note_start..note_start, attributes.to_owned()));
                            out.push_str(attributes);
                            state = wanted;
                            switches += 1;
                        }
                    }
                out.push_str(note);
                last = note_end;
                scan = note_end;
            }
            (None, None) => break,
        }
    }
    out.push_str(&measure[last..]);
    LowerStaffClefMeasure { xml: out, switches, high_notes, state, insertions }
}
#[cfg(test)]
mod lower_clef_preparation_tests {
    use super::*;

    fn pitched(staff: u8, member: &str, octave: u8) -> String {
        format!("<note>{member}<pitch><step>C</step><octave>{octave}</octave></pitch><duration>12</duration><staff>{staff}</staff></note>")
    }

    #[test]
    fn chord_members_cannot_put_a_change_at_the_end_of_the_principal() {
        for member in ["<chord/>", "<chord />", "<chord></chord>"] {
            for head_staff in [1, 2] {
                let head = pitched(head_staff, "", 4);
                let high = pitched(2, member, 6);
                let xml = format!("<measure>{head}{high}</measure>");
                let result = lower_staff_clef_measure(&xml, LowerStaffClefState::Bass);
                assert_eq!(result.high_notes, 1);
                assert_eq!(result.xml, xml);
                assert!(result.insertions.is_empty());
                assert_eq!(result.state, LowerStaffClefState::Bass);
            }
        }
    }

    #[test]
    fn a_later_principal_keeps_the_change_with_the_original_cursor_and_receipt() {
        let start = pitched(2, "", 5);
        let low = pitched(2, "<chord/>", 3);
        let next = pitched(2, "", 3);
        let xml = format!("<measure>{start}{low}{next}</measure>");
        let result = lower_staff_clef_measure(&xml, LowerStaffClefState::Bass);
        let first = xml.find(&start).unwrap();
        let second = xml.find(&next).unwrap();
        let g = lower_staff_clef_attributes(LowerStaffClefState::Treble);
        let f = lower_staff_clef_attributes(LowerStaffClefState::Bass);
        assert_eq!(result.switches, 2);
        assert_eq!(result.insertions, vec![(first..first, g.to_owned()), (second..second, f.to_owned())]);
        assert_eq!(result.xml, format!("<measure>{g}{start}{low}{f}{next}</measure>"));
        assert_eq!(result.state, LowerStaffClefState::Bass);
    }

    #[test]
    fn existing_changes_on_another_cursor_are_never_removed() {
        let start = pitched(1, "", 4);
        let high = pitched(2, "<chord/>", 5);
        let f = lower_staff_clef_attributes(LowerStaffClefState::Bass);
        let xml = format!("<measure>{start}{high}<backup><duration>12</duration></backup>{f}</measure>");
        let result = lower_staff_clef_measure(&xml, LowerStaffClefState::Bass);
        assert_eq!(result.xml, xml);
        assert_eq!(result.state, LowerStaffClefState::Bass);
        assert_eq!(result.high_notes, 1);
        assert_eq!(result.switches, 0);
    }
}

fn lower_staff_clef_attributes(state: LowerStaffClefState) -> &'static str {
    match state {
        LowerStaffClefState::Treble => "\n      <attributes>\n        <clef number=\"2\"><sign>G</sign><line>2</line></clef>\n      </attributes>",
        LowerStaffClefState::Bass => "\n      <attributes>\n        <clef number=\"2\"><sign>F</sign><line>4</line></clef>\n      </attributes>",
    }
}
#[derive(Debug, Clone, Copy)]
struct OctaveExportStats {
    checked_shifts: usize,
    above_shifts: usize,
    below_shifts: usize,
    continue_shifts: usize,
    visible_continue_recues: usize,
    layout_restart_continues: usize,
}
#[derive(Debug, Default)]
struct PartialBeatPostRestBeamPatchStats {
    representation_edits: Vec<(std::ops::Range<usize>, String)>,
    groups: usize,
    notes: usize,
    beam_tags_added: usize,
    /// PRESERVING receipt (E053) of the whole-document owner call, minted only
    /// if the conserved musical content of input and output is identical.
    preserving_receipt: Option<crate::master_state_identity::PreservingTransformationReceipt>,
}

/// Sealed mint capability of `enforce_partial_beat_post_rest_beams_in_xml`
/// (PRESERVING E053).
pub(crate) struct PartialBeatBeamPreservingMint {
    _sealed: (),
}
fn realize_metric_rest_bridge_receipt(
    before: &str,
    after: &str,
    edits: Vec<(std::ops::Range<usize>, String)>,
) -> PreservingTransformationReceipt {
    use crate::arrangement::representation_transport::{RepresentationStep, RhythmicRepresentationTransport};
    let owner = PartialBeatBeamPreservingMint { _sealed: () };
    let journal = RhythmicRepresentationTransport::partial_beam(&owner, RepresentationStep::recorded(before, after, edits));
    journal.recorded_documents().expect("Metric bridge journal must replay before minting");
    PreservingTransformationReceipt::mint_preserving_receipt(PartialBeatBeamPreservingMint { _sealed: () }, before, after)
        .expect("Metric bridge changes must preserve the non-beam document")
        .with_metric_rest_bridge(journal, &owner)
}

fn enforce_partial_beat_post_rest_beams_in_xml(xml: &mut String) -> PartialBeatPostRestBeamPatchStats {
    let spans = partial_beat_measure_spans(xml);
    if spans.is_empty() {
        return PartialBeatPostRestBeamPatchStats::default();
    }
    let mut out = String::with_capacity(xml.len() + 1024);
    let mut last = 0_usize;
    let mut inherited_divisions = 1_i64;
    let mut total = PartialBeatPostRestBeamPatchStats::default();
    for span in spans {
        out.push_str(&xml[last..span.start]);
        let measure_text = &xml[span.start..span.end];
        inherited_divisions = partial_beat_first_i64(measure_text, "divisions")
            .unwrap_or(inherited_divisions)
            .max(1);
        let (patched, stats) = patch_partial_beat_post_rest_beams_in_measure(measure_text, inherited_divisions);
        total.groups += stats.groups;
        total.notes += stats.notes;
        total.beam_tags_added += stats.beam_tags_added;
        total.representation_edits.extend(stats.representation_edits.into_iter().map(|(range, text)|
            (range.start + span.start..range.end + span.start, text)));
        out.push_str(&patched);
        last = span.end;
    }
    out.push_str(&xml[last..]);
    total.preserving_receipt =
        crate::master_state_identity::PreservingTransformationReceipt::mint_preserving_receipt(
            PartialBeatBeamPreservingMint { _sealed: () },
            xml,
            &out,
        );
    let journal = crate::arrangement::representation_transport::RepresentationStep::recorded(
        xml, &out, std::mem::take(&mut total.representation_edits));
    let transport = crate::arrangement::representation_transport::RhythmicRepresentationTransport::partial_beam(
        &PartialBeatBeamPreservingMint { _sealed: () }, journal);
    total.preserving_receipt = total.preserving_receipt.map(|receipt|
        receipt.with_recorded_representation(transport));
    *xml = out;
    total
}
#[derive(Debug, Clone, Default)]
struct BeatScopedBeamPatchStats {
    actual_note_map: ActualBeamNoteMap,
    actual_beam_emissions: Vec<ActualBeamEmission>,
    groups: usize,
    notes: usize,
    affected_measures: usize,
}

#[derive(Debug, Clone, Default)]
struct BeatScopedRestPatchStats {
    actual_note_map: ActualBeamNoteMap,
    rest_notes_inserted: usize,
    rests_rewritten: usize,
    rest_only_aux_rests_hidden: usize,
    affected_measures: usize,
}

fn enforce_beat_scoped_beaming_and_rest_completion_in_xml(xml: &mut String) -> crate::master_state_identity::CapturedBlockReceiptInput {
    let lineage_pre_xml = xml.clone();
    let beams = enforce_beat_scoped_beaming_in_xml(xml);
    let rests = enforce_beat_scoped_rest_completion_in_xml(xml);
    let receipt = BlockTransformationReceipt::mint_block_receipt(
        BeatScopedBeamingBlockMint { _sealed: () }, &lineage_pre_xml, xml, None,
    );
    match receipt {
        Some(receipt) => {
            let capture = ActualCanonicalBeamCapture::at_owner(&receipt, &lineage_pre_xml, xml,
                &beams.actual_note_map, &rests.actual_note_map, &beams.actual_beam_emissions);
            crate::master_state_identity::CapturedBlockReceiptInput::observed_beam(receipt,capture)
        },
        None => None.into(),
    }
}

/// Sealed mint capability of
/// `enforce_beat_scoped_beaming_and_rest_completion_in_xml` (BLOCK #53).
pub(crate) struct BeatScopedBeamingBlockMint {
    _sealed: (),
}

/// E053 re-evaluates its own grouping against an adopted candidate clef course.
/// All note ranges in the plan belong to the post-clef document.
pub(crate) fn prepare_clef_beam_revision(before: &str, source: &str) -> anyhow::Result<Vec<ActualBeamEmission>> {
    let original = partial_beat_measure_spans(before);
    let updated = partial_beat_measure_spans(source);
    anyhow::ensure!(original.len() == updated.len(), "Clef owner changed beam measure topology");
    let mut divisions = 1;
    let mut result = Vec::new();
    for (old, new) in original.into_iter().zip(updated) {
        let pre = &before[old.start..old.end];
        let post = &source[new.start..new.end];
        divisions = partial_beat_first_i64(post, "divisions").unwrap_or(divisions).max(1);
        if pre == post {
            continue;
        }
        let (Some(old_cuts), Some(new_cuts)) =
            (metric_beam_clef_boundaries(pre), metric_beam_clef_boundaries(post))
        else { anyhow::bail!("Unresolved clef boundary at E053 continuation"); };
        if old_cuts == new_cuts {
            continue;
        }
        let notes = partial_beat_raw_notes(post);
        anyhow::ensure!(partial_beat_raw_notes(pre).iter().map(|note| &note.text)
            .eq(notes.iter().map(|note| &note.text)), "Clef transition changed a beam note container");
        let infos = partial_beat_note_infos(post, &notes);
        let plan = |cuts| {
            let mut stats = BeatScopedBeamPatchStats::default();
            plan_metric_beam_emissions(&metric_beam_support(&infos, &notes), (post,&notes), divisions, cuts,
                &mut BTreeMap::new(), &mut BTreeSet::new(), &mut stats);
            stats.actual_beam_emissions
        };
        let old_plan = plan(&old_cuts);
        let new_plan = plan(&new_cuts);
        let mut changed = new_plan.iter().filter(|emission| !old_plan.contains(emission))
            .cloned().collect::<Vec<_>>();
        let replaced = old_plan.iter().filter(|emission| !new_plan.contains(emission))
            .flat_map(|emission| emission.members.iter().copied()).collect::<BTreeSet<_>>();
        let planned = changed.iter().flat_map(|emission| emission.members.iter().copied())
            .collect::<BTreeSet<_>>();
        changed.extend(replaced.difference(&planned).map(|index| ActualBeamEmission::negative(*index)));
        for mut emission in changed {
            emission.lift(new.start);
            result.push(emission);
        }
    }
    validate_revised_beam_register_boundaries(source, &result)?;
    Ok(result)
}

fn validate_revised_beam_register_boundaries(source: &str, emissions: &[ActualBeamEmission]) -> anyhow::Result<()> {
    if emissions.iter().any(|emission| emission.members.len() > 1) {
        let clock = c3_adapter::observe_clock(source).map_err(|error| anyhow!("{error:?}"))?;
        let course = c3_adapter::read_register_courses(source).map_err(|error| anyhow!("{error:?}"))?;
        let doc = roxmltree::Document::parse(source)?;
        let staff = doc.descendants().filter(|node| node.has_tag_name("note"))
            .map(|note| (note.range().start, beam_note_field(note, "staff").unwrap_or("1")))
            .collect::<BTreeMap<_, _>>();
        for emission in emissions.iter().filter(|emission| emission.members.len() > 1) {
            let first = emission.members[0];
            let last = *emission.members.last().expect("positive group has members");
            let from = clock.times.get(&(first, false)).ok_or_else(|| anyhow!("Missing beam onset"))?;
            let to = clock.times.get(&(last, false)).ok_or_else(|| anyhow!("Missing beam endpoint"))?;
            let staff = staff.get(&first).ok_or_else(|| anyhow!("Missing beam staff"))?;
            let states = course.get(*staff).ok_or_else(|| anyhow!("Missing beam register course"))?;
            anyhow::ensure!(c3_adapter::course_state_at(states, *from).is_some()
                && states.iter().all(|(at, _)| at <= from || at > to),
                "E053 continuation would cross a retained clef or octave boundary");
        }
    }
    Ok(())
}

pub(crate) fn realize_clef_beam_revision(
    source: &str,
    previous: &ActualCanonicalBeamCapture,
    emissions: &[ActualBeamEmission],
) -> anyhow::Result<(String, crate::master_state_identity::CapturedBlockReceiptInput)> {
    let old = previous.occurrences(source)?.iter()
        .map(|(range, levels)| (range.start, levels)).collect::<BTreeMap<_, _>>();
    realize_metric_beam_revision(source, Some(previous), emissions, |start, written| {
        let owned = old.get(&start).into_iter().flat_map(|levels| levels.iter())
            .filter_map(|(level, _, state)| state.as_ref().map(|state| (*level, state.clone())))
            .collect::<BTreeMap<_, _>>();
        *written == owned
    })
}

fn realize_metric_beam_revision(
    source: &str,
    previous: Option<&ActualCanonicalBeamCapture>,
    emissions: &[ActualBeamEmission],
    verifies_written: impl Fn(usize, &BTreeMap<u8, String>) -> bool,
) -> anyhow::Result<(String, crate::master_state_identity::CapturedBlockReceiptInput)> {
    let mut edits = BTreeMap::<usize, Vec<(usize, String)>>::new();
    for emission in emissions {
        for &member in &emission.members {
            anyhow::ensure!(edits.insert(member, Vec::new()).is_none(), "Ambiguous revised beam member");
        }
        for (ordinal, level, state) in &emission.edits {
            edits.get_mut(&emission.members[*ordinal]).expect("declared emission member")
                .push((usize::from(*level), state.clone()));
        }
    }
    let mut output = String::with_capacity(source.len());
    let mut map = ActualBeamNoteMap::default();
    let mut cursor = 0;
    for note in partial_beat_raw_notes(source) {
        output.push_str(&source[cursor..note.start]);
        let start = output.len();
        if let Some(states) = edits.remove(&note.start) {
            let original = roxmltree::Document::parse(&note.text)?;
            let written = actual_beam_written_states(original.root_element())?;
            anyhow::ensure!(verifies_written(note.start, &written), "E053 continuation overlaps another owner's beam");
            let desired = states.iter().map(|(level, state)| (*level as u8, state.clone())).collect();
            if written == desired {
                output.push_str(&note.text);
                map.copied(note.start..note.end, start..output.len());
            } else {
                output.push_str(&partial_beat_insert_beam_text_tags(&partial_beat_strip_beam_tags(&note.text), &states));
                map.0.push((note.start..note.end, start..output.len()));
            }
        } else {
            output.push_str(&note.text);
            map.copied(note.start..note.end, start..output.len());
        }
        cursor = note.end;
    }
    anyhow::ensure!(edits.is_empty(), "Revised beam plan refers outside complete source notes");
    output.push_str(&source[cursor..]);
    let Some(receipt) = BlockTransformationReceipt::mint_block_receipt(
        BeatScopedBeamingBlockMint { _sealed: () }, source, &output, None,
    ) else { return Ok((output, None.into())); };
    let identity = ActualBeamNoteMap::unchanged(&partial_beat_raw_notes(&output));
    let mut capture = ActualCanonicalBeamCapture::at_owner(&receipt, source, &output, &map, &identity, emissions)?;
    if let Some(previous) = previous {
        capture.inherit_untouched_clef_beams(previous, &map, &identity, emissions)?;
    }
    capture.course_carry_births(&receipt)?;
    Ok((output, crate::master_state_identity::CapturedBlockReceiptInput::observed_beam(receipt, Ok(capture))))
}

/// A generated tied head may extend a complete, already-owned metric group.
/// The caller binds the written tail and final voice to actual owner records.
pub(crate) fn extend_bound_sustain_beam_group(
    source: &str,
    generated: &BTreeSet<usize>,
    authorized: impl Fn(&[usize], &BTreeMap<usize, BTreeMap<u8, String>>) -> bool,
    previous: Option<&ActualCanonicalBeamCapture>,
) -> anyhow::Result<Option<(String, crate::master_state_identity::CapturedBlockReceiptInput)>> {
    if generated.is_empty() { return Ok(None); }
    let mut divisions = 1;
    let mut emissions = Vec::new();
    let mut verified = BTreeMap::new();
    for span in partial_beat_measure_spans(source) {
        let measure = &source[span.start..span.end];
        divisions = partial_beat_first_i64(measure, "divisions").unwrap_or(divisions).max(1);
        if generated.range(span.start..span.end).next().is_none() { continue; }
        let Some(cuts) = metric_beam_clef_boundaries(measure) else { continue; };
        let raw_notes = partial_beat_raw_notes(measure);
        let infos = partial_beat_note_infos(measure, &raw_notes);
        let raw = raw_notes.iter().map(|note| (note.start, note)).collect::<BTreeMap<_, _>>();
        let by_start = infos.iter().map(|note| (note.index, note)).collect::<BTreeMap<_, _>>();
        let mut stats = BeatScopedBeamPatchStats::default();
        plan_metric_beam_emissions(&metric_beam_support(&infos, &raw_notes), (measure,&raw_notes), divisions, &cuts,
            &mut BTreeMap::new(), &mut BTreeSet::new(), &mut stats);
        for mut emission in stats.actual_beam_emissions {
            let Some(&head) = emission.members.first() else { continue; };
            if emission.members.len() < 3 || !generated.contains(&(span.start + head))
                || emission.members.windows(2).any(|pair| {
                    let left = by_start[&pair[0]];
                    let right = by_start[&pair[1]];
                    left.start + left.duration != right.start
                }) { continue; }
            let levels = emission.members.iter().map(|start| {
                let note = roxmltree::Document::parse(&raw[start].text)?;
                Ok((span.start + *start, actual_beam_written_states(note.root_element())?))
            }).collect::<anyhow::Result<BTreeMap<_, _>>>()?;
            if !levels[&(span.start + head)].is_empty() { continue; }
            emission.lift(span.start);
            if authorized(&emission.members, &levels) {
                verified.extend(levels);
                emissions.push(emission);
            }
        }
    }
    if emissions.is_empty() { return Ok(None); }
    validate_revised_beam_register_boundaries(source, &emissions)?;
    realize_metric_beam_revision(source, previous, &emissions, |start, written| {
        verified.get(&start) == Some(written)
    }).map(Some)
}

#[derive(Clone, Copy)]
struct BeatScopedMetric {
    divisions: i64,
    beats: i64,
    beat_type: i64,
}

impl Default for BeatScopedMetric {
    fn default() -> Self {
        Self { divisions: 1, beats: 4, beat_type: 4 }
    }
}

impl BeatScopedMetric {
    fn update(&mut self, measure: &str) {
        self.divisions = partial_beat_first_i64(measure, "divisions").unwrap_or(self.divisions).max(1);
        self.beats = partial_beat_first_i64(measure, "beats").unwrap_or(self.beats).max(1);
        self.beat_type = partial_beat_first_i64(measure, "beat-type").unwrap_or(self.beat_type).max(1);
    }

    fn pulse(self) -> i64 {
        crate::midi::source_time::notation_pulse_duration(self.divisions, self.beats, self.beat_type)
    }

    fn measure_duration(self, measure: &str) -> i64 {
        crate::musicxml::implicit_measure_extent(measure, self.divisions, self.beats, self.beat_type)
            .unwrap_or_else(|| (self.divisions.saturating_mul(self.beats).saturating_mul(4) / self.beat_type).max(1))
    }
}

fn enforce_beat_scoped_beaming_in_xml(xml: &mut String) -> BeatScopedBeamPatchStats {
    let spans = partial_beat_measure_spans(xml);
    if spans.is_empty() {
        return BeatScopedBeamPatchStats { actual_note_map: beat_scoped_unchanged_note_map(xml, 0, 0), ..Default::default() };
    }
    let mut out = String::with_capacity(xml.len() + 2048);
    let mut last = 0_usize;
    let mut metric = BeatScopedMetric::default();
    let mut total = BeatScopedBeamPatchStats::default();
    for span in spans {
        total.actual_note_map.extend(beat_scoped_unchanged_note_map(&xml[last..span.start], last, out.len()));
        out.push_str(&xml[last..span.start]);
        let measure_text = &xml[span.start..span.end];
        metric.update(measure_text);
        let (patched, mut stats) = patch_beat_scoped_beaming_in_measure(
            measure_text,
            metric,
        );
        if stats.groups > 0 {
            total.affected_measures += 1;
        }
        total.groups += stats.groups;
        total.notes += stats.notes;
        stats.actual_note_map.lift(span.start, out.len());
        total.actual_note_map.extend(stats.actual_note_map);
        for emission in &mut stats.actual_beam_emissions { emission.lift(span.start); }
        total.actual_beam_emissions.extend(stats.actual_beam_emissions);
        out.push_str(&patched);
        last = span.end;
    }
    total.actual_note_map.extend(beat_scoped_unchanged_note_map(&xml[last..], last, out.len()));
    out.push_str(&xml[last..]);
    *xml = out;
    total
}

/// Emitter-side identity carry of complete notes outside the patched spans.
fn beat_scoped_unchanged_note_map(text: &str, source: usize, output: usize) -> ActualBeamNoteMap {
    let mut map = ActualBeamNoteMap::unchanged(&partial_beat_raw_notes(text));
    map.lift(source, output);
    map
}

// E053 owns the connected runs and their explicit negative decisions. A lone
// secondary edge has no connection of its own. Define it once, on exactly
// those members, before exposing either the writer map or the capture.

// Restrict the decision to plain, complete primary edges and their
// inward secondary hooks. No foreign levels, annotations or extra moves.
fn split_pulse_pair(left:&PartialBeatRawNote,right:&PartialBeatRawNote,
    l:&PartialBeatNoteInfo,r:&PartialBeatNoteInfo,gap:&str)->bool{
    let Some(end)=l.start.checked_add(l.duration) else{return false};
    let Some(distance)=r.start.checked_sub(end).filter(|v|*v>0) else{return false};
    let Ok(doc)=roxmltree::Document::parse(gap) else{return false};
    let root=doc.root_element();
    let mut fields=BTreeMap::new();
    if root.range()!=(0..gap.len()) || !root.has_tag_name("forward")
        || root.children().any(|n|{
            if n.is_text(){return n.text().is_none_or(|t|!t.trim().is_empty())}
            !n.is_element() || n.attributes().len()!=0 || n.children().count()!=1
                || !n.first_child().is_some_and(|c|c.is_text())
                || fields.insert(n.tag_name().name(),n.text().unwrap_or("").trim()).is_some()
        }){return false}
    let Some(&v)=fields.get("voice") else{return false};
    if fields.len()!=3 || v.is_empty() || (v==l.voice && v==r.voice)
        || (v!=l.voice && v!=r.voice) || fields.get("staff").copied()!=Some(l.staff.as_str())
        || fields.get("duration").and_then(|d|d.parse::<i64>().ok())!=Some(distance){return false}
    let simple=|note:&PartialBeatRawNote,n:&PartialBeatNoteInfo,edge:&str,hook:&str|{
        let Ok(xml)=roxmltree::Document::parse(&note.text) else{return false};
        let carrier=xml.root_element();
        if carrier.children().filter(|x|x.is_element()).any(|x|!matches!(x.tag_name().name(),
            "pitch"|"voice"|"duration"|"staff"|"stem"|"type"|"beam"|"accidental")
            || x.has_tag_name("beam") && x.attributes().any(|a|a.name()!="number")){return false}
        match partial_beat_observed_beam_states(&note.text).as_deref(){
            Some([(1,a)])=>a==edge && n.note_type=="eighth",
            Some([(1,a),(2,b)])=>a==edge && b==hook && n.note_type=="16th",
            _=>false,
        }
    };
    simple(left,l,"begin","forward hook") && simple(right,r,"end","backward hook")
}

fn plan_metric_beam_emissions(
    notes: &[PartialBeatNoteInfo],
    (measure,raw): (&str,&[PartialBeatRawNote]),
    beat: i64,
    cuts: &BTreeMap<String, Vec<i64>>,
    states: &mut BTreeMap<usize, Vec<(usize, &'static str)>>,
    negative: &mut BTreeSet<usize>,
    stats: &mut BeatScopedBeamPatchStats,
) {
    let first = stats.actual_beam_emissions.len();
    add_beat_scoped_beam_groups(notes, beat, cuts, states, negative, stats);
    // A complete, isolated old pair can straddle a cursor movement
    // assigned to a different lane. Retire both ends together, and
    // never claim a member of another positive decision.
    for pair in raw.windows(2) {
        let [left,right]=[&pair[0],&pair[1]];
        let Some(gap)=measure.get(left.end..right.start).map(str::trim) else{continue};
        if !gap.starts_with("<forward>") || beat<=0 {continue}
        let lookup=|index| notes.iter().find(|n|n.index==index);
        let (Some(l),Some(r))=(lookup(left.start),lookup(right.start)) else{continue};
        if l.staff!=r.staff || l.cursor_run.is_none() || l.cursor_run!=r.cursor_run
            || !partial_beat_is_beam_candidate(l) || !partial_beat_is_beam_candidate(r)
            || l.start<0 || l.start%beat!=0 || r.start.checked_add(r.duration)!=l.start.checked_add(beat)
            || [l,r].iter().any(|n|states.contains_key(&n.index) || negative.contains(&n.index))
            || !split_pulse_pair(left,right,l,r,gap) {continue}
        for index in [l.index,r.index] {
            negative.insert(index);
            stats.actual_beam_emissions.push(ActualBeamEmission::negative(index));
        }
    }
    // A rewritten pulse may leave the preceding eighth with a lone
    // opening edge. Retire only that exact edge, at its metric owner.
    for pair in notes.windows(2) {
        let [left,right]=[&pair[0],&pair[1]];
        if beat<=0 || left.note_type!="eighth" || left.existing_beams!=1
            || !partial_beat_is_beam_candidate(left) || !partial_beat_is_beam_candidate(right)
            || left.cursor_run.is_none() || left.cursor_run!=right.cursor_run
            || left.staff!=right.staff || left.voice!=right.voice
            || left.start.checked_add(left.duration)!=Some(right.start)
            || right.start%beat!=0 || states.contains_key(&left.index)
            || negative.contains(&left.index)
            || !states.get(&right.index).is_some_and(|levels|levels.contains(&(1,"begin")))
        {continue}
        let Some(old)=raw.iter().find(|r|r.start==left.index) else{continue};
        if !matches!(partial_beat_observed_beam_states(&old.text).as_deref(),Some([(1,mark)]) if mark=="begin"){continue}
        let conflicts=notes.iter().any(|other| other.index!=left.index && !other.is_chord
            && other.staff==left.staff && other.voice==left.voice && other.duration>0
            && other.start<right.start && other.start.saturating_add(other.duration)>left.start);
        if !conflicts && negative.insert(left.index){
            stats.actual_beam_emissions.push(ActualBeamEmission::negative(left.index));
        }
    }
    let depths = notes
        .iter()
        .filter(|n| partial_beat_is_beam_candidate(n))
        .map(|n| (n.index, partial_beat_level(n)))
        .collect::<BTreeMap<_, _>>();
    for emission in &mut stats.actual_beam_emissions[first..] {
        let count = emission.members.len();
        if count < 2 || emission.owned_levels < 2 {
            continue;
        }
        let depth = emission.members.iter()
            .map(|index| depths.get(index).copied().unwrap_or_default())
            .collect::<Vec<_>>();
        for (i, primary, mark) in structural_write_authority::BeamPlan::secondary_edges(&depth) {
            let at = emission.members[i];
            if negative.contains(&at) { continue; }
            let Some(written) = states.get_mut(&at) else {
                continue;
            };
            if written.as_slice() != [(1, primary)] {
                continue;
            }
            let mut rows = emission.edits.iter().filter(|row| row.0 == i);
            if !matches!(rows.next(),Some((_,1,s)) if s == primary) || rows.next().is_some() {
                continue;
            }
            written.push((2, mark));
            emission.edits.push((i, 2, mark.into()));
        }
        emission.edits.sort_by_key(|row| (row.0, row.1));
    }
}

fn patch_beat_scoped_beaming_in_measure(
    measure_text: &str,
    metric: BeatScopedMetric,
) -> (String, BeatScopedBeamPatchStats) {
    let raw_notes = partial_beat_raw_notes(measure_text);
    if raw_notes.is_empty() {
        return (measure_text.to_string(), BeatScopedBeamPatchStats::default());
    }
    let note_infos = partial_beat_note_infos(measure_text, &raw_notes);
    let beat_unit = metric.pulse();
    let mut states_by_note: BTreeMap<usize, Vec<(usize, &'static str)>> = BTreeMap::new();
    let mut explicit_negative_notes = BTreeSet::new();
    let mut stats = BeatScopedBeamPatchStats { actual_note_map: ActualBeamNoteMap::unchanged(&raw_notes), ..Default::default() };
    let Some(clef_boundaries) = metric_beam_clef_boundaries(measure_text) else {
        return (measure_text.to_owned(), stats);
    };
    plan_metric_beam_emissions(
        &metric_beam_support(&note_infos, &raw_notes),
        (measure_text,&raw_notes),
        beat_unit,
        &clef_boundaries,
        &mut states_by_note,
        &mut explicit_negative_notes,
        &mut stats,
    );
    if states_by_note.is_empty() && explicit_negative_notes.is_empty() {
        return (measure_text.to_string(), stats);
    }
    stats.actual_note_map = ActualBeamNoteMap::default();
    let mut rebuilt = String::with_capacity(measure_text.len() + stats.notes * 40);
    let mut last = 0_usize;
    for note in &raw_notes {
        rebuilt.push_str(&measure_text[last..note.start]);
        let emitted_start = rebuilt.len();
        let planned = if let Some(states) = states_by_note.get(&note.start) {
            let cleaned = partial_beat_strip_beam_tags(&note.text);
            Some(partial_beat_insert_beam_tags(&cleaned, states))
        } else if explicit_negative_notes.contains(&note.start) {
            Some(partial_beat_strip_beam_tags(&note.text))
        } else {
            None
        };
        if let Some(write) = planned.filter(|value| value != &note.text) {
            if let Some(copied) = copy_pitched_note_with_layout(&note.text, &write) {
                rebuilt.push_str(&copied);
                stats.actual_note_map.copied(note.start..note.end, emitted_start..rebuilt.len());
            } else {
                rebuilt.push_str(&write);
                stats.actual_note_map.0.push((note.start..note.end, emitted_start..rebuilt.len()));
            }
        } else {
            rebuilt.push_str(&note.text);
            stats.actual_note_map.copied(note.start..note.end, emitted_start..rebuilt.len());
        }
        last = note.end;
    }
    rebuilt.push_str(&measure_text[last..]);
    (rebuilt, stats)
}

#[cfg(test)]
mod beat_scoped_beam_decision_scope_materialization_tests {
    use super::{BeatScopedMetric, copy_pitched_note_with_layout, patch_beat_scoped_beaming_in_measure};

    fn note(step: &str, duration: i64, note_type: &str, beams: &str) -> String {
        format!(
            "<note><pitch><step>{step}</step><octave>5</octave></pitch><duration>{duration}</duration><voice>1</voice><type>{note_type}</type><staff>1</staff>{beams}</note>"
        )
    }

    fn rest(duration: i64, note_type: &str) -> String {
        format!(
            "<note><rest/><duration>{duration}</duration><voice>1</voice><type>{note_type}</type><staff>1</staff></note>"
        )
    }

    fn planned_marks(body: &str, divisions: i64) -> (String, Vec<(usize, u8, String)>) {
        let measure = format!(
            "<measure><attributes><divisions>{divisions}</divisions></attributes>{body}</measure>"
        );
        let (after, stats) = patch_beat_scoped_beaming_in_measure(
            &measure,
            BeatScopedMetric {
                divisions,
                ..Default::default()
            },
        );
        let edges = stats
            .actual_beam_emissions
            .into_iter()
            .flat_map(|group| group.edits)
            .filter(|row| row.1 == 2)
            .collect::<Vec<_>>();
        assert_eq!(after.matches(r#"<beam number="2">"#).count(), edges.len());
        (after, edges)
    }

    #[test]
    fn separated_pulse_retires_only_the_complete_foreign_cursor_pair(){
        for d in [48,96]{
            let left=note("D",d/2,"eighth",r#"<beam number="1">begin</beam>"#);
            let right=note("F",d/4,"16th",r#"<beam number="1">end</beam><beam number="2">backward hook</beam>"#)
                .replace("<voice>1","<voice>3");
            let gap=format!("<forward><duration>{}</duration><voice>3</voice><staff>1</staff></forward>",d/4);
            let body=format!("{left}{gap}{right}");
            let (after,_)=planned_marks(&body,d);
            assert!(!after.contains("<beam "));
            assert!(after.contains(&gap));
            for bad in [body.replace("<voice>3","<voice>1"),body.replace("backward hook","forward hook"),
                body.replace("</forward>","</forward><direction/>"),body.replace("end</beam>","continue</beam>")]{
                let measure=format!("<measure>{bad}</measure>");
                let (kept,_)=patch_beat_scoped_beaming_in_measure(&measure,BeatScopedMetric{divisions:d,..Default::default()});
                assert_eq!(kept,measure);
            }
        }
    }

    #[test]
    fn overwritten_pulse_retires_only_the_stranded_primary_begin(){
        for d in [48,96] {
            let beam=r#"<beam number="1">begin</beam>"#;
            let prefix=note("D",d/2,"eighth",beam);
            let pair=format!("{}{}",note("E",d/4,"16th",""),note("F",d/4,"16th",""));
            let body=format!("{}{prefix}{pair}",rest(d/2,"eighth"));
            let (after,_)=planned_marks(&body,d);
            assert_eq!(after.matches(beam).count(),1);
            assert!(after.contains(&note("D",d/2,"eighth","")));
            let (stable,_)=patch_beat_scoped_beaming_in_measure(&after,BeatScopedMetric{divisions:d,..Default::default()});
            // The emitter can add indentation between elements on each pass.
            // Compare all non-layout bytes and the unclaimed prefix exactly.
            let tokens=|xml:&str|xml.split_whitespace().collect::<String>();
            assert_eq!(tokens(&stable),tokens(&after));
            assert!(stable.contains(&note("D",d/2,"eighth","")));
            let (foreign,_)=planned_marks(&body.replace(&pair,&pair.replace("<voice>1","<voice>2")),d);
            assert!(foreign.contains(&prefix));
        }
    }

    #[test]
    fn metric_edge_hooks_follow_the_written_depth_before_capture() {
        for unit in [3, 12, 24] {
            for step in ["C", "F", "A"] {
                let a = note(step, unit, "16th", "");
                let b = note("D", 2 * unit, "eighth", "");
                for prefix in [String::new(), rest(4 * unit, "quarter")] {
                    for (body, i, mark) in [
                        (format!("{prefix}{a}{b}"), 0, "forward hook"),
                        (format!("{prefix}{b}{a}"), 1, "backward hook"),
                    ] {
                        let (xml, edits) = planned_marks(&body, 4 * unit);
                        assert_eq!(edits, [(i, 2, mark.into())]);
                        assert!(xml.contains(&format!(r#"<beam number="2">{mark}</beam>"#)));
                    }
                }
            }
        }
    }

    #[test]
    fn secondary_edge_never_creates_a_primary_bridge() {
        let a = note("A", 24, "16th", "");
        let b = note("B", 48, "eighth", "");
        let skip = "<forward><duration>24</duration></forward>";
        for body in [
            format!("{a}{skip}{b}"),
            format!("{a}{}{b}", rest(72, "quarter")),
            format!("{a}"),
        ] {
            assert!(planned_marks(&body, 96).1.is_empty());
        }
        let (xml, edits) = planned_marks(&format!("{b}{}{a}", rest(24, "16th")), 96);
        assert!(xml.contains(r#"<beam number="1">end</beam>"#));
        assert_eq!(edits, [(1, 2, "backward hook".into())]);
    }

    #[test]
    fn secondary_runs_and_two_independent_copies_stay_separate() {
        let a = note("A", 24, "16th", "");
        let b = note("B", 48, "eighth", "");
        let (_, run) = planned_marks(&format!("{a}{a}{b}"), 96);
        assert_eq!(run, [(0, 2, "begin".into()), (1, 2, "end".into())]);
        let (_, copies) = planned_marks(&format!("{a}{b}{a}{a}{b}{a}"), 96);
        let half = [
            (0, 2, "forward hook".into()),
            (2, 2, "backward hook".into()),
        ];
        assert_eq!(copies, [half.clone(), half].concat());
    }

    #[test]
    fn accepted_subrun_clears_stale_prefix_inside_the_same_decided_beat_group() {
        let stale_prefix = note(
            "B",
            24,
            "16th",
            r#"<beam number="1">begin</beam><beam number="2">begin</beam>"#,
        );
        let old_middle = note(
            "F",
            24,
            "16th",
            r#"<beam number="1">continue</beam><beam number="2">continue</beam>"#,
        );
        let old_end = note(
            "G",
            24,
            "16th",
            r#"<beam number="1">end</beam><beam number="2">end</beam>"#,
        );
        let measure = format!(
            "<measure number=\"\
17\"><attributes><divisions>96</divisions></attributes><forward><duration>192</duration></forward>{stale_prefix}{}{old_middle}{old_end}</measure>",
            rest(24, "16th"),
        );

        let (after, stats) = patch_beat_scoped_beaming_in_measure(&measure, BeatScopedMetric { divisions: 96, ..Default::default() });
        assert_eq!(stats.groups, 1);

        let prefix_start = after.find("<step>B</step>").expect("prefix");
        let prefix_end = after[prefix_start..]
            .find("</note>")
            .map(|relative| prefix_start + relative + "</note>".len())
            .expect("prefix end");
        let prefix_note = &after[prefix_start..prefix_end];
        assert!(!prefix_note.contains("<beam"));

        let middle_start = after.find("<step>F</step>").expect("middle");
        let middle_end = after[middle_start..]
            .find("</note>")
            .map(|relative| middle_start + relative + "</note>".len())
            .expect("middle end");
        let middle_note = &after[middle_start..middle_end];
        assert!(middle_note.contains(r#"<beam number="1">begin</beam>"#));
        assert!(middle_note.contains(r#"<beam number="2">begin</beam>"#));

        let end_start = after.find("<step>G</step>").expect("end");
        let end_end = after[end_start..]
            .find("</note>")
            .map(|relative| end_start + relative + "</note>".len())
            .expect("end note end");
        let end_note = &after[end_start..end_end];
        assert!(end_note.contains(r#"<beam number="1">end</beam>"#));
        assert!(end_note.contains(r#"<beam number="2">end</beam>"#));
    }

    #[test]
    fn metric_beam_stops_at_a_same_staff_clef_change() {
        let notes = [
            note("C", 24, "16th", ""),
            note("D", 24, "16th", ""),
            note("E", 24, "16th", ""),
        ];
        let initial = r#"<attributes><clef number="1"><sign>G</sign><line>2</line></clef></attributes>"#;
        for label in ["synthetic-a", "synthetic-b"] {
            for (staff, sign, line, expected) in [
                (1, "F", 4, vec![Some("begin"), Some("end"), None]),
                (2, "F", 4, vec![Some("begin"), Some("continue"), Some("end")]),
                (1, "G", 2, vec![Some("begin"), Some("continue"), Some("end")]),
            ] {
                let measure = format!(
                    r#"<measure number="{label}">{initial}{}{}<attributes><clef number="{staff}"><sign>{sign}</sign><line>{line}</line></clef></attributes>{}</measure>"#,
                    notes[0], notes[1], notes[2],
                );
                let (after, _) = patch_beat_scoped_beaming_in_measure(&measure, BeatScopedMetric { divisions: 96, ..Default::default() });
                let document = roxmltree::Document::parse(&after).unwrap();
                let actual: Vec<_> = document.root_element().children()
                    .filter(|node| node.has_tag_name("note"))
                    .map(|node| node.children()
                        .find(|beam| beam.has_tag_name("beam") && beam.attribute("number") == Some("1"))
                        .and_then(|beam| beam.text()))
                    .collect();
                assert_eq!(actual, expected);
            }
        }
    }

    #[test]
    fn stable_beam_plan_emits_the_canonical_members_as_copies() {
        let mut measure = String::from("<measure><attributes><divisions>96</divisions></attributes>");
        for step in ["D","F","E","G"] { measure.push_str(&note(step,24,"16th","")); }
        measure.push_str("</measure>");
        let metric = BeatScopedMetric { divisions: 96, ..Default::default() };
        let (first, first_run) = patch_beat_scoped_beaming_in_measure(&measure, metric);
        assert!(first_run.groups > 0);
        let (second, second_run) = patch_beat_scoped_beaming_in_measure(&first, metric);
        assert_ne!(first, second, "the historical emitter also produces inter-element layout");
        assert_eq!(second_run.actual_note_map.0,second_run.actual_note_map.1);
        for (from,to) in &second_run.actual_note_map.1 {
            assert_eq!(copy_pitched_note_with_layout(&first[from.clone()],&second[to.clone()]).as_deref(),
                Some(&second[to.clone()]));
        }
    }

    #[test]
    fn beat_without_a_positive_run_keeps_foreign_beam_bytes_untouched() {
        let foreign = note(
            "E",
            24,
            "16th",
            r#"<beam number="1">forward hook</beam><beam number="2">forward hook</beam>"#,
        );
        let measure = format!(
            "<measure number=\"\
1\"><attributes><divisions>96</divisions></attributes>{foreign}<forward><duration>72</duration></forward></measure>"
        );
        let (after, stats) = patch_beat_scoped_beaming_in_measure(&measure, BeatScopedMetric { divisions: 96, ..Default::default() });
        assert_eq!(stats.groups, 0);
        assert_eq!(after, measure);
    }
}

fn enforce_beat_scoped_rest_completion_in_xml(xml: &mut String) -> BeatScopedRestPatchStats {
    let spans = partial_beat_measure_spans(xml);
    if spans.is_empty() {
        return BeatScopedRestPatchStats { actual_note_map: beat_scoped_unchanged_note_map(xml, 0, 0), ..Default::default() };
    }
    let mut out = String::with_capacity(xml.len() + 2048);
    let mut last = 0_usize;
    let mut metric = BeatScopedMetric::default();
    let mut total = BeatScopedRestPatchStats::default();
    for span in spans {
        total.actual_note_map.extend(beat_scoped_unchanged_note_map(&xml[last..span.start], last, out.len()));
        out.push_str(&xml[last..span.start]);
        let measure_text = &xml[span.start..span.end];
        metric.update(measure_text);
        let (patched, mut stats) = patch_beat_scoped_rest_completion_in_measure(
            measure_text,
            metric,
        );
        if stats.rest_notes_inserted > 0
            || stats.rests_rewritten > 0
            || stats.rest_only_aux_rests_hidden > 0
        {
            total.affected_measures += 1;
        }
        total.rest_notes_inserted += stats.rest_notes_inserted;
        total.rests_rewritten += stats.rests_rewritten;
        total.rest_only_aux_rests_hidden += stats.rest_only_aux_rests_hidden;
        stats.actual_note_map.lift(span.start, out.len());
        total.actual_note_map.extend(stats.actual_note_map);
        out.push_str(&patched);
        last = span.end;
    }
    total.actual_note_map.extend(beat_scoped_unchanged_note_map(&xml[last..], last, out.len()));
    out.push_str(&xml[last..]);
    *xml = out;
    total
}

fn patch_beat_scoped_rest_completion_in_measure(
    measure_text: &str,
    metric: BeatScopedMetric,
) -> (String, BeatScopedRestPatchStats) {
    let raw_notes = partial_beat_raw_notes(measure_text);
    if raw_notes.is_empty() {
        return (measure_text.to_string(), BeatScopedRestPatchStats { actual_note_map:ActualBeamNoteMap::unchanged(&raw_notes), ..Default::default() });
    }
    let note_infos = partial_beat_note_infos(measure_text, &raw_notes);
    let beat_unit = metric.pulse();
    let measure_duration = metric.measure_duration(measure_text);
    let mut stats = BeatScopedRestPatchStats { actual_note_map: ActualBeamNoteMap::unchanged(&raw_notes), ..Default::default() };
    let mut replacements: BTreeMap<usize, String> = BTreeMap::new();
    let mut inserts_before: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    let mut inserted_rest_staffs: BTreeSet<String> = BTreeSet::new();
    let mut retained_replacements = BTreeSet::new();

    let (rest_completion_plans, cross_staff_suppressed_completion_staffs) =
        plan_visible_voice_rest_completion_gaps(&note_infos, measure_duration);
    add_visible_voice_rest_completion(
        &rest_completion_plans,
        measure_duration,
        beat_unit,
        &mut inserts_before,
        &mut inserted_rest_staffs,
        &mut stats,
    );

    for info in &note_infos {
        if !info.is_rest || info.is_hidden || info.is_chord || info.duration <= 0 {
            continue;
        }
        let Some(durations) = plan_exact_metric_visible_rest_durations(
            info.start,
            info.duration,
            measure_duration,
            beat_unit,
        ) else {
            continue;
        };
        if durations.len() == 1 && durations[0] == info.duration {
            continue;
        }
        replacements.insert(
            info.index,
            durations
                .into_iter()
                .map(|duration| {
                    beat_scoped_visible_rest_note(duration, &info.staff, &info.voice)
                })
                .collect::<Vec<_>>()
                .join(""),
        );
        stats.rests_rewritten += 1;
    }

    let visible_pitched_staffs = note_infos
        .iter()
        .filter(|info| !info.is_hidden && !info.is_rest && !info.is_chord)
        .map(|info| info.staff.clone())
        .collect::<BTreeSet<_>>();
    let visible_pitched_by_voice = note_infos
        .iter()
        .filter(|info| !info.is_hidden && !info.is_rest && !info.is_chord)
        .map(|info| (info.staff.clone(), info.voice.clone()))
        .collect::<BTreeSet<_>>();
    for info in &note_infos {
        if !info.is_rest || info.is_hidden || info.is_chord || info.duration <= 0 {
            continue;
        }
        if (inserted_rest_staffs.contains(&info.staff)
            || cross_staff_suppressed_completion_staffs.contains(&info.staff))
            && visible_pitched_staffs.contains(&info.staff)
            && !visible_pitched_by_voice.contains(&(info.staff.clone(), info.voice.clone()))
            && !replacements.contains_key(&info.index)
        {
            replacements.insert(
                info.index,
                beat_scoped_mark_note_hidden(&raw_note_text(&raw_notes, info.index)).0,
            );
            // Preserve this candidate's original physical rest and footprint.
            // The legacy elision owner now returns the same bytes, so no rest
            // was hidden and the hidden-rest counter must stay unchanged.
            retained_replacements.insert(info.index);
        }
    }
    if replacements.is_empty() && inserts_before.is_empty() {
        return (measure_text.to_string(), stats);
    }

    let mut assembled_map=ActualBeamNoteMap::default();
    let mut rebuilt = String::with_capacity(
        measure_text.len() + stats.rest_notes_inserted * 160,
    );
    let mut last = 0_usize;
    for note in &raw_notes {
        rebuilt.push_str(&measure_text[last..note.start]);
        if let Some(inserts) = inserts_before.get(&note.start) {
            for insert in inserts {
                rebuilt.push_str(insert);
            }
        }
        let emitted_start=rebuilt.len();
        if let Some(replacement) = replacements.get(&note.start) {
            rebuilt.push_str(replacement);
            if retained_replacements.contains(&note.start) {
                assembled_map.0.push((note.start..note.end, emitted_start..rebuilt.len()));
            }
        } else {
            rebuilt.push_str(&note.text);
            assembled_map.copied(note.start..note.end, emitted_start..rebuilt.len());
        }
        last = note.end;
    }
    rebuilt.push_str(&measure_text[last..]);

    // Rest-Completion kann die reale Cursorposition spaeterer Pausen verschieben.
    // Diese zweite Lesung besitzt keinerlei Gap-, Beam- oder Silence-Entscheidungsrecht:
    // sie normalisiert ausschliesslich bereits materialisierte sichtbare Restdauern
    // ueber denselben zentralen MetricRestNotation-Owner.
    let (normalized, rewritten_after_materialization, normalized_map) =
        normalize_metric_visible_rests_with_actual_carry(
            &rebuilt,
            measure_duration,
            beat_unit,
        );

    // Rest completion owns visible silence only. It must not move pitched events
    // or turn a metrically green MusicXML cursor into an overflowing lane. The
    // checks are read-only postconditions on this existing owner; failure keeps
    // the pre-owner measure unchanged instead of delegating to a later repair.
    let pitched_timeline_stable = beat_scoped_rest_completion_pitched_timeline(measure_text)
        == beat_scoped_rest_completion_pitched_timeline(&normalized);
    let before_cursor =
        beat_scoped_rest_completion_cursor_state(measure_text, measure_duration);
    let after_cursor =
        beat_scoped_rest_completion_cursor_state(&normalized, measure_duration);
    if !pitched_timeline_stable
        || (before_cursor.is_green(measure_duration)
            && !after_cursor.is_green(measure_duration))
    {
        return (measure_text.to_string(), BeatScopedRestPatchStats { actual_note_map:ActualBeamNoteMap::unchanged(&raw_notes), ..Default::default() });
    }

    stats.actual_note_map=assembled_map.then(&normalized_map);
    stats.rests_rewritten += rewritten_after_materialization;
    (normalized, stats)
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct BeatScopedRestCompletionCursorState {
    cursor_min: i64,
    cursor_max: i64,
    cursor_final: i64,
    partial_backup_count: usize,
    overflow_events: usize,
    post_expected_events: usize,
}

impl BeatScopedRestCompletionCursorState {
    fn is_green(self, expected_duration: i64) -> bool {
        self.cursor_min >= 0
            && self.cursor_max <= expected_duration
            && self.cursor_final == expected_duration
            && self.partial_backup_count == 0
            && self.overflow_events == 0
            && self.post_expected_events == 0
    }
}

type BeatScopedRestCompletionPitchedKey = (
    i64,
    i64,
    String,
    String,
    bool,
    bool,
    String,
    String,
    String,
);

fn beat_scoped_rest_completion_pitched_timeline(
    measure_text: &str,
) -> Vec<BeatScopedRestCompletionPitchedKey> {
    let raw_notes = partial_beat_raw_notes(measure_text);
    let note_infos = partial_beat_note_infos(measure_text, &raw_notes);
    let mut pitched = note_infos
        .iter()
        .zip(raw_notes.iter())
        .filter_map(|(info, raw)| {
            if info.is_rest || !raw.text.contains("<pitch") {
                return None;
            }
            Some((
                info.start,
                info.duration,
                info.staff.clone(),
                info.voice.clone(),
                info.is_chord,
                info.is_hidden,
                partial_beat_first_text(&raw.text, "step").unwrap_or_default(),
                partial_beat_first_text(&raw.text, "alter").unwrap_or_default(),
                partial_beat_first_text(&raw.text, "octave").unwrap_or_default(),
            ))
        })
        .collect::<Vec<_>>();
    pitched.sort();
    pitched
}

fn beat_scoped_rest_completion_cursor_state(
    measure_text: &str,
    expected_duration: i64,
) -> BeatScopedRestCompletionCursorState {
    let mut state = BeatScopedRestCompletionCursorState::default();
    let mut cursor = 0_i64;
    let mut scan = 0_usize;
    while scan < measure_text.len() {
        let next_note = measure_text[scan..].find("<note").map(|p| scan + p);
        let next_backup = measure_text[scan..].find("<backup").map(|p| scan + p);
        let next_forward = measure_text[scan..].find("<forward").map(|p| scan + p);
        let Some((pos, kind)) = [
            next_note.map(|p| (p, "note")),
            next_backup.map(|p| (p, "backup")),
            next_forward.map(|p| (p, "forward")),
        ]
        .into_iter()
        .flatten()
        .min_by_key(|(p, _)| *p)
        else {
            break;
        };
        match kind {
            "note" => {
                let Some(close_rel) = measure_text[pos..].find("</note>") else {
                    break;
                };
                let end = pos + close_rel + "</note>".len();
                let block = &measure_text[pos..end];
                let duration = partial_beat_first_i64(block, "duration")
                    .unwrap_or(0)
                    .max(0);
                if !block.contains("<chord") {
                    let before = cursor;
                    let after = cursor.saturating_add(duration);
                    if after > expected_duration || before >= expected_duration {
                        if after > expected_duration {
                            state.overflow_events = state.overflow_events.saturating_add(1);
                        }
                        state.post_expected_events = state.post_expected_events.saturating_add(1);
                    }
                    cursor = after;
                    state.cursor_min = state.cursor_min.min(cursor);
                    state.cursor_max = state.cursor_max.max(cursor);
                } else if cursor > expected_duration {
                    state.post_expected_events = state.post_expected_events.saturating_add(1);
                }
                scan = end;
            }
            "backup" => {
                let Some(close_rel) = measure_text[pos..].find("</backup>") else {
                    break;
                };
                let end = pos + close_rel + "</backup>".len();
                let duration = partial_beat_first_i64(&measure_text[pos..end], "duration")
                    .unwrap_or(0)
                    .max(0);
                cursor = cursor.saturating_sub(duration);
                if cursor != 0 {
                    state.partial_backup_count = state.partial_backup_count.saturating_add(1);
                }
                state.cursor_min = state.cursor_min.min(cursor);
                state.cursor_max = state.cursor_max.max(cursor);
                scan = end;
            }
            "forward" => {
                let Some(close_rel) = measure_text[pos..].find("</forward>") else {
                    break;
                };
                let end = pos + close_rel + "</forward>".len();
                let duration = partial_beat_first_i64(&measure_text[pos..end], "duration")
                    .unwrap_or(0)
                    .max(0);
                let before = cursor;
                let after = cursor.saturating_add(duration);
                if after > expected_duration || before >= expected_duration {
                    if after > expected_duration {
                        state.overflow_events = state.overflow_events.saturating_add(1);
                    }
                    state.post_expected_events = state.post_expected_events.saturating_add(1);
                }
                cursor = after;
                state.cursor_min = state.cursor_min.min(cursor);
                state.cursor_max = state.cursor_max.max(cursor);
                scan = end;
            }
            _ => break,
        }
    }
    state.cursor_final = cursor;
    state
}

fn beat_scoped_plain_visible_rest(block: &str) -> bool {
    block.contains("<rest")
        && !block.contains("<chord")
        && !block.contains("print-object=\"no\"")
        && !block.contains("print-object='no'")
        && !block.contains("print-spacing=\"no\"")
        && !block.contains("print-spacing='no'")
        && !block.contains("<pitch")
        && !block.contains("<beam")
        && !block.contains("<tie")
        && !block.contains("<notations")
        && !block.contains("<stem")
        && !block.contains("default-x=")
        && !block.contains("default-y=")
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BeatScopedOpenRestRun {
    start: usize,
    last_end: usize,
    cursor_start: i64,
    staff: String,
    voice: String,
    count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BeatScopedCrossingRestSuffix {
    run_start: usize,
    last_rest_end: usize,
    backup_end: usize,
    rest_start: i64,
    old_lane_end: i64,
    staff: String,
    voice: String,
    rewritten_rests: usize,
}

fn beat_scoped_rest_completion_crossing_rest_suffix(
    measure_text: &str,
    expected_duration: i64,
) -> Option<BeatScopedCrossingRestSuffix> {
    let mut cursor = 0_i64;
    let mut scan = 0_usize;
    let mut rest_run: Option<BeatScopedOpenRestRun> = None;
    while scan < measure_text.len() {
        let next_note = measure_text[scan..].find("<note").map(|p| scan + p);
        let next_backup = measure_text[scan..].find("<backup").map(|p| scan + p);
        let next_forward = measure_text[scan..].find("<forward").map(|p| scan + p);
        let Some((pos, kind)) = [
            next_note.map(|p| (p, "note")),
            next_backup.map(|p| (p, "backup")),
            next_forward.map(|p| (p, "forward")),
        ]
        .into_iter()
        .flatten()
        .min_by_key(|(p, _)| *p)
        else {
            break;
        };
        match kind {
            "note" => {
                let Some(close_rel) = measure_text[pos..].find("</note>") else {
                    break;
                };
                let end = pos + close_rel + "</note>".len();
                let block = &measure_text[pos..end];
                let duration = partial_beat_first_i64(block, "duration")
                    .unwrap_or(0)
                    .max(0);
                let before = cursor;
                if !block.contains("<chord") {
                    cursor = cursor.saturating_add(duration);
                }
                if duration > 0 && beat_scoped_plain_visible_rest(block) {
                    let staff = partial_beat_first_text(block, "staff")
                        .unwrap_or_else(|| "1".to_string());
                    let voice = partial_beat_first_text(block, "voice")
                        .unwrap_or_else(|| "1".to_string());
                    rest_run = match rest_run.take() {
                        Some(mut run)
                            if run.staff == staff
                                && run.voice == voice
                                && run.last_end <= pos
                                && measure_text[run.last_end..pos].trim().is_empty() =>
                        {
                            run.last_end = end;
                            run.count = run.count.saturating_add(1);
                            Some(run)
                        }
                        _ => Some(BeatScopedOpenRestRun {
                            start: pos,
                            last_end: end,
                            cursor_start: before,
                            staff,
                            voice,
                            count: 1,
                        }),
                    };
                } else {
                    rest_run = None;
                }
                scan = end;
            }
            "backup" => {
                let Some(close_rel) = measure_text[pos..].find("</backup>") else {
                    break;
                };
                let end = pos + close_rel + "</backup>".len();
                let duration = partial_beat_first_i64(&measure_text[pos..end], "duration")
                    .unwrap_or(0)
                    .max(0);
                if duration == expected_duration
                    && cursor > expected_duration
                    && let Some(run) = rest_run.take()
                    && run.cursor_start >= 0
                    && run.cursor_start < expected_duration
                    && run.start < run.last_end
                    && run.last_end <= pos
                    && measure_text[run.last_end..pos].trim().is_empty()
                {
                    return Some(BeatScopedCrossingRestSuffix {
                        run_start: run.start,
                        last_rest_end: run.last_end,
                        backup_end: end,
                        rest_start: run.cursor_start,
                        old_lane_end: cursor,
                        staff: run.staff,
                        voice: run.voice,
                        rewritten_rests: run.count,
                    });
                }
                cursor = cursor.saturating_sub(duration);
                rest_run = None;
                scan = end;
            }
            "forward" => {
                let Some(close_rel) = measure_text[pos..].find("</forward>") else {
                    break;
                };
                let end = pos + close_rel + "</forward>".len();
                let duration = partial_beat_first_i64(&measure_text[pos..end], "duration")
                    .unwrap_or(0)
                    .max(0);
                cursor = cursor.saturating_add(duration);
                rest_run = None;
                scan = end;
            }
            _ => break,
        }
    }
    None
}

fn close_beat_scoped_rest_completion_crossing_rest_suffix(
    measure_text: &str,
    expected_duration: i64,
    beat_unit: i64,
) -> Option<(String, usize)> {
    let suffix =
        beat_scoped_rest_completion_crossing_rest_suffix(measure_text, expected_duration)?;
    let overflow = suffix.old_lane_end.checked_sub(expected_duration)?;
    let retained_duration = expected_duration.checked_sub(suffix.rest_start)?;
    if overflow <= 0 || retained_duration <= 0 {
        return None;
    }
    let parts = plan_exact_metric_visible_rest_durations(
        suffix.rest_start,
        retained_duration,
        expected_duration,
        beat_unit,
    )?;
    if parts.is_empty() || parts.iter().copied().sum::<i64>() != retained_duration {
        return None;
    }
    let rest_replacement = parts
        .into_iter()
        .map(|duration| {
            beat_scoped_visible_rest_note(duration, &suffix.staff, &suffix.voice)
        })
        .collect::<Vec<_>>()
        .join("");
    let mut candidate = String::with_capacity(measure_text.len() + 128);
    candidate.push_str(&measure_text[..suffix.run_start]);
    candidate.push_str(&rest_replacement);
    candidate.push_str(&measure_text[suffix.last_rest_end..suffix.backup_end]);
    candidate.push_str(&format!(
        "\n        <forward>\n          <duration>{overflow}</duration>\n        </forward>"
    ));
    candidate.push_str(&measure_text[suffix.backup_end..]);

    if beat_scoped_rest_completion_pitched_timeline(measure_text)
        != beat_scoped_rest_completion_pitched_timeline(&candidate)
    {
        return None;
    }
    if !beat_scoped_rest_completion_cursor_state(&candidate, expected_duration)
        .is_green(expected_duration)
    {
        return None;
    }
    if beat_scoped_rest_completion_crossing_rest_suffix(&candidate, expected_duration).is_some() {
        return None;
    }
    Some((candidate, suffix.rewritten_rests))
}


fn close_beat_scoped_rest_completion_crossing_rests_in_xml(
    xml: &str,
) -> ((String, usize), Option<BlockTransformationReceipt>) {
    
    
    let output = {
    let mut out = String::with_capacity(xml.len() + 256);
    let mut scan = 0_usize;
    let mut metric = BeatScopedMetric::default();
    let mut closed_measures = 0_usize;

    while let Some((start, end, _)) = find_next_measure_bounds(xml, scan) {
        out.push_str(&xml[scan..start]);
        let measure_xml = &xml[start..end];
        metric.update(measure_xml);
        let expected_duration = metric.measure_duration(measure_xml);
        let beat_unit = metric.pulse();
        if let Some((closed, _rewritten_rests)) =
            close_beat_scoped_rest_completion_crossing_rest_suffix(
                measure_xml,
                expected_duration,
                beat_unit,
            )
        {
            out.push_str(&closed);
            closed_measures = closed_measures.saturating_add(1);
        } else {
            out.push_str(measure_xml);
        }
        scan = end;
    }
    out.push_str(&xml[scan..]);
    (out, closed_measures)
};
    
    let receipt = Some(output.0.as_str()).filter(|post| *post != xml).map(|post| crate::master_state_identity::BlockTransformationReceipt::mint_block_receipt(RenderRow54BlockMint { _private: () }, xml, post, Some((0, xml.len()))).expect("frozen owner changed bytes without receipt"));
    (output, receipt)
}

fn normalize_metric_visible_rests_with_actual_carry(
    measure_text: &str,
    measure_duration: i64,
    beat_unit: i64,
) -> (String, usize, ActualBeamNoteMap) {
    let raw_notes = partial_beat_raw_notes(measure_text);
    if raw_notes.is_empty() {
        return (measure_text.to_string(), 0, ActualBeamNoteMap::unchanged(&raw_notes));
    }
    let note_infos = partial_beat_note_infos(measure_text, &raw_notes);
    let mut replacements: BTreeMap<usize, String> = BTreeMap::new();
    let mut rewritten = 0_usize;
    for info in &note_infos {
        if !info.is_rest || info.is_hidden || info.is_chord || info.duration <= 0 {
            continue;
        }
        let Some(durations) = plan_exact_metric_visible_rest_durations(
            info.start,
            info.duration,
            measure_duration,
            beat_unit,
        ) else {
            continue;
        };
        if durations.len() == 1 && durations[0] == info.duration {
            continue;
        }
        let replacement = durations
            .into_iter()
            .map(|duration| {
                beat_scoped_visible_rest_note(duration, &info.staff, &info.voice)
            })
            .collect::<Vec<_>>()
            .join("");
        replacements.insert(info.index, replacement);
        rewritten += 1;
    }
    if replacements.is_empty() {
        return (measure_text.to_string(), 0, ActualBeamNoteMap::unchanged(&raw_notes));
    }
    let mut actual_note_map=ActualBeamNoteMap::default();
    let mut rebuilt = String::with_capacity(measure_text.len() + rewritten * 160);
    let mut last = 0_usize;
    for note in &raw_notes {
        rebuilt.push_str(&measure_text[last..note.start]);
        let emitted_start=rebuilt.len();
        if let Some(replacement) = replacements.get(&note.start) {
            rebuilt.push_str(replacement);
        } else {
            rebuilt.push_str(&note.text);
            actual_note_map.copied(note.start..note.end, emitted_start..rebuilt.len());
        }
        last = note.end;
    }
    rebuilt.push_str(&measure_text[last..]);
    (rebuilt, rewritten, actual_note_map)
}

fn add_visible_voice_rest_completion(
    plans: &[BeatScopedRestCompletionGapPlan],
    measure_duration: i64,
    beat_unit: i64,
    inserts_before: &mut BTreeMap<usize, Vec<String>>,
    inserted_rest_staffs: &mut BTreeSet<String>,
    stats: &mut BeatScopedRestPatchStats,
) {
    for plan in plans {
        let Some(durations) = plan_exact_metric_visible_rest_durations(
            plan.gap_start,
            plan.gap_end - plan.gap_start,
            measure_duration,
            beat_unit,
        ) else {
            continue;
        };
        let mut created = Vec::new();
        for duration in durations {
            created.push(beat_scoped_visible_rest_note(
                duration,
                &plan.staff,
                &plan.voice,
            ));
            stats.rest_notes_inserted += 1;
        }
        if !created.is_empty() {
            inserts_before
                .entry(plan.insert_before)
                .or_default()
                .extend(created);
            inserted_rest_staffs.insert(plan.staff.clone());
        }
    }
}
fn beat_scoped_visible_rest_note(duration: i64, staff: &str, voice: &str) -> String {
    let (note_type, dots) = beat_scoped_rest_type_and_dots(duration);
    let dots_text = (0..dots).map(|_| "        <dot/>\n").collect::<String>();
    format!(
        "      <note>\n        <rest/>\n        <duration>{}</duration>\n        <voice>{}</voice>\n        <type>{}</type>\n{}        <staff>{}</staff>\n      </note>\n",
        duration.max(1),
        voice,
        note_type,
        dots_text,
        staff
    )
}
fn beat_scoped_rest_type_and_dots(duration: i64) -> (&'static str, usize) {
    match duration {
        384 => ("whole", 0),
        288 => ("half", 1),
        192 => ("half", 0),
        144 => ("quarter", 1),
        96 => ("quarter", 0),
        72 => ("eighth", 1),
        48 => ("eighth", 0),
        36 => ("16th", 1),
        24 => ("16th", 0),
        18 => ("32nd", 1),
        12 => ("32nd", 0),
        _ if duration >= 192 => ("half", 0),
        _ if duration >= 96 => ("quarter", 0),
        _ if duration >= 48 => ("eighth", 0),
        _ if duration >= 24 => ("16th", 0),
        _ => ("32nd", 0),
    }
}
fn beat_scoped_mark_note_hidden(note_text: &str) -> (String, Option<BlockTransformationReceipt>) {
    
    
    // A cross-staff gap refusal and an auxiliary XML label are not a bound
    // proof that this existing visible rest interval is dispensable. Keep the
    // actual physical carrier; do not reveal any already hidden carrier.
    // Retain the original receipt comparison and mint surface below. An exact
    // no-op returns no receipt and grants no new authority.
    let output = note_text.to_string();

    let receipt = Some(output.as_str()).filter(|post| *post != note_text).map(|post| crate::master_state_identity::BlockTransformationReceipt::mint_block_receipt(RenderRow19BlockMint { _private: () }, note_text, post, Some((0, note_text.len()))).expect("frozen owner changed bytes without receipt"));
    (output, receipt)
}
fn patch_partial_beat_post_rest_beams_in_measure(measure_text: &str, divisions: i64) -> (String, PartialBeatPostRestBeamPatchStats) {
    let raw_notes = partial_beat_raw_notes(measure_text);
    if raw_notes.is_empty() {
        return (measure_text.to_string(), PartialBeatPostRestBeamPatchStats::default());
    }
    let note_infos = partial_beat_note_infos(measure_text, &raw_notes);
    let beat_unit = divisions.max(1);
    let mut groups: BTreeMap<(String, String, i64), Vec<usize>> = BTreeMap::new();
    for info in &note_infos {
        if partial_beat_is_beam_candidate(info) {
            groups
                .entry((info.staff.clone(), info.voice.clone(), info.start.div_euclid(beat_unit)))
                .or_default()
                .push(info.index);
        }
    }
    let mut states_by_note: BTreeMap<usize, Vec<(usize, &'static str)>> = BTreeMap::new();
    let mut stats = PartialBeatPostRestBeamPatchStats::default();
    for (_key, mut indices) in groups {
        indices.sort_by_key(|idx| {
            note_infos
                .iter()
                .find(|info| info.index == *idx)
                .map_or((0, *idx), |info| (info.start, info.index))
        });
        let group = indices
            .iter()
            .filter_map(|idx| note_infos.iter().find(|info| info.index == *idx))
            .collect::<Vec<_>>();
        if !partial_beat_group_needs_post_rest_beam(&note_infos, &group, beat_unit) {
            continue;
        }
        if group.iter().all(|info| info.existing_beams > 0) {
            continue;
        }
        let Some(beam_tags_added) =
            partial_beat_extend_states_from_plan(&group, &mut states_by_note)
        else {
            continue;
        };
        stats.groups += 1;
        stats.notes += group.len();
        stats.beam_tags_added += beam_tags_added;
    }
    if states_by_note.is_empty() {
        return (measure_text.to_string(), stats);
    }
    let mut rebuilt = String::with_capacity(measure_text.len() + stats.beam_tags_added * 40);
    let mut last = 0_usize;
    for note in &raw_notes {
        rebuilt.push_str(&measure_text[last..note.start]);
        if let Some(states) = states_by_note.get(&note.start) {
            let cleaned = partial_beat_strip_beam_tags(&note.text);
            let replacement = partial_beat_insert_beam_tags(&cleaned, states);
            stats.representation_edits.push((note.start..note.end, replacement.clone()));
            rebuilt.push_str(&replacement);
        } else {
            rebuilt.push_str(&note.text);
        }
        last = note.end;
    }
    rebuilt.push_str(&measure_text[last..]);
    (rebuilt, stats)
}
// v0.10.1278: Behind-Bars authority is structural and scorewide.
// No measure role or external-feedback locator is permitted in productive beaming.

#[derive(Debug, Default)]
struct MetricRestContinuationAudit {
    source_label: String,
    output_path: String,
    attempted: bool,
    written: bool,
    target_measure: String,
    target_staff: String,
    target_voice: String,
    target_rows: usize,
    written_rows: usize,
    beam_level1_rows: usize,
    beam_level2_rows: usize,
    variant_b_blocked: bool,
    write_footprint_outside_decision_scope_rows: usize,
    write_footprint_within_decision_scope: bool,
    parse_after_ok: bool,
    backup_forward_after_ok: bool,
    raw_cursor_after_ok: bool,
    sounding_stable: bool,
    verdict: String,
    done_fragment: String,
    pipeline_line: String,
    frozen_voice_split_groups: usize,
    // r1485: withheld split groups whose rewrite would not change any owned beam
    // state; reported separately so `split_groups` counts only real withholdings.
    frozen_voice_unchanged_split_groups: usize,
    frozen_voice_unbound_groups: usize,
}
fn realize_metric_rest_continuation( xml: &str, source_label: &str, output_path: &std::path::Path, voice_guard: &structural_write_authority::CanonicalFinalChordStructuralPlan, ) -> ((String, MetricRestContinuationAudit), Option<PreservingTransformationReceipt>, Option<structural_write_authority::RestBridgeExtensionOccurrenceEvidence>) {
    let mut edits = Vec::new();
    let mut authored_groups = Vec::<Vec<(usize,usize)>>::new();
    // r1484: parallel to authored_groups; true marks a group split in the sealed
    // plan that is written only provisionally, with its own bound evidence.
    let mut provisional_flags = Vec::<bool>::new();
    let withdrawal = voice_guard.rest_bridge_withdrawal_rows(xml).expect("authentic exact bridge withdrawal input");
    let finish = |post: String, audit: MetricRestContinuationAudit, groups: &[Vec<(usize,usize)>], flags: &[bool], edits: Vec<(std::ops::Range<usize>, String)>| {
        let receipt = (post != xml).then(|| realize_metric_rest_bridge_receipt(xml, &post, edits));
        let (evidence, bound) = if let (None, Some(receipt)) = (withdrawal.as_ref(), receipt.as_ref()) {
            voice_guard.capture_rest_bridge_extension_output_offered(xml, &post, groups, flags, receipt)
                .expect("Rest bridge extension binding to the actual metric operation")
        } else {
            (None, BTreeSet::new())
        };
        let offered = flags.iter().enumerate().filter(|(_, provisional)| **provisional)
            .map(|(index, _)| index).collect::<std::collections::BTreeSet<_>>();
        if !offered.is_subset(&bound) {
            // Provisional groups without complete evidence are never written:
            // discard this pass and repeat with only the evidenced ones offered.
            let mut chain = crate::master_state_identity::RenderTransitionReceipts::new();
            chain.push_preserving(receipt, &post);
            chain.discard_unadopted(crate::master_state_identity::RenderDiscardReason::LosingCandidate);
            let kept = offered.intersection(&bound).map(|index| groups[*index].clone()).collect();
            return realize_metric_rest_continuation(
                xml, &audit.source_label, output_path, &voice_guard.with_bound_provisional_bridges(kept));
        }
        if withdrawal.is_none() && !voice_guard.bridge_is_post_projection() {
            observe_metric_rest_continuation(xml, voice_guard);
        }
        eprintln!("BridgeFrozenVoiceCompatibility: file={}; split_groups={}; unchanged_split_groups={}; unbound_groups={}; provisional_bound={}; phase=proposal_evaluated_not_adoption_evidence", audit.output_path, audit.frozen_voice_split_groups, audit.frozen_voice_unchanged_split_groups, audit.frozen_voice_unbound_groups, offered.len());
        ((post, audit), receipt, evidence)
    };
    let mut audit = MetricRestContinuationAudit {
        source_label: source_label.to_string(),
        output_path: output_path.display().to_string(),
        attempted: true,
        variant_b_blocked: true,
        write_footprint_outside_decision_scope_rows: 0,
        write_footprint_within_decision_scope: true,
        parse_after_ok: true,
        backup_forward_after_ok: true,
        raw_cursor_after_ok: true,
        sounding_stable: true,
        verdict: "external_notation_feedback_beam_variant_a_no_matching_cell".to_string(),
        ..MetricRestContinuationAudit::default()
    };
    // v0.10.442: Dieser Write materialisiert nur den freigegebenen Variante-A-Vertrag.
    // Er setzt ausschliesslich Beam-Tags auf vorhandene Nachbar-Noten in einer dynamisch
    // ausgelesenen lower-staff/voice-Zelle. Rest-Bridge bleibt Kontext, nicht produktiver
    // MusicXML-Rest-Beam-Tag. Der Write-Footprint ist exakt die Vereinigung der
    // BeamPlan-Zielnoten im entschiedenen Beat; Folgebeats bleiben byteidentisch.
    // Pitch, Onset, Dauer und Pausen bleiben unveraendert.
    let spans = partial_beat_measure_spans(xml);
    if spans.is_empty() {
        audit.done_fragment = "ExternalNotationFeedbackBeamVariantATinyRenderWriteWithPdfReadback: keine Measure-Spans; RenderXmlWrite nein; MusicMutation nein".to_string();
        audit.pipeline_line = format!(
            "ExternalNotationFeedbackBeamVariantATinyRenderWriteWithPdfReadback v{}: Source {}; Output {}; attempted {}; written nein; VariantBBlocked {}; keine Measure-Spans; RenderXmlWrite nein; MusicMutation nein.",
            env!("CARGO_PKG_VERSION"),
            audit.source_label,
            audit.output_path,
            yes_no(audit.attempted),
            yes_no(audit.variant_b_blocked)
        );
        return finish(xml.to_string(), audit, &authored_groups, &provisional_flags, Vec::new());
    }
    let mut out = String::with_capacity(xml.len() + 256);
    let mut last = 0_usize;
    let mut inherited_divisions = 1_i64;
    let mut affected_measures = Vec::<String>::new();
    for span in spans {
        out.push_str(&xml[last..span.start]);
        let measure_text = &xml[span.start..span.end];
        inherited_divisions = partial_beat_first_i64(measure_text, "divisions")
            .unwrap_or(inherited_divisions)
            .max(1);
        let measure_no = partial_beat_measure_number(measure_text).unwrap_or_default();
        let raw_notes = partial_beat_raw_notes(measure_text);
        let infos = partial_beat_note_infos(measure_text, &raw_notes);
        let beat_unit = inherited_divisions.max(1);
        let restore_rows = withdrawal.into_iter().flat_map(|rows| rows.iter())
            .filter(|(begin,end,_)| *begin >= span.start && *end <= span.end).collect::<Vec<_>>();
        let support = metric_beam_support(&infos, &raw_notes);
        let candidate_groups = if withdrawal.is_some() {
            Vec::new()
        } else {
            choose_clef_bounded_rest_bridges(
                measure_text, &support, beat_unit, voice_guard.bridge_is_post_projection(),
            )
        };
        if candidate_groups.is_empty() && restore_rows.is_empty() {
            out.push_str(measure_text);
            last = span.end;
            continue;
        }
        let target_staff = candidate_groups
            .first()
            .map_or_else(|| "2".to_string(), |(_, staff, _, _, _, _)| staff.clone());
        let target_voice = candidate_groups
            .first()
            .map_or_else(|| "2".to_string(), |(_, _, voice, _, _, _)| voice.clone());
        let mut states: BTreeMap<usize, Vec<(usize, &'static str)>> = restore_rows.iter()
            .map(|(begin,_,rows)| (begin - span.start, rows.clone())).collect();
        let mut target_rows = states.len();
        for (
            _target_beat,
            _staff,
            _voice,
            mut targets,
            _has_rest_bridge,
            _has_mixed_hierarchy,
        ) in candidate_groups
        {
            targets.sort_by_key(|info| (info.start, info.index));
            // The post-projection scope may fill an entirely unowned connection
            // only. Existing primary/secondary beam decisions are never revised.
            if voice_guard.bridge_is_post_projection() && targets.iter().any(|info| {
                raw_notes.iter().find(|raw| raw.start == info.index)
                    .and_then(|raw| partial_beat_observed_beam_states(&raw.text))
                    .is_none_or(|rows| rows.iter().any(|(level, _)| *level <= 2))
            }) { continue; }
            let members = targets.iter().filter_map(|info| raw_notes.iter().find(|raw| raw.start == info.index)
                .map(|raw| (span.start + raw.start, span.start + raw.end))).collect::<Vec<_>>();
            let admission = if members.len() == targets.len() {
                voice_guard.bridge_voice_admission(xml, &members)
            } else { None };
            // Simulate and emit the same complete decision. In particular a
            // confirmed primary bridge never discards its isolated end marks.
            let mut planned_bridge = structural_rest_bridge_beam_states(&targets);
            let depths = targets.iter().map(|n| partial_beat_level(n)).collect::<Vec<_>>();
            for (i, primary, mark) in structural_write_authority::BeamPlan::secondary_edges(&depths) {
                if let Some(rows) = planned_bridge.get_mut(&targets[i].index)
                    && rows.as_slice() == [(1, primary)]
                {
                    rows.push((2, mark));
                }
            }
            // The rest keeps its proven notes. The connection yields instead of
            // breaking their custody and with it the whole print.
            if planned_bridge.iter().any(|(idx, rows)| {
                raw_notes.iter().find(|raw| raw.start == *idx).is_some_and(|raw| {
                    voice_guard.carries_bound_rest(span.start + raw.start, span.start + raw.end)
                        && partial_beat_rewrite_owned_beam_levels(&raw.text, rows, 2)
                            .is_some_and(|rewritten| rewritten != raw.text)
                })
            }) {
                audit.frozen_voice_split_groups += 1;
                continue;
            }
            match admission {
                Some(true) => provisional_flags.push(false),
                Some(false) if voice_guard.bridge_is_post_projection() => {
                    audit.frozen_voice_split_groups += 1;
                    continue;
                },
                Some(false) if voice_guard.provisional_bridge_offered(&members) => provisional_flags.push(true),
                Some(false) => {
                    let unchanged = planned_bridge.iter().all(|(idx, rows)| {
                        raw_notes.iter().find(|raw| raw.start == *idx).and_then(|raw| partial_beat_observed_beam_states(&raw.text))
                            .is_some_and(|observed| {
                                let mut owned = observed.into_iter().filter(|(level, _)| *level <= 2).collect::<Vec<_>>();
                                let mut planned = rows.iter().map(|(level, state)| (*level, (*state).to_owned())).collect::<Vec<_>>();
                                owned.sort();
                                planned.sort();
                                owned == planned
                            })
                    });
                    if unchanged {
                        audit.frozen_voice_unchanged_split_groups += 1;
                    } else {
                        audit.frozen_voice_split_groups += 1;
                    }
                    continue;
                },
                None => {
                    audit.frozen_voice_unbound_groups += 1;
                    continue;
                },
            }
            authored_groups.push(members);
            target_rows += targets.len();
            for (idx, rows) in planned_bridge {
                states.entry(idx).or_default().extend(rows);
            }
        }
        if states.is_empty() {
            out.push_str(measure_text);
            last = span.end;
            continue;
        }
        let mut rebuilt = String::with_capacity(measure_text.len() + 256);
        let mut note_last = 0_usize;
        let mut written_rows = 0_usize;
        let mut beam_level1_rows = 0_usize;
        let mut beam_level2_rows = 0_usize;
        for raw in &raw_notes {
            rebuilt.push_str(&measure_text[note_last..raw.start]);
            if let Some(state_rows) = states.get(&raw.start) {
                let rewritten = partial_beat_rewrite_owned_beam_levels(&raw.text, state_rows, 2)
                    .unwrap_or_else(|| raw.text.clone());
                if rewritten != raw.text {
                    edits.push((span.start + raw.start..span.start + raw.end, rewritten.clone()));
                }
                rebuilt.push_str(&rewritten);
                written_rows += 1;
                if state_rows.iter().any(|(level, _)| *level == 1) { beam_level1_rows += 1; }
                if state_rows.iter().any(|(level, _)| *level == 2) { beam_level2_rows += 1; }
            } else {
                rebuilt.push_str(&raw.text);
            }
            note_last = raw.end;
        }
        rebuilt.push_str(&measure_text[note_last..]);
        let rebuilt_raw_notes = partial_beat_raw_notes(&rebuilt);
        let mut outside_scope_rows = raw_notes.len().abs_diff(rebuilt_raw_notes.len());
        for (ordinal, raw) in raw_notes.iter().enumerate() {
            if states.contains_key(&raw.start) {
                continue;
            }
            if rebuilt_raw_notes
                .get(ordinal)
                .is_none_or(|after_raw| after_raw.text != raw.text)
            {
                outside_scope_rows += 1;
            }
        }
        audit.write_footprint_outside_decision_scope_rows = audit
            .write_footprint_outside_decision_scope_rows
            .saturating_add(outside_scope_rows);
        out.push_str(&rebuilt);
        last = span.end;
        let changed = written_rows > 0 && rebuilt != measure_text;
        if changed {
            audit.written = true;
            if !affected_measures.contains(&measure_no) {
                affected_measures.push(measure_no.clone());
            }
            audit.target_measure = affected_measures.join(",");
            audit.target_staff = target_staff;
            audit.target_voice = target_voice;
            audit.target_rows = audit.target_rows.saturating_add(target_rows);
            audit.written_rows = audit.written_rows.saturating_add(written_rows);
            audit.beam_level1_rows = audit.beam_level1_rows.saturating_add(beam_level1_rows);
            audit.beam_level2_rows = audit.beam_level2_rows.saturating_add(beam_level2_rows);
            audit.verdict = "scorewide_behind_bars_variant_a_beaming_written_render_xml_only".to_string();
        }
    }
    out.push_str(&xml[last..]);
    audit.write_footprint_within_decision_scope =
        audit.write_footprint_outside_decision_scope_rows == 0;
    if !audit.write_footprint_within_decision_scope {
        audit.written = false;
        audit.verdict = "variant_a_write_footprint_outside_decision_scope_blocked".to_string();
        audit.done_fragment = format!(
            "ExternalNotationFeedbackBeamVariantATinyRenderWriteWithPdfReadback: Write-Footprint ausserhalb Decision-Scope erkannt; rows {}; RenderXmlWrite nein; fail-closed",
            audit.write_footprint_outside_decision_scope_rows
        );
        audit.pipeline_line = format!(
            "ExternalNotationFeedbackBeamVariantATinyRenderWriteWithPdfReadback v{}: Source {}; Output {}; attempted {}; WriteFootprintOutsideDecisionScopeRows {}; DecisionScopeWriteFootprintGreen nein; VariantBBlocked {}; RenderXmlWrite nein; fail-closed; Urteil {}.",
            env!("CARGO_PKG_VERSION"),
            audit.source_label,
            audit.output_path,
            yes_no(audit.attempted),
            audit.write_footprint_outside_decision_scope_rows,
            yes_no(audit.variant_b_blocked),
            audit.verdict
        );
        return finish(xml.to_string(), audit, &authored_groups, &provisional_flags, Vec::new());
    }
    if !audit.written {
        audit.done_fragment = "ExternalNotationFeedbackBeamVariantATinyRenderWriteWithPdfReadback: kein sicherer Variante-A-Schreibkandidat; RenderXmlWrite nein; MusicMutation nein".to_string();
        audit.pipeline_line = format!(
            "ExternalNotationFeedbackBeamVariantATinyRenderWriteWithPdfReadback v{}: Source {}; Output {}; attempted {}; written nein; VariantBBlocked {}; RenderXmlWrite nein; MusicMutation nein; Urteil {}.",
            env!("CARGO_PKG_VERSION"),
            audit.source_label,
            audit.output_path,
            yes_no(audit.attempted),
            yes_no(audit.variant_b_blocked),
            audit.verdict
        );
        return finish(xml.to_string(), audit, &authored_groups, &provisional_flags, Vec::new());
    }
    audit.done_fragment = format!(
        "ExternalNotationFeedbackBeamVariantATinyRenderWriteWithPdfReadback: Variante A geschrieben; Scope {} staff {} voice {}; rows {}; Beam1 {}; Beam2 {}; WriteFootprintOutsideDecisionScopeRows {}; DecisionScopeWriteFootprintGreen {}; VariantBBlocked ja; RenderXmlWrite ja; MusicMutation nein",
        audit.target_measure, audit.target_staff, audit.target_voice, audit.written_rows, audit.beam_level1_rows, audit.beam_level2_rows, audit.write_footprint_outside_decision_scope_rows, yes_no(audit.write_footprint_within_decision_scope)
    );
    audit.pipeline_line = format!(
        "ExternalNotationFeedbackBeamVariantATinyRenderWriteWithPdfReadback v{}: Source {}; Output {}; attempted {}; target {} staff {} voice {}; target_rows {}; written_rows {}; BeamLevel1Rows {}; BeamLevel2Rows {}; WriteFootprintOutsideDecisionScopeRows {}; DecisionScopeWriteFootprintGreen {}; VariantAOnly ja; VariantBBlocked {}; no_crossbeat_merge ja; no_duration_change ja; no_pitch_change ja; parse/back-forward/raw {}/{}/{}; SoundingStable {}; RenderXmlWrite ja; MusicXmlWrite nein; PdfWrite source-selected; MasterApply nein; P3/P4 nein; MXL nein; MusicMutation nein; Urteil {}.",
        env!("CARGO_PKG_VERSION"),
        audit.source_label,
        audit.output_path,
        yes_no(audit.attempted),
        audit.target_measure,
        audit.target_staff,
        audit.target_voice,
        audit.target_rows,
        audit.written_rows,
        audit.beam_level1_rows,
        audit.beam_level2_rows,
        audit.write_footprint_outside_decision_scope_rows,
        yes_no(audit.write_footprint_within_decision_scope),
        yes_no(audit.variant_b_blocked),
        if audit.parse_after_ok { "ok" } else { "fail" },
        if audit.backup_forward_after_ok { "ok" } else { "fail" },
        if audit.raw_cursor_after_ok { "ok" } else { "fail" },
        yes_no(audit.sounding_stable),
        audit.verdict
    );
    finish(out, audit, &authored_groups, &provisional_flags, edits)
}

fn choose_clef_bounded_rest_bridges<'a>(
    measure: &str,
    infos: &'a [PartialBeatNoteInfo],
    beat_unit: i64,
    projected: bool,
) -> Vec<MetricRestContinuationGroup<'a>> {
    let Some(boundaries) = metric_beam_clef_boundaries(measure) else {
        return Vec::new();
    };
    let mut groups: Vec<_> = choose_structural_rest_bridge_candidate_groups(infos, beat_unit)
        .into_iter()
        .filter(|(_, staff, _, targets, _, _)| {
            let Some(boundaries) = boundaries.get(staff) else {
                return true;
            };
            !targets.windows(2).any(|pair| {
                crosses_metric_beam_clef_boundary(boundaries, pair[0].start, pair[1].start)
            })
        })
        .collect();
    if projected {
        append_unclaimed_projected_rest_runs(
            &mut groups, metric_rest_continuation_plans(infos, beat_unit, &boundaries)
                .into_iter().map(|(run, _)| run), beat_unit,
        );
    }
    groups
}

fn append_unclaimed_projected_rest_runs<'a>(
    groups: &mut Vec<MetricRestContinuationGroup<'a>>,
    projected_runs: impl IntoIterator<Item = Vec<&'a PartialBeatNoteInfo>>,
    beat_unit: i64,
) {
    let mut claimed: BTreeSet<_> = groups.iter()
        .flat_map(|(_, _, _, run, _, _)| run.iter().map(|note| note.index))
        .collect();
    for run in projected_runs {
        if run.iter().any(|note| claimed.contains(&note.index)) {
            continue;
        }
        let first = run[0];
        claimed.extend(run.iter().map(|note| note.index));
        groups.push((
            first.start.div_euclid(beat_unit), first.staff.clone(), first.voice.clone(),
            run, true, false,
        ));
    }
    groups.sort_by(|a, b| (&a.0, &a.1, &a.2, a.3[0].start)
        .cmp(&(&b.0, &b.1, &b.2, b.3[0].start)));
}

#[cfg(test)]
mod clef_bounded_rest_bridge_tests {
    use super::*;

    #[test]
    fn projected_rest_runs_preserve_disjoint_notes_inside_an_occupied_beat() {
        let note = |step| format!(
            "<note><pitch><step>{step}</step><octave>4</octave></pitch><duration>12</duration><voice>synthetic</voice><type>32nd</type><staff>1</staff></note>"
        );
        let measure = format!("<measure>{}</measure>", ["C", "D", "E", "F", "G", "A"]
            .into_iter().map(note).collect::<String>());
        let infos = partial_beat_note_infos(&measure, &partial_beat_raw_notes(&measure));
        let initial = vec![&infos[0], &infos[1]];
        let mut groups = vec![(0, "1".to_string(), "synthetic".to_string(), initial, true, false)];
        append_unclaimed_projected_rest_runs(&mut groups, [
            vec![&infos[1], &infos[2]],
            vec![&infos[3], &infos[4]],
            vec![&infos[4], &infos[5]],
        ], 96);
        let starts: Vec<Vec<_>> = groups.iter().map(|group| {
            group.3.iter().map(|note| note.start).collect()
        }).collect();
        assert_eq!(starts, [vec![0, 12], vec![36, 48]]);
    }

    #[test]
    fn same_staff_clef_change_excludes_only_the_crossing_bridge() {
        let note = |kind, duration| format!(
            "<note><pitch><step>D</step><octave>4</octave></pitch><duration>{duration}</duration><voice>2</voice><type>{kind}</type><staff>2</staff></note>"
        );
        let eighth = note("eighth", 48);
        let short = note("16th", 24);
        for label in ["alpha", "beta"] {
            for (staff, expected) in [(2, vec![1]), (1, vec![0, 1])] {
                let measure = format!(
                    r#"<measure number="{label}">{eighth}{short}<attributes><clef number="{staff}"><sign>G</sign><line>2</line></clef></attributes>{short}{eighth}{short}{short}</measure>"#
                );
                let infos = partial_beat_note_infos(&measure, &partial_beat_raw_notes(&measure));
                let actual: Vec<_> = choose_clef_bounded_rest_bridges(&measure, &infos, 96, false)
                    .into_iter().map(|(beat, _, _, _, _, _)| beat).collect();
                assert_eq!(actual, expected);
            }
        }
    }
}

#[cfg(test)]
mod variant_a_decision_scope_write_footprint_tests {
    use super::{
        PartialBeatBeamPreservingMint,
        realize_metric_rest_continuation,
        close_committed_cross_staff_beam_gestures,
    };
    use std::path::Path;

    #[test]
    fn mixed_hierarchy_write_keeps_following_beat_byte_identical() {
        // The original admitted E050 writer test owns these additional
        // actual-owner subcases; no new legacy writer caller is introduced.
        use super::projected_rest_bridge_owner_tests::{score, fixture, state_for};
        use super::{partial_beat_note_infos, partial_beat_raw_notes, choose_structural_rest_bridge_candidate_groups};
        use crate::master_state_identity::{RenderTransitionReceipts, RenderDiscardReason};
        {

        for (ordinal, unit, label, copies) in [(7,96,"2",1),(41,96,"13",1),(53,144,"13",1),(19,96,"7",2)] {
            let input=score(ordinal,unit,label,copies);
            let (mut canonical,voices,course)=fixture(&input,label,copies);
            let projected=course.xml();
            assert_ne!(input,projected);
            let infos=partial_beat_note_infos(&input,&partial_beat_raw_notes(&input));
            assert!(choose_structural_rest_bridge_candidate_groups(&infos,unit).is_empty());
            let (mut state,path)=state_for(projected);
            let mut guard=canonical.bind_projected_bridge_voice_guard(&course,&voices,None,&Default::default()).unwrap();
            guard.bind_rest_bridge_main_state(&state);
            let ((post,audit),receipt,pending)=realize_metric_rest_continuation(projected,"synthetic projected source",&path,&guard);
            if unit != 96 {
                // The unchanged partial-rest owner is deliberately defined only
                // on the normalized basis. Scaling cannot invent its permit.
                assert!(!audit.written);assert_eq!(post,projected);assert!(pending.is_none());
                let mut discarded=RenderTransitionReceipts::new();discarded.push_preserving(receipt,&post);discarded.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
                std::fs::remove_file(path).unwrap();
                continue;
            }
            assert!(audit.written);assert_eq!(audit.written_rows,copies*2);
            receipt.as_ref().unwrap().validate_preserving_transition::<PartialBeatBeamPreservingMint>(projected,&post).unwrap();
            let root=state.require_state_root("projected owner test");
            
            state.adopt_metric_rest_continuation(root, &post, receipt.unwrap()).unwrap();
            let carried=canonical.adopt_projected_rest_bridge_output(&course,pending,&state,&voices,&Default::default()).unwrap();
            canonical.bind_projected_bridge_voice_guard(&carried,&voices,None,&Default::default()).unwrap();
            assert_eq!(carried.xml(),state.document().unwrap());
            assert_eq!(std::fs::read_to_string(&path).unwrap(),post);
            // The new evidence must come from this actual E050 execution and
            // its successful Main adoption, not from synthetic endpoint tags.
            let exchange = canonical.bind_rest_bridge_cursor_exchange(&carried,&voices,&Default::default()).unwrap();
            assert_eq!(exchange.cursor_exchange_edits(carried.xml()).unwrap().0,copies);

            // A second application preserves every already-owned connection.
            let guard=canonical.bind_projected_bridge_voice_guard(&carried,&voices,None,&Default::default()).unwrap();
            let ((again,again_audit),again_receipt,_)=realize_metric_rest_continuation(&post,"synthetic repeated source",&path,&guard);
            assert_eq!(again,post);assert!(!again_audit.written);
            let mut discarded=RenderTransitionReceipts::new();discarded.push_preserving(again_receipt,&again);discarded.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
            std::fs::remove_file(path).unwrap();
        }
    
        }
        {

        // Exercise the original E050 sink with a projected, unowned course on
        // either staff. A tied endpoint and a new attack alone do not make a run.
        for (staff_index, staff) in ["1", "2"].into_iter().enumerate() {
            for with_neighbor in [false, true] {
                let ordinal = 10 * (staff_index + 1) + usize::from(with_neighbor);
                let note = |step, tie| format!(
                    "<note><pitch><step>{step}</step><octave>4</octave></pitch><duration>24</duration>{tie}<voice>1</voice><type>16th</type><staff>{staff}</staff></note>"
                );
                let second = if with_neighbor { note("D", "") } else { String::new() };
                let rest_duration = if with_neighbor { 24 } else { 48 };
                let input = format!(
                    r#"<score-partwise><part-list><score-part id="P"><part-name>Piano</part-name></score-part></part-list><part id="P"><measure number="{ordinal}"><attributes><divisions>96</divisions></attributes>{}{second}<note><rest/><duration>{rest_duration}</duration><voice>1</voice><type>16th</type><staff>{staff}</staff></note>{}</measure></part></score-partwise>"#,
                    note("C", r#"<tie type="stop"/>"#), note("E", ""),
                );
                let labels = if with_neighbor { vec!["1"; 3] } else { vec!["1"; 2] };
                let (mut canonical, voices, course) = crate::structural_write_authority::CanonicalFinalChordStructuralPlan::synthetic_projected_bridge_fixture(&input, &labels).unwrap();
                let (mut state, path) = state_for(course.xml());
                let mut guard = canonical.bind_projected_bridge_voice_guard(&course, &voices, None, &Default::default()).unwrap();
                guard.bind_rest_bridge_main_state(&state);
                let ((post, audit), receipt, pending) = realize_metric_rest_continuation(course.xml(), "synthetic projected metric course", &path, &guard);
                // Staff 2 already admits the legacy isolated pair.
                if with_neighbor || staff == "2" {
                    let root = state.require_state_root("projected rest continuation test");
                    let receipt = receipt.expect("owner receipt");
                    assert!(audit.written);
                    state.adopt_metric_rest_continuation(root, &post, receipt).unwrap();
                    let carried = canonical.adopt_projected_rest_bridge_output(&course, pending, &state, &voices, &Default::default()).unwrap();
                    assert_eq!(carried.xml(), std::fs::read_to_string(&path).unwrap());
                } else {
                    assert!(!audit.written);
                    assert!(receipt.is_none() && pending.is_none());
                    assert_eq!(post, course.xml());
                }
                std::fs::remove_file(path).unwrap();
            }
        }

        let input=score(17,96,"2",1);let (mut canonical,voices,course)=fixture(&input,"2",1);
        let (state,path)=state_for(course.xml());
        let mut guard=canonical.bind_projected_bridge_voice_guard(&course,&voices,None,&Default::default()).unwrap();guard.bind_rest_bridge_main_state(&state);
        let ((post,audit),receipt,pending)=realize_metric_rest_continuation(course.xml(),"synthetic pending source",&path,&guard);
        assert!(audit.written);
        assert!(canonical.adopt_projected_rest_bridge_output(&course,pending,&state,&voices,&Default::default()).is_err());
        assert_eq!(state.document(),Some(course.xml()));
        let mut discarded=RenderTransitionReceipts::new();discarded.push_preserving(receipt,&post);discarded.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
        std::fs::remove_file(path).unwrap();
    
        }
        {

        let input=score(11,96,"2",1);let (canonical,voices,course)=fixture(&input,"2",1);
        let guard=canonical.bind_projected_bridge_voice_guard(&course,&voices,None,&Default::default()).unwrap();
        let foreign=course.xml().replace("<step>G</step>","<step>A</step>");
        let ((post,audit),receipt,_)=realize_metric_rest_continuation(&foreign,"synthetic stale source",Path::new("unused"),&guard);
        assert_eq!(post,foreign);assert!(!audit.written);assert!(audit.frozen_voice_unbound_groups>0);
        let mut discarded=RenderTransitionReceipts::new();discarded.push_preserving(receipt,&post);discarded.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
    
        }
        {

        let original=score(23,96,"2",1);
        let input=original.replacen("<staff>2</staff>","<staff>2</staff><beam number=\"1\">begin</beam>",1);
        let (canonical,voices,course)=fixture(&input,"2",1);
        let guard=canonical.bind_projected_bridge_voice_guard(&course,&voices,None,&Default::default()).unwrap();
        let ((post,audit),receipt,_)=realize_metric_rest_continuation(course.xml(),"synthetic owned source",Path::new("unused"),&guard);
        assert_eq!(post,course.xml());assert!(!audit.written);
        let mut discarded=RenderTransitionReceipts::new();discarded.push_preserving(receipt,&post);discarded.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
    
        }
        {

        let original=score(31,96,"2",1);
        let cases=[
            original.replace("<note><rest/>","<note print-object=\"no\"><rest/>"),
            original.replace("<rest/><duration>96</duration>","<rest/><duration>36</duration>"),
            original.replace("<rest/><duration>96</duration><voice>2</voice>","<rest/><duration>96</duration><voice>9</voice>"),
        ];
        for input in cases {
            let (canonical,voices,course)=fixture(&input,"2",1);
            let guard=canonical.bind_projected_bridge_voice_guard(&course,&voices,None,&Default::default()).unwrap();
            let ((post,audit),receipt,_)=realize_metric_rest_continuation(course.xml(),"synthetic incomplete coverage",Path::new("unused"),&guard);
            assert_eq!(post,course.xml());assert!(!audit.written);
            let mut discarded=RenderTransitionReceipts::new();discarded.push_preserving(receipt,&post);discarded.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
        }
    
        }
        let following_beat = r#"<note><pitch><step>F</step><octave>4</octave></pitch><duration>24</duration><voice>2</voice><type>16th</type><staff>2</staff><beam number="1">begin</beam><beam number="2">begin</beam></note>
<note><pitch><step>G</step><octave>4</octave></pitch><duration>24</duration><voice>2</voice><type>16th</type><staff>2</staff><beam number="1">continue</beam><beam number="2">continue</beam></note>
<note><pitch><step>A</step><octave>4</octave></pitch><duration>24</duration><voice>2</voice><type>16th</type><staff>2</staff><beam number="1">continue</beam><beam number="2">continue</beam></note>
<note><pitch><step>B</step><octave>4</octave></pitch><duration>24</duration><voice>2</voice><type>16th</type><staff>2</staff><beam number="1">end</beam><beam number="2">end</beam></note>"#;
        let xml = format!(
            r#"<score-partwise><part id="P1"><measure number="scope"><attributes><divisions>96</divisions></attributes>
<note><pitch><step>C</step><octave>4</octave></pitch><duration>48</duration><voice>2</voice><type>eighth</type><staff>2</staff></note>
<note><pitch><step>D</step><octave>4</octave></pitch><duration>24</duration><voice>2</voice><type>16th</type><staff>2</staff></note>
<note><pitch><step>E</step><octave>4</octave></pitch><duration>24</duration><voice>2</voice><type>16th</type><staff>2</staff></note>
{following_beat}</measure></part></score-partwise>"#
        );
        let ((after, audit), receipt, _pending_extension) = realize_metric_rest_continuation(
            &xml,
            "synthetic decision-scope proof",
            Path::new("test.render.musicxml"),
        
            &crate::structural_write_authority::CanonicalFinalChordStructuralPlan::synthetic_bridge_voice_guard(&xml),
        );

        assert!(audit.written);
        let receipt = receipt.expect("E050 changed post must carry preserving receipt");
        assert!(receipt
            .validate_preserving_transition::<PartialBeatBeamPreservingMint>(&xml, &after)
            .is_ok());
        assert_eq!(audit.write_footprint_outside_decision_scope_rows, 0);
        assert!(audit.write_footprint_within_decision_scope);
        assert!(after.contains(following_beat));
        let target_e_start = after.find("<step>E</step>").expect("target E note");
        let target_e_end = after[target_e_start..]
            .find("</note>")
            .map(|relative| target_e_start + relative + "</note>".len())
            .expect("target E note end");
        let target_e_note = &after[target_e_start..target_e_end];
        assert!(target_e_note.contains(r#"<beam number="1">end</beam>"#));
        assert!(target_e_note.contains(r#"<beam number="2">end</beam>"#));

        // Historical counterexample A: a visible rest carrier must not become a BeamPlan event.
        {
            let xml = r#"<score-partwise><part id="P1"><measure number="scope"><attributes><divisions>96</divisions></attributes>
<note><pitch><step>C</step><octave>4</octave></pitch><duration>24</duration><voice>2</voice><type>16th</type><staff>2</staff></note>
<note><rest/><duration>48</duration><voice>2</voice><type>eighth</type><staff>2</staff></note>
<note><pitch><step>D</step><octave>4</octave></pitch><duration>24</duration><voice>2</voice><type>16th</type><staff>2</staff></note>
</measure></part></score-partwise>"#;
            let ((after_early, early_audit), early_receipt, _pending_extension) = realize_metric_rest_continuation(
                xml,
                "synthetic rest-carrier counterexample proof",
                Path::new("test.render.musicxml"),
            
            &crate::structural_write_authority::CanonicalFinalChordStructuralPlan::synthetic_bridge_voice_guard(xml),
        );
            assert!(early_audit.written);
            let early_receipt = early_receipt.expect("E050 changed rest-carrier post must carry receipt");
            assert!(early_receipt
                .validate_preserving_transition::<PartialBeatBeamPreservingMint>(xml, &after_early)
                .is_ok());
            let mut early_probe = crate::master_state_identity::RenderTransitionReceipts::new();
            early_probe.push_preserving(Some(early_receipt), &after_early);
            early_probe.discard_unadopted(crate::master_state_identity::RenderDiscardReason::ReadOnlyProbe);
            let rest_start = after_early.find("<rest/>").expect("rest");
            let rest_note_start = after_early[..rest_start].rfind("<note").expect("rest note start");
            let rest_note_end = after_early[rest_start..]
                .find("</note>")
                .map(|relative| rest_start + relative + "</note>".len())
                .expect("rest note end");
            assert!(!after_early[rest_note_start..rest_note_end].contains("<beam"));

            // Historical counterexample B: an early begin must survive the late checkpoint.
            let first_note_end = after_early.find("</note>").expect("first note end") + "</note>".len();
            let first_note = &after_early[..first_note_end];
            assert!(first_note.contains(r#"<beam number="1">begin</beam>"#));
            assert!(first_note.contains(r#"<beam number="2">begin</beam>"#));

            let mut after_late = after_early.clone();
            let (_late_stats, receipt) = close_committed_cross_staff_beam_gestures(&mut after_late);
            let mut probe = crate::master_state_identity::RenderTransitionReceipts::new();
            probe.push_preserving(receipt, &after_late);
            probe.discard_unadopted(crate::master_state_identity::RenderDiscardReason::ReadOnlyProbe);
            let first_note_end = after_late.find("</note>").expect("final first note end") + "</note>".len();
            let first_note = &after_late[..first_note_end];
            assert!(first_note.contains(r#"<beam number="1">begin</beam>"#));
            assert!(first_note.contains(r#"<beam number="2">begin</beam>"#));
            let rest_start = after_late.find("<rest/>").expect("final rest");
            let rest_note_start = after_late[..rest_start].rfind("<note").expect("final rest note start");
            let rest_note_end = after_late[rest_start..]
                .find("</note>")
                .map(|relative| rest_start + relative + "</note>".len())
                .expect("final rest note end");
            assert!(!after_late[rest_note_start..rest_note_end].contains("<beam"));
        }

        // Historical counterexample C: a silent four-quarter-rest voice keeps full visible coverage.
        {
            let xml = r#"<score-partwise><part id="P1"><measure number="scope"><attributes><divisions>96</divisions><time><beats>4</beats><beat-type>4</beat-type></time></attributes>
<note><rest/><duration>96</duration><voice>2</voice><type>quarter</type><staff>2</staff></note>
<note><rest/><duration>96</duration><voice>2</voice><type>quarter</type><staff>2</staff></note>
<note><rest/><duration>96</duration><voice>2</voice><type>quarter</type><staff>2</staff></note>
<note><rest/><duration>96</duration><voice>2</voice><type>quarter</type><staff>2</staff></note>
</measure></part></score-partwise>"#;
            let ((after_early, early_audit), early_receipt, _pending_extension) = realize_metric_rest_continuation(
                xml,
                "synthetic silent-voice coverage counterexample proof",
                Path::new("test.render.musicxml"),
            
            &crate::structural_write_authority::CanonicalFinalChordStructuralPlan::synthetic_bridge_voice_guard(xml),
        );
            assert!(!early_audit.written);
            assert!(early_receipt.is_none());
            assert_eq!(after_early, xml);
            let mut after_late = after_early;
            let (_late_stats, receipt) = close_committed_cross_staff_beam_gestures(&mut after_late);
            let mut probe = crate::master_state_identity::RenderTransitionReceipts::new();
            probe.push_preserving(receipt, &after_late);
            probe.discard_unadopted(crate::master_state_identity::RenderDiscardReason::ReadOnlyProbe);
            assert_eq!(after_late, xml);
            assert_eq!(after_late.matches("<rest/>").count(), 4);
        }

        // The L1/L2 convergence must preserve pre-existing higher beam authority as read-through.
        {
            let xml = r#"<score-partwise><part id="P1"><measure number="scope"><attributes><divisions>96</divisions></attributes>
<note><pitch><step>C</step><octave>4</octave></pitch><duration>12</duration><voice>2</voice><type>32nd</type><staff>2</staff><beam number="3">begin</beam></note>
<note><rest/><duration>12</duration><voice>2</voice><type>32nd</type><staff>2</staff></note>
<note><pitch><step>D</step><octave>4</octave></pitch><duration>12</duration><voice>2</voice><type>32nd</type><staff>2</staff><beam number="3">end</beam></note>
</measure></part></score-partwise>"#;
            let ((after, audit), receipt, _pending_extension) = realize_metric_rest_continuation(
                xml,
                "synthetic higher-level read-through proof",
                Path::new("test.render.musicxml"),
            
            &crate::structural_write_authority::CanonicalFinalChordStructuralPlan::synthetic_bridge_voice_guard(xml),
        );
            assert!(audit.written);
            let receipt = receipt.expect("E050 higher-level changed post must carry receipt");
            assert!(receipt
                .validate_preserving_transition::<PartialBeatBeamPreservingMint>(xml, &after)
                .is_ok());
            let mut probe = crate::master_state_identity::RenderTransitionReceipts::new();
            probe.push_preserving(Some(receipt), &after);
            probe.discard_unadopted(crate::master_state_identity::RenderDiscardReason::ReadOnlyProbe);
            assert!(after.contains(r#"<beam number="3">begin</beam>"#));
            assert!(after.contains(r#"<beam number="3">end</beam>"#));
        }

        // CrossStaffHandProjectionReadability: add this scenario to the already
        // writer-reaching owner test so no new Recovery-shard writer root is created.
        {
            let xml = "<score-partwise><part id=\"P1\"><measure number=\"\
5\"><attributes><divisions>96</divisions></attributes>\n<note><pitch><step>B</step><octave>5</octave></pitch><duration>24</duration><voice>1</voice><type>16th</type><staff>1</staff><beam number=\"1\">begin</beam><beam number=\"2\">begin</beam></note>\n<note><pitch><step>C</step><octave>5</octave></pitch><duration>24</duration><voice>1</voice><type>16th</type><staff>1</staff><beam number=\"1\">end</beam><beam number=\"2\">end</beam></note>\n<note><pitch><step>D</step><octave>5</octave></pitch><duration>24</duration><voice>1</voice><type>16th</type><staff>2</staff></note>\n<note><pitch><step>G</step><octave>5</octave></pitch><duration>24</duration><voice>1</voice><type>16th</type><staff>1</staff></note>\n</measure></part></score-partwise>";
            let mut after = xml.to_string();
            let (stats, receipt) = close_committed_cross_staff_beam_gestures(&mut after);
            let mut probe = crate::master_state_identity::RenderTransitionReceipts::new();
            probe.push_preserving(receipt, &after);
            probe.discard_unadopted(crate::master_state_identity::RenderDiscardReason::ReadOnlyProbe);
            assert_eq!(stats.cross_staff_groups, 1);
            assert_eq!(after.matches(r#"<beam number="1">begin</beam>"#).count(), 1);
            assert_eq!(after.matches(r#"<beam number="1">continue</beam>"#).count(), 2);
            assert_eq!(after.matches(r#"<beam number="1">end</beam>"#).count(), 1);
            assert_eq!(after.matches(r#"<beam number="2">begin</beam>"#).count(), 1);
            assert_eq!(after.matches(r#"<beam number="2">continue</beam>"#).count(), 2);
            assert_eq!(after.matches(r#"<beam number="2">end</beam>"#).count(), 1);
        }

        // CrossStaffDottedEighthSixteenthBeamRule: a complete beat remains one
        // metric beam unit when the musical voice changes staff. The shared plan
        // owns only L1 here; the renderer derives the isolated sixteenth hook.
        {
            let xml = "<score-partwise><part id=\"P1\"><measure number=\"\
19\"><attributes><divisions>96</divisions></attributes>\n<note><pitch><step>C</step><octave>4</octave></pitch><duration>72</duration><voice>1</voice><type>eighth</type><dot/><staff>2</staff></note>\n<note><pitch><step>D</step><octave>5</octave></pitch><duration>24</duration><voice>1</voice><type>16th</type><staff>1</staff></note>\n</measure></part></score-partwise>";
            let mut after = xml.to_string();
            let (stats, receipt) = close_committed_cross_staff_beam_gestures(&mut after);
            let mut probe = crate::master_state_identity::RenderTransitionReceipts::new();
            probe.push_preserving(receipt, &after);
            probe.discard_unadopted(crate::master_state_identity::RenderDiscardReason::ReadOnlyProbe);
            assert_eq!(stats.cross_staff_groups, 1);
            assert_eq!(stats.level1_rows, 2);
            assert_eq!(stats.level2_rows, 0);
            assert_eq!(after.matches(r#"<beam number="1">begin</beam>"#).count(), 1);
            assert_eq!(after.matches(r#"<beam number="1">end</beam>"#).count(), 1);
            assert!(!after.contains(r#"<beam number="2">"#));

            let once = after.clone();
            let (second_stats, receipt) = close_committed_cross_staff_beam_gestures(&mut after);
            let mut probe = crate::master_state_identity::RenderTransitionReceipts::new();
            probe.push_preserving(receipt, &after);
            probe.discard_unadopted(crate::master_state_identity::RenderDiscardReason::ReadOnlyProbe);
            assert_eq!(second_stats.cross_staff_groups, 0);
            assert_eq!(after, once);
        }

        // The inverse 1/4 + 3/4 ordering is the same complete-beat rule.
        {
            let xml = r#"<score-partwise><part id="P1"><measure number="mirror"><attributes><divisions>96</divisions></attributes>
<note><pitch><step>C</step><octave>5</octave></pitch><duration>24</duration><voice>1</voice><type>16th</type><staff>1</staff></note>
<note><pitch><step>D</step><octave>4</octave></pitch><duration>72</duration><voice>1</voice><type>eighth</type><dot/><staff>2</staff></note>
</measure></part></score-partwise>"#;
            let mut after = xml.to_string();
            let (stats, receipt) = close_committed_cross_staff_beam_gestures(&mut after);
            let mut probe = crate::master_state_identity::RenderTransitionReceipts::new();
            probe.push_preserving(receipt, &after);
            probe.discard_unadopted(crate::master_state_identity::RenderDiscardReason::ReadOnlyProbe);
            assert_eq!(stats.cross_staff_groups, 1);
            assert_eq!(after.matches(r#"<beam number="1">begin</beam>"#).count(), 1);
            assert_eq!(after.matches(r#"<beam number="1">end</beam>"#).count(), 1);
            assert!(!after.contains(r#"<beam number="2">"#));
        }

        // Same-staff and non-3/4+1/4 pairs remain outside this Cross-Staff owner.
        {
            let same_staff = r#"<score-partwise><part id="P1"><measure number="same"><attributes><divisions>96</divisions></attributes>
<note><pitch><step>C</step><octave>4</octave></pitch><duration>72</duration><voice>1</voice><type>eighth</type><dot/><staff>2</staff></note>
<note><pitch><step>D</step><octave>4</octave></pitch><duration>24</duration><voice>1</voice><type>16th</type><staff>2</staff></note>
</measure></part></score-partwise>"#;
            let mut after = same_staff.to_string();
            let (stats, receipt) = close_committed_cross_staff_beam_gestures(&mut after);
            let mut probe = crate::master_state_identity::RenderTransitionReceipts::new();
            probe.push_preserving(receipt, &after);
            probe.discard_unadopted(crate::master_state_identity::RenderDiscardReason::ReadOnlyProbe);
            assert_eq!(stats.cross_staff_groups, 0);
            assert_eq!(after, same_staff);

            let wrong_ratio = r#"<score-partwise><part id="P1"><measure number="ratio"><attributes><divisions>96</divisions></attributes>
<note><pitch><step>C</step><octave>4</octave></pitch><duration>60</duration><voice>1</voice><type>eighth</type><staff>2</staff></note>
<note><pitch><step>D</step><octave>5</octave></pitch><duration>36</duration><voice>1</voice><type>16th</type><staff>1</staff></note>
</measure></part></score-partwise>"#;
            let mut after = wrong_ratio.to_string();
            let (stats, receipt) = close_committed_cross_staff_beam_gestures(&mut after);
            let mut probe = crate::master_state_identity::RenderTransitionReceipts::new();
            probe.push_preserving(receipt, &after);
            probe.discard_unadopted(crate::master_state_identity::RenderDiscardReason::ReadOnlyProbe);
            assert_eq!(stats.cross_staff_groups, 0);
            assert_eq!(after, wrong_ratio);

            let incomplete_beat = r#"<score-partwise><part id="P1"><measure number="incomplete"><attributes><divisions>96</divisions></attributes>
<note><pitch><step>C</step><octave>4</octave></pitch><duration>72</duration><voice>1</voice><type>eighth</type><dot/><staff>2</staff></note>
<note><pitch><step>D</step><octave>5</octave></pitch><duration>12</duration><voice>1</voice><type>16th</type><staff>1</staff></note>
</measure></part></score-partwise>"#;
            let mut after = incomplete_beat.to_string();
            let (stats, receipt) = close_committed_cross_staff_beam_gestures(&mut after);
            let mut probe = crate::master_state_identity::RenderTransitionReceipts::new();
            probe.push_preserving(receipt, &after);
            probe.discard_unadopted(crate::master_state_identity::RenderDiscardReason::ReadOnlyProbe);
            assert_eq!(stats.cross_staff_groups, 0);
            assert_eq!(after, incomplete_beat);
        }
    }
}
#[derive(Debug, Clone, Default)]
struct ExternalFeedbackClosureRenderWriteAudit {
    attempted: bool,
    written: bool,
    cross_staff_beam_groups: usize,
    beam_rows_written: usize,
    beam_level1_rows: usize,
    beam_level2_rows: usize,
    note_count_before: usize,
    note_count_after: usize,
    parse_after_ok: bool,
    sounding_stable: bool,
    verdict: String,
    done_fragment: String,
    pipeline_line: String,
}

/// Final export normalization. A wrapper only: it returns the PRESERVING E055
/// receipt of its inner owner on every path, including the validation error.
fn normalize_final_export_xml(
    xml: &mut String,
) -> (anyhow::Result<String>, Option<master_state_identity::PreservingTransformationReceipt>) {
    let _detail = crate::audit_only::performance_timings::ScopedCallTiming::current("FinalExportNormalization", "");
    let (removed_words, receipt) = remove_generated_octave_word_labels(xml);
    let stats = match validate_octave_shift_direction_semantics(xml)
        .context("OctaveShiftExportGuard: finale Oktavlinien sind semantisch widersprüchlich")
    {
        Ok(stats) => stats,
        Err(error) => return (Err(error), receipt),
    };
    (Ok(format!(
        "OctaveShiftExportGuard: kanonische Final-XML geprüft; {} alte Oktav-Textlabel entfernt; Registernotations-Placement unverändert; {} Oktavrichtungen geprüft (above={}, below={}, continue={}).",
        removed_words,
        stats.checked_shifts,
        stats.above_shifts,
        stats.below_shifts,
        stats.continue_shifts
    )), receipt)
}
fn purge_previous_report_outputs(source: &source::SourcePlan) -> anyhow::Result<()> {
    let outputs: Vec<PathBuf> = vec![
        source.musicxml_out.clone(),
        source.render_musicxml_out.clone(),
        source.pdf_out.clone(),
        source.report_out.clone(),
    ];
    for path in outputs {
        match std::fs::remove_file(&path) {
            Ok(_) => {},
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {},
            Err(err) => {
                return Err(anyhow!("Konnte alte Ausgabedatei nicht entfernen: {}: {}", path.display(), err));
            }
        }
    }
    Ok(())
}
fn validate_musicxml_export_semantics(musicxml_out: &Path) -> anyhow::Result<String> {
    let musicxml = std::fs::read_to_string(musicxml_out)
        .with_context(|| format!("Konnte MusicXML für ExportGuard nicht lesen: {}", musicxml_out.display()))?;
    validate_musicxml_export_semantics_from_xml(musicxml_out, &musicxml)
}
fn validate_musicxml_export_semantics_from_xml(musicxml_out: &Path, musicxml: &str) -> anyhow::Result<String> {
    let stats = validate_final_layout_aware_octave_shift_direction_semantics(musicxml)
        .context("EXPORT_INCONSISTENT: Oktavlinien-Semantik in der geschriebenen Final-XML ist ungültig")?;
    Ok(format!(
        "MusicXmlExportGuard: XML-Datei exportfähig geschrieben; {} Oktavlinien semantisch geprüft; Continues {} davon inner-systemisch sichtbar {} und an finalem Layout-Neustart {}; Quelle Speicher-XML statt Datei-ReRead; Ziel {} ; MXL-Standardausgabe entfällt.",
        stats.checked_shifts,
        stats.continue_shifts,
        stats.visible_continue_recues,
        stats.layout_restart_continues,
        musicxml_out.display()
    ))
}
/// Sealed mint capability of `remove_generated_octave_word_labels`
/// (PRESERVING E055).
pub(crate) struct OctaveWordLabelPreservingMint {
    _sealed: (),
}

fn remove_generated_octave_word_labels(xml: &mut String) -> (usize, Option<PreservingTransformationReceipt>) {
    let mut removed = 0_usize;
    let mut out = String::with_capacity(xml.len());
    let mut scan = 0_usize;

    while let Some(rel_start) = xml[scan..].find("<direction") {
        let start = scan + rel_start;
        let Some(close_rel) = xml[start..].find("</direction>") else { break; };
        let end = start + close_rel + "</direction>".len();
        out.push_str(&xml[scan..start]);
        let mut block = xml[start..end].to_string();
        let (cleaned, count) = remove_octave_words_from_direction_block(&block);
        block = cleaned;
        removed += count;
        if count == 0 || !all_direction_types_empty(&block) {
            out.push_str(&block);
        }
        scan = end;
    }
    out.push_str(&xml[scan..]);
    // PRESERVING receipt E055, minted by this owner only if the conserved
    // musical content projection is unchanged (directions are presentation).
    let receipt = master_state_identity::PreservingTransformationReceipt::mint_preserving_receipt(
        OctaveWordLabelPreservingMint { _sealed: () },
        xml,
        &out,
    );
    *xml = out;
    (removed, receipt)
}

fn all_direction_types_empty(block: &str) -> bool {
    let mut found = false;
    let mut scan = 0_usize;
    while let Some(rel_start) = block[scan..].find("<direction-type>") {
        found = true;
        let start = scan + rel_start + "<direction-type>".len();
        let Some(close_rel) = block[start..].find("</direction-type>") else { return false; };
        let end = start + close_rel;
        if !block[start..end].trim().is_empty() {
            return false;
        }
        scan = end + "</direction-type>".len();
    }
    found
}

fn direction_block_contains_continue_octave_shift(block: &str) -> bool {
    let mut scan = 0_usize;
    while let Some(rel_start) = block[scan..].find("<octave-shift") {
        let start = scan + rel_start;
        let Some(tag_end_rel) = block[start..].find('>') else {
            return false;
        };
        let tag_end = start + tag_end_rel + 1;
        let shift_tag = &block[start..tag_end];
        if extract_attr_from_opening_tag(shift_tag, "type").as_deref() == Some("continue") {
            return true;
        }
        scan = tag_end;
    }
    false
}

fn direction_words_texts(block: &str) -> Vec<String> {
    let mut texts = Vec::new();
    let mut scan = 0_usize;
    while let Some(rel_start) = block[scan..].find("<words") {
        let start = scan + rel_start;
        let Some(tag_end_rel) = block[start..].find('>') else {
            break;
        };
        let text_start = start + tag_end_rel + 1;
        let Some(close_rel) = block[text_start..].find("</words>") else {
            break;
        };
        let text_end = text_start + close_rel;
        let end = text_end + "</words>".len();
        let text = block[text_start..text_end].trim();
        if !text.is_empty() {
            texts.push(text.to_string());
        }
        scan = end;
    }
    texts
}

fn remove_octave_words_from_direction_block(block: &str) -> (String, usize) {
    let preserve_continue_recue = direction_block_contains_continue_octave_shift(block);
    let mut removed = 0_usize;
    let mut out = String::with_capacity(block.len());
    let mut scan = 0_usize;

    while let Some(rel_start) = block[scan..].find("<words") {
        let start = scan + rel_start;
        let Some(tag_end_rel) = block[start..].find('>') else { break; };
        let text_start = start + tag_end_rel + 1;
        let Some(close_rel) = block[text_start..].find("</words>") else { break; };
        let text_end = text_start + close_rel;
        let end = text_end + "</words>".len();
        let text = block[text_start..text_end].trim();
        if matches!(text, "8va" | "15ma" | "8vb" | "15mb") && !preserve_continue_recue {
            out.push_str(&block[scan..start]);
            removed += 1;
        } else {
            out.push_str(&block[scan..end]);
        }
        scan = end;
    }
    out.push_str(&block[scan..]);
    (out, removed)
}

fn validate_octave_shift_direction_semantics(xml: &str) -> anyhow::Result<OctaveExportStats> {
    validate_octave_shift_direction_semantics_with_layout(xml, false)
}


fn validate_final_layout_aware_octave_shift_direction_semantics(
    xml: &str,
) -> anyhow::Result<OctaveExportStats> {
    validate_octave_shift_direction_semantics_with_layout(xml, true)
}

fn validate_octave_shift_direction_semantics_with_layout(
    xml: &str,
    final_layout_aware: bool,
) -> anyhow::Result<OctaveExportStats> {
    for word in ["<words>8va</words>", "<words>15ma</words>", "<words>8vb</words>", "<words>15mb</words>"] {
        if xml.contains(word) {
            return Err(anyhow!("alte Oktavierungs-Textangabe gefunden: {word}"));
        }
    }

    let mut stats = OctaveExportStats {
        checked_shifts: 0,
        above_shifts: 0,
        below_shifts: 0,
        continue_shifts: 0,
        visible_continue_recues: 0,
        layout_restart_continues: 0,
    };
    let mut layout_restart_direction_starts = BTreeSet::<usize>::new();
    if final_layout_aware {
        let dokument = roxmltree::Document::parse(xml)
            .map_err(|fehler| anyhow!("OctaveShiftExportGuard: finale XML ungueltig: {fehler}"))?;
        for takt in dokument
            .descendants()
            .filter(|knoten| knoten.is_element() && knoten.tag_name().name() == "measure")
        {
            let layout_neustart = takt.children().any(|knoten| {
                knoten.is_element()
                    && knoten.tag_name().name() == "print"
                    && (knoten.attribute("new-system") == Some("yes")
                        || knoten.attribute("new-page") == Some("yes"))
            });
            if layout_neustart {
                for richtung in takt.children().filter(|knoten| {
                    knoten.is_element() && knoten.tag_name().name() == "direction"
                }) {
                    let staff = richtung
                        .children()
                        .find(|kind| kind.is_element() && kind.tag_name().name() == "staff")
                        .and_then(|kind| kind.text())
                        .map(str::trim);
                    let erstes_gepitchtes_ereignis_dieses_staffs = staff.and_then(|staff| {
                        takt.children()
                            .filter(|knoten| {
                                knoten.is_element() && knoten.tag_name().name() == "note"
                            })
                            .find(|note| {
                                let hat_pitch = note.children().any(|kind| {
                                    kind.is_element() && kind.tag_name().name() == "pitch"
                                });
                                let note_staff = note
                                    .children()
                                    .find(|kind| {
                                        kind.is_element() && kind.tag_name().name() == "staff"
                                    })
                                    .and_then(|kind| kind.text())
                                    .map(str::trim);
                                hat_pitch && note_staff == Some(staff)
                            })
                            .map(|note| note.range().start)
                    });
                    if erstes_gepitchtes_ereignis_dieses_staffs
                        .is_some_and(|erste_note| richtung.range().start < erste_note)
                    {
                        layout_restart_direction_starts.insert(richtung.range().start);
                    }
                }
            }
        }
    }
    let mut scan = 0_usize;
    let mut direction_ordinal = 0usize;
    while let Some(rel_start) = xml[scan..].find("<direction") {
        let current_direction_ordinal = direction_ordinal;
        direction_ordinal += 1;
        let start = scan + rel_start;
        let Some(close_rel) = xml[start..].find("</direction>") else { break; };
        let end = start + close_rel + "</direction>".len();
        let block = &xml[start..end];
        let layout_neustart = final_layout_aware
            && layout_restart_direction_starts.contains(&start);
        scan = end;

        if !block.contains("<octave-shift") {
            continue;
        }
        let placement = extract_attr_from_opening_tag(block, "placement");
        let mut shift_scan = 0_usize;
        while let Some(shift_rel) = block[shift_scan..].find("<octave-shift") {
            let shift_start = shift_scan + shift_rel;
            let Some(shift_end_rel) = block[shift_start..].find('>') else { break; };
            let shift_tag = &block[shift_start..shift_start + shift_end_rel + 1];
            shift_scan = shift_start + shift_end_rel + 1;

            let shift_type = extract_attr_from_opening_tag(shift_tag, "type")
                .ok_or_else(|| anyhow!("octave-shift ohne type-Attribut"))?;
            if extract_attr_from_opening_tag(shift_tag, "default-y").is_some() {
                return Err(anyhow!(
                    "OCTAVE_GEOMETRY_AUTHORITY_CONFLICT: Registernotations-Oktavlinie enthaelt unerlaubtes default-y"
                ));
            }
            if shift_type == "stop" {
                continue;
            }
            let size = extract_attr_from_opening_tag(shift_tag, "size")
                .ok_or_else(|| anyhow!("octave-shift ohne size-Attribut"))?;
            if !matches!(size.as_str(), "8" | "15") {
                return Err(anyhow!("octave-shift mit unerwarteter size={size}"));
            }

            if shift_type == "continue" {
                let expected_recue = match (size.as_str(), placement.as_deref()) {
                    ("8", Some("above")) => "8va",
                    ("15", Some("above")) => "15ma",
                    ("8", Some("below")) => "8vb",
                    ("15", Some("below")) => "15mb",
                    _ => {
                        return Err(anyhow!(
                            "octave-shift continue ohne eindeutige Darstellung fuer sichtbaren Re-Cue"
                        ));
                    }
                };
                let words = direction_words_texts(block);
                if layout_neustart {
                    if !words.is_empty() {
                        return Err(anyhow!(
                            "OCTAVE_CONTINUE_RECUE_DUPLICATES_LAYOUT_RESTART: octave-shift continue an finalem System-/Seitenneustart darf keinen zusaetzlichen Words-Re-Cue tragen"
                        ));
                    }
                    stats.layout_restart_continues += 1;
                } else if final_layout_aware && words.is_empty()
                    && crate::registernotation::reader_policy::omission_is_adopted(xml, current_direction_ordinal) {
                    // The unchanged baseline rule is replaced only for this exact
                    // adopted E007 post and its transported continuation ordinal.
                } else {
                    if words.len() != 1
                        || words.first().map(String::as_str) != Some(expected_recue)
                    {
                        return Err(anyhow!(
                            "OCTAVE_CONTINUE_RECUE_MISSING: inner-systemischer octave-shift continue besitzt keinen exakt passenden sichtbaren Re-Cue"
                        ));
                    }
                    stats.visible_continue_recues += 1;
                }
                match placement.as_deref() {
                    Some("above") => stats.above_shifts += 1,
                    Some("below") => stats.below_shifts += 1,
                    _ => {
                        return Err(anyhow!(
                            "octave-shift continue ohne eindeutiges placement above/below"
                        ));
                    }
                }
                stats.checked_shifts += 1;
                stats.continue_shifts += 1;
                continue;
            }
            if !matches!(shift_type.as_str(), "up" | "down") {
                return Err(anyhow!("octave-shift mit unerwartetem type={shift_type}"));
            }
            match (shift_type.as_str(), placement.as_deref()) {
                ("down", Some("above")) => {
                    stats.checked_shifts += 1;
                    stats.above_shifts += 1;
                }
                ("up", Some("below")) => {
                    stats.checked_shifts += 1;
                    stats.below_shifts += 1;
                }
                ("down", Some("below")) | ("up", Some("above")) => {
                    return Err(anyhow!(
                        "OCTAVE_PLACEMENT_AMBIGUOUS: Oktavierungsart und sichtbare Seite widersprechen einander"
                    ));
                }
                _ => return Err(anyhow!("octave-shift ohne eindeutiges placement above/below")),
            }
        }
    }
    Ok(stats)
}

#[cfg(test)]
mod registernotations_export_guard_tests {
    use super::{
        normalize_final_export_xml,
        validate_final_layout_aware_octave_shift_direction_semantics,
        validate_octave_shift_direction_semantics,
    };

    #[test]
    fn untere_registernotation_bleibt_unten_und_ohne_default_y() {
        let mut xml = "<score-partwise><part id=\"P1\"><measure number=\"\
1\"><direction placement=\"below\"><direction-type><octave-shift type=\"up\" size=\"8\" number=\"1\"/></direction-type><staff>2</staff></direction></measure></part></score-partwise>".to_string();
        let vorher = xml.clone();
        normalize_final_export_xml(&mut xml).0.expect("untere Registernotation muss exportierbar bleiben");
        assert_eq!(xml, vorher);
        assert!(xml.contains("placement=\"below\""));
        assert!(!xml.contains("default-y="));
    }

    #[test]
    fn exportguard_akzeptiert_musicxml40_continue_mit_sichtbarem_recue() {
        let mut xml = "<score-partwise><part id=\"P1\"><measure number=\"\
1\"><direction placement=\"above\"><direction-type><octave-shift type=\"down\" size=\"8\" number=\"1\"/></direction-type><staff>1</staff></direction><note><pitch><step>C</step><octave>6</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note><forward><duration>24</duration></forward><direction placement=\"above\"><direction-type><words font-style=\"italic\">8va</words></direction-type><direction-type><octave-shift type=\"continue\" size=\"8\" number=\"1\"/></direction-type><staff>1</staff></direction><note><pitch><step>D</step><octave>6</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note><direction placement=\"above\"><direction-type><octave-shift type=\"stop\" size=\"8\" number=\"1\"/></direction-type><staff>1</staff></direction></measure></part></score-partwise>".to_string();
        let summary = normalize_final_export_xml(&mut xml).0
            .expect("autorisierter Continue-Re-Cue muss den Final-Export-Cleanup ueberleben");
        assert!(summary.contains("0 alte Oktav-Textlabel entfernt"));
        assert!(xml.contains("<words font-style=\"italic\">8va</words>"));
        let stats = validate_octave_shift_direction_semantics(&xml)
            .expect("MusicXML 4.0 continue mit sichtbarem Re-Cue muss exportierbar sein");
        assert_eq!(stats.checked_shifts, 2);
        assert_eq!(stats.continue_shifts, 1);
        assert_eq!(stats.above_shifts, 2);
        assert_eq!(stats.below_shifts, 0);
    }

    #[test]
    fn exportguard_verweigert_continue_wenn_cleanup_keinen_sichtbaren_recue_hinterlaesst() {
        let xml = "<score-partwise><part id=\"P1\"><measure number=\"\
1\"><direction placement=\"above\"><direction-type><octave-shift type=\"continue\" size=\"8\" number=\"1\"/></direction-type><staff>1</staff></direction></measure></part></score-partwise>";
        let fehler = validate_octave_shift_direction_semantics(xml)
            .expect_err("Continue ohne sichtbaren Re-Cue muss final fail-closed bleiben");
        assert!(fehler.to_string().contains("OCTAVE_CONTINUE_RECUE_MISSING"));
    }

    #[test]
    fn finaler_exportguard_akzeptiert_layout_neustart_continue_ohne_words_recue() {
        let xml = "<score-partwise><part id=\"P1\"><measure number=\"\
1\"><print new-system=\"yes\"/><note><pitch><step>C</step><octave>5</octave></pitch><duration>24</duration><voice>1</voice><staff>2</staff></note><direction placement=\"above\"><direction-type><octave-shift type=\"continue\" size=\"8\" number=\"1\"/></direction-type><staff>1</staff></direction><note><pitch><step>D</step><octave>6</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note></measure></part></score-partwise>";
        let stats = validate_final_layout_aware_octave_shift_direction_semantics(xml)
            .expect("finaler Layout-Neustart muss continue ohne zusaetzlichen Words-Re-Cue akzeptieren");
        assert_eq!(stats.continue_shifts, 1);
        assert_eq!(stats.visible_continue_recues, 0);
        assert_eq!(stats.layout_restart_continues, 1);
    }

    #[test]
    fn finaler_exportguard_behaelt_spaeteren_inneren_recue_im_restart_takt() {
        let xml = "<score-partwise><part id=\"P1\"><measure number=\"\
1\"><print new-system=\"yes\"/><note><pitch><step>C</step><octave>5</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note><direction placement=\"above\"><direction-type><words font-style=\"italic\">8va</words></direction-type><direction-type><octave-shift type=\"continue\" size=\"8\" number=\"1\"/></direction-type><staff>1</staff></direction></measure></part></score-partwise>";
        let stats = validate_final_layout_aware_octave_shift_direction_semantics(xml)
            .expect("spaeterer innerer Continue im Restart-Takt braucht weiterhin seinen sichtbaren Re-Cue");
        assert_eq!(stats.continue_shifts, 1);
        assert_eq!(stats.visible_continue_recues, 1);
        assert_eq!(stats.layout_restart_continues, 0);
    }

    #[test]
    fn finaler_exportguard_verweigert_doppelten_recue_am_layout_neustart() {
        let xml = "<score-partwise><part id=\"P1\"><measure number=\"\
1\"><print new-page=\"yes\"/><direction placement=\"above\"><direction-type><words font-style=\"italic\">8va</words></direction-type><direction-type><octave-shift type=\"continue\" size=\"8\" number=\"1\"/></direction-type><staff>1</staff></direction><note><pitch><step>D</step><octave>6</octave></pitch><duration>24</duration><voice>1</voice><staff>1</staff></note></measure></part></score-partwise>";
        let fehler = validate_final_layout_aware_octave_shift_direction_semantics(xml)
            .expect_err("finaler Layout-Neustart darf keinen zusaetzlichen Words-Re-Cue tragen");
        assert!(fehler
            .to_string()
            .contains("OCTAVE_CONTINUE_RECUE_DUPLICATES_LAYOUT_RESTART"));
    }

    #[test]
    fn exportguard_verweigert_spaete_default_y_oktavgeometrie() {
        let xml = "<score-partwise><part id=\"P1\"><measure number=\"\
1\"><direction placement=\"above\"><direction-type><octave-shift type=\"down\" size=\"8\" number=\"1\" default-y=\"54\"/></direction-type><staff>1</staff></direction></measure></part></score-partwise>";
        let fehler = validate_octave_shift_direction_semantics(xml)
            .expect_err("spaete Oktav-default-y-Geometrie muss fail-closed bleiben");
        assert!(fehler.to_string().contains("OCTAVE_GEOMETRY_AUTHORITY_CONFLICT"));
    }
}

fn extract_attr_from_opening_tag(fragment: &str, attr: &str) -> Option<String> {
    let end = fragment.find('>').unwrap_or(fragment.len());
    let opening = &fragment[..end];
    let marker = format!("{attr}=\"");
    let start = opening.find(&marker)? + marker.len();
    let stop = start + opening[start..].find('"')?;
    Some(opening[start..stop].to_string())
}

fn collect_measure_note_fragments(measure: &str) -> Vec<String> {
    let mut notes = Vec::new();
    let mut scan = 0_usize;
    while let Some(rel_start) = measure[scan..].find("<note") {
        let start = scan + rel_start;
        let Some(close_rel) = measure[start..].find("</note>") else { break; };
        let end = start + close_rel + "</note>".len();
        notes.push(measure[start..end].to_string());
        scan = end;
    }
    notes
}

fn midi_from_note_fragment(note: &str) -> Option<i32> {
    if note.contains("<rest") || !note.contains("<pitch>") {
        return None;
    }
    let step = extract_first_text_from_fragment(note, "step")?;
    let alter = extract_first_text_from_fragment(note, "alter")
        .and_then(|value| value.trim().parse::<i32>().ok())
        .unwrap_or(0);
    let octave = extract_first_text_from_fragment(note, "octave")?.trim().parse::<i32>().ok()?;
    midi_for_pitch(&step, alter, octave)
}

fn midi_for_pitch(step: &str, alter: i32, octave: i32) -> Option<i32> {
    let base = match step.trim() {
        "C" => 0,
        "D" => 2,
        "E" => 4,
        "F" => 5,
        "G" => 7,
        "A" => 9,
        "B" => 11,
        _ => return None,
    };
    Some((octave + 1) * 12 + base + alter)
}

fn extract_first_text_from_fragment(text: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = text.find(&open)? + open.len();
    let end = text[start..].find(&close)? + start;
    Some(text[start..end].trim().to_string())
}

/// Expression polish transports the selected tempo through the existing E036 owner.
fn apply_expression_polish(
    xml: &mut String,
    tempo_decision: Option<&crate::reference::OpeningTempoDecision>,
    opening_tempo: Option<&AuthoredOpeningTempo>,
) -> anyhow::Result<master_state_identity::OwnerReceipts> {
    let mut receipts = master_state_identity::OwnerReceipts::default();
    if let Some(mark) = opening_tempo {
        let (locator, direction) = authored_opening_tempo_direction(xml, mark)?;
        let (_, receipt) = insert_direction_into_measure(xml, &locator, &direction);
        let receipt = receipt.ok_or_else(|| anyhow!("Anfangstempo wurde nicht in die Partitur übernommen"))?;
        receipts.push_additive(Some(receipt));
        return Ok(receipts);
    }

    if let Some(crate::reference::OpeningTempoDecision::Measured { mark, .. }) = tempo_decision
        && let Some(measure) = crate::structural_write_authority::first_structural_measure_locator(xml)
    {
        receipts.append(insert_tempo_words_direction_into_measure(xml, &measure, mark).1);
    }
    Ok(receipts)
}

enum OpeningTempoSurface {
    Bound { visible: bool, playback: bool },
    Conflict,
    Unbound,
}

fn positive_tempo_rate(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok().filter(|v| v.is_finite() && *v > 0.0)
}

fn written_tempo_rate(text: &str) -> Option<(f64, bool)> {
    let text = text.trim();
    let approximate = text.starts_with("ca.");
    let rate = positive_tempo_rate(text.strip_prefix("ca.").unwrap_or(text))?;
    Some((rate, approximate))
}

fn legacy_tempo_words(text: &str) -> Option<(&'static str, bool, &str)> {
    let (label, rate) = text.split_once('=')?;
    let label = label.trim();
    let undotted = label.strip_suffix('.').or_else(|| label.strip_suffix('𝅭'));
    let unit = match undotted.unwrap_or(label).trim_end() {
        "𝅝" => "whole",
        "𝅗𝅥" => "half",
        "♩" => "quarter",
        "♪" | "𝅘𝅥𝅮" => "eighth",
        "𝅘𝅥𝅯" => "16th",
        "𝅘𝅥𝅰" => "32nd",
        "𝅘𝅥𝅱" => "64th",
        "𝅘𝅥𝅲" => "128th",
        _ => return None,
    };
    Some((unit, undotted.is_some(), rate))
}

fn tempo_quarters_per_beat(unit: &str, dotted: bool) -> Option<f64> {
    let denominator = match unit {
        "whole" => 1,
        "half" => 2,
        "quarter" => 4,
        "eighth" => 8,
        "16th" => 16,
        "32nd" => 32,
        "64th" => 64,
        "128th" => 128,
        "256th" => 256,
        "512th" => 512,
        "1024th" => 1024,
        _ => return None,
    };
    Some(if dotted { 6.0 } else { 4.0 } / f64::from(denominator))
}

fn read_opening_tempo_surface(
    xml: &str,
    mark: &crate::reference::TempoMark,
) -> OpeningTempoSurface {
    let Ok(document) = roxmltree::Document::parse(xml) else {
        return OpeningTempoSurface::Unbound;
    };
    let mut parts = document.root_element().children().filter(|n| n.has_tag_name("part"));
    let Some(part) = parts.next() else {
        return OpeningTempoSurface::Unbound;
    };
    if parts.next().is_some() {
        return OpeningTempoSurface::Unbound;
    }
    let Some(opening) = part.children().find(|n| n.has_tag_name("measure")) else {
        return OpeningTempoSurface::Unbound;
    };
    let near = |observed: f64, expected: f64| (observed - expected).abs() < 0.001;
    let display_matches = |unit: &str, dotted: bool, value: (f64, bool)| {
        unit == mark.beat_unit && dotted == mark.dotted
            && near(value.0, f64::from(mark.per_minute)) && value.1 == mark.approximate
    };
    let mut visible = false;
    let mut playback = false;
    for sound in opening.descendants().filter(|n| n.has_tag_name("sound")) {
        if let Some(raw) = sound.attribute("tempo") {
            if !positive_tempo_rate(raw).is_some_and(|quarter_bpm| near(quarter_bpm, mark.quarter_bpm)) {
                return OpeningTempoSurface::Conflict;
            }
            playback = true;
        }
    }
    for direction in opening.children().filter(|n| n.has_tag_name("direction")) {
        let hidden = direction.attribute("print-object") == Some("no");
        for node in direction.descendants().filter(roxmltree::Node::is_element) {
            let text = |tag: &str| node.children().find(|n| n.has_tag_name(tag)).and_then(|n| n.text());
            let shown = !hidden && node.attribute("print-object") != Some("no");
            match node.tag_name().name() {
                "metronome" => {
                    let Some(unit) = text("beat-unit") else {
                        return OpeningTempoSurface::Conflict;
                    };
                    let Some(rate) = text("per-minute").and_then(written_tempo_rate) else {
                        return OpeningTempoSurface::Conflict;
                    };
                    let dots = node.children().filter(|n| n.has_tag_name("beat-unit-dot")).count();
                    if dots > 1 {
                        return OpeningTempoSurface::Conflict;
                    }
                    let dotted = dots == 1;
                    let metronome_playback = !rate.1 && tempo_quarters_per_beat(unit, dotted)
                        .is_some_and(|scale| near(rate.0 * scale, mark.quarter_bpm));
                    if shown {
                        if !display_matches(unit, dotted, rate) {
                            return OpeningTempoSurface::Conflict;
                        }
                        visible = true;
                    } else if !metronome_playback {
                        return OpeningTempoSurface::Conflict;
                    }
                    playback |= metronome_playback;
                }
                "words" if shown => {
                    if let Some((unit, dotted, raw_rate)) = node.text().and_then(legacy_tempo_words) {
                        if !written_tempo_rate(raw_rate).is_some_and(|rate| display_matches(unit, dotted, rate)) {
                            return OpeningTempoSurface::Conflict;
                        }
                        visible = true;
                    }
                }
                _ => {}
            }
        }
    }
    OpeningTempoSurface::Bound { visible, playback }
}

fn insert_tempo_words_direction_into_measure(
    xml: &mut String,
    measure: &crate::structural_write_authority::StructuralMeasureLocator,
    mark: &crate::reference::TempoMark,
) -> (usize, master_state_identity::OwnerReceipts) {
    let mut receipts = master_state_identity::OwnerReceipts::default();
    let OpeningTempoSurface::Bound { visible, playback } = read_opening_tempo_surface(xml, mark)
    else {
        return (0, receipts);
    };
    if visible && playback {
        return (0, receipts);
    }

    // One E036 direction supplies whichever representation is missing.
    // An approximate display is text within the metronome rate, while sound uses raw quarter BPM.
    let display_xml = if visible {
        "          <words></words>".to_string()
    } else {
        let unit = mark.beat_unit;
        let dot = if mark.dotted { "<beat-unit-dot/>" } else { "" };
        let qualifier = if mark.approximate { "ca. " } else { "" };
        format!(
            "          <metronome default-x=\"0\" default-y=\"88\" font-size=\"11\" font-weight=\"bold\"><beat-unit>{unit}</beat-unit>{dot}<per-minute>{qualifier}{}</per-minute></metronome>",
            mark.per_minute,
        )
    };
    let playback_xml = if playback {
        String::new()
    } else {
        format!("        <sound tempo=\"{}\"/>\n", mark.quarter_bpm)
    };
    let marker = if visible {
        "etuschlopf_playback_tempo"
    } else {
        "etuschlopf_visible_tempo"
    };
    let direction = format!(
        "      <!-- {marker} -->\n      <direction placement=\"above\">\n        <direction-type>\n{display_xml}\n        </direction-type>\n        <staff>1</staff>\n{playback_xml}      </direction>\n"
    );
    let (inserted, receipt) = insert_direction_into_measure(xml, measure, &direction);
    receipts.push_additive(receipt);
    (inserted, receipts)
}

#[cfg(test)]
#[path = "../../tests/fixtures/synthetic/wav_metronome_construction.rs"]
mod wav_metronome_construction_tests;

fn insert_direction_into_measure(
    xml: &mut String,
    measure: &crate::structural_write_authority::StructuralMeasureLocator,
    direction: &str,
) -> (usize, Option<master_state_identity::AdditiveTransformationReceipt>) {
    crate::structural_write_authority::insert_direction_into_measure_authorized(xml, measure, direction)
}


/// Final notation polish guard. A wrapper only: it returns the receipts of its
/// inner owners (#5 note visibility, #6 allowed range removal) in application
/// order and mints none of its own.
fn apply_final_notation_polish_guard(xml: &mut String) -> master_state_identity::OwnerReceipts {
    let _detail = crate::audit_only::performance_timings::ScopedCallTiming::current("FinalNotationPolishGuard", "");
    let mut receipts = master_state_identity::OwnerReceipts::default();
    receipts.append(hide_exact_duplicate_visible_noteheads(xml).1);

    // Each existing owner closes its own domain in one visit. Clef-only
    // deletions cannot invalidate retained endpoints or create a new empty
    // visible-pitch interval; no outer fixed-point repair is necessary.
    receipts.append(remove_orphan_slur_and_tie_endpoints(xml).1);
    receipts.push_exact(prune_rest_only_staff2_clef_noops(xml).1);
    receipts.push_exact(prune_redundant_lower_staff_clefs(xml).1);

    receipts
}

pub(crate) struct RenderRow19BlockMint { _private: () }

pub(crate) struct RenderRow54BlockMint { _private: () }

#[cfg(test)]
#[path = "../../tests/unit/selected_master_notation_journal.rs"]
mod selected_master_notation_journal_tests;

#[cfg(test)]
#[path = "../../tests/unit/notation_endpoint_cleanup_adoption.rs"]
mod notation_endpoint_cleanup_adoption_tests;

#[cfg(test)]
#[path = "../../tests/unit/preserving_representation_receipt_custody.rs"]
pub(crate) mod preserving_representation_receipt_custody_tests;

#[cfg(test)]
#[path = "../../tests/unit/register_tie_boundary_owner.rs"]
mod register_tie_boundary_owner;

#[cfg(test)]
mod same_beat_existing_beam_edge_protection_tests {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/support/same_beat_existing_beam_edge_protection.rs"));
}

#[cfg(test)]
mod bridge_frozen_voice_compatibility_tests {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/support/bridge_frozen_voice_compatibility.rs"));
}

fn append_external_feedback_closure_render_write_section(
    out: &mut String,
    audit: &ExternalFeedbackClosureRenderWriteAudit,
) {
    out.push_static_section_header_v795("\nEXTERNAL-FEEDBACK-CLOSURE-RENDER-WRITE", "----------------------------------------");
    out.push_format_args(format_args!(
        "CommittedCrossStaffBeamProjection: Attempted {}; Written {}; CrossStaffBeamGroups {}; BeamRows {}; BeamLevel1Rows {}; BeamLevel2Rows {}; NoteCountBeforeAfter {}/{}; ParseAfter {}; SoundingStable {}; Urteil {}.\n",
        yes_no(audit.attempted), yes_no(audit.written), audit.cross_staff_beam_groups,
        audit.beam_rows_written, audit.beam_level1_rows, audit.beam_level2_rows,
        audit.note_count_before, audit.note_count_after, yes_no(audit.parse_after_ok),
        yes_no(audit.sounding_stable), audit.verdict,
    ));
}

#[cfg(test)]
mod behind_bars_beam_single_owner_tests {
    use super::{
        structural_metric_beam_hierarchy_plan,
        structural_beam_group_needs_owned_plan_normalization,
        partial_beat_rewrite_owned_beam_levels,
        PartialBeatNoteInfo,
        PartialBeatRawNote,
    };
    fn info(index: usize, start: i64) -> PartialBeatNoteInfo {
        PartialBeatNoteInfo {
            index,
            cursor_run: Some(0),
            start,
            duration: 24,
            staff: "1".to_string(),
            voice: "1".to_string(),
            note_type: "16th".to_string(),
            is_rest: false,
            is_chord: false,
            is_hidden: false,
            existing_beams: 2,
        }
    }

    fn typed_info(
        index: usize,
        start: i64,
        duration: i64,
        note_type: &str,
    ) -> PartialBeatNoteInfo {
        PartialBeatNoteInfo {
            index,
            cursor_run: Some(0),
            start,
            duration,
            staff: "1".to_string(),
            voice: "1".to_string(),
            note_type: note_type.to_string(),
            is_rest: false,
            is_chord: false,
            is_hidden: false,
            existing_beams: 0,
        }
    }

    fn upper_plan_rows(
        infos: &[PartialBeatNoteInfo],
    ) -> Vec<(usize, u8, &'static str)> {
        let group = infos.iter().collect::<Vec<_>>();
        structural_metric_beam_hierarchy_plan(&group, 2)
            .expect("upper plan")
            .edits()
            .iter()
            .copied()
            .map(|edit| {
                (
                    edit.event_ordinal(),
                    edit.level(),
                    edit.state().as_musicxml_text(),
                )
            })
            .collect()
    }
    #[test]
    fn already_normalized_pair_is_idempotent() {
        let first = r#"<note><pitch><step>C</step><octave>5</octave></pitch><duration>24</duration><type>16th</type><voice>1</voice><staff>1</staff><beam number="1">begin</beam><beam number="2">begin</beam></note>"#;
        let second = r#"<note><pitch><step>D</step><octave>5</octave></pitch><duration>24</duration><type>16th</type><voice>1</voice><staff>1</staff><beam number="1">end</beam><beam number="2">end</beam></note>"#;
        let raw = vec![
            PartialBeatRawNote { start: 0, end: first.len(), text: first.to_string() },
            PartialBeatRawNote { start: 100, end: 100 + second.len(), text: second.to_string() },
        ];
        let infos = [info(0, 0), info(100, 24)];
        let group = vec![&infos[0], &infos[1]];
        let plan = structural_metric_beam_hierarchy_plan(&group, 2).expect("upper plan");
        assert!(!structural_beam_group_needs_owned_plan_normalization(
            &raw, &group, &plan, 2
        ));
    }
    #[test]
    fn missing_beams_require_normalization() {
        let first = r"<note><pitch><step>C</step><octave>5</octave></pitch><duration>24</duration><type>16th</type><voice>1</voice><staff>1</staff></note>";
        let second = r"<note><pitch><step>D</step><octave>5</octave></pitch><duration>24</duration><type>16th</type><voice>1</voice><staff>1</staff></note>";
        let raw = vec![
            PartialBeatRawNote { start: 0, end: first.len(), text: first.to_string() },
            PartialBeatRawNote { start: 100, end: 100 + second.len(), text: second.to_string() },
        ];
        let infos = [info(0, 0), info(100, 24)];
        let group = vec![&infos[0], &infos[1]];
        let plan = structural_metric_beam_hierarchy_plan(&group, 2).expect("upper plan");
        assert!(structural_beam_group_needs_owned_plan_normalization(
            &raw, &group, &plan, 2
        ));
    }

    #[test]
    fn upper_plan_stops_secondary_before_trailing_eighth() {
        let infos = vec![
            typed_info(0, 0, 24, "16th"),
            typed_info(100, 24, 24, "16th"),
            typed_info(200, 48, 48, "eighth"),
        ];
        assert_eq!(
            upper_plan_rows(&infos),
            vec![
                (0, 1, "begin"),
                (0, 2, "begin"),
                (1, 1, "continue"),
                (1, 2, "end"),
                (2, 1, "end"),
            ]
        );
    }

    #[test]
    fn upper_plan_starts_secondary_after_leading_eighth() {
        let infos = vec![
            typed_info(0, 0, 48, "eighth"),
            typed_info(100, 48, 24, "16th"),
            typed_info(200, 72, 24, "16th"),
        ];
        assert_eq!(
            upper_plan_rows(&infos),
            vec![
                (0, 1, "begin"),
                (1, 1, "continue"),
                (1, 2, "begin"),
                (2, 1, "end"),
                (2, 2, "end"),
            ]
        );
    }

    #[test]
    fn upper_plan_keeps_four_sixteenths_fully_secondary_beamed() {
        let infos = vec![
            typed_info(0, 0, 24, "16th"),
            typed_info(100, 24, 24, "16th"),
            typed_info(200, 48, 24, "16th"),
            typed_info(300, 72, 24, "16th"),
        ];
        let rows = upper_plan_rows(&infos);
        assert_eq!(rows.iter().filter(|(_, level, _)| *level == 1).count(), 4);
        assert_eq!(rows.iter().filter(|(_, level, _)| *level == 2).count(), 4);
    }

    #[test]
    fn upper_plan_does_not_expand_authority_to_tertiary_or_quaternary_levels() {
        let infos = vec![
            typed_info(0, 0, 12, "32nd"),
            typed_info(100, 12, 12, "32nd"),
            typed_info(200, 24, 6, "64th"),
            typed_info(300, 30, 6, "64th"),
        ];
        let rows = upper_plan_rows(&infos);
        assert!(rows.iter().all(|(_, level, _)| *level <= 2));
        assert_eq!(rows.iter().filter(|(_, level, _)| *level == 2).count(), 4);
    }

    #[test]
    fn upper_rewrite_preserves_existing_higher_beam_levels() {
        let raw = r#"<note><pitch><step>C</step><octave>5</octave></pitch><duration>6</duration><type>64th</type><voice>1</voice><staff>1</staff><beam number="1">continue</beam><beam number="2">continue</beam><beam number="3">begin</beam><beam number="4">forward hook</beam></note>"#;
        let normalized = partial_beat_rewrite_owned_beam_levels(
            raw,
            &[(1, "begin"), (2, "end")],
            2,
        )
        .expect("owned-level rewrite");
        assert!(normalized.contains(r#"<beam number="1">begin</beam>"#));
        assert!(normalized.contains(r#"<beam number="2">end</beam>"#));
        assert!(normalized.contains(r#"<beam number="3">begin</beam>"#));
        assert!(normalized.contains(r#"<beam number="4">forward hook</beam>"#));
    }

    #[test]
    fn upper_plan_does_not_invent_secondary_beam_for_isolated_short_note() {
        let infos = vec![
            typed_info(0, 0, 48, "eighth"),
            typed_info(100, 48, 24, "16th"),
            typed_info(200, 72, 24, "eighth"),
        ];
        let rows = upper_plan_rows(&infos);
        assert!(rows.iter().all(|(_, level, _)| *level == 1));
    }

    #[test]
    fn shared_metric_hierarchy_plan_preserves_early_four_level_semantics() {
        let infos = [
            typed_info(0, 0, 6, "64th"),
            typed_info(100, 6, 6, "64th"),
            typed_info(200, 12, 12, "32nd"),
            typed_info(300, 24, 24, "16th"),
        ];
        let group = infos.iter().collect::<Vec<_>>();
        let plan = structural_metric_beam_hierarchy_plan(&group, 4).expect("shared plan");
        let rows = plan
            .edits()
            .iter()
            .copied()
            .map(|edit| (edit.event_ordinal(), edit.level(), edit.state().as_musicxml_text()))
            .collect::<Vec<_>>();
        assert_eq!(rows.iter().filter(|(_, level, _)| *level == 1).count(), 4);
        assert_eq!(rows.iter().filter(|(_, level, _)| *level == 2).count(), 4);
        assert_eq!(rows.iter().filter(|(_, level, _)| *level == 3).count(), 3);
        assert_eq!(rows.iter().filter(|(_, level, _)| *level == 4).count(), 2);
    }


    #[test]
    fn mixed_upper_group_uses_same_plan_for_detection() {
        let first = r#"<note><pitch><step>C</step><octave>5</octave></pitch><duration>24</duration><type>16th</type><voice>1</voice><staff>1</staff><beam number="1">begin</beam><beam number="2">begin</beam></note>"#;
        let second = r#"<note><pitch><step>D</step><octave>5</octave></pitch><duration>24</duration><type>16th</type><voice>1</voice><staff>1</staff><beam number="1">continue</beam><beam number="2">end</beam></note>"#;
        let third = r#"<note><pitch><step>E</step><octave>5</octave></pitch><duration>48</duration><type>eighth</type><voice>1</voice><staff>1</staff><beam number="1">end</beam></note>"#;
        let raw = vec![
            PartialBeatRawNote { start: 0, end: first.len(), text: first.to_string() },
            PartialBeatRawNote { start: 100, end: 100 + second.len(), text: second.to_string() },
            PartialBeatRawNote { start: 200, end: 200 + third.len(), text: third.to_string() },
        ];
        let infos = [
            typed_info(0, 0, 24, "16th"),
            typed_info(100, 24, 24, "16th"),
            typed_info(200, 48, 48, "eighth"),
        ];
        let group = infos.iter().collect::<Vec<_>>();
        let plan = structural_metric_beam_hierarchy_plan(&group, 2).expect("upper plan");
        assert!(!structural_beam_group_needs_owned_plan_normalization(
            &raw, &group, &plan, 2
        ));
    }
}

#[cfg(test)]
#[path = "../../tests/unit/register_common_span_owner.rs"]
mod register_common_span_owner_tests;

#[cfg(test)]
mod joint_register_preview_parse_reuse_tests {
    use super::*;
    #[test]
    fn exact_memo_preserves_complete_results_collisions_unknown_and_epochs() {
        let plain = proposal(Vec::new());
        let shifted = proposal(vec![plan()]);
        let mut missing = plan(); missing.teil = "absent".into();
        let missing = proposal(vec![missing]);
        let mut metadata = shifted.clone(); metadata.kontaktfusionen += 1;
        let proposals = [plain, shifted, missing, metadata];
        // All four deliberately share one fingerprint. Distinct full proposals
        // must remain distinct entries even when their measured costs coincide.
        for initial in ["F", "G"] {
            let source = score("memo-relocated", initial);
            let input = JointRegisterPreviewInput::new(&source);
            assert!(!parent_preview(&source, &proposals[0]).unwrap().is_empty());
            for p in proposals.iter().chain(proposals.iter().rev()) {
                assert_eq!(input.evaluate(p), parent_preview(&source, p).ok());
            }
            let memo = input.costs.borrow();
            assert_eq!((memo.requests, memo.hits, memo.entries), (8, 4, 4));
        }
        let invalid = JointRegisterPreviewInput::new("<score-partwise>");
        assert_eq!(invalid.evaluate(&proposals[0]), None);
        assert_eq!(invalid.evaluate(&proposals[0]), None);
        assert_eq!(invalid.costs.borrow().hits, 1);
        let empty_source = "<score-partwise/>";
        let empty = JointRegisterPreviewInput::new(empty_source);
        assert_eq!(empty.evaluate(&proposals[0]), Some(BTreeMap::new()));
        assert_eq!(empty.evaluate(&proposals[0]), Some(BTreeMap::new()));
        assert_eq!(empty.costs.borrow().hits, 1);
    }
    #[test]
    fn memo_limits_only_disable_storage_and_preserve_full_evaluation() {
        let source = score("bounded", "F");
        let proposals = [proposal(Vec::new()), proposal(vec![plan()])];
        for (entries, bytes) in [(0, usize::MAX), (1, usize::MAX), (100, 0)] {
            let input = JointRegisterPreviewInput::new(&source);
            *input.costs.borrow_mut() = JointRegisterPreviewMemo::new(entries, bytes);
            for p in proposals.iter().chain(proposals.iter().rev()) {
                assert_eq!(input.evaluate(p), parent_preview(&source, p).ok());
            }
            let memo = input.costs.borrow();
            assert!(memo.entries <= entries);
            assert!(memo.payload_bytes <= bytes);
            assert!(memo.capacity_bypasses > 0);
            assert_eq!(memo.hits, usize::from(entries == 1));
        }
    }
    fn generated_comparison_source() -> String {
        let mut source = String::from("<score-partwise><part id=\"synthetic\">");
        for ordinal in 0..12 {
            source.push_str(&format!("<measure number=\"{}\">", ordinal + 701));
            if ordinal == 0 {
                source.push_str("<attributes><divisions>96</divisions><time><beats>4</beats><beat-type>4</beat-type></time><staves>2</staves><clef number=\"1\"><sign>G</sign><line>2</line></clef><clef number=\"2\"><sign>F</sign><line>4</line></clef></attributes>");
            }
            let octave = if ordinal % 2 == 0 { 8 } else { 3 };
            for _ in 0..4 {
                source.push_str(&format!("<note><pitch><step>C</step><octave>{octave}</octave></pitch><duration>96</duration><voice>2</voice><type>quarter</type><staff>2</staff></note>"));
            }
            source.push_str("</measure>");
        }
        source.push_str("</part></score-partwise>");
        source
    }
    #[test]
    fn actual_original_owner_selects_identical_complete_proposal_with_memo() {
        let _lock = crate::registernotation::sperre_fuer_tests();
        let source = generated_comparison_source();
        let mut selected = Vec::new();
        let mut visited = Vec::new();
        for mode in ["original", "exact-memo", "bounded"] {
            crate::registernotation::loesche();
            crate::registernotation::beobachte_vor_k00(&source);
            let initial = crate::registernotation::sichtmaterialisierungsauftrag().unwrap();
            assert!(initial.plaene.len() > 1, "exercise the actual multi-span comparison");
            let input = JointRegisterPreviewInput::new(&source);
            let visits = std::cell::RefCell::new(Vec::new());
            crate::registernotation::vergleiche_gebundene_lesekurse_mit_schreibsicht(&source, &source, false, |p, limit| {
                visits.borrow_mut().push(p.clone());
                match mode {
                    "original" => parent_preview(&source, p).ok(),
                    "exact-memo" => input.evaluate(p),
                    _ => input.evaluate_comparison(p, limit),
                }
            }).unwrap();
            selected.push(crate::registernotation::sichtmaterialisierungsauftrag().unwrap());
            visited.push(visits.into_inner());
        }
        assert_eq!(selected[0], selected[1]);
        assert_eq!(visited[0], visited[1]);
        assert_eq!(selected[0], selected[2]);
        assert_eq!(visited[0], visited[2]);
        crate::registernotation::loesche();
    }
    #[test]
    fn losing_bound_applies_to_the_same_part_and_keeps_equal_cost_out() {
        let source = score("threshold", "F");
        let p = proposal(Vec::new());
        let exact = parent_preview(&source, &p).unwrap();
        let value = exact["synthetic"].total;
        for next in [None, Some(("synthetic", value + 1)), Some(("another-part", value))] {
            let input = JointRegisterPreviewInput::new(&source);
            assert_eq!(input.evaluate_comparison(&p, Some(("synthetic", value))), None);
            assert_eq!(input.evaluate_comparison(&p, Some(("synthetic", value - 1))), None);
            assert_eq!(input.costs.borrow().skipped_readbacks, 1);
            assert_eq!(input.costs.borrow().hits, 1);
            assert_eq!(input.evaluate_comparison(&p, next).as_ref(), Some(&exact));
        }
    }

    #[test]
    fn duplicate_part_ids_use_the_original_cost_overwrite_order() {
        let source = score("first", "F");
        let other = score("second", "G");
        let second_part = other.trim_start_matches("<score-partwise>").trim_end_matches("</score-partwise>");
        let duplicate = source.replace("</score-partwise>", &format!("{second_part}</score-partwise>"));
        let p = proposal(Vec::new());
        let exact = parent_preview(&duplicate, &p).unwrap();
        assert!(exact.contains_key("synthetic"));
        let input = JointRegisterPreviewInput::new(&duplicate);
        assert_eq!(input.evaluate_comparison(&p, Some(("synthetic", i64::MIN))).as_ref(), Some(&exact));
        assert_eq!(input.costs.borrow().skipped_readbacks, 0);
    }
    #[test]
    #[ignore = "manual synthetic timing only; no native corpus runtime claim"]
    fn exact_preview_memo_synthetic_timing() {
        let source = generated_comparison_source();
        let proposals = (0..6).map(|index| {
            let mut p = plan();
            p.beginn_takt_ordinal = index * 2 + 1;
            p.ende_takt_ordinal = p.beginn_takt_ordinal;
            proposal(vec![p])
        }).collect::<Vec<_>>();
        let reference = JointRegisterPreviewInput::new(&source);
        let started = std::time::Instant::now();
        let mut expected = Vec::new();
        for p in proposals.iter().cycle().take(180) {
            let cost = gemeinsame_registerkurs_gegenrechnung(&reference, p).ok();
            assert!(cost.as_ref().is_some_and(|map| !map.is_empty()));
            expected.push(cost);
        }
        let parent = started.elapsed();
        let cached = JointRegisterPreviewInput::new(&source);
        let started = std::time::Instant::now();
        for (p, expected) in proposals.iter().cycle().zip(expected).take(180) {
            assert_eq!(cached.evaluate(p), expected);
        }
        let elapsed = started.elapsed();
        assert_eq!(cached.costs.borrow().hits, 174);
        println!("JointRegisterPreviewMemoSynthetic: Requests=180; Evaluated=6; Hits=174; ParentMs={}; MemoMs={}; FullCostsEqual=true; NativeCorpusClaim=none", parent.as_millis(), elapsed.as_millis());
    }
fn parent_preview(
    source: &str,
    proposal: &crate::registernotation::RegisternotationsSichtmaterialisierungsauftrag,
) -> anyhow::Result<BTreeMap<String, crate::registernotation::JointLowerCourseCost>> {
    let directions = registernotationsrichtungen_aus_sichtauftrag(source, &proposal.plaene)?;
    let document = roxmltree::Document::parse(source)?;
    let mut fragments = Vec::new();
    let mut previous = 0;
    for part in document.root_element().children().filter(|n| n.has_tag_name("part")) {
        let id = part.attribute("id").ok_or_else(|| anyhow!("joint course part identity missing"))?;
        for (index, measure) in part.children().filter(|n| n.has_tag_name("measure")).enumerate() {
            let range = measure.range();
            let local = directions.iter().filter(|d| d.teil == id && d.takt_ordinal == index + 1).cloned().collect::<Vec<_>>();
            let original = &source[range.clone()];
            let octave = if local.is_empty() { original.to_owned() }
                else { registernotationsrichtungen_in_takt(original, &local)?.0 };
            fragments.push(source[previous..range.start].to_owned());
            fragments.push(octave);
            previous = range.end;
        }
    }
    fragments.push(source[previous..].to_owned());
    let octave_preview = fragments.concat();
    let mut state = LowerStaffClefState::Bass;
    let mut scan = 0;
    let mut previous = 0;
    let mut prepared = Vec::new();
    // Match the next original owner's measure traversal and carried state too.
    while let Some((start, end, _)) = find_next_measure_bounds(&octave_preview, scan) {
        let measure = lower_staff_clef_measure(&octave_preview[start..end], state);
        state = measure.state;
        prepared.push(octave_preview[previous..start].to_owned());
        prepared.push(measure.xml);
        previous = end;
        scan = end;
    }
    prepared.push(octave_preview[previous..].to_owned());
    Ok(crate::structural_write_authority::RustigClefSurfaceDecision::joint_lower_course_measurements(&prepared.concat()))
}


    fn proposal(plans: Vec<crate::registernotation::RegisternotationsMaterialisierungsPlan>) -> crate::registernotation::RegisternotationsSichtmaterialisierungsauftrag {
        crate::registernotation::RegisternotationsSichtmaterialisierungsauftrag {
            semantische_plaene: plans.len(), kontaktfusionen: 0, stille_bruecken: 0,
            plaene: plans, semantischer_plan_fingerabdruck: String::new(), sicht_fingerabdruck: String::new(),
        }
    }
    fn score(label: &str, initial: &str) -> String {
        let note = "<note><pitch><step>C</step><octave>6</octave></pitch><duration>96</duration><voice>lower</voice><type>quarter</type><staff>2</staff></note>";
        format!("<score-partwise><part id=\"synthetic\"><measure number=\"{label}\"><attributes><divisions>96</divisions><time><beats>4</beats><beat-type>4</beat-type></time><staves>2</staves><clef number=\"1\"><sign>G</sign><line>2</line></clef><clef number=\"2\"><sign>{initial}</sign><line>{}</line></clef></attributes>{}</measure><measure number=\"{label}-next\">{}</measure></part></score-partwise>", if initial == "F" {4} else {2}, note.repeat(4), note.repeat(4))
    }
    fn plan() -> crate::registernotation::RegisternotationsMaterialisierungsPlan {
        crate::registernotation::RegisternotationsMaterialisierungsPlan {
            teil: "synthetic".into(), beginn_takt_ordinal: 1, ende_takt_ordinal: 2, system: "2".into(),
            beginn_einsatz: 0, ende_einsatz: 384,
            darstellung: crate::registernotation::RegisternotationsDarstellung::Achtva,
            sichtwiederholungen: Vec::new(),
        }
    }
    fn compare(source: &str, proposals: &[crate::registernotation::RegisternotationsSichtmaterialisierungsauftrag]) {
        let before = source.to_owned();
        let input = JointRegisterPreviewInput::new(source);
        assert!(input.document.get().is_none());
        for proposal in proposals.iter().chain(proposals.iter().rev()) {
            let parent = parent_preview(source, proposal).map_err(|error| error.to_string());
            let prepared = gemeinsame_registerkurs_gegenrechnung(&input, proposal).map_err(|error| error.to_string());
            assert_eq!(parent, prepared);
        }
        assert_eq!(source, before);
        assert!(input.document.get().is_some());
        if input.document().is_ok() {
            assert!(std::ptr::eq(input.document().unwrap(), input.document().unwrap()));
        }
    }
    #[test]
    fn original_input_reuse_preserves_full_costs_and_unknown_results() {
        let plain = proposal(Vec::new());
        let shifted = proposal(vec![plan()]);
        let mut continued = plan();
        continued.sichtwiederholungen.push(crate::registernotation::RegisternotationsSichtwiederholung {takt_ordinal: 2, einsatz: 0});
        let continued = proposal(vec![continued]);
        let mut missing = plan(); missing.teil = "absent".into();
        let missing = proposal(vec![missing]);
        for label in ["alpha", "relocated"] { for initial in ["G", "F"] {
            let source = score(label, initial);
            assert!(!parent_preview(&source, &plain).unwrap().is_empty(), "exercise a complete cost, not only equal empty results");
            compare(&source, &[plain.clone(), shifted.clone(), continued.clone(), missing.clone()]);
            compare(&source.replace("<duration>96</duration>", "<duration>0</duration>"), &[plain.clone(), shifted.clone()]);
        }}
    }
    #[test]
    fn indexed_intervals_preserve_visible_extrema_errors_and_first_part_binding() {
        let note = "<note><pitch><step>C</step><octave>6</octave></pitch><duration>96</duration><voice>2</voice><staff>2</staff></note>";
        let hidden = note.replace("<note>", "<note print-object=\"no\">");
        let backup = "<backup><duration>96</duration></backup>";
        let source = format!(r#"<score-partwise><part id="synthetic">
            <measure number="{}">{hidden}{backup}{note}{backup}{hidden}</measure>
            <measure number="{}">{note}</measure>
            </part><part id="synthetic"><measure number="unchosen">{hidden}</measure></part>
            <part id="other"><measure number="{}">{note}</measure></part></score-partwise>"#,
            "relocated", "relocated", "repeated");
        let mut span = plan();
        span.ende_einsatz = 96;
        let mut tied = span.clone();
        tied.ende_takt_ordinal = 1;
        let mut missing_measure = span.clone();
        missing_measure.ende_takt_ordinal = 3;
        let mut other = tied.clone();
        other.teil = "other".into();
        let input = JointRegisterPreviewInput::new(&source);
        let document = input.document().unwrap();
        let index = PreviewMeasureIndex::new(&source, document);
        for p in [&span, &tied, &missing_measure, &other, &tied] {
            assert_eq!(index.interval(p).map_err(|e| e.to_string()),
                registernotations_dokumentintervall(&source, document, p).map_err(|e| e.to_string()));
            compare(&source, &[proposal(vec![p.clone()])]);
        }
        let (first, last) = index.interval(&tied).unwrap();
        assert!(source[first..last].starts_with(&hidden) && source[first..last].ends_with(&hidden));
        let simultaneous = [span.clone(), tied.clone(), other.clone()];
        let actual = registernotationsrichtungen_aus_intervallen(&simultaneous, |p| index.interval(p)).unwrap();
        assert_eq!(actual, registernotationsrichtungen_aus_sichtauftrag(&source, &simultaneous).unwrap());
        // A prefix inherited from the score makes the measure slice invalid
        // on its own. The stop parse failure must win over a missing start.
        let broken = source.replacen("<score-partwise>", "<score-partwise xmlns:p=\"urn:test\">", 1)
            .replacen("</measure>\n            </part>", "<p:mark/></measure>\n            </part>", 1);
        span.beginn_einsatz = -1;
        compare(&broken, &[proposal(vec![span])]);
    }
    #[test]
    fn parse_failure_is_lazy_repeatable_and_bound_to_one_original_input() {
        let invalid = "<score-partwise><part>";
        let empty = proposal(Vec::new());
        compare(invalid, std::slice::from_ref(&empty));
        let source = score("new-input", "F");
        let fresh = JointRegisterPreviewInput::new(&source);
        assert!(fresh.document.get().is_none());
        assert!(fresh.document().is_ok());
        assert!(!gemeinsame_registerkurs_gegenrechnung(&fresh, &empty).unwrap().is_empty());
    }
}

#[cfg(test)]
include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/structural_write_authority/projected_rest_bridge_owner_tests.rs"));


include!("authored_opening_tempo.rs");
