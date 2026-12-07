//! Qualify a complete mixed beam group on the physical release route.
use super::h3_direct_stage::{DirectProfile, DirectStage};
use super::h3_print_proof::{
    BoundPrint, H3PrintProof, page_starts, qualify_staged_mixed_print, validate_h3_staged_pdf,
};
use super::native_mscx::{self, NativePageSpacing, NativePrintProfile, StagedNativePrint};
use super::{PhraseSvgPreview, RenderResult};
use crate::pipeline::H3MixedGroup;
use crate::pipeline::notation::{draft_h3_mixed_stems, plan_h3_mixed_stems};
use crate::pipeline::svg_notation_geometry::h3_mixed::{
    AttackMarks, GroupMarks, GroupReading, Scene, Veto,
};
use crate::source::SourcePlan;
use roxmltree::{Document, Node};
use std::collections::BTreeMap;
use std::path::Path;

pub(in crate::pipeline) struct MixedSelection {
    pub(in crate::pipeline) xml: String,
    pub(in crate::pipeline) groups: Vec<H3MixedGroup>,
    pub(in crate::pipeline) proof: H3PrintProof,
    pub(in crate::pipeline) stage: MixedStage,
}

pub(in crate::pipeline) struct MixedReleasePrint {
    pub(in crate::pipeline) xml: String,
    pub(in crate::pipeline) stage: MixedStage,
}

pub(in crate::pipeline) enum MixedStage {
    Native(Box<StagedNativePrint>),
    Direct(Box<DirectStage>),
}

impl MixedStage {
    pub(in crate::pipeline) fn staged_pdf(&self) -> &Path {
        self.observation().pdf
    }

    pub(in crate::pipeline) fn matches_page_consumer(
        &self, consumer: &super::RendererProbeIdentity, input: &Path, output: &Path,
    ) -> bool {
        let stage = self.observation();
        super::renderer_executable_identity(&consumer.executable) == stage.renderer
            && consumer.command_at_bound_paths(input, output) == Some(stage.command)
    }

    pub(in crate::pipeline) fn matches_preview(&self, preview: &PhraseSvgPreview) -> bool {
        match self {
            Self::Native(stage) => stage.matches_preview(preview),
            Self::Direct(stage) => stage.matches_preview(preview),
        }
    }

    pub(in crate::pipeline) fn matches_page_spacing(&self, spacing: Option<&NativePageSpacing>) -> bool {
        match self {
            Self::Native(stage) => stage.matches_page_spacing(spacing),
            Self::Direct(_) => spacing.is_none(),
        }
    }

    fn observation(&self) -> BoundPrint<'_> {
        match self {
            Self::Native(stage) => {
                let observed = stage.print_observation();
                BoundPrint {
                    pdf: observed.pdf,
                    native: true,
                    renderer: observed.renderer_identity,
                    command: observed.command_label,
                }
            }
            Self::Direct(stage) => BoundPrint {
                pdf: stage.pdf(),
                native: false,
                renderer: stage.renderer_identity(),
                command: stage.command_label(),
            },
        }
    }

    pub(super) fn publish_bound_mixed_print(
        self,
        input: &Path,
        output: &Path,
        source: &SourcePlan,
        previous_native: Option<&str>,
        proof: &H3PrintProof,
        admit_direct: impl FnOnce() -> anyhow::Result<()>,
    ) -> anyhow::Result<RenderResult> {
        match self {
            Self::Native(stage) => native_mscx::publish_staged_native_print(
                *stage,
                input,
                source,
                previous_native,
                Some(proof),
            ),
            Self::Direct(stage) => {
                let evidence = validate_h3_staged_pdf(
                    Some(proof),
                    input,
                    stage.pdf(),
                    None,
                    stage.renderer_identity(),
                    stage.command_label(),
                )?;
                let mut render = (*stage).publish_bound_direct_print(input, output, admit_direct)?;
                if let Some(line) = evidence {
                    render.message.push('\n');
                    render.message.push_str(&line);
                }
                Ok(render)
            }
        }
    }
}

enum Route<'a> {
    Native(NativeRoute<'a>),
    Direct(DirectProfile),
}

struct NativeRoute<'a> {
    input: &'a Path,
    source: &'a SourcePlan,
    profile: NativePrintProfile,
    page_spacing: Option<&'a NativePageSpacing>,
    beam_slot_sp: Option<f64>,
}

