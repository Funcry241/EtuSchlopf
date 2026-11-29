//! Read the selected, continued material. Byte ranges locate authenticated
//! occurrences within one epoch. They never identify an occurrence at birth.
use super::*;
use crate::master_state_identity::{
    BlockTransformationReceipt, ExactTransformationReceipt, FinalChordCourseCapture,
    FinalChordCourseRow, PreservingTransformationReceipt,
};
use crate::midi_seed::{
    boundary_rest_role::{BoundBoundaryRest, BoundaryRestOccurrence},
    interior_rest_role::{BoundInteriorRole, WrittenRole},
    local_voice_rest::BoundLocalVoiceRest,
};
use super::super::native_rest_scope::FrozenNativeScope;
use anyhow::{Context, bail};

#[derive(Clone, Debug)]
pub(crate) struct InteriorRoleGroup {
    binding: Arc<RestBinding>,
    locations: std::result::Result<Vec<RoleLocation>, String>,
    exchange: Option<(usize, usize)>,
}

#[derive(Debug)]
struct RestBinding {
    members: Vec<BoundaryRestOccurrence>,
    written: Option<WrittenAppearance>,
    local_measure: Option<Range<i64>>,
}

#[derive(Debug)]
struct WrittenAppearance {
    roles: Vec<WrittenRole>,
    flanks_and_rest: Vec<[RhythmicCreationIdentity; 3]>,
}

impl From<&BoundInteriorRole> for RestBinding {
    fn from(binding: &BoundInteriorRole) -> Self {
        Self {
            members: binding.members.iter().map(|member| BoundaryRestOccurrence {
                root: member.root,
                course: member.course,
                source: member.source,
                interval: member.interval.clone(),
                staff: member.staff,
                written_voice: member.written_voice,
                pitch: member.pitch,
            }).collect(),
            written: Some(WrittenAppearance {
                roles: binding.members.iter().map(|member| member.role).collect(),
                flanks_and_rest: binding.flanks_and_rest.clone(),
            }),
            local_measure: None,
        }
    }
}

impl From<&BoundBoundaryRest> for RestBinding {
    fn from(binding: &BoundBoundaryRest) -> Self {
        Self {
            members: std::iter::once(&binding.left)
                .chain(binding.rests.iter())
                .chain(std::iter::once(&binding.right))
                .cloned()
                .collect(),
            written: None,
            local_measure: None,
        }
    }
}

impl From<&BoundLocalVoiceRest> for RestBinding {
    fn from(binding: &BoundLocalVoiceRest) -> Self {
        Self {
            members: binding.sounding.iter().chain(&binding.rests).cloned().collect(),
            written: None,
            local_measure: Some(binding.physical_measure.clone()),
        }
    }
}

impl RestBinding {
    fn validate_membership(&self) -> Result<()> {
        if let Some(measure) = &self.local_measure {
            validate_local_voice_rest_members(&self.members, measure)?;
        } else if let Some(written) = &self.written {
            for [left, pause, right] in &written.flanks_and_rest {
                let [Some(l), Some(p), Some(r)] = [left, pause, right]
                    .map(|root| self.members.iter().position(|member| member.root == *root))
                else {
                    bail!("Incomplete flank triple");
                };
                ensure!(
                    self.members[p].source.is_none()
                        && self.members[l].source.is_some()
                        && self.members[r].source.is_some()
                        && self.members[l].interval.end == self.members[p].interval.start
                        && self.members[p].interval.end == self.members[r].interval.start
                        && written.roles[l] == written.roles[p]
                        && written.roles[r] == written.roles[p],
                    "Changed flank or role binding"
                );
            }
        } else {
            let [left, rests @ .., right] = self.members.as_slice() else {
                bail!("Incomplete boundary rest membership");
            };
            ensure!(
                !rests.is_empty()
                    && left.source.is_some()
                    && right.source.is_some()
                    && rests.iter().all(|rest| rest.source.is_none())
                    && self.members.windows(2).all(|pair| {
                        pair[0].interval.end == pair[1].interval.start
                            && pair[0].course == pair[1].course
                            && pair[0].staff == pair[1].staff
                            && pair[0].written_voice == pair[1].written_voice
                    }),
                "Changed boundary rest membership"
            );
        }
        Ok(())
    }
}

enum BoundaryOperation<'a> {
    Strict,
    RestDisplay,
    LocalRespelling,
    LocalStemDirection,
    FinalChord {
        rows: BTreeMap<(usize, usize), &'a FinalChordCourseRow>,
        has_source_bindings: bool,
    },
}

#[derive(Clone, Debug)]
enum RoleCarrier {
    Member(usize),
    LocalRestFragment {
        member: usize,
        creation: RhythmicCreationIdentity,
    },
    ExchangeAnchor(ExchangeAnchor),
}

#[derive(Clone, Debug)]
struct RoleLocation {
    carrier: RoleCarrier,
    interval: Range<i64>,
    bytes: Range<usize>,
    written_voice: usize,
}

impl RoleLocation {
    fn member<'a>(&self, members: &'a [BoundaryRestOccurrence]) -> Option<&'a BoundaryRestOccurrence> {
        match &self.carrier {
            RoleCarrier::Member(index) | RoleCarrier::LocalRestFragment { member: index, .. } => {
                Some(&members[*index])
            }
            RoleCarrier::ExchangeAnchor(_) => None,
        }
    }

    fn is_rest(&self, members: &[BoundaryRestOccurrence]) -> bool {
        self.member(members).is_some_and(|member| member.source.is_none())
    }
}

#[derive(Clone, Debug)]
pub(crate) struct InteriorRoleEpoch {
    source: Arc<str>,
    groups: Vec<InteriorRoleGroup>,
    native_scope: Option<FrozenNativeScope>,
}

#[derive(Default)]
pub(crate) struct InteriorRestReadSet {
    written: std::collections::BTreeSet<(usize, usize)>,
    boundary: BTreeMap<(usize, usize), RhythmicCreationIdentity>,
    local_lines: std::collections::BTreeSet<(usize, usize)>,
}
impl InteriorRestReadSet {
    pub(crate) fn contains_note(&self, start: usize, end: usize) -> bool {
        self.contains_placement_note(start, end)
    }

