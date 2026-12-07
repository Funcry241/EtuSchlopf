use super::{
    DirectPdfStageBinding, RenderResult, RenderStatus, absolute_path, renderer_executable_identity,
    unix_ms_now_string_v1110,
};
use crate::audit_only::renderer_system_break_readback::{
    RendererPrimaryBeamGeometryReadback, RendererStemDirection, audit_paths_text,
    primary_beam_geometry_readback,
};
use crate::pipeline::notation::{H3PrintDirection, H3PrintGroup};
use crate::pipeline::H3MixedGroup;
use std::cell::RefCell;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

thread_local! {
    static LIVE_STEM_SCOPE: RefCell<Option<Option<H3PrintProof>>> = const { RefCell::new(None) };
    static RELEASE_STEM_SCOPE: RefCell<Option<H3PrintProof>> = const { RefCell::new(None) };
    static MIXED_OWNER_TRIAL: RefCell<Option<MixedOwnerTrial>> = const { RefCell::new(None) };
}

#[derive(Clone)]
pub(in crate::pipeline) struct MixedOwnerSource {
    pub(in crate::pipeline) before: String,
    pub(in crate::pipeline) after: String,
    pub(in crate::pipeline) groups: Vec<H3MixedGroup>,
}

struct MixedOwnerTrial {
    winner: Option<MixedOwnerSource>,
    observed: Option<String>,
    role_input: Option<crate::arrangement::InteriorRoleEpoch>,
    role_output: Option<MixedRoleWitness>,
}

pub(in crate::pipeline) struct MixedRoleWitness {
    pub(in crate::pipeline) xml: String,
    pub(in crate::pipeline) roles: Option<crate::arrangement::InteriorRoleEpoch>,
}

pub(in crate::pipeline) fn with_mixed_owner<T>(
    winner: Option<&MixedOwnerSource>,
    role_input: Option<&crate::arrangement::InteriorRoleEpoch>,
    action: impl FnOnce() -> T,
) -> (T, Option<String>, Option<MixedRoleWitness>) {
    struct Reset(Option<MixedOwnerTrial>);
    impl Drop for Reset {
        fn drop(&mut self) {
            MIXED_OWNER_TRIAL.replace(self.0.take());
        }
    }
    let _reset = Reset(MIXED_OWNER_TRIAL.replace(Some(MixedOwnerTrial {
        winner: winner.cloned(), observed: None, role_input: role_input.cloned(), role_output: None,
    })));
    let outcome = action();
    let trial = MIXED_OWNER_TRIAL.replace(None).expect("mixed owner scope");
    (outcome, trial.observed, trial.role_output)
}

pub(super) fn observe_mixed_owner_source(xml: &str) {
    MIXED_OWNER_TRIAL.with_borrow_mut(|trial| {
        if let Some(trial) = trial {
            trial.observed = Some(xml.to_owned());
        }
    });
}

pub(super) fn selected_mixed_source(xml: &str) -> Option<(Vec<H3MixedGroup>, String)> {
    MIXED_OWNER_TRIAL.with_borrow(|trial| {
        let winner = trial.as_ref()?.winner.as_ref()?;
        (winner.before == xml).then(|| (winner.groups.clone(), winner.after.clone()))
    })
}

pub(super) fn observe_mixed_owner_roles(
    before: &str, after: &str, receipts: &crate::master_state_identity::RenderTransitionReceipts,
) {
    MIXED_OWNER_TRIAL.with_borrow_mut(|trial| {
        let Some(trial) = trial else { return };
        let roles = if let Some(input) = &trial.role_input {
            let Ok(carried) = receipts.interior_role_epoch_after(input, before, after, "H3 owner shadow") else {
                return;
            };
            Some(carried)
        } else {
            None
        };
        trial.role_output = Some(MixedRoleWitness { xml: after.to_owned(), roles });
    });
}

// The existing notation writer is also invoked for several read-only plans.
// Only its live source preparation may spend or return a print proof.
pub(in crate::pipeline) fn capture_h3_render_proof<T>(
    action: impl FnOnce() -> T,
) -> (T, Option<H3PrintProof>) {
    struct Reset(Option<Option<H3PrintProof>>);
    impl Drop for Reset {
        fn drop(&mut self) {
            LIVE_STEM_SCOPE.replace(self.0.take());
        }
    }
    let _reset = Reset(LIVE_STEM_SCOPE.replace(Some(None)));
    let result = action();
    (result, LIVE_STEM_SCOPE.replace(None).flatten())
}