impl NativeRoute<'_> {
    fn stage_mixed_native_candidate(&self, xml: &str) -> Option<StagedNativePrint> {
        let stage = self.profile.stage_bound_native_print(self.input, xml.as_bytes(), self.source, self.page_spacing)
            .ok().flatten()?;
        if self.beam_slot_sp.is_some() && self.beam_slot_sp != stage.print_observation().beam_slot_sp {
            return None;
        }
        Some(stage)
    }
}

struct Trial {
    scene: Scene,
    stage: Option<MixedStage>,
}

impl Route<'_> {
    fn individual_scene(
        &self, xml: &str, group: &H3MixedGroup, marks: &GroupMarks,
        page: usize, baseline: Option<(&MixedStage, &[String])>,
    ) -> Option<Scene> {
        let groups = [group];
        let marks = std::slice::from_ref(marks);
        match self {
            Self::Native(route) => {
                let alternate;
                let stage = match baseline {
                    Some((MixedStage::Native(stage), _)) => stage.as_ref(),
                    Some(_) => return None,
                    None => {
                        alternate = route.stage_mixed_native_candidate(xml)?;
                        &alternate
                    }
                };
                let observed = stage.print_observation();
                if observed.source_bytes != xml.as_bytes() {
                    return None;
                }
                let plain = observed.svg.get(page)?;
                let tagged = stage.mixed_marked_svg_page(&groups, marks, page)?;
                Scene::read(std::slice::from_ref(plain), std::slice::from_ref(&tagged), marks)
            }
            Self::Direct(profile) => {
                let rendered;
                let plain = match baseline {
                    Some((MixedStage::Direct(_), pages)) => pages.get(page)?,
                    Some(_) => return None,
                    None => {
                        rendered = profile.svg_page(xml, page)?;
                        &rendered
                    }
                };
                let tagged = profile.svg_page(&mark_direct_xml(xml, &groups, marks)?, page)?;
                Scene::read(std::slice::from_ref(plain), std::slice::from_ref(&tagged), marks)
            }
        }
    }

    fn incumbent_page_scene(
        &self,
        xml: &str,
        groups: &[&H3MixedGroup],
        marks: &[GroupMarks],
        page: usize,
        baseline: &MixedStage,
        direct_plain: &[String],
    ) -> Result<Scene, &'static str> {
        let (plain, tagged) = match (self, baseline) {
            (Self::Native(_), MixedStage::Native(stage)) => {
                let observed = stage.print_observation();
                if observed.source_bytes != xml.as_bytes() {
                    return Err("unbound_baseline");
                }
                let plain = observed.svg.get(page).ok_or("missing_baseline_page")?;
                let tagged = stage.mixed_marked_svg_page(groups, marks, page)
                    .ok_or("grouped_native_export")?;
                (plain, tagged)
            }
            (Self::Direct(profile), MixedStage::Direct(_)) => {
                let plain = direct_plain.get(page).ok_or("missing_baseline_page")?;
                let marked_xml = mark_direct_xml(xml, groups, marks).ok_or("invalid_marker_plan")?;
                let tagged = profile.svg_page(&marked_xml, page).ok_or("grouped_svg_export")?;
                (plain, tagged)
            }
            _ => return Err("unbound_baseline"),
        };
        Scene::read_incumbent_page(plain, &tagged, marks)
    }

    fn incumbent_scene(
        &self, xml: &str, groups: &[&H3MixedGroup], marks: &[GroupMarks],
        baseline: &MixedStage, direct_plain: &[String],
    ) -> Option<Scene> {
        match (self, baseline) {
            (Self::Native(_), MixedStage::Native(stage)) => {
                let observed = stage.print_observation();
                let tagged = stage.mixed_marked_svg(groups, marks)?;
                Scene::read(observed.svg, &tagged, marks)
            }
            (Self::Direct(profile), MixedStage::Direct(_)) => {
                let tagged = profile.svg(&mark_direct_xml(xml, groups, marks)?)?;
                Scene::read(direct_plain, &tagged, marks)
            }
            _ => None,
        }
    }

    fn render_mixed_selection_scene(
        &self,
        xml: &str,
        groups: &[&H3MixedGroup],
        marks: &[GroupMarks],
    ) -> Option<Trial> {
        match self {
            Self::Native(route) => {
                let native = route.stage_mixed_native_candidate(xml)?;
                let observed = native.print_observation();
                if observed.source_bytes != xml.as_bytes()
                    || observed.input != super::absolute_path(route.input)
                {
                    return None;
                }
                let tagged = native.mixed_marked_svg(groups, marks)?;
                Some(Trial {
                    scene: Scene::read(observed.svg, &tagged, marks)?,
                    stage: Some(MixedStage::Native(Box::new(native))),
                })
            }
            Self::Direct(profile) => {
                let plain = profile.svg(xml)?;
                let tagged = profile.svg(&mark_direct_xml(xml, groups, marks)?)?;
                Some(Trial {
                    scene: Scene::read(&plain, &tagged, marks)?,
                    stage: None,
                })
            }
        }
    }
}