    pub(crate) fn contains_rest_duty(&self, start: usize, end: usize) -> bool {
        self.contains_placement_note(start, end) || self.boundary_root(start, end).is_some()
    }

    pub(crate) fn contains_placement_note(&self, start: usize, end: usize) -> bool {
        self.written.contains(&(start, end))
    }

    pub(crate) fn contains_local_line_duty(&self, start: usize, end: usize) -> bool {
        self.local_lines.contains(&(start, end))
    }

    pub(crate) fn boundary_root(&self, start: usize, end: usize) -> Option<RhythmicCreationIdentity> {
        self.boundary.get(&(start, end)).copied()
    }

    pub(crate) fn boundary_carriers(
        &self,
    ) -> impl Iterator<Item = (Range<usize>, RhythmicCreationIdentity)> + '_ {
        self.boundary.iter().map(|(&(start, end), &root)| (start..end, root))
    }

    pub(crate) fn local_rest_carriers(&self) -> impl Iterator<Item = RhythmicCreationIdentity> + '_ {
        self.local_lines.iter().filter_map(|span| self.boundary.get(span).copied())
    }

    pub(crate) fn with_proven_local_rest_carriers(
        mut self,
        proven: &std::collections::BTreeSet<RhythmicCreationIdentity>,
    ) -> Self {
        self.boundary.retain(|span, root| !self.local_lines.contains(span) || proven.contains(root));
        self.local_lines.retain(|span| self.boundary.contains_key(span));
        self
    }

    pub(crate) fn with_retained_boundaries(
        mut self,
        retained: &std::collections::BTreeSet<RhythmicCreationIdentity>,
    ) -> Self {
        self.boundary.retain(|_, root| retained.contains(root));
        self.local_lines.retain(|span| self.boundary.contains_key(span));
        self
    }
}

