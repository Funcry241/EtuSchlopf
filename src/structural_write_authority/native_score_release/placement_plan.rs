use super::{
    Scratch, StockRenderer,
    edit::{NativeScore, RelativeSide, RestEdit, StaffGap},
    materialize::{self, TempoOffset},
    proof_jobs,
};
use crate::audit_only::native_staff_brace::{BraceScales, native_staff_brace_scales};
use crate::pipeline::svg_notation_geometry::rests::{
    native_cells,
    native_observe::{
        self, CarrierSide, MarkedRestCenter, Observation, RestBinding, RestCarrier, RestCell,
        RestPlacement, RestSide, staff_anchors, tagged_rest_centers,
    },
    native_placement,
};
use anyhow::{Context, Result, ensure};
use roxmltree::Document;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

// MuseScore 4.7.5 writes the positions at its PNG export scale. The
// native cell is also bound to the independently observed SVG staff row.
const POSITION_UNITS_PER_SVG_UNIT: f64 = 12.0;
const SVG_OBSERVATION_RESERVE: f64 = 0.16;

pub(super) struct Prepared {
    pub(super) score: String,
    pub(super) svg: Vec<String>,
    pub(super) ink_custody: materialize::NativeInkCustody,
}

fn xml_export(renderer: &StockRenderer, input: &Path, output: &Path) -> Result<String> {
    renderer.convert(input, output)?;
    Ok(fs::read_to_string(output)?)
}