fn make_marks(groups: &[H3MixedGroup]) -> Option<Vec<GroupMarks>> {
    let mut id = 0u16;
    let mut next = |kind| {
        id = id.checked_add(1)?;
        Some(format!("#{kind}{id:04x}"))
    };
    groups
        .iter()
        .map(|group| {
            group
                .attacks
                .iter()
                .map(|attack| {
                    let stem = next("32")?;
                    let heads = attack
                        .pitched_ordinals
                        .iter()
                        .map(|_| next("31"))
                        .collect::<Option<Vec<_>>>()?;
                    Some(AttackMarks { stem, heads })
                })
                .collect()
        })
        .collect()
}

fn read_child<'a, 'input>(node: Node<'a, 'input>, name: &str) -> Option<Node<'a, 'input>> {
    node.children().find(|child| child.has_tag_name(name))
}

/// Put observation marks in shadow-only byte copies, anchored to the same
/// pitched occurrences counted by the direction owner.
fn mark_direct_xml(xml: &str, groups: &[&H3MixedGroup], marks: &[GroupMarks]) -> Option<String> {
    let document = Document::parse(xml).ok()?;
    let mut parts = document
        .root_element()
        .children()
        .filter(|node| node.has_tag_name("part"));
    let part = parts.next()?;
    if parts.next().is_some() || groups.len() != marks.len() {
        return None;
    }
    let mut targets = BTreeMap::new();
    for (group, marks) in groups.iter().zip(marks) {
        if group.attacks.len() != marks.len() {
            return None;
        }
        for (attack, marks) in group.attacks.iter().zip(marks) {
            if attack.pitched_ordinals.len() != marks.heads.len() {
                return None;
            }
            for (index, (&ordinal, head)) in
                attack.pitched_ordinals.iter().zip(&marks.heads).enumerate()
            {
                let key = (group.print.measure, ordinal);
                let value = (group.print.staff, head, (index == 0).then_some(&marks.stem));
                if targets.insert(key, value).is_some() {
                    return None;
                }
            }
        }
    }
    let mut insertions = BTreeMap::new();
    let mut insert_color = |node: Node<'_, '_>, name: &str, color: &str| {
        let start = node.range().start;
        let opening = format!("<{name}");
        let end = start + opening.len();
        if node.attribute("color").is_some()
            || xml.get(start..end) != Some(opening.as_str())
            || !xml
                .as_bytes()
                .get(end)
                .is_some_and(|byte| *byte == b'>' || byte.is_ascii_whitespace())
        {
            return None;
        }
        insertions
            .insert(end, format!(" color=\"{color}\""))
            .is_none()
            .then_some(())
    };
    for (measure, node) in part
        .children()
        .filter(|node| node.has_tag_name("measure"))
        .enumerate()
    {
        for (ordinal, note) in node
            .children()
            .filter(|note| note.has_tag_name("note") && read_child(*note, "pitch").is_some())
            .enumerate()
        {
            let Some((staff, head, stem)) = targets.remove(&(measure + 1, ordinal)) else {
                continue;
            };
            if read_child(note, "staff")
                .and_then(|staff| staff.text())
                .unwrap_or("1")
                .trim()
                .parse::<u8>()
                .ok()
                != Some(staff)
            {
                return None;
            }
            insert_color(note, "note", head)?;
            if let Some(stem) = stem {
                insert_color(read_child(note, "stem")?, "stem", stem)?;
            }
        }
    }
    if !targets.is_empty() {
        return None;
    }
    let mut tagged = String::new();
    let mut last = 0;
    for (at, color) in insertions {
        tagged.push_str(xml.get(last..at)?);
        tagged.push_str(&color);
        last = at;
    }
    tagged.push_str(xml.get(last..)?);
    Some(tagged)
}