fn preserves_split_ties(
    original: &str,
    fragment: &str,
    position: usize,
    count: usize,
    allow_display_cleanup: bool,
) -> Result<bool> {
    let source = roxmltree::Document::parse(original.trim())?;
    let current = roxmltree::Document::parse(fragment.trim())?;
    let has = |doc: &roxmltree::Document<'_>, name: &str, direction: &str| {
        doc.descendants()
            .any(|node| node.has_tag_name(name) && node.attribute("type") == Some(direction))
    };
    if allow_display_cleanup {
        let marks_are_valid = |document: &roxmltree::Document<'_>, name: &str| {
            let mut seen = std::collections::BTreeSet::new();
            document.descendants().filter(|node| node.has_tag_name(name)).all(|node| {
                let kind = node.attribute("type");
                matches!(kind, Some("start" | "stop")) && seen.insert(kind)
            })
        };
        if [&source, &current].into_iter().any(|document| {
            !marks_are_valid(document, "tie") || !marks_are_valid(document, "tied")
        }) {
            return Ok(false);
        }
    }
    for name in ["tie", "tied"] {
        let incoming = position > 0 || has(&source, name, "stop");
        let outgoing = position + 1 < count || has(&source, name, "start");
        for (actual, expected) in [(has(&current, name, "stop"), incoming), (has(&current, name, "start"), outgoing)] {
            // The original selected-Master endpoint cleanup can remove only
            // the display tag. The bound local line still needs every
            // original playback edge and cannot gain a contrary display edge.
            if actual != expected && !(allow_display_cleanup && name == "tied" && !actual) {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn agree_exchange<'a>(
    consensus: &mut Option<&'a LocalLaneExchange>,
    candidate: &'a LocalLaneExchange,
) -> Result<()> {
    ensure!(consensus.is_none_or(|known| known == candidate),
        "Original rests disagree on their reciprocal #65 exchange");
    *consensus = Some(candidate);
    Ok(())
}

fn require_all_exchange_rests(binding: &RestBinding, witnessed_rests: usize) -> Result<()> {
    ensure!(witnessed_rests == binding.members.iter().filter(|member| member.source.is_none()).count(),
        "A reciprocal #65 exchange omitted an original rest");
    Ok(())
}

fn exchange_location(
    exchange: &LocalLaneExchange,
    anchor: &ExchangeAnchor,
    bytes: Range<usize>,
) -> RoleLocation {
    RoleLocation {
        carrier: RoleCarrier::ExchangeAnchor(anchor.clone()),
        interval: anchor.interval.clone(),
        bytes,
        written_voice: exchange.original_voice,
    }
}

impl OwnedRhythmicContinuation {
    /// Read the original identity of a local rest or its authenticated
    /// metric fragment. IR16 and IR17 can retain fragments independently.
    fn local_rest_carrier(
        &self,
        index: usize,
        member: &BoundaryRestOccurrence,
        piece: &Occurrence,
    ) -> Result<RoleCarrier> {
        if member.source.is_some() || piece.creation == member.root {
            return Ok(RoleCarrier::Member(index));
        }
        let mut creation = piece.creation;
        while creation != member.root {
            let origin = self.history.get(&creation).context("Missing local-rest ancestor")?;
            ensure!(
                origin.source.is_none() && origin.relocation.is_none()
                    && (origin.birth == Some(PhysicalBirthKind::MetricFragment)
                        || (origin.birth.is_none() && self.initial_custody.history.contains_key(&creation))),
                "Local rest has a non-metric ancestor"
            );
            creation = origin.parent.context("Local rest has a foreign root")?;
        }
        Ok(RoleCarrier::LocalRestFragment { member: index, creation: piece.creation })
    }

    pub(crate) fn interior_role_epoch(&self, xml: &str) -> Result<InteriorRoleEpoch> {
        self.require_complete_course_context(xml)?;
        let mut by_root = BTreeMap::<_, Vec<_>>::new();
        for occurrence in &self.occurrences {
            by_root
                .entry(occurrence.origin.root)
                .or_default()
                .push(occurrence);
        }
        let groups = self
            .initial_custody
            .interior_roles
            .iter()
            .map(RestBinding::from)
            .chain(self.initial_custody.boundary_rests.iter().map(RestBinding::from))
            .chain(self.initial_custody.local_voice_rests.iter().map(RestBinding::from))
            .map(|binding| {
                let mut exchange = None;
                let locations = (|| -> Result<Vec<RoleLocation>> {
                    let mut result = Vec::new();
                    let mut exchange_candidate: Option<&LocalLaneExchange> = None;
                    let mut witnessed_rests = 0;
                    for (index, member) in binding.members.iter().enumerate() {
                        let original = self.initial_custody.roots.get(&member.root)
                            .context("Unknown role birth")?;
                        if binding.local_measure.is_some()
                            && self.final_chord_execution.is_some()
                        {
                            let mut emitted = Vec::new();
                            for carrier in self.encoded.iter().filter(|encoded| {
                                encoded.received.origin.root == member.root
                            }) {
                                ensure!(carrier.received.origin.source == member.source
                                    && carrier.received.origin.course == Some(member.course)
                                    && carrier.received.staff == member.staff,
                                    "Foreign local voice encoding");
                                let location = self.local_rest_carrier(index, member, &carrier.received)?;
                                if member.source.is_none()
                                    && let Some(candidate) = carrier.local_lane_exchange()
                                        .map_err(anyhow::Error::msg)?
                                {
                                    agree_exchange(&mut exchange_candidate, candidate)?;
                                    witnessed_rests += 1;
                                }
                                emitted.extend(carrier.licensed_local_voice_pieces(member.written_voice)
                                    .context("FinalChord changed the original local voice carrier")?
                                    .map(|(interval, bytes, voice)| (interval, bytes, voice, location.clone())));
                            }
                            emitted.sort_by_key(|(interval, ..)| (interval.start, interval.end));
                            let count = emitted.len();
                            ensure!(count > 0, "Missing original local voice emission");
                            let mut cursor = member.interval.start;
                            for (position, (interval, bytes, written_voice, carrier)) in emitted.into_iter().enumerate() {
                                ensure!(interval.start == cursor && interval.end > cursor
                                    && interval.end <= member.interval.end, "Broken local voice emission partition");
                                if count > 1 && member.source.is_some() {
                                    ensure!(preserves_split_ties(&original.note,
                                        xml.get(bytes.clone()).context("Missing encoded role fragment")?,
                                        position, count, true)?, "Encoded pitched fragments lack an original continuous tie");
                                }
                                cursor = interval.end;
                                result.push(RoleLocation { carrier, interval, bytes, written_voice });
                            }
                            ensure!(cursor == member.interval.end, "Incomplete local voice emission partition");
                            continue;
                        }
                        let mut pieces = by_root
                            .get(&member.root)
                            .context("Missing written role root")?
                            .clone();
                        pieces.sort_by_key(|p| (p.origin.interval.start, p.origin.interval.end));
                        ensure!(!pieces.is_empty(), "Empty role continuation");
                        let count = pieces.len();
                        if member.source.is_none() && binding.local_measure.is_none() {
                            ensure!(
                                count == 1 && pieces[0].creation == member.root,
                                "Interior rest was replaced or split"
                            );
                        }
                        let mut cursor = member.interval.start;
                        for (position, piece) in pieces.into_iter().enumerate() {
                            let interval = &piece.origin.interval;
                            ensure!(
                                piece.origin.source == member.source
                                    && piece.origin.course == Some(member.course)
                                    && piece.staff == member.staff
                                    && interval.start == cursor
                                    && interval.end > cursor
                                    && interval.end <= member.interval.end,
                                "Role pieces do not partition the received source interval"
                            );
                            if count > 1 && member.source.is_some() {
                                let text = xml
                                    .get(piece.bytes.clone())
                                    .context("Missing written role fragment")?;
                                ensure!(
                                    preserves_split_ties(&original.note, text, position, count, binding.local_measure.is_some())?,
                                    "Pitched fragments lack an original continuous tie"
                                );
                            }
                            cursor = interval.end;
                            let carrier = if binding.local_measure.is_some() {
                                self.local_rest_carrier(index, member, piece)?
                            } else {
                                RoleCarrier::Member(index)
                            };
                            result.push(RoleLocation {
                                carrier,
                                interval: interval.clone(),
                                bytes: piece.bytes.clone(),
                                written_voice: member.written_voice,
                            });
                        }
                        ensure!(cursor == member.interval.end, "Incomplete role interval");
                    }
                    if let Some(candidate) = exchange_candidate {
                        require_all_exchange_rests(&binding, witnessed_rests)?;
                        let execution = self.final_chord_execution.context("Exchange lost its #65 execution")?;
                        for anchor in &candidate.anchors {
                            let mut authenticated = self.encoded.iter().filter_map(|encoded| {
                                encoded.local_lane_anchor(execution, anchor)
                            });
                            let bytes = authenticated.next().context("Missing exact original #65 anchor output")?;
                            ensure!(authenticated.next().is_none(), "Duplicate original #65 anchor output");
                            result.push(exchange_location(candidate, anchor, bytes));
                        }
                        exchange = Some((candidate.original_voice, candidate.other_voice));
                    }
                    Ok(result)
                })()
                .map_err(|error| format!("{error:#}"));
                InteriorRoleGroup {
                    binding: Arc::new(binding),
                    locations,
                    exchange,
                }
            })
            .collect();
        let mut epoch = InteriorRoleEpoch {
            source: self.snapshot.clone(),
            groups,
            native_scope: self.frozen_native_scope(),
        };
        epoch.inspect_material(xml, "selected Master")?;
        Ok(epoch)
    }
}

impl InteriorRoleEpoch {
    pub(crate) fn source(&self) -> &str {
        &self.source
    }

    pub(crate) fn pitched_role_groups(
        &self,
    ) -> impl Iterator<Item = Vec<(usize, u8, WrittenRole)>> + '_ {
        self.groups
            .iter()
            .filter(|group| group.locations.is_ok())
            .filter_map(|group| {
                let written = group.binding.written.as_ref()?;
                Some(
                    group.binding.members.iter().zip(&written.roles)
                        .filter_map(|(member, &role)| {
                            member.source.map(|source| (source, member.staff, role))
                        })
                        .collect(),
                )
            })
    }

    pub(crate) fn has_written_roles(&self) -> bool {
        self.groups.iter().any(|group| group.binding.written.is_some())
    }

    pub(crate) fn has_bound_groups(&self) -> bool {
        self.groups.iter().any(|group| group.locations.is_ok())
    }

    pub(crate) fn has_local_voice_rest_groups(&self) -> bool {
        self.groups.iter().any(|group| group.binding.local_measure.is_some() && group.locations.is_ok())
    }

    pub(crate) fn local_voice_rest_epoch(&self) -> Self {
        let groups = self.groups.iter()
            .filter(|group| group.binding.local_measure.is_some() && group.locations.is_ok())
            .cloned().collect();
        Self { source: self.source.clone(), groups, native_scope: None }
    }

    pub(crate) fn local_voice_rest_inputs(&self, xml: &str)
        -> impl Iterator<Item = Vec<(Range<usize>, Option<usize>)>> + '_ {
        let exact_source = self.source() == xml;
        self.groups.iter().filter_map(move |group| {
            if !exact_source || group.binding.local_measure.is_none() || group.exchange.is_some() {
                return None;
            }
            let locations = group.locations.as_ref().ok()?;
            Some(locations.iter().map(|location| {
                let member = location.member(&group.binding.members)
                    .expect("pre-#65 group contains only original members");
                (location.bytes.clone(), member.source)
            }).collect())
        })
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.groups.is_empty()
    }

    pub(crate) fn observe(&self, actual: &str, stage: &str) {
        let written_count = self.groups.iter().filter(|group| group.binding.written.is_some()).count();
        if written_count != 0 {
            match self.observed_digest(actual) {
                Ok((bound, digest)) => eprintln!(
                    "WrittenInteriorRole stage={stage} bound={bound}/{written_count} sha256={digest} first_open={:?}",
                    self.first_open()
                ),
                Err(error) => eprintln!("WrittenInteriorRole stage={stage} unavailable={error:#}"),
            }
        }
        for group in self.groups.iter().filter(|group| group.binding.written.is_none()) {
            if let Some(measure) = &group.binding.local_measure {
                eprintln!(
                    "VisibleLocalVoiceRest stage={stage} measure={measure:?} rests={} continued={} open={:?}",
                    group.binding.members.iter().filter(|member| member.source.is_none()).count(),
                    group.locations.is_ok(),
                    group.locations.as_ref().err(),
                );
                continue;
            }
            let [left, rests @ .., right] = group.binding.members.as_slice() else {
                continue;
            };
            eprintln!(
                "VisibleBoundaryRest stage={stage} flanks={:?}/{:?} rest_intervals={:?} continued={} open={:?}",
                left.source,
                right.source,
                rests.iter().map(|member| &member.interval).collect::<Vec<_>>(),
                group.locations.is_ok(),
                group.locations.as_ref().err(),
            );
        }
    }

    fn observed_digest(&self, actual: &str) -> Result<(usize, String)> {
        use std::io::Write as _;
        let bound = self
            .groups
            .iter()
            .filter(|group| group.binding.written.is_some() && group.locations.is_ok())
            .count();
        let mut projected = Vec::new();
        if bound == 0 {
            return Ok((0, String::from("open")));
        }
        ensure!(
            self.source() == actual,
            "Role projection belongs to another document"
        );
        let physical = physical_inventory(actual)?;
        let by_span: BTreeMap<_, _> = physical
            .iter()
            .map(|note| ((note.bytes.start, note.bytes.end), note))
            .collect();
        for group in &self.groups {
            let Ok(locations) = &group.locations else {
                continue;
            };
            let Some(written) = &group.binding.written else {
                continue;
            };
            writeln!(projected, "group {}", locations.len())?;
            for location in locations {
                let RoleCarrier::Member(index) = location.carrier else {
                    bail!("A written appearance has a foreign exchange anchor");
                };
                let member = &group.binding.members[index];
                let span = &location.bytes;
                let note = by_span
                    .get(&(span.start, span.end))
                    .context("Missing continued carrier")?;
                let content = roxmltree::Document::parse(note.text.trim())?;
                let element = content.root_element();
                let voice =
                    extract_first_i64(&note.text, "voice").context("Missing current voice")?;
                let stem = element
                    .children()
                    .find(|node| node.has_tag_name("stem"))
                    .and_then(|node| node.text());
                let beams = element
                    .children()
                    .filter(|n| n.has_tag_name("beam"))
                    .map(|n| (n.attribute("number"), n.text()))
                    .collect::<Vec<_>>();
                let rest = element.children().find(|n| n.has_tag_name("rest"));
                let display = rest.map(|r| {
                    r.children()
                        .filter(|n| n.is_element())
                        .map(|n| (n.tag_name().name(), n.text()))
                        .collect::<Vec<_>>()
                });
                let visible = element.attribute("print-object") != Some("no");
                member.append_ancestry(&mut projected);
                writeln!(
                    projected,
                    " src={:?} staff={} span={}..{} voice={} pitch={:?} stem={:?} beams={beams:?} rest_display={display:?} visible={} role={:?}",
                    member.source,
                    note.staff,
                    note.interval.start,
                    note.interval.end,
                    voice,
                    sounding_midi(&note.text),
                    stem,
                    visible,
                    written.roles[index]
                )?;
            }
            for triple in &written.flanks_and_rest {
                write!(projected, "flanks ")?;
                for root in triple {
                    let member = group
                        .binding
                        .members
                        .iter()
                        .find(|m| m.root == *root)
                        .context("Lost flank binding")?;
                    member.append_ancestry(&mut projected);
                }
                writeln!(projected)?;
            }
        }
        Ok((bound, crate::sha256::hex(&projected)))
    }

    pub(crate) fn advance_open_document(&mut self, document: &str) {
        debug_assert!(!self.has_bound_groups());
        self.native_scope = None;
        self.source = Arc::from(document);
    }

    pub(crate) fn carry_emitted_copies(
        &mut self,
        before: &str,
        after: &str,
        copies: &[(Range<usize>, Range<usize>)],
        stage: &str,
    ) -> Result<()> {
        ensure!(self.source() == before, "Foreign copy proof predecessor");
        let mut by_source = BTreeMap::new();
        let mut targets = std::collections::BTreeSet::new();
        for (source, target) in copies {
            let text = before
                .get(source.clone())
                .context("Invalid original copy span")?;
            let received = after
                .get(target.clone())
                .context("Invalid output copy span")?;
            ensure!(
                received == text
                    || crate::pipeline::copy_pitched_note_with_layout(text, received).as_deref()
                        == Some(received),
                "Emitter changed protected note content"
            );
            ensure!(
                by_source
                    .insert((source.start, source.end), target)
                    .is_none()
                    && targets.insert((target.start, target.end)),
                "Ambiguous physical copy"
            );
        }
        self.native_scope = self.native_scope.as_ref().and_then(|scope| {
            scope.carry_copies(before, after, &by_source)
        });
        for group in &mut self.groups {
            let Ok(locations) = &group.locations else {
                continue;
            };
            group.locations = locations
                .iter()
                .map(|location| {
                    let span = &location.bytes;
                    let target = by_source.get(&(span.start, span.end)).ok_or_else(|| {
                        format!(
                            "{stage}: no unmodified emitter path for {} at {}..{}",
                            if location.is_rest(&group.binding.members) {
                                "interior rest"
                            } else {
                                "pitched carrier"
                            },
                            span.start,
                            span.end,
                        )
                    })?;
                    Ok(RoleLocation {
                        bytes: (*target).clone(),
                        ..location.clone()
                    })
                })
                .collect();
        }
        self.inspect_material(after, stage)?;
        self.source = Arc::from(after);
        Ok(())
    }

    /// E007 copies complete rhythmic elements in its horizontal layout and
    /// then inserts only the approved phrase markup. Its original receipt
    /// maps each input occurrence, including visually identical neighbours.
    pub(crate) fn carry_final_layout(
        &mut self,
        course: &crate::structural_write_authority::FinalLayoutCourseTransport,
        stage: &str,
    ) -> Result<()> {
        let (before, after) = course.documents();
        ensure!(self.source() == before, "Foreign E007 role document");
        self.native_scope = self.native_scope.as_ref().and_then(|scope| {
            scope.carry_projected(before, after, |span| course.carry(span).ok())
        });
        for group in &mut self.groups {
            let Ok(locations) = &group.locations else {
                continue;
            };
            let carried = locations
                .iter()
                .map(|location| {
                    let span = &location.bytes;
                    let target = course.carry(span.clone())?;
                    if location.is_rest(&group.binding.members) {
                        let original = before
                            .get(span.clone())
                            .context("Missing original E007 rest")?;
                        ensure!(
                            after.get(target.clone()) == Some(original),
                            "E007 inserted markup inside a bound rest"
                        );
                    }
                    Ok(RoleLocation {
                        bytes: target,
                        ..location.clone()
                    })
                })
                .collect::<Result<Vec<_>>>();
            group.locations = carried.map_err(|error| format!("{stage}: {error:#}"));
        }
        self.inspect_material(after, stage)?;
        self.source = Arc::from(after);
        Ok(())
    }

    pub(crate) fn rest_read_set(&self, xml: &str) -> Result<InteriorRestReadSet> {
        let mut output = InteriorRestReadSet::default();
        if !self.has_bound_groups() {
            return Ok(output);
        }
        ensure!(
            self.source() == xml,
            "Foreign adopted interior-rest document"
        );
        for group in &self.groups {
            let Ok(spans) = &group.locations else {
                continue;
            };
            for location in spans {
                let Some(member) = location.member(&group.binding.members) else { continue; };
                let span = &location.bytes;
                if member.source.is_none() {
                    let inserted = if group.binding.written.is_some() {
                        output.written.insert((span.start, span.end))
                    } else {
                        if group.binding.local_measure.is_some() {
                            output.local_lines.insert((span.start, span.end));
                        }
                        let identity = match location.carrier {
                            RoleCarrier::LocalRestFragment { creation, .. } => creation,
                            _ => member.root,
                        };
                        output.boundary.insert((span.start, span.end), identity).is_none()
                    };
                    ensure!(inserted, "Duplicate rest authorization");
                }
            }
        }
        Ok(output)
    }

    pub(crate) fn mark_open(&mut self, reason: &str) {
        self.native_scope = None;
        for group in &mut self.groups {
            if group.locations.is_ok() {
                group.locations = Err(reason.to_owned());
            }
        }
    }

    pub(crate) fn first_open(&self) -> Option<&str> {
        self.groups
            .iter()
            .filter(|group| group.binding.written.is_some())
            .find_map(|group| group.locations.as_ref().err().map(String::as_str))
    }

    fn inspect_material(&mut self, xml: &str, stage: &str) -> Result<()> {
        if !self.has_bound_groups() {
            return Ok(());
        }
        let physical = physical_inventory(xml)?;
        let by_span: BTreeMap<_, _> = physical
            .iter()
            .map(|note| ((note.bytes.start, note.bytes.end), note))
            .collect();
        for group in &mut self.groups {
            let Ok(locations) = &group.locations else {
                continue;
            };
            let checked = (|| -> Result<()> {
                for location in locations {
                    let member = location.member(&group.binding.members);
                    let (staff, pitch) = match &location.carrier {
                        RoleCarrier::Member(index) | RoleCarrier::LocalRestFragment { member: index, .. } => {
                            let member = &group.binding.members[*index];
                            (member.staff, member.pitch.map(i64::from))
                        }
                        RoleCarrier::ExchangeAnchor(anchor) => {
                            ensure!(group.exchange.is_some(), "Foreign exchange anchor");
                            (group.binding.members[0].staff, Some(anchor.pitch))
                        }
                    };
                    let rest = member.is_some_and(|member| member.source.is_none());
                    let span = &location.bytes;
                    let actual = by_span
                        .get(&(span.start, span.end))
                        .context("Missing continued physical occurrence")?;
                    ensure!(
                        actual.staff == staff
                            && actual.interval == location.interval
                            && extract_first_i64(&actual.text, "voice")
                                == Some(i64::try_from(location.written_voice)?),
                        "Different written staff, cursor interval or voice"
                    );
                    ensure!(
                        sounding_midi(&actual.text) == pitch && actual.text.contains("<rest") == rest,
                        "Changed role carrier"
                    );
                    if rest || group.binding.written.is_none() {
                        let node = roxmltree::Document::parse(actual.text.trim())?;
                        let hidden_reason = if rest {
                            "Bound interior rest is hidden"
                        } else {
                            "Bound boundary flank is hidden"
                        };
                        ensure!(
                            node.root_element().attribute("print-object") != Some("no"),
                            "{hidden_reason}"
                        );
                        if rest && group.binding.local_measure.is_some() {
                            ensure!(
                                !node.root_element().children().any(|child| {
                                    child.has_tag_name("chord") || child.has_tag_name("grace")
                                }),
                                "Local silence needs an ordinary rest carrier"
                            );
                        }
                    }
                }
                group.binding.validate_membership()?;
                if let Some(measure) = &group.binding.local_measure {
                    verify_complete_local_voice(&group.binding.members, locations, measure, &physical, group.exchange)?;
                }
                Ok(())
            })();
            if let Err(error) = checked {
                group.locations = Err(format!("{stage}: {error:#}"));
            }
        }
        Ok(())
    }

    // The original executed splice list is in pre-state coordinates. Any
    // write on a protected carrier opens its group, even a same-text write.
    pub(crate) fn carry_operations(
        &mut self,
        before: &str,
        after: &str,
        edits: &[(Range<usize>, &str)],
        stage: &str,
    ) -> Result<()> {
        self.carry_operations_with_boundary_proof(before, after, edits, stage, BoundaryOperation::Strict)
    }

    /// A retention-only group can follow a single authentic #65 emission.
    /// Ordinary written-role geometry still requires the original strict splice.
    pub(crate) fn carry_boundary_final_chord(
        &mut self,
        before: &str,
        after: &str,
        edits: &[(Range<usize>, &str)],
        receipt: &ExactTransformationReceipt,
        capture: &FinalChordCourseCapture,
        stage: &str,
    ) -> Result<()> {
        let mut rows = BTreeMap::new();
        let mut outputs = std::collections::BTreeSet::new();
        if capture
            .validate_execution(receipt, before)
            .is_ok_and(|document| document == after)
        {
            for row in capture.rows() {
                let input = row.input();
                if rows.insert((input.start, input.end), row).is_some()
                    || row
                        .outputs()
                        .iter()
                        .any(|(range, _)| !outputs.insert((range.start, range.end)))
                {
                    rows.clear();
                    break;
                }
            }
        }
        self.carry_operations_with_boundary_proof(
            before, after, edits, stage, BoundaryOperation::FinalChord {
                has_source_bindings: rows.values().any(|row| row.source().is_some()),
                rows,
            },
        )
    }

    pub(crate) fn carry_boundary_rest_display(
        &mut self,
        before: &str,
        after: &str,
        edits: &[(Range<usize>, &str)],
        receipt: &ExactTransformationReceipt,
        stage: &str,
    ) -> Result<()> {
        ensure!(
            receipt.minted_by::<crate::structural_write_authority::RenderRow30ExactMint>(),
            "Foreign rest-display execution"
        );
        self.carry_operations_with_boundary_proof(
            before, after, edits, stage, BoundaryOperation::RestDisplay,
        )
    }

    /// Follow the original #66 spelling operation without extending the native geometry proof.
    pub(crate) fn carry_local_respelling(
        &mut self,
        before: &str,
        after: &str,
        receipt: &BlockTransformationReceipt,
        stage: &str,
    ) -> Result<()> {
        use crate::arrangement::representation_transport::RepresentationStep;

        fn edits(step: &RepresentationStep) -> Vec<(Range<usize>, &str)> {
            step.original_operations().iter()
                .map(|(span, value)| (span.clone(), value.as_str()))
                .collect()
        }

        receipt.validate_block_transition::<crate::pipeline::RenderRow66BlockMint>(before, after)?;
        let journal = receipt.original_render_notes()
            .context("Missing original Render respelling journal")?
            .as_ref().map_err(|reason| anyhow::anyhow!("{reason}"))?;
        ensure!(journal.recorded_documents()? == (before, after), "Foreign role journal");
        let [key, notes] = journal.interior_role_steps() else {
            bail!("Render respelling requires its original key and note journals");
        };
        let (from, to) = key.original_documents();
        self.carry_operations(from, to, &edits(key), stage)?;
        let (from, to) = notes.original_documents();
        self.carry_operations_with_boundary_proof(
            from,
            to,
            &edits(notes),
            stage,
            BoundaryOperation::LocalRespelling,
        )
    }

    pub(crate) fn carry_local_stem_directions(
        &mut self,
        before: &str,
        after: &str,
        edits: &[(Range<usize>, &str)],
        receipt: &PreservingTransformationReceipt,
        stage: &str,
    ) -> Result<()> {
        receipt.validate_preserving_transition::<crate::pipeline::NotationPolishPreservingMint>(before, after)?;
        self.carry_operations_with_boundary_proof(
            before, after, edits, stage, BoundaryOperation::LocalStemDirection,
        )
    }

    fn carry_operations_with_boundary_proof(
        &mut self,
        before: &str,
        after: &str,
        edits: &[(Range<usize>, &str)],
        stage: &str,
        boundary_proof: BoundaryOperation<'_>,
    ) -> Result<()> {
        ensure!(
            self.source() == before,
            "Interior role custody belongs to another epoch"
        );
        let mut cursor = 0;
        let mut checked = String::with_capacity(after.len());
        for (span, value) in edits {
            ensure!(
                cursor <= span.start && span.start <= span.end,
                "Overlapping owner operations"
            );
            checked.push_str(
                before
                    .get(cursor..span.start)
                    .context("Invalid original owner range")?,
            );
            before
                .get(span.clone())
                .context("Invalid removed owner range")?;
            checked.push_str(value);
            cursor = span.end;
        }
        checked.push_str(before.get(cursor..).context("Invalid final owner range")?);
        ensure!(
            checked == after,
            "Owner operations do not reproduce the adopted document"
        );
        self.native_scope = self.native_scope.as_ref().and_then(|scope| {
            scope.carry_operations(before, after, edits)
        });
        let physical = if matches!(&boundary_proof, BoundaryOperation::FinalChord { .. })
            && self.has_local_voice_rest_groups()
        {
            physical_inventory(after)?
        } else {
            Vec::new()
        };
        let output = physical.iter().map(|note| ((note.bytes.start, note.bytes.end), note))
            .collect::<BTreeMap<_, _>>();
        let original_physical = if let BoundaryOperation::FinalChord { rows, .. } = &boundary_proof
            && self.has_local_voice_rest_groups()
            && rows.values().any(|row| row.written_lane_exchange().is_some())
        {
            physical_inventory(before)?
        } else {
            Vec::new()
        };
        let input = original_physical.iter().map(|note| ((note.bytes.start, note.bytes.end), note))
            .collect::<BTreeMap<_, _>>();
        for group in &mut self.groups {
            let Ok(locations) = &mut group.locations else {
                continue;
            };
            let mut touched = None;
            let mut tied_continuations = Vec::new();
            let mut exchange_candidate = None;
            let mut witnessed_rests = 0;
            for piece in locations.iter_mut() {
                let is_rest = piece.is_rest(&group.binding.members);
                if group.binding.written.is_none()
                    && group.exchange.is_none()
                    && let BoundaryOperation::FinalChord { rows, has_source_bindings } = &boundary_proof
                    && let Some(row) = rows.get(&(piece.bytes.start, piece.bytes.end))
                    && let Some(member) = piece.member(&group.binding.members)
                    && (group.binding.local_measure.is_some() || member.source.is_some() || *has_source_bindings)
                {
                    if group.binding.local_measure.is_some() && row.written_lane_exchange().is_some() {
                        let candidate = read_local_lane_exchange(row, rows, &input, &output);
                        if let Some(candidate) = candidate.filter(|candidate| {
                            is_rest && exchange_candidate.as_ref().is_none_or(|known| known == candidate)
                        }) {
                            witnessed_rests += 1;
                            exchange_candidate = Some(candidate);
                        } else {
                            touched.get_or_insert_with(|| format!("{stage}: invalid reciprocal #65 rest proof"));
                        }
                    }
                    if group.binding.local_measure.is_some() && row.outputs().len() > 1
                        && let Some(mut continued) = local_voice_transport::continue_local_tied_pieces(
                            before, after, row, member, piece, &output,
                        )
                    {
                        *piece = continued.remove(0);
                        tied_continuations.extend(continued);
                        continue;
                    }
                    let next = if group.binding.local_measure.is_some() {
                        local_voice_transport::continue_local_note_from_final_chord(
                            before, after, row, member, piece.written_voice, *has_source_bindings,
                        )
                    } else {
                        continue_boundary_note_from_final_chord(before, after, row, member, piece.written_voice)
                    };
                    if let Some((successor, voice)) = next {
                        piece.bytes = successor;
                        piece.written_voice = voice;
                        continue;
                    }
                    if group.binding.local_measure.is_none() {
                        touched.get_or_insert_with(|| {
                            format!("{stage}: no valid single original note emission for boundary carrier {:?}", piece.bytes)
                        });
                        continue;
                    }
                    // An existing local carrier does not need a new emission
                    // when the exact #65 script carries its bytes unchanged.
                    // A real write still needs the original owner row proof.
                }
                let location = &mut piece.bytes;
                let mut removed = 0;
                let mut inserted = 0;
                let mut successor_len = location.len();
                for (edit, replacement) in edits {
                    if edit.end <= location.start {
                        removed += edit.len();
                        inserted += replacement.len();
                    } else if (group.binding.written.is_none()
                        && is_rest
                        && matches!(&boundary_proof, BoundaryOperation::RestDisplay)
                        && edit == location
                        && before.get(edit.clone()).is_some_and(|original| {
                            only_rest_display_coordinates_changed(original, replacement)
                        }))
                        || (group.binding.local_measure.is_some()
                            && !is_rest
                            && edit == location
                            && before.get(edit.clone()).is_some_and(|original| {
                                match &boundary_proof {
                                    BoundaryOperation::LocalRespelling => {
                                        crate::pipeline::verify_render_respelling_note(original, replacement).is_ok()
                                    }
                                    BoundaryOperation::LocalStemDirection => {
                                        only_plain_stem_direction_changed(original, replacement)
                                    }
                                    _ => false,
                                }
                            }))
                    {
                        successor_len = replacement.len();
                    } else if edit.start < location.end && touched.is_none() {
                        let kind = if is_rest {
                            "interior rest"
                        } else {
                            "pitched carrier"
                        };
                        let equal = before.get(edit.clone()) == Some(*replacement);
                        touched = Some(format!(
                            "{stage}: write on a bound role carrier ({kind}, same bytes={equal}, write={}..{}, carrier={}..{})",
                            edit.start, edit.end, location.start, location.end
                        ));
                    }
                }
                let successor_start = location.start - removed + inserted;
                *location = successor_start..successor_start + successor_len;
            }
            if let Some(candidate) = exchange_candidate {
                if let Err(error) = require_all_exchange_rests(&group.binding, witnessed_rests) {
                    touched.get_or_insert_with(|| format!("{stage}: {error:#}"));
                } else {
                    tied_continuations.extend(candidate.anchors.iter().map(|anchor| {
                        exchange_location(&candidate, anchor, anchor.emitted.clone())
                    }));
                    group.exchange = Some((candidate.original_voice, candidate.other_voice));
                }
            }
            if let Some(reason) = touched {
                group.locations = Err(reason);
            } else {
                locations.extend(tied_continuations);
            }
        }
        self.inspect_material(after, stage)?;
        self.source = Arc::from(after);
        Ok(())
    }

    pub(crate) fn native_rest_binding_report(&self, xml: &str, route: &str) -> Result<String> {
        use std::fmt::Write as _;

        let mut report = String::new();
        if !self.has_written_roles() {
            return Ok(report);
        }
        ensure!(xml == self.source(), "Native binding belongs to another selected document");
        for group in &self.groups {
            let Some(written) = &group.binding.written else { continue; };
            for &[_, pause, _] in &written.flanks_and_rest {
                let Some((index, member)) = group.binding.members.iter().enumerate()
                    .find(|(_, member)| member.root == pause)
                else { continue; };
                let location = group.locations.as_ref().ok().and_then(|locations| {
                    locations.iter().find(|location| matches!(location.carrier,
                        RoleCarrier::Member(member_index) if member_index == index))
                });
                let binding = if location.is_some() { "continued" } else { "open" };
                let scope = match (location, &self.native_scope) {
                    (Some(location), Some(scope)) if scope.contains(&location.bytes) => "unchanged",
                    _ => "open",
                };
                let _ = writeln!(
                    report,
                    "NativeInteriorRestBinding: route={route}; staff={}; written_voice={}; pause={:?}; binding={binding}; frozen_scope={scope}; renderer_profile=unqualified; projection_only=true",
                    member.staff, member.written_voice, member.interval,
                );
            }
        }
        Ok(report)
    }

    #[cfg(test)]
    pub(crate) fn live_triples(&self) -> Vec<[RhythmicCreationIdentity; 3]> {
        self.groups
            .iter()
            .filter(|g| g.locations.is_ok())
            .filter_map(|group| group.binding.written.as_ref())
            .flat_map(|written| written.flanks_and_rest.iter().copied())
            .collect()
    }
}