pub(in crate::pipeline) fn with_h3_release_proof<T>(
    proof: Option<H3PrintProof>,
    publish: impl FnOnce() -> T,
) -> T {
    struct Reset(Option<H3PrintProof>);
    impl Drop for Reset {
        fn drop(&mut self) {
            RELEASE_STEM_SCOPE.replace(self.0.take());
        }
    }
    let _reset = Reset(RELEASE_STEM_SCOPE.replace(proof));
    publish()
}

pub(super) fn active_h3_release_proof() -> Option<H3PrintProof> {
    RELEASE_STEM_SCOPE.with_borrow(Clone::clone)
}

pub(super) fn h3_live_scope() -> bool {
    LIVE_STEM_SCOPE.with_borrow(Option::is_some)
}

pub(super) fn certify_h3_render_source(
    before: &str,
    candidate: &str,
    groups: &[H3PrintGroup],
) -> bool {
    let proof = qualify_h3_print(before, candidate, groups);
    let admitted = proof.is_some();
    LIVE_STEM_SCOPE.with_borrow_mut(|current| {
        if let Some(slot) = current {
            *slot = proof;
        }
    });
    admitted
}

#[derive(Clone, Debug)]
pub(in crate::pipeline) struct H3PrintProof {
    groups: Vec<H3PrintGroup>,
    note_binding: SourceBinding,
    routes: Vec<PrintRoute>,
}

#[derive(Clone, Debug)]
struct PrintRoute {
    native: bool,
    renderer: String,
    command: String,
}

#[derive(Clone)]
struct SourceBinding {
    digest: String,
    qualified_source: Arc<str>,
}

impl fmt::Debug for SourceBinding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("SourceBinding")
            .field(&self.digest)
            .finish()
    }
}

#[derive(Clone, Copy)]
struct FieldLocation<'a> {
    measure: usize,
    staff: Option<&'a str>,
    pitched_ordinal: Option<usize>,
    measure_child: Option<usize>,
}

struct BindingField<'a> {
    location: FieldLocation<'a>,
    kind: &'a str,
    value: &'a str,
}

impl<'a> FieldLocation<'a> {
    fn field(self, kind: &'a str, value: &'a str) -> BindingField<'a> {
        BindingField {
            location: self,
            kind,
            value,
        }
    }
}

fn staff_label<'a>(node: roxmltree::Node<'a, '_>) -> Option<&'a str> {
    node.children()
        .find(|child| child.has_tag_name("staff"))?
        .text()
        .map(str::trim)
}

fn append_octave_direction_binding<'a>(
    xml: &'a str,
    direction: roxmltree::Node<'a, 'a>,
    location: FieldLocation<'a>,
    fields: &mut Vec<BindingField<'a>>,
) -> Option<()> {
    let continues = direction.descendants().any(|child| {
        child.has_tag_name("octave-shift") && child.attribute("type") == Some("continue")
    });
    fields.push(location.field("octave-direction", "octave-direction"));
    for attribute in direction.attributes() {
        fields.extend([
            location.field("attribute-namespace", attribute.namespace().unwrap_or("")),
            location.field("attribute-name", attribute.name()),
            location.field(attribute.name(), attribute.value()),
        ]);
    }
    // The final layout may consume origin comments and shorten a repeated visible cue.
    // The actual octave event and its staff, voice and score position stay bound.
    let mut omitted_cue = false;
    for child in direction.children() {
        if child.is_comment()
            && child
                .text()
                .and_then(|text| text.strip_prefix("ets-ottava-"))
                .is_some_and(|id| {
                    id.len() == 64
                        && id
                            .bytes()
                            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
                })
        {
            continue;
        }
        if child.is_text() && child.text().is_some_and(|text| text.trim().is_empty()) {
            continue;
        }
        let content = xml.get(child.range())?;
        if continues
            && !omitted_cue
            && matches!(
                content,
                "<direction-type><words font-style=\"italic\">8va</words></direction-type>"
                    | "<direction-type><words font-style=\"italic\">15ma</words></direction-type>"
                    | "<direction-type><words font-style=\"italic\">8vb</words></direction-type>"
                    | "<direction-type><words font-style=\"italic\">15mb</words></direction-type>"
            )
        {
            omitted_cue = true;
            continue;
        }
        let kind = if child
            .descendants()
            .any(|node| node.has_tag_name("octave-shift"))
        {
            "octave-shift"
        } else if child.is_element() {
            child.tag_name().name()
        } else {
            "direction-content"
        };
        fields.push(location.field(kind, content));
    }
    fields.push(location.field("end-octave-direction", "end-octave-direction"));
    Some(())
}

