//! Read the selected, continued material. Byte ranges locate authenticated
//! occurrences within one epoch. They never identify an occurrence at birth.
use super::*;
use crate::midi_seed::interior_rest_role::BoundInteriorRole;
use anyhow::{Context, bail};

#[derive(Clone, Debug)]
pub(crate) struct InteriorRoleGroup {
    binding: Arc<BoundInteriorRole>,
    locations: std::result::Result<Vec<RoleLocation>, String>,
}

#[derive(Clone, Debug)]
struct RoleLocation {
    member: usize,
    interval: Range<i64>,
    bytes: Range<usize>,
}

#[derive(Clone, Debug)]
pub(crate) struct InteriorRoleEpoch {
    source: Arc<str>,
    groups: Vec<InteriorRoleGroup>,
}

#[derive(Default)]
pub(crate) struct InteriorRestReadSet(BTreeMap<(usize, usize), RhythmicCreationIdentity>);
impl InteriorRestReadSet {
    pub(crate) fn contains_note(&self, start: usize, end: usize) -> bool {
        self.0.contains_key(&(start, end))
    }
}

fn preserves_split_ties(
    original: &str,
    fragment: &str,
    position: usize,
    count: usize,
) -> Result<bool> {
    let source = roxmltree::Document::parse(original.trim())?;
    let current = roxmltree::Document::parse(fragment.trim())?;
    let has = |doc: &roxmltree::Document<'_>, name: &str, direction: &str| {
        doc.descendants()
            .any(|node| node.has_tag_name(name) && node.attribute("type") == Some(direction))
    };
    for name in ["tie", "tied"] {
        let incoming = position > 0 || has(&source, name, "stop");
        let outgoing = position + 1 < count || has(&source, name, "start");
        if has(&current, name, "stop") != incoming || has(&current, name, "start") != outgoing {
            return Ok(false);
        }
    }
    Ok(true)
}