fn continue_boundary_note_from_final_chord(
    before: &str,
    after: &str,
    row: &FinalChordCourseRow,
    member: &BoundaryRestOccurrence,
    written_voice: usize,
) -> Option<(Range<usize>, usize)> {
    continue_retention_note_from_final_chord(before, after, row, member, written_voice, None)
}

fn continue_retention_note_from_final_chord(
    before: &str,
    after: &str,
    row: &FinalChordCourseRow,
    member: &BoundaryRestOccurrence,
    written_voice: usize,
    local_has_sources: Option<bool>,
) -> Option<(Range<usize>, usize)> {
    let [(successor, false)] = row.outputs() else {
        return None;
    };
    // Render's original partial capture uses the authenticated pre-note span
    // as the link. A missing source id in that capture adds no authority.
    let omitted_source = local_has_sources == Some(false) && row.source().is_none();
    if row.emission_ordinals() != [0]
        || (row.source() != member.source && !omitted_source)
        || (row.tied_chain() && (local_has_sources.is_none() || member.source.is_none()))
        || (row.auxiliary() && local_has_sources.is_none())
    {
        return None;
    }
    let original = before.get(row.input().clone())?;
    let continued = after.get(successor.clone())?;
    let original_document = roxmltree::Document::parse(original.trim()).ok()?;
    let continued_document = roxmltree::Document::parse(continued.trim()).ok()?;
    let original_note = original_document.root_element();
    let continued_note = continued_document.root_element();
    if [original_note, continued_note]
        .iter()
        .any(|note| !note.has_tag_name("note") || note.attribute("print-object") == Some("no"))
    {
        return None;
    }
    let voice = usize::try_from(extract_first_i64(continued, "voice")?).ok()?;
    if local_has_sources.is_some()
        && (voice != row.local_voice_successor(written_voice)?
            || usize::try_from(extract_first_i64(original, "voice")?).ok()? != written_voice)
    {
        return None;
    }
    if member.source.is_none() {
        return ((local_has_sources.is_some() || voice == written_voice)
            && continued_note.children().any(|n| n.has_tag_name("rest")))
            .then(|| (successor.clone(), voice));
    }
    let playback_ties = |note: roxmltree::Node<'_, '_>| {
        note.children()
            .filter(|child| child.has_tag_name("tie"))
            .map(|child| child.attribute("type").map(str::to_owned))
            .collect::<Vec<_>>()
    };
    if voice == 0
        || sounding_midi(continued) != member.pitch.map(i64::from)
        || playback_ties(original_note) != playback_ties(continued_note)
        || (local_has_sources.is_some()
            && !preserves_split_ties(original, continued, 0, 1, true).ok()?)
        || ["chord", "grace"].iter().any(|&tag| {
            original_note.children().any(|child| child.has_tag_name(tag))
                != continued_note.children().any(|child| child.has_tag_name(tag))
        })
    {
        return None;
    }
    Some((successor.clone(), voice))
}