fn note_binding_fields<'a>(
    xml: &'a str,
    document: &'a roxmltree::Document<'a>,
) -> Option<Vec<BindingField<'a>>> {
    let root = document.root_element();
    let mut parts = root.children().filter(|node| node.has_tag_name("part"));
    let part = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    let mut fields = Vec::new();
    for (index, measure) in part
        .children()
        .filter(|node| node.has_tag_name("measure"))
        .enumerate()
    {
        let measure_location = FieldLocation {
            measure: index + 1,
            staff: None,
            pitched_ordinal: None,
            measure_child: None,
        };
        fields.push(measure_location.field("measure-number", measure.attribute("number")?));
        let mut pitched_ordinal = 0;
        for (index, node) in measure
            .children()
            .filter(roxmltree::Node::is_element)
            .enumerate()
        {
            let location = FieldLocation {
                measure_child: Some(index),
                ..measure_location
            };
            match node.tag_name().name() {
                "note" => {
                    let pitched = node.children().any(|child| child.has_tag_name("pitch"));
                    let location = FieldLocation {
                        staff: staff_label(node).or(Some("1")),
                        pitched_ordinal: pitched.then_some(pitched_ordinal),
                        ..location
                    };
                    if pitched {
                        pitched_ordinal += 1;
                        fields.push(location.field(
                            "print-object",
                            node.attribute("print-object").unwrap_or("yes"),
                        ));
                    }
                    for child in node.children().filter(roxmltree::Node::is_element) {
                        if matches!(
                            child.tag_name().name(),
                            "pitch"
                                | "duration"
                                | "staff"
                                | "voice"
                                | "chord"
                                | "grace"
                                | "cue"
                                | "stem"
                                | "beam"
                                | "notehead"
                                | "tie"
                        ) {
                            fields.push(
                                location.field(child.tag_name().name(), xml.get(child.range())?),
                            );
                        }
                    }
                }
                "forward" | "backup" => {
                    let location = FieldLocation {
                        staff: staff_label(node),
                        ..location
                    };
                    fields.push(location.field(node.tag_name().name(), xml.get(node.range())?));
                }
                "attributes" => {
                    for field in node.children().filter(|child| {
                        child.has_tag_name("divisions") || child.has_tag_name("clef")
                    }) {
                        let location = FieldLocation {
                            staff: field
                                .has_tag_name("clef")
                                .then(|| field.attribute("number").unwrap_or("1")),
                            ..location
                        };
                        fields
                            .push(location.field(field.tag_name().name(), xml.get(field.range())?));
                    }
                }
                "direction"
                    if node
                        .descendants()
                        .any(|child| child.has_tag_name("octave-shift")) =>
                {
                    let location = FieldLocation {
                        staff: staff_label(node).or(Some("1")),
                        ..location
                    };
                    append_octave_direction_binding(xml, node, location, &mut fields)?;
                }
                _ => {}
            }
        }
    }
    Some(fields)
}