fn color([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn single_tempo_offset(native: &str, before: &[String], after: &[String]) -> Option<TempoOffset> {
    let (a, b) = (
        native_observe::tempo_vertical_anchors(before)?,
        native_observe::tempo_vertical_anchors(after)?,
    );
    let (first, other) = (a.first()?, b.first()?);
    let delta = (first.top - other.top) / other.space;
    if a.len() != b.len()
        || a.iter().zip(&b).any(|(a, b)| {
            a.page != b.page
                || (a.space - b.space).abs() > SVG_OBSERVATION_RESERVE
                || (a.top - b.top - delta * b.space).abs() > SVG_OBSERVATION_RESERVE
        })
    {
        return None;
    }
    let doc = Document::parse(native).ok()?;
    let mut tempos = doc.descendants().filter(|n| n.has_tag_name("Tempo"));
    let tempo = tempos.next()?;
    if tempos.next().is_some() || !tempo.parent()?.has_tag_name("voice") {
        return None;
    }
    let measure = tempo.parent()?.parent()?;
    let staff = measure.parent()?;
    if !measure.has_tag_name("Measure") || !staff.has_tag_name("Staff") {
        return None;
    }
    let offset = tempo.children().find(|n| n.has_tag_name("offset"));
    let read = |key| match offset {
        Some(element) => element.attribute(key)?.parse::<f64>().ok(),
        None => Some(0.0),
    };
    Some(TempoOffset {
        native_staff: staff.attribute("id")?.parse().ok()?,
        measure: measure
            .prev_siblings()
            .skip(1)
            .filter(|n| n.has_tag_name("Measure"))
            .count()
            + 1,
        ordinal: 0,
        x: read("x")?,
        y: read("y")? + delta,
    })
}

struct GapBinding {
    page: usize,
    system: usize,
    space: f64,
    spacing: StaffGap,
}

fn fixed_gaps(
    pdf: &[u8],
    direct: &[String],
    measures: &[usize],
    cells: &[RestCell],
) -> Option<Vec<GapBinding>> {
    let anchors = staff_anchors(direct)?;
    crate::audit_only::engraving_native_export_proof::native_fixed_gap_offsets_from_pdf(
        pdf, direct,
    )?
    .into_iter()
    .map(|(page, system, staff, gap)| {
        let top = anchors
            .iter()
            .find(|a| a.page == page && a.system == system && a.staff == 1)?;
        let (_, &measure) = cells.iter().zip(measures).find(|(cell, _)| {
            cell.page == page && (cell.measure_y - top.y).abs() <= SVG_OBSERVATION_RESERVE
        })?;
        Some(GapBinding {
            page,
            system,
            space: top.space,
            spacing: StaffGap {
                staff,
                measure,
                gap,
            },
        })
    })
    .collect()
}

fn align_brace_heights(
    gaps: &mut [GapBinding],
    direct: &BraceScales,
    reopened: &BraceScales,
) -> Option<()> {
    if direct.keys().ne(reopened.keys()) {
        return None;
    }
    for (&(page, system), &direct_scale) in direct {
        let at = gaps.iter().position(|entry| {
            entry.page == page && entry.system == system && entry.spacing.staff == 1
        })?;
        let (head, tail) = gaps.split_at_mut(at + 1);
        let upper = &mut head[at];
        let reopened_scale = reopened[&(page, system)];
        // The brace height includes the gap and the four line intervals
        // of each staff. Translate the scale correction into that gap.
        let shift = (direct_scale / reopened_scale - 1.0) * (upper.spacing.gap + 8.0);
        if !shift.is_finite() || shift.abs() * upper.space > SVG_OBSERVATION_RESERVE {
            return None;
        }
        upper.spacing.gap += shift;
        if let Some(lower) = tail.first_mut()
            && lower.page == page
            && lower.system == system
            && lower.spacing.staff == 2
        {
            lower.spacing.gap -= shift;
        }
    }
    Some(())
}

fn edited_offsets(
    native: &NativeScore<'_>,
    observation: &Observation,
    moves: &[RestPlacement],
    zero: &BTreeMap<usize, MarkedRestCenter>,
    manual: &BTreeSet<usize>,
) -> Option<Vec<RestEdit>> {
    let moving: BTreeSet<_> = moves.iter().map(|plan| plan.id).collect();
    let retained = manual.difference(&moving).map(|&id| (id, 0.0, 0.0));
    moves.iter().map(|plan| (plan.id, plan.dx, plan.dy)).chain(retained)
        .map(|(id, dx, dy)| {
            let rest = native.rests().get(id)?;
            let target = observation.rests.iter().find(|rest| rest.id == id)?;
            let apply_manually = manual.contains(&id);
            let current = zero.get(&id)?;
            let delta_x = (target.baseline_x + dx - current.x) / target.space;
            let delta_y = (target.baseline_y + dy - current.y) / target.space;
            if !apply_manually {
                return native.retained_autoplace_edit(id, delta_x, delta_y).ok();
            }
            Some(RestEdit {
                id,
                x: rest.x + delta_x,
                y: rest.y + delta_y,
                autoplace: false,
                align: false,
                following: None,
            })
        })
        .collect()
}

struct PreviewTrial<'a> {
    renderer: &'a StockRenderer,
    native: &'a NativeScore<'a>,
    observation: &'a Observation,
    bindings: &'a [RestBinding],
    source: &'a Path,
    direct: &'a [String],
    segment_measures: &'a [usize],
    cells: &'a [RestCell],
    ink_custody: &'a materialize::NativeInkCustody,
}

impl PreviewTrial<'_> {
    fn manual_run_members(&self, moves: &[RestPlacement]) -> BTreeSet<usize> {
        let retained = self.bindings.iter().filter(|binding| {
            binding.eligible
                && self.observation.rests.iter().any(|rest| rest.id == binding.id)
                && moves.iter().any(|plan| self.native.in_same_measure_rest_run(plan.id, binding.id))
        });
        moves.iter().map(|plan| plan.id).chain(retained.map(|binding| binding.id)).collect()
    }

    fn zero(
        &self,
        folder: &Path,
        manual: &BTreeSet<usize>,
        gaps: &[StaffGap],
    ) -> Result<Vec<String>> {
        let edits = manual
            .iter()
            .map(|&id| {
                let rest = &self.native.rests()[id];
                RestEdit {
                    id,
                    x: rest.x,
                    y: rest.y,
                    autoplace: false,
                    align: false,
                    following: None,
                }
            })
            .collect::<Vec<_>>();
        let zero = self
            .native
            .apply(&edits, gaps)
            .map_err(anyhow::Error::msg)?;
        let marked = NativeScore::parse(&zero)
            .and_then(|parsed| parsed.marked())
            .map_err(anyhow::Error::msg)?;
        let zero_path = folder.join("zero.mscx");
        fs::write(&zero_path, marked)?;
        self.renderer.svg(&zero_path, folder, "zero-marked")
    }

    fn calibrate(&self, scratch: &Scratch, all: &BTreeSet<usize>) -> Result<BTreeSet<usize>> {
        let together = self.zero(&scratch.child("all-manual")?, all, &[])?;
        if self
            .observation
            .foreign_horizontal_unchanged(&together, all)
        {
            return Ok(all.clone());
        }
        let mut groups = BTreeMap::<_, BTreeSet<_>>::new();
        for &id in all {
            groups
                .entry(self.native.rests()[id].measure)
                .or_default()
                .insert(id);
        }
        let mut manual = BTreeSet::new();
        for (index, group) in groups.into_values().enumerate() {
            let zero = self.zero(&scratch.child(&format!("local-mode-{index}"))?, &group, &[])?;
            if self.observation.foreign_horizontal_unchanged(&zero, &group) {
                manual.extend(group);
            }
        }
        Ok(manual)
    }

    fn run(
        &self,
        folder: &Path,
        plans: &[Vec<RestPlacement>],
        manual: &BTreeSet<usize>,
        gaps: &[StaffGap],
    ) -> Result<Option<Prepared>> {
        let zero = self.zero(folder, manual, gaps)?;
        let centers = tagged_rest_centers(&zero, self.bindings)
            .context("markierte Nullstellprobe nicht gebunden")?;

        for (number, moves) in plans.iter().enumerate() {
            let Some(edits) =
                edited_offsets(self.native, self.observation, moves, &centers, manual)
            else {
                continue;
            };
            let Ok(candidate) = self.native.apply(&edits, gaps) else {
                continue;
            };
            let candidate_path = folder.join(format!("candidate-{number}.mscx"));
            let tagged_path = folder.join(format!("candidate-{number}-marked.mscx"));
            fs::write(&candidate_path, candidate.as_bytes())?;
            let tagged = NativeScore::parse(&candidate)
                .and_then(|parsed| parsed.marked())
                .map_err(anyhow::Error::msg)?;
            fs::write(&tagged_path, tagged)?;
            let marked = self
                .renderer
                .svg(&tagged_path, folder, &format!("proof-{number}"))?;
            if !self
                .observation
                .foreign_horizontal_unchanged(&marked, &moves.iter().map(|p| p.id).collect())
            {
                continue;
            }
            let plain = self
                .renderer
                .svg(&candidate_path, folder, &format!("plain-{number}"))?;
            if self.observation.validate_final(&plain, &marked, moves) {
                return Ok(Some(Prepared {
                    score: candidate,
                    svg: plain,
                    ink_custody: self.ink_custody.clone(),
                }));
            }
        }
        Ok(None)
    }

    fn prove(&self, scratch: &Scratch, plans: &[Vec<RestPlacement>]) -> Result<Option<Prepared>> {
        // A manually placed rest can change the automatic position of other
        // rests in its run. Calibrate them together. Non-targeted run members
        // stay at their observed position and retain the unchanged-ink proof.
        let all = self.manual_run_members(&plans[0]);
        let manual = self.calibrate(scratch, &all)?;
        if let Some(result) = self.run(&scratch.child("local")?, &plans[..1], &manual, &[])? {
            return Ok(Some(result));
        }
        let direct_pdf = scratch.0.join("direct-staff-evidence.pdf");
        self.renderer.convert(self.source, &direct_pdf)?;
        let direct_pdf = fs::read(direct_pdf)?;
        let mut gaps = fixed_gaps(&direct_pdf, self.direct, self.segment_measures, self.cells)
            .context("gedruckte Abstände der Notenzeilen sind nicht eindeutig gebunden")?;
        if !gaps.is_empty() {
            let direct_scales =
                native_staff_brace_scales(self.direct, &direct_pdf, SVG_OBSERVATION_RESERVE)
                    .context("gedruckte Akkoladenklammern sind nicht eindeutig gebunden")?;
            if !direct_scales.is_empty() {
                let spacing = gaps.iter().map(|gap| gap.spacing).collect::<Vec<_>>();
                let neutral_gaps = self
                    .native
                    .apply(&[], &spacing)
                    .map_err(anyhow::Error::msg)?;
                let neutral_gaps_path = scratch.0.join("neutral-gaps.mscx");
                let neutral_gaps_pdf = scratch.0.join("neutral-gaps.pdf");
                fs::write(&neutral_gaps_path, neutral_gaps)?;
                self.renderer
                    .convert(&neutral_gaps_path, &neutral_gaps_pdf)?;
                let reopened_scales = native_staff_brace_scales(
                    self.direct,
                    &fs::read(neutral_gaps_pdf)?,
                    SVG_OBSERVATION_RESERVE,
                )
                .context("native Akkoladenklammern sind nicht eindeutig gebunden")?;
                align_brace_heights(&mut gaps, &direct_scales, &reopened_scales)
                    .context("gedruckte Akkoladenklammern weichen vom neutralen Layout ab")?;
            }
            let gaps = gaps.iter().map(|gap| gap.spacing).collect::<Vec<_>>();
            if let Some(result) = self.run(&scratch.child("fixed-local")?, plans, &manual, &gaps)? {
                return Ok(Some(result));
            }
            if manual != all {
                return self.run(&scratch.child("fixed-manual")?, plans, &all, &gaps);
            }
        }
        Ok(None)
    }
}