fn only_plain_stem_direction_changed(before: &str, after: &str) -> bool {
    let Ok(document) = roxmltree::Document::parse(before) else {
        return false;
    };
    let note = document.root_element();
    if !note.has_tag_name("note") || !note.children().any(|child| child.has_tag_name("pitch")) {
        return false;
    }
    let mut stems = note.children().filter(|child| child.has_tag_name("stem"));
    let (Some(stem), None) = (stems.next(), stems.next()) else {
        return false;
    };
    let span = stem.range();
    let replacement = match before.get(span.clone()) {
        Some("<stem>up</stem>") => "<stem>down</stem>",
        Some("<stem>down</stem>") => "<stem>up</stem>",
        _ => return false,
    };
    after.strip_prefix(&before[..span.start])
        .and_then(|suffix| suffix.strip_prefix(replacement)) == Some(&before[span.end..])
}

fn only_rest_display_coordinates_changed(before: &str, after: &str) -> bool {
    fn payload(node: roxmltree::Node<'_, '_>) -> bool {
        if node.is_text() {
            return node.text().is_some_and(|text| !text.trim().is_empty());
        }
        node.is_element()
            && !(node.parent().is_some_and(|parent| parent.has_tag_name("rest"))
                && ["display-step", "display-octave"].iter().any(|&tag| node.has_tag_name(tag)))
    }

    fn same(left: roxmltree::Node<'_, '_>, right: roxmltree::Node<'_, '_>) -> bool {
        if left.is_text() || right.is_text() {
            return left.is_text() && right.is_text() && left.text() == right.text();
        }
        if left.tag_name() != right.tag_name()
            || left.attributes().len() != right.attributes().len()
            || !left.attributes().all(|attribute| {
                right.attribute(attribute.name()) == Some(attribute.value())
            })
        {
            return false;
        }
        let mut right_children = right.children().filter(|node| payload(*node));
        left.children().filter(|node| payload(*node)).all(|child| {
            right_children.next().is_some_and(|other| same(child, other))
        }) && right_children.next().is_none()
    }

    let (Ok(original), Ok(continued)) = (
        roxmltree::Document::parse(before.trim()),
        roxmltree::Document::parse(after.trim()),
    ) else {
        return false;
    };
    same(original.root_element(), continued.root_element())
}

#[cfg(test)]
#[path = "../tests/unit/final_chord_boundary_carrier.rs"]
mod boundary_chord_tests;

#[cfg(test)]
#[path = "../tests/unit/local_voice_metric_rest_transport.rs"]
mod local_metric_rest_tests;

#[path = "owned_local_voice_rest.rs"]
pub(super) mod local_voice_transport;
use local_voice_transport::{
    ExchangeAnchor, LocalLaneExchange, read_local_lane_exchange, validate_local_voice_rest_members,
    verify_complete_local_voice,
};