fn binding_digest(fields: &[BindingField<'_>]) -> String {
    let values = fields.iter().map(|field| field.value).collect::<Vec<_>>();
    crate::sha256::hex(values.join("\0").as_bytes())
}

fn note_binding(xml: &str) -> Option<String> {
    let document = roxmltree::Document::parse(xml).ok()?;
    Some(binding_digest(&note_binding_fields(xml, &document)?))
}

fn describe_binding_field(field: Option<&BindingField<'_>>) -> String {
    let Some(field) = field else {
        return "<fehlt>".into();
    };
    let location = field.location;
    let ordinal =
        |index: Option<usize>| index.map_or_else(|| "-".into(), |index| index.to_string());
    format!(
        "Taktordinal={} Notenzeile={} Tonordinal={} XML-Elementindex={} Art={} Wert={:?}",
        location.measure,
        location.staff.unwrap_or("-"),
        ordinal(location.pitched_ordinal),
        ordinal(location.measure_child),
        field.kind,
        field.value,
    )
}

fn verify_note_binding(binding: &SourceBinding, xml: &str) -> anyhow::Result<()> {
    let document = roxmltree::Document::parse(xml).ok();
    let actual = document
        .as_ref()
        .and_then(|document| note_binding_fields(xml, document));
    let Some(actual) = actual else {
        anyhow::bail!(
            "H3: die gebundenen Notenvorkommen der Druckquelle haben sich geändert; Druckquelle nicht lesbar"
        );
    };
    if binding_digest(&actual) == binding.digest {
        return Ok(());
    }
    let expected_xml = binding.qualified_source.as_ref();
    let expected_document = roxmltree::Document::parse(expected_xml).ok();
    let expected = expected_document
        .as_ref()
        .and_then(|document| note_binding_fields(expected_xml, document));
    let Some(expected) = expected else {
        anyhow::bail!(
            "H3: die gebundenen Notenvorkommen der Druckquelle haben sich geändert; belegte Quelle nicht lesbar"
        );
    };
    let index = expected
        .iter()
        .zip(&actual)
        .take_while(|(before, after)| before.value == after.value)
        .count();
    anyhow::bail!(
        "H3: die gebundenen Notenvorkommen der Druckquelle haben sich geändert; Feld {}: erwartet [{}]; gefunden [{}]",
        index + 1,
        describe_binding_field(expected.get(index)),
        describe_binding_field(actual.get(index)),
    );
}

type Breaks = (Vec<usize>, Vec<usize>, usize);

pub(super) fn page_starts(xml: &str, pdf: &Path) -> Option<Vec<usize>> {
    let bytes = fs::read(pdf).ok()?;
    let layout = audit_paths_text(xml, &bytes).ok()?;
    let pages = layout.rendered_page_starts;
    (pages.len() == layout.pdf_pages
        && pages.first() == Some(&1)
        && pages.windows(2).all(|pair| pair[0] < pair[1])).then_some(pages)
}

fn inspect(xml: &str, pdf: &Path) -> Option<(RendererPrimaryBeamGeometryReadback, Breaks)> {
    let bytes = std::fs::read(pdf).ok()?;
    let layout = audit_paths_text(xml, &bytes).ok()?;
    let geometry = primary_beam_geometry_readback(xml, &bytes).ok()?;
    Some((
        geometry,
        (
            layout.rendered_system_starts,
            layout.rendered_page_starts,
            layout.pdf_pages,
        ),
    ))
}

fn observed_group(
    geometries: &RendererPrimaryBeamGeometryReadback,
    group: &H3PrintGroup,
) -> Option<Vec<RendererStemDirection>> {
    if group.beamed
        && geometries
            .cohort_geometry(group.measure, group.staff, &group.pitched_ordinals)?
            .visible_fragments
            != 1
    {
        return None;
    }
    group
        .pitched_ordinals
        .iter()
        .map(|&ordinal| geometries.stem_direction(group.measure, group.staff, ordinal))
        .collect()
}

fn expected(group: &H3PrintGroup) -> RendererStemDirection {
    match group.direction {
        H3PrintDirection::Up => RendererStemDirection::Up,
        H3PrintDirection::Down => RendererStemDirection::Down,
    }
}

pub(super) struct BoundPrint<'a> {
    pub(super) pdf: &'a Path,
    pub(super) native: bool,
    pub(super) renderer: &'a str,
    pub(super) command: &'a str,
}

impl BoundPrint<'_> {
    fn same_route(&self, other: &Self) -> bool {
        self.native == other.native
            && self.renderer == other.renderer
            && self.command == other.command
    }

    fn matches(&self, route: &PrintRoute) -> bool {
        self.native == route.native
            && self.renderer == route.renderer
            && self.command == route.command
    }
}