impl OwnedRhythmicContinuation {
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
            .map(|binding| {
                let locations = (|| -> Result<Vec<RoleLocation>> {
                    let mut result = Vec::new();
                    for (index, member) in binding.members.iter().enumerate() {
                        let mut pieces = by_root
                            .get(&member.root)
                            .context("Missing written role root")?
                            .clone();
                        pieces.sort_by_key(|p| (p.origin.interval.start, p.origin.interval.end));
                        ensure!(!pieces.is_empty(), "Empty role continuation");
                        let count = pieces.len();
                        if member.source.is_none() {
                            ensure!(
                                count == 1 && pieces[0].creation == member.root,
                                "Interior rest was replaced or split"
                            );
                        }
                        let original = self
                            .initial_custody
                            .roots
                            .get(&member.root)
                            .context("Unknown role birth")?;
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
                            if count > 1 {
                                let text = xml
                                    .get(piece.bytes.clone())
                                    .context("Missing written role fragment")?;
                                ensure!(
                                    preserves_split_ties(&original.note, text, position, count)?,
                                    "Pitched fragments lack an original continuous tie"
                                );
                            }
                            cursor = interval.end;
                            result.push(RoleLocation {
                                member: index,
                                interval: interval.clone(),
                                bytes: piece.bytes.clone(),
                            });
                        }
                        ensure!(cursor == member.interval.end, "Incomplete role interval");
                    }
                    Ok(result)
                })()
                .map_err(|error| format!("{error:#}"));
                InteriorRoleGroup {
                    binding: Arc::new(binding.clone()),
                    locations,
                }
            })
            .collect();
        let mut epoch = InteriorRoleEpoch {
            source: self.snapshot.clone(),
            groups,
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
    ) -> impl Iterator<Item = Vec<(usize, u8, crate::midi_seed::interior_rest_role::WrittenRole)>> + '_
    {
        self.groups
            .iter()
            .filter(|group| group.locations.is_ok())
            .map(|group| {
                group
                    .binding
                    .members
                    .iter()
                    .filter_map(|member| {
                        member
                            .source
                            .map(|source| (source, member.staff, member.role))
                    })
                    .collect()
            })
    }

    pub(crate) fn has_bound_groups(&self) -> bool {
        self.groups.iter().any(|group| group.locations.is_ok())
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.groups.is_empty()
    }

    pub(crate) fn observe(&self, actual: &str, stage: &str) {
        if self.is_empty() {
            return;
        }
        match self.observed_digest(actual) {
            Ok((bound, digest)) => eprintln!(
                "WrittenInteriorRole stage={stage} bound={bound}/{} sha256={digest} first_open={:?}",
                self.groups.len(),
                self.first_open()
            ),
            Err(error) => eprintln!("WrittenInteriorRole stage={stage} unavailable={error:#}"),
        }
    }

    fn observed_digest(&self, actual: &str) -> Result<(usize, String)> {
        use std::io::Write as _;
        let bound = self
            .groups
            .iter()
            .filter(|group| group.locations.is_ok())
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
            writeln!(projected, "group {}", locations.len())?;
            for location in locations {
                let member = &group.binding.members[location.member];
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
                    member.role
                )?;
            }
            for triple in &group.binding.flanks_and_rest {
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
                            if group.binding.members[location.member].source.is_some() {
                                "pitched carrier"
                            } else {
                                "interior rest"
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
        for group in &mut self.groups {
            let Ok(locations) = &group.locations else {
                continue;
            };
            let carried = locations
                .iter()
                .map(|location| {
                    let span = &location.bytes;
                    let member = &group.binding.members[location.member];
                    let target = course.carry(span.clone())?;
                    if member.source.is_none() {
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
                let member = &group.binding.members[location.member];
                let span = &location.bytes;
                if member.source.is_none() {
                    ensure!(
                        output
                            .0
                            .insert((span.start, span.end), member.root)
                            .is_none(),
                        "Duplicate rest authorization"
                    );
                }
            }
        }
        Ok(output)
    }

    pub(crate) fn mark_open(&mut self, reason: &str) {
        for group in &mut self.groups {
            if group.locations.is_ok() {
                group.locations = Err(reason.to_owned());
            }
        }
    }

    pub(crate) fn first_open(&self) -> Option<&str> {
        self.groups
            .iter()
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
                    let member = &group.binding.members[location.member];
                    let span = &location.bytes;
                    let actual = by_span
                        .get(&(span.start, span.end))
                        .context("Missing continued physical occurrence")?;
                    ensure!(
                        actual.staff == member.staff
                            && actual.interval == location.interval
                            && extract_first_i64(&actual.text, "voice")
                                == Some(i64::try_from(member.written_voice)?),
                        "Different written staff, cursor interval or voice"
                    );
                    ensure!(
                        sounding_midi(&actual.text) == member.pitch.map(i64::from)
                            && actual.text.contains("<rest") == member.source.is_none(),
                        "Changed role carrier"
                    );
                    if member.source.is_none() {
                        let node = roxmltree::Document::parse(actual.text.trim())?;
                        ensure!(
                            node.root_element().attribute("print-object") != Some("no"),
                            "Bound interior rest is hidden"
                        );
                    }
                }
                for [left, pause, right] in &group.binding.flanks_and_rest {
                    let mut members = [left, pause, right]
                        .map(|root| group.binding.members.iter().find(|m| m.root == *root));
                    let [Some(l), Some(p), Some(r)] = members.as_mut_slice() else {
                        bail!("Incomplete flank triple");
                    };
                    ensure!(
                        p.source.is_none()
                            && l.source.is_some()
                            && r.source.is_some()
                            && l.interval.end == p.interval.start
                            && p.interval.end == r.interval.start
                            && l.role == p.role
                            && r.role == p.role,
                        "Changed flank or role binding"
                    );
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
        for group in &mut self.groups {
            let Ok(locations) = &mut group.locations else {
                continue;
            };
            let mut touched = None;
            for piece in locations {
                let member = &group.binding.members[piece.member];
                let location = &mut piece.bytes;
                let mut removed = 0;
                let mut inserted = 0;
                for (edit, replacement) in edits {
                    if edit.end <= location.start {
                        removed += edit.len();
                        inserted += replacement.len();
                    } else if edit.start < location.end && touched.is_none() {
                        let kind = if member.source.is_none() {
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
                *location = location.start - removed + inserted..location.end - removed + inserted;
            }
            if let Some(reason) = touched {
                group.locations = Err(reason);
            }
        }
        self.inspect_material(after, stage)?;
        self.source = Arc::from(after);
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn live_triples(&self) -> Vec<[RhythmicCreationIdentity; 3]> {
        self.groups
            .iter()
            .filter(|g| g.locations.is_ok())
            .flat_map(|g| g.binding.flanks_and_rest.iter().copied())
            .collect()
    }
}