#[derive(Default)]
struct Triage {
    binding: usize,
    contact: usize,
    foreign_beam_slot: usize,
    neighborhood: usize,
}

impl Triage {
    fn record(&mut self, veto: Veto) {
        match veto {
            Veto::Binding => self.binding += 1,
            Veto::Contact => self.contact += 1,
            Veto::ForeignBeamSlot => self.foreign_beam_slot += 1,
        }
    }
}

fn readings<'a>(
    scene: &'a Scene,
    groups: &[&H3MixedGroup],
    marks: &[GroupMarks],
    slot: Option<f64>,
) -> Option<Vec<GroupReading<'a>>> {
    groups
        .iter()
        .zip(marks)
        .map(|(&group, marks)| {
            let direction = if slot.is_some() {
                group.print.direction
            } else {
                group.incumbent_direction
            };
            scene.reading(group, marks, direction, slot).ok()
        })
        .collect()
}

pub(in crate::pipeline) fn qualify_mixed_print_groups(
    input: &Path,
    xml: &str,
    source: &SourcePlan,
    preview: &PhraseSvgPreview,
    page_spacing: Option<&NativePageSpacing>,
    prior: Option<&H3PrintProof>,
) -> Option<MixedSelection> {
    if preview.slur_paint_plan().is_some() {
        return None;
    }
    let groups = plan_h3_mixed_stems(xml)?;
    if groups.is_empty() {
        return None;
    }
    let marks = make_marks(&groups)?;
    let native = native_mscx::resolve_native_print_profile(preview).map(|profile| NativeRoute {
        input, source, profile, page_spacing, beam_slot_sp: None,
    });
    let staged_native = native.as_ref().and_then(|route| route.stage_mixed_native_candidate(xml));
    let (route, slot, baseline, direct_plain) = if let (Some(incumbent), Some(mut native)) = (staged_native, native) {
        let slot = incumbent.print_observation().beam_slot_sp?;
        native.beam_slot_sp = Some(slot);
        (Route::Native(native), slot, MixedStage::Native(Box::new(incumbent)), Vec::new())
    } else {
        if page_spacing.is_some() {
            return None;
        }
        let (direct, stage) = DirectProfile::bind_direct_mixed_profile(xml, preview, input)?;
        let slot = direct.beam_slot_sp();
        let plain = direct.svg(xml)?;
        (Route::Direct(direct), slot, MixedStage::Direct(Box::new(stage)), plain)
    };
    let pages = page_starts(xml, baseline.observation().pdf)?;
    let group_pages = groups
        .iter()
        .map(|group| pages.partition_point(|start| *start <= group.print.measure).checked_sub(1))
        .collect::<Option<Vec<_>>>()?;
    let route_name = match &route {
        Route::Native(_) => "native",
        Route::Direct(_) => "direct",
    };
    let mut keep = Vec::new();
    let mut triage = Triage::default();
    let mut start = 0;
    for page_run in group_pages.chunk_by(|a, b| a == b) {
        let page = page_run[0];
        let range = start..start + page_run.len();
        start = range.end;
        let page_marks = &marks[range.clone()];
        let report_page = |outcome, reason, avoided_baseline_exports, vetoes: Triage| {
            let group_vetoes = vetoes.binding + vetoes.contact + vetoes.foreign_beam_slot;
            eprintln!(
                "ETUSCHLOPF: H3MixedIncumbentPageProof: page={}; route={route_name}; groups={}; outcome={outcome}; reason={reason}; avoided_baseline_exports={avoided_baseline_exports}; group_vetoes={group_vetoes}; binding={}; contact={}; foreign_beam_slot={}",
                page + 1, page_run.len(), vetoes.binding, vetoes.contact, vetoes.foreign_beam_slot,
            );
        };
        let batch_scene = if page_run.len() > 1 {
            let refs = groups[range.clone()].iter().collect::<Vec<_>>();
            route.incumbent_page_scene(xml, &refs, page_marks, page, &baseline, &direct_plain)
                .map(|scene| (scene, refs))
                .inspect_err(|&reason| report_page("fallback", reason, 0, Triage::default()))
                .ok()
        } else {
            None
        };
        let batch = batch_scene.as_ref().and_then(|(scene, refs)| {
            let Some(readings) = scene.incumbent_page_readings(refs, page_marks) else {
                report_page("fallback", "shared_contour", 0, Triage::default());
                return None;
            };
            let mut vetoes = Triage::default();
            for veto in readings.iter().filter_map(|reading| reading.as_ref().err()) {
                vetoes.record(*veto);
            }
            report_page("reused", "none", page_run.len() - 1, vetoes);
            Some((scene, readings))
        });
        // Trials still compare each changed group with the same immutable score.
        for (page_index, index) in range.enumerate() {
            let (group, marks) = (&groups[index], &marks[index]);
            let individual;
            let individual_reading;
            let (incumbent, old) = if let Some((scene, readings)) = &batch {
                (*scene, &readings[page_index])
            } else {
                let Some(scene) = route.individual_scene(xml, group, marks, page, Some((&baseline, &direct_plain))) else {
                    triage.record(Veto::Binding);
                    continue;
                };
                individual = scene;
                individual_reading = individual.reading(group, marks, group.incumbent_direction, None);
                (&individual, &individual_reading)
            };
            let old = match old {
                Ok(old) => old,
                Err(veto) => {
                    triage.record(*veto);
                    continue;
                }
            };
            let changed = draft_h3_mixed_stems(xml, &[group]).and_then(|post| {
                route.individual_scene(&post, group, marks, page, None)
            });
            let Some(changed) = changed else {
                triage.record(Veto::Binding);
                continue;
            };
            match changed.reading(group, marks, group.print.direction, Some(slot)) {
                Ok(new) => {
                    if changed.preserves_neighborhood(incumbent, &[old], &[&new]) {
                        keep.push(index);
                    } else {
                        triage.neighborhood += 1;
                    }
                }
                Err(veto) => triage.record(veto),
            }
        }
    }
    let individually_confirmed = keep.len();
    let proposed = groups.len();
    let combined = || {
        if keep.is_empty() {
            return None;
        }
        let selected = keep.iter().map(|&index| &groups[index]).collect::<Vec<_>>();
        let chosen_marks = keep
            .iter()
            .map(|&index| marks[index].clone())
            .collect::<Vec<_>>();
        let post = draft_h3_mixed_stems(xml, &selected)?;
        let before = route.incumbent_scene(xml, &selected, &chosen_marks, &baseline, &direct_plain)?;
        let after = route.render_mixed_selection_scene(&post, &selected, &chosen_marks)?;
        let old = readings(&before, &selected, &chosen_marks, None)?;
        let new = readings(&after.scene, &selected, &chosen_marks, Some(slot))?;
        if !after.scene.preserves_neighborhood(
            &before,
            &old.iter().collect::<Vec<_>>(),
            &new.iter().collect::<Vec<_>>(),
        ) {
            return None;
        }
        let bind_pdf = |trial: Trial, xml| match (&route, trial.stage) {
            (_, Some(stage)) => Some(stage),
            (Route::Direct(profile), None) => {
                Some(MixedStage::Direct(Box::new(profile.stage_pdf(xml, input)?)))
            }
            _ => None,
        };
        let stage = bind_pdf(after, &post)?;
        let proof = qualify_staged_mixed_print(
            (xml, baseline.observation()),
            (&post, stage.observation()),
            &selected,
            prior,
        )?;
        Some(MixedSelection {
            xml: post,
            groups: selected.into_iter().cloned().collect(),
            proof,
            stage,
        })
    };
    let selection = combined();
    let qualified = selection
        .as_ref()
        .map_or(0, |selection| selection.groups.len());
    eprintln!(
        "ETUSCHLOPF: H3MixedPrintAdmission: proposed={proposed}; individually_confirmed={individually_confirmed}; qualified={qualified}; binding={}; contact={}; foreign_beam_slot={}; neighborhood={}",
        triage.binding, triage.contact, triage.foreign_beam_slot, triage.neighborhood,
    );
    selection
}