pub(super) fn prepare(
    renderer: &StockRenderer,
    scratch: &Scratch,
    bytes: &[u8],
    fixed_page_layout_requested: bool,
) -> Result<Option<Prepared>> {
    let source_xml = std::str::from_utf8(bytes)?;
    let marked_xml = match materialize::mark_stems(source_xml) {
        Ok(marked) => marked,
        Err(_) => return Ok(None),
    };
    let folder = scratch.child("native-evidence")?;
    let shadow = folder
        .join("target")
        .join("etuschlopf_renderer_feasibility_shadow");
    let source = shadow
        .join("direct")
        .join("constraint_candidate.render.musicxml");
    let marked_source = shadow
        .join("stem-proof")
        .join("constraint_candidate.render.musicxml");
    let import_dir = scratch.child("native-import")?;
    let imported = import_dir.join("score.mscx");
    let stem_proof = scratch.child("native-stem-proof")?.join("score.mscx");
    crate::structural_write_authority::write_renderer_feasibility_shadow_candidate_authorized(
        &source, source_xml,
    )?;
    crate::structural_write_authority::write_renderer_feasibility_shadow_candidate_authorized(
        &marked_source,
        &marked_xml,
    )?;
    let neutral_path = folder.join("neutral.mscx");
    let (direct, neutral, preview, ink_custody) = {
        let native_xml = xml_export(renderer, &source, &imported)?;
        let marked_native = xml_export(renderer, &marked_source, &stem_proof)?;
        let marked_source_doc = materialize::parse_xml(&marked_xml).map_err(anyhow::Error::msg)?;
        let marked_import_doc = materialize::parse_xml(&marked_native).map_err(anyhow::Error::msg)?;
        let native_doc = materialize::parse_xml(&native_xml).map_err(anyhow::Error::msg)?;
        let bound = materialize::BoundNativeImport::bind(
            &marked_source_doc, &marked_import_doc, &native_doc,
        ).map_err(anyhow::Error::msg)?;
        let (direct, from_source) = match proof_jobs::direct_layout(renderer, &folder, &source)? {
            Some(layout) => layout,
            None => (
                renderer.svg(&source, &folder, "direct")?,
                xml_export(renderer, &source, &folder.join("direct-layout.musicxml"))?,
            ),
        };
        let from_import = xml_export(
            renderer,
            &imported,
            &folder.join("reopened-layout.musicxml"),
        )?;
        let style = fs::read_to_string(import_dir.join("score_style.mss"))?;
        let materialize_with = |tempo: &[TempoOffset]| {
            bound.materialize(&from_source, &from_import, &style, tempo)
                .map_err(anyhow::Error::msg)
        };
        let mut neutral = materialize_with(&[])?;
        fs::write(&neutral_path, &neutral)?;
        let mut preview = renderer.svg(&neutral_path, &folder, "neutral")?;
        if !native_observe::same_layout(&direct, &preview) {
            let tempo = single_tempo_offset(&neutral, &direct, &preview)
                .context("MusicXML-Import und native Nullprobe haben verschiedene Konturen")?;
            neutral = materialize_with(&[tempo])?;
            fs::write(&neutral_path, &neutral)?;
            preview = renderer.svg(&neutral_path, &folder, "neutral-tempo")?;
            ensure!(
                native_observe::same_layout(&direct, &preview),
                "MusicXML und native Nullprobe haben verschiedene Konturen"
            );
        }
        (direct, neutral, preview, bound.into_ink_custody())
    };

    let native = NativeScore::parse(&neutral).map_err(anyhow::Error::msg)?;
    let segment_measures = native
        .segments()
        .iter()
        .map(|n| n.measure)
        .collect::<Vec<_>>();
    let read_cells = |spos: &str, mpos: &str| {
        native_cells::read(
            spos,
            mpos,
            native.measures().len(),
            &segment_measures,
            POSITION_UNITS_PER_SVG_UNIT,
        )
        .map_err(anyhow::Error::msg)
    };
    let cells = match proof_jobs::positions(renderer, &folder, &neutral_path, read_cells)? {
        Some(cells) => cells,
        None => {
            let spos = xml_export(renderer, &neutral_path, &folder.join("neutral.spos"))?;
            let mpos = xml_export(renderer, &neutral_path, &folder.join("neutral.mpos"))?;
            read_cells(&spos, &mpos)?
        }
    };
    let mut onset_heads = BTreeMap::<_, Vec<_>>::new();
    for head in native.noteheads() {
        onset_heads
            .entry((head.measure, head.tick))
            .or_default()
            .push(head);
    }
    let mut bindings = Vec::new();
    for rest in native.rests().iter().filter(|r| r.visible) {
        let eligible = rest.displayed_staff.is_some()
            && rest.eligible()
            && rest.x == 0.0
            && rest.y == 0.0
            && rest.autoplace
            && rest.align;
        let optional = eligible && !rest.previously_eligible();
        let cell = native
            .segments()
            .binary_search_by_key(&(rest.measure, rest.tick), |s| (s.measure, s.tick))
            .ok()
            .and_then(|index| cells.get(index).copied());
        ensure!(
            cell.is_some() || optional,
            "Pausensegment nicht eindeutig gebunden"
        );
        bindings.push(RestBinding {
            id: rest.id,
            staff: rest.displayed_staff.unwrap_or(rest.staff),
            eligible,
            optional,
            primary: color(rest.primary),
            dots: rest.dot_colors.iter().copied().map(color).collect(),
            cell,
            carriers: onset_heads
                .get(&(rest.measure, rest.tick))
                .into_iter()
                .flatten()
                .map(|head| {
                    let same_staff = head
                        .staff
                        .zip(rest.displayed_staff)
                        .map(|(head, rest)| head == rest);
                    let own_voice = (rest.staff, rest.voice);
                    let sounding_voice = (head.owner_staff, head.voice);
                    let peer = (same_staff == Some(true) && sounding_voice != own_voice)
                        .then_some(sounding_voice);
                    let side = match peer.and_then(|_| native.relative_side(rest, head)) {
                        Some(RelativeSide::Above) => CarrierSide::Proven(RestSide::Above),
                        Some(RelativeSide::Below) => CarrierSide::Proven(RestSide::Below),
                        Some(RelativeSide::Ambiguous) => CarrierSide::Ambiguous,
                        None => CarrierSide::NotObserved,
                    };
                    RestCarrier {
                        marker: color(head.color),
                        same_staff,
                        peer,
                        side,
                    }
                })
                .collect(),
        });
    }
    let tagged_path = folder.join("neutral-marked.mscx");
    fs::write(&tagged_path, native.marked().map_err(anyhow::Error::msg)?)?;
    let tagged = renderer.svg(&tagged_path, &folder, "neutral-marked")?;
    let observation = Observation::read(&preview, &tagged, &bindings)
        .context("Pausenkonturen und Rhythmuszellen nicht eindeutig gebunden")?;
    let plans = native_placement::plans(&observation)
        .context("keine gemeinsame kollisionsfreie Pausenlage nachgewiesen")?;
    if plans.first().is_none_or(Vec::is_empty) {
        if fixed_page_layout_requested {
            // A qualified native null rendition may host layout only. Its
            // score and rests already match the imported source above.
            return Ok(Some(Prepared { score: neutral, svg: preview, ink_custody }));
        }
        return Ok(None);
    }
    let trial = PreviewTrial {
        renderer,
        native: &native,
        observation: &observation,
        bindings: &bindings,
        source: &source,
        direct: &direct,
        segment_measures: &segment_measures,
        cells: &cells,
        ink_custody: &ink_custody,
    };
    let remaining = if observation.uses_optional(&plans[0])
        && plans.len() > 1
        && plans[1..]
            .iter()
            .all(|plan| !observation.uses_optional(plan))
    {
        let optional_proof = Scratch(scratch.child("optional-proof")?);
        if let Ok(Some(result)) = trial.prove(&optional_proof, &plans[..1]) {
            return Ok(Some(result));
        }
        &plans[1..]
    } else {
        &plans[..]
    };
    trial
        .prove(scratch, remaining)?
        .map(Some)
        .context("native Pausenlage hat den Konturvergleich nach erneutem Öffnen nicht bestanden")
}