pub(super) fn qualify_staged_mixed_print(
    before: (&str, BoundPrint<'_>),
    after: (&str, BoundPrint<'_>),
    groups: &[&crate::pipeline::H3MixedGroup],
    prior: Option<&H3PrintProof>,
) -> Option<H3PrintProof> {
    let (before_xml, before) = before;
    let (after_xml, after) = after;
    if groups.is_empty() || !before.same_route(&after) {
        return None;
    }
    let (old_ink, old_breaks) = inspect(before_xml, before.pdf)?;
    let (new_ink, new_breaks) = inspect(after_xml, after.pdf)?;
    if old_breaks != new_breaks {
        return None;
    }
    let all_in_direction = |ink, group: &H3PrintGroup| {
        observed_group(ink, group).is_some_and(|directions| {
            directions.into_iter().all(|direction| direction == expected(group))
        })
    };
    let mut verified = Vec::new();
    if let Some(prior) = prior {
        verify_note_binding(&prior.note_binding, before_xml).ok()?;
        if !prior.routes.iter().any(|route| before.matches(route))
            || !prior.groups.iter().all(|group| all_in_direction(&old_ink, group))
        {
            return None;
        }
        verified.clone_from(&prior.groups);
    }
    for group in groups {
        let mut incumbent = group.print.clone();
        incumbent.direction = group.incumbent_direction;
        if !all_in_direction(&old_ink, &incumbent) {
            return None;
        }
        verified.push(group.print.clone());
    }
    if !verified.iter().all(|group| all_in_direction(&new_ink, group)) {
        return None;
    }
    Some(H3PrintProof {
        groups: verified,
        note_binding: SourceBinding {
            digest: note_binding(after_xml)?,
            qualified_source: Arc::from(after_xml),
        },
        routes: vec![PrintRoute {
            native: after.native,
            renderer: after.renderer.to_owned(),
            command: after.command.to_owned(),
        }],
    })
}

pub(in crate::pipeline) fn qualify_h3_print(
    before: &str,
    candidate: &str,
    groups: &[H3PrintGroup],
) -> Option<H3PrintProof> {
    if groups.is_empty() {
        return None;
    }
    let note_binding = note_binding(candidate)?;
    let mut routes = Vec::new();
    for native in [true, false] {
        let mut baseline = None;
        let Some((before_renderer, before_command)) =
            super::native_mscx::probe_stem_pdf(before, native, |pdf| {
                baseline = inspect(before, pdf);
                baseline.is_some()
            })
        else {
            continue;
        };
        let (before_ink, before_breaks) = baseline?;
        if !groups.iter().all(|group| {
            observed_group(&before_ink, group).is_some_and(|directions| {
                directions
                    .into_iter()
                    .any(|direction| direction != expected(group))
            })
        }) {
            continue;
        }
        let proof = super::native_mscx::probe_stem_pdf(candidate, native, |pdf| {
            inspect(candidate, pdf).is_some_and(|(ink, breaks)| {
                breaks == before_breaks
                    && groups.iter().all(|group| {
                        observed_group(&ink, group).is_some_and(|directions| {
                            directions
                                .into_iter()
                                .all(|direction| direction == expected(group))
                        })
                    })
            })
        });
        if let Some((renderer, command)) = proof
            && renderer == before_renderer
            && command == before_command
        {
            routes.push(PrintRoute {
                native,
                renderer,
                command,
            });
        }
    }
    eprintln!(
        "ETUSCHLOPF: H3PrintAdmission: proposed_groups={}; qualified_routes={}; retained_groups={}",
        groups.len(),
        routes.len(),
        if routes.is_empty() { groups.len() } else { 0 },
    );
    (!routes.is_empty()).then(|| H3PrintProof {
        groups: groups.to_vec(),
        note_binding: SourceBinding {
            digest: note_binding,
            qualified_source: Arc::from(candidate),
        },
        routes,
    })
}

pub(super) fn validate_h3_staged_pdf(
    proof: Option<&H3PrintProof>,
    input: &Path,
    pdf: &Path,
    native: Option<&Path>,
    renderer: &str,
    command: &str,
) -> anyhow::Result<Option<String>> {
    let Some(proof) = proof else { return Ok(None) };
    anyhow::ensure!(
        proof
            .routes
            .iter()
            .any(|route| route.native == native.is_some()
                && route.renderer == renderer
                && route.command == command),
        "H3: tatsächlicher Druckweg ist für die Halsgruppen nicht belegt"
    );
    let xml = std::fs::read_to_string(input)?;
    verify_note_binding(&proof.note_binding, &xml)?;
    let (ink, _) = inspect(&xml, pdf)
        .ok_or_else(|| anyhow::anyhow!("H3: endgültige Halsgeometrie ist nicht lesbar"))?;
    anyhow::ensure!(
        proof.groups.iter().all(|group| {
            observed_group(&ink, group).is_some_and(|directions| {
                directions
                    .into_iter()
                    .all(|direction| direction == expected(group))
            })
        }),
        "H3: endgültiges PDF bestätigt die Richtung der vollständigen Halsgruppen nicht"
    );
    let file_hash =
        |path: &Path| -> anyhow::Result<String> { Ok(crate::sha256::hex(&std::fs::read(path)?)) };
    let native_hash = native
        .map(file_hash)
        .transpose()?
        .unwrap_or_else(|| "none".into());
    Ok(Some(format!(
        "H3FinalPrint: groups={}; native_sha256={}; source_sha256={}; pdf_sha256={}; after_owner_writes=0",
        proof.groups.len(),
        native_hash,
        crate::sha256::hex(xml.as_bytes()),
        file_hash(pdf)?,
    )))
}

pub(super) fn render_direct_with_h3(
    input: &Path,
    output: &Path,
    proof: &H3PrintProof,
    write_staged_pdf: impl FnOnce(&Path, &Path) -> RenderResult,
    admit: impl FnOnce() -> anyhow::Result<()>,
) -> anyhow::Result<RenderResult> {
    use anyhow::Context as _;
    use std::sync::atomic::{AtomicU64, Ordering};
    static ID: AtomicU64 = AtomicU64::new(0);
    struct Stage(PathBuf);
    impl Drop for Stage {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    let output = absolute_path(output);
    let directory = output
        .parent()
        .context("H3: PDF-Ausgabeordner fehlt")?
        .join(format!(
            ".etuschlopf-h3-{}-{}-{}",
            std::process::id(),
            unix_ms_now_string_v1110(),
            ID.fetch_add(1, Ordering::Relaxed),
        ));
    fs::create_dir(&directory)?;
    let stage = Stage(directory);
    let staged_pdf = stage
        .0
        .join(output.file_name().context("H3: PDF-Ausgabename fehlt")?);
    let before = fs::read(input)?;
    let mut rendered = write_staged_pdf(input, &staged_pdf);
    anyhow::ensure!(
        rendered.status == RenderStatus::Written,
        "H3: gestufter MusicXML-Druck war nicht erfolgreich: {}",
        rendered.message
    );
    let consumer = rendered
        .probe_identity
        .as_mut()
        .context("H3: tatsächlicher Renderer fehlt")?;
    let command = consumer
        .command_at_bound_paths(input, &staged_pdf)
        .context("H3: tatsächlicher Renderer-Aufruf fehlt")?;
    let identity = renderer_executable_identity(&consumer.executable);
    anyhow::ensure!(
        fs::read(input)? == before,
        "H3: MusicXML änderte sich beim Druck"
    );
    let evidence =
        validate_h3_staged_pdf(Some(proof), input, &staged_pdf, None, &identity, command)?;
    let pdf_sha256 = crate::sha256::hex(&fs::read(&staged_pdf)?);
    admit()?;
    fs::rename(&staged_pdf, &output)?;
    consumer.direct_stage = Some(DirectPdfStageBinding {
        consumed_input: None,
        published: output.clone(),
        consumed: staged_pdf.clone(),
        pdf_sha256,
    });
    rendered.message = rendered
        .message
        .replace(&staged_pdf.to_string_lossy()[..], &output.to_string_lossy());
    if let Some(evidence) = evidence {
        rendered.message.push('\n');
        rendered.message.push_str(&evidence);
    }
    Ok(rendered)
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPEATED_OCTAVE_CUE: &str =
        "<direction-type><words font-style=\"italic\">8va</words></direction-type>";

    fn origin_comment(event: &str) -> String {
        format!("<!--ets-ottava-{}-->", crate::sha256::hex(event.as_bytes()))
    }

    fn synthetic_beam() -> String {
        let measure = 1;
        let heads = [("C", "begin"), ("D", "continue"), ("E", "continue"), ("F", "end")]
            .into_iter().map(|(step, beam)| format!(
                "<note><pitch><step>{step}</step><octave>5</octave></pitch><duration>1</duration>\
                 <voice>1</voice><type>eighth</type><stem>up</stem><staff>1</staff><beam>{beam}</beam></note>",
            )).collect::<String>();
        format!(
            r#"<score-partwise version="4.0">
        <defaults><scaling><millimeters>7</millimeters><tenths>40</tenths></scaling></defaults>
        <part-list><score-part id="P1"><part-name>Piano</part-name></score-part></part-list>
        <part id="P1"><measure number="{measure}">
        <attributes><divisions>2</divisions><time><beats>2</beats><beat-type>4</beat-type></time>
        <staves>2</staves><clef number="1"><sign>G</sign><line>2</line></clef>
        <clef number="2"><sign>F</sign><line>4</line></clef></attributes>
        {heads}<backup><duration>4</duration></backup>
        <note><rest measure="yes"/><duration>4</duration><voice>2</voice><staff>2</staff></note>
        </measure></part></score-partwise>"#
        )
    }

    fn with_octave_markers(xml: &str) -> String {
        let start = origin_comment("start");
        let stop = origin_comment("stop");
        xml.replace("<octave>5</octave>", "<octave>6</octave>")
            .replace(
                "</attributes>",
                &format!(
                    "</attributes><direction placement=\"above\">{start}<direction-type>\
                     <octave-shift type=\"down\" size=\"8\" number=\"1\"/></direction-type>\
                     <staff>1</staff></direction>"
                ),
            )
            .replace(
                "<backup>",
                &format!(
                    "<direction placement=\"above\">{stop}<direction-type>\
                     <octave-shift type=\"stop\" size=\"8\" number=\"1\"/></direction-type>\
                     <staff>1</staff></direction><backup>"
                ),
            )
    }

    fn without_origin_comments(xml: &str) -> String {
        xml.replace(&origin_comment("start"), "")
            .replace(&origin_comment("stop"), "")
    }

    fn continued_octave() -> String {
        format!(
            "<direction placement=\"above\">{REPEATED_OCTAVE_CUE}<direction-type>\
             <octave-shift type=\"continue\" size=\"8\" number=\"1\"/></direction-type>\
             <staff>1</staff></direction>"
        )
    }

    #[test]
    fn proof_binding_rejects_late_stem_or_voice_changes_but_permits_layout_attributes() {
        let xml = synthetic_beam();
        let original = note_binding(&xml);
        assert!(original.is_some());
        assert_eq!(
            original,
            note_binding(&xml.replace("<measure ", "<measure width=\"90\" "))
        );
        assert_ne!(
            original,
            note_binding(&xml.replace("<stem>up</stem>", "<stem>down</stem>"))
        );
        assert_ne!(
            original,
            note_binding(&xml.replace("<voice>1</voice>", "<voice>7</voice>"))
        );
    }

    #[test]
    fn binding_failure_reports_first_differing_field_and_physical_occurrence() {
        let xml = synthetic_beam();
        let binding = SourceBinding {
            digest: note_binding(&xml).unwrap(),
            qualified_source: Arc::from(xml.as_str()),
        };
        let after = xml.replacen("<stem>up</stem>", "<stem>down</stem>", 1);
        let failure = verify_note_binding(&binding, &after)
            .unwrap_err()
            .to_string();
        assert!(failure.contains("Taktordinal=1 Notenzeile=1 Tonordinal=0"));
        assert!(failure.contains("Art=stem Wert=\"<stem>up</stem>\""));
        assert!(failure.contains("Art=stem Wert=\"<stem>down</stem>\""));
        verify_note_binding(
            &binding,
            &xml.replace("<measure ", "<measure width=\"90\" "),
        )
        .unwrap();
    }

    #[test]
    fn proof_binding_preserves_octave_course_across_reader_label_removal() {
        let next_note = "<note><pitch><step>D</step>";
        let xml = with_octave_markers(&synthetic_beam()).replacen(
            next_note,
            &format!("{}{next_note}", continued_octave()),
            1,
        );
        let layout = without_origin_comments(&xml).replace(REPEATED_OCTAVE_CUE, "");
        let qualified = note_binding(&xml);
        assert!(qualified.is_some());
        assert_ne!(xml, layout);
        assert_eq!(qualified, note_binding(&layout));
        for (old, new) in [
            ("type=\"down\"", "type=\"up\""),
            ("size=\"8\"", "size=\"15\""),
            ("size=\"8\" number=\"1\"", "size=\"8\" number=\"2\""),
            ("placement=\"above\"", "placement=\"below\""),
            ("</direction-type><staff>1", "</direction-type><staff>2"),
            (
                "</direction-type><staff>1",
                "</direction-type><offset>1</offset><staff>1",
            ),
            (
                "</direction-type><staff>1",
                "</direction-type><voice>2</voice><staff>1",
            ),
            ("<octave>6</octave>", "<octave>5</octave>"),
            ("<duration>1</duration>", "<duration>2</duration>"),
        ] {
            let changed = layout.replacen(old, new, 1);
            assert_ne!(changed, layout, "missing fixture field {old}");
            assert_ne!(qualified, note_binding(&changed), "changed field {old}");
        }
        let different_appearance = layout.replacen(
            "<direction placement=\"above\">",
            &format!("<direction placement=\"above\">{REPEATED_OCTAVE_CUE}"),
            1,
        );
        assert_ne!(qualified, note_binding(&different_appearance));
    }

    #[test]
    #[ignore = "requires stock MuseScore 4.7.5 and its bundled engraving fonts"]
    fn stock_pdf_reports_the_opposite_direction_before_and_after_a_complete_group_edit() {
        let root = std::env::temp_dir().join(format!(
            "etuschlopf-h3-stock-test-{}-{}",
            std::process::id(),
            super::unix_ms_now_string_v1110(),
        ));
        std::fs::create_dir(&root).unwrap();
        crate::pipeline::persisted_schema_validation::register_final_artifacts(
            &root.join("product.musicxml"),
            &root.join("product.render.musicxml"),
            &root.join("product.pdf"),
        )
        .unwrap();
        let continuation_measure = 2;
        let first_measure = "<note><pitch><step>C</step><octave>6</octave></pitch>\
                             <duration>4</duration><voice>1</voice><type>half</type><staff>1</staff>\
                             </note><backup><duration>4</duration></backup>\
                             <note><rest measure=\"yes\"/><duration>4</duration><voice>2</voice>\
                             <staff>2</staff></note>";
        let before = with_octave_markers(&synthetic_beam()).replacen(
            "<note><pitch>",
            &format!(
                "{first_measure}</measure><measure number=\"{continuation_measure}\">\
                 <print new-system=\"yes\"/>{}<note><pitch>",
                continued_octave()
            ),
            1,
        );
        let after = before.replace("<stem>up</stem>", "<stem>down</stem>");
        let group = H3PrintGroup {
            measure: continuation_measure,
            staff: 1,
            pitched_ordinals: vec![0, 1, 2, 3],
            direction: H3PrintDirection::Down,
            beamed: true,
        };
        let proof = qualify_h3_print(&before, &after, std::slice::from_ref(&group)).unwrap();
        let direct_route = proof.routes.iter().find(|route| !route.native).unwrap();
        let final_source = without_origin_comments(&after).replace(REPEATED_OCTAVE_CUE, "");
        let input = root.join("product.musicxml");
        std::fs::write(&input, &final_source).unwrap();
        assert!(
            super::super::native_mscx::probe_stem_pdf(&final_source, false, |pdf| {
                let receipt = validate_h3_staged_pdf(
                    Some(&proof),
                    &input,
                    pdf,
                    None,
                    &direct_route.renderer,
                    &direct_route.command,
                )
                .unwrap()
                .unwrap();
                receipt.starts_with("H3FinalPrint: groups=1;")
            })
            .is_some()
        );
        assert!(qualify_h3_print(&after, &after, &[group]).is_none());
        std::fs::remove_dir_all(root).unwrap();
    }
}
