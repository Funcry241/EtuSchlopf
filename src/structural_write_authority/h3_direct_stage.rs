//! Direct MusicXML print staging for the bound H3 consumer.
//!
//! The print observer can write only authorized shadow MusicXML. Publication
//! promotes PDF bytes rendered from the exact source the existing writer
//! subsequently commits.

use super::{
    DirectPdfStageBinding, PhraseSvgPreview, RenderAttempt, RenderResult, RenderStatus,
    RendererProbeIdentity, absolute_path, discover_renderer_candidates, format_command,
    pdf_structure_probe_v1110, render_command_variants, renderer_executable_identity,
    run_renderer_command, strip_optional_quotes, try_render_with_candidate,
    unix_ms_now_string_v1110, validate_renderer_executable,
};
use anyhow::{Context, Result, ensure};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

struct Scratch(PathBuf);

impl Scratch {
    fn create(parent: &Path) -> Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = absolute_path(parent).join(format!(
            ".ets-h3-{}-{}-{}",
            std::process::id(),
            unix_ms_now_string_v1110(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }

    fn shadow_source(&self, xml: &str, output_name: &str) -> Option<(PathBuf, PathBuf)> {
        let directory = self
            .0
            .join("target")
            .join("etuschlopf_renderer_feasibility_shadow")
            .join("h3");
        fs::create_dir_all(&directory).ok()?;
        let input = directory.join("constraint_candidate.render.musicxml");
        let output = directory.join(output_name);
        if !super::super::persisted_schema_validation::shadow_renderer_paths_outside_products(
            &input, &output,
        ) || input.try_exists().ok()?
            || output.try_exists().ok()?
        {
            return None;
        }
        crate::structural_write_authority::write_renderer_feasibility_shadow_candidate_authorized(
            &input, xml,
        )
        .ok()?;
        Some((input, output))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[derive(Clone)]
pub(in crate::pipeline) struct DirectProfile {
    executable: String,
    label: &'static str,
    identity: String,
    beam_slot_sp: f64,
}

impl DirectProfile {
    pub(in crate::pipeline) fn bind_direct_mixed_profile(
        xml: &str,
        preview: &PhraseSvgPreview,
        live_input: &Path,
    ) -> Option<(Self, DirectStage)> {
        if preview.slur_paint_plan().is_some() {
            return None;
        }
        let live_input = absolute_path(live_input);
        let scratch = Scratch::create(live_input.parent()?).ok()?;
        let (consumed, pdf) = scratch.shadow_source(xml, "print.pdf")?;
        let (executable, label, identity, command) =
            if let Some((executable, label, identity)) = &preview.renderer {
                if !verified_identity(executable, identity) {
                    return None;
                }
                let variant = render_command_variants(&consumed, &pdf)
                    .into_iter()
                    .find(|candidate| candidate.label == label)?;
                let run = run_renderer_command(executable, &variant.args, None).ok()?;
                if run.code != Some(0) || !verified_identity(executable, identity) {
                    return None;
                }
                (
                    executable.clone(),
                    variant.label,
                    identity.clone(),
                    format_command(executable, &variant.args),
                )
            } else {
                if preview.attempted || preview.adopted {
                    return None;
                }
                let (executable, label, command) = observe_direct_pdf(&consumed, &pdf)?;
                let identity = renderer_executable_identity(&executable);
                (executable, label, identity, command)
            };
        if !verified_identity(&executable, &identity) || !stock_version(&executable) {
            return None;
        }
        let style_scratch = Scratch::create(&std::env::temp_dir()).ok()?;
        let (style_source, mscx) = style_scratch.shadow_source(xml, "style.mscx")?;
        let mut profile = Self {
            executable,
            label,
            identity,
            beam_slot_sp: 0.0,
        };
        profile.convert(&style_source, &mscx, xml, None)?;
        profile.beam_slot_sp = read_beam_slot(&mscx)?;
        let baseline =
            profile.seal_rendered_pdf(scratch, live_input, consumed, pdf, xml, command)?;
        Some((profile, baseline))
    }

    pub(in crate::pipeline) fn beam_slot_sp(&self) -> f64 {
        self.beam_slot_sp
    }

    fn still_bound(&self) -> bool {
        verified_identity(&self.executable, &self.identity)
    }

    fn convert(
        &self,
        input: &Path,
        output: &Path,
        xml: &str,
        page_one_based: Option<usize>,
    ) -> Option<String> {
        if !self.still_bound() || output.try_exists().ok()? {
            return None;
        }
        let mut variant = render_command_variants(input, output)
            .into_iter()
            .find(|candidate| candidate.label == self.label)?;
        if let Some(page) = page_one_based {
            variant
                .args
                .splice(..0, ["--page".to_owned(), page.to_string()]);
        }
        let run = run_renderer_command(&self.executable, &variant.args, None).ok()?;
        if run.code != Some(0)
            || fs::read(input).ok()?.as_slice() != xml.as_bytes()
            || !self.still_bound()
        {
            return None;
        }
        Some(format_command(&self.executable, &variant.args))
    }

    pub(in crate::pipeline) fn svg(&self, xml: &str) -> Option<Vec<String>> {
        let scratch = Scratch::create(&std::env::temp_dir()).ok()?;
        let (input, output) = scratch.shadow_source(xml, "print.svg")?;
        self.convert(&input, &output, xml, None)?;
        let mut pages = BTreeMap::new();
        for entry in fs::read_dir(output.parent()?).ok()? {
            let path = entry.ok()?.path();
            if path.extension().and_then(std::ffi::OsStr::to_str) != Some("svg") {
                continue;
            }
            let stem = path.file_stem()?.to_str()?;
            let index = if stem == "print" {
                1
            } else {
                stem.strip_prefix("print-")?.parse().ok()?
            };
            if pages
                .insert(index, fs::read_to_string(path).ok()?)
                .is_some()
            {
                return None;
            }
        }
        if pages.is_empty() || !pages.keys().copied().eq(1..=pages.len()) {
            return None;
        }
        Some(pages.into_values().collect())
    }

    pub(in crate::pipeline) fn svg_page(
        &self,
        xml: &str,
        page_zero_based: usize,
    ) -> Option<String> {
        let page = page_zero_based.checked_add(1)?;
        let scratch = Scratch::create(&std::env::temp_dir()).ok()?;
        let (input, output) = scratch.shadow_source(xml, "print.svg")?;
        self.convert(&input, &output, xml, Some(page))?;
        // Stock --page emits one unsuffixed file. A full export is no evidence
        // that the selected sheet was rendered by the bound page command.
        for entry in fs::read_dir(output.parent()?).ok()? {
            let path = entry.ok()?.path();
            if path != output && path.extension().and_then(std::ffi::OsStr::to_str) == Some("svg") {
                return None;
            }
        }
        fs::read_to_string(output).ok()
    }

    pub(in crate::pipeline) fn stage_pdf(
        &self,
        xml: &str,
        live_input: &Path,
    ) -> Option<DirectStage> {
        let live_input = absolute_path(live_input);
        let scratch = Scratch::create(live_input.parent()?).ok()?;
        let (consumed, pdf) = scratch.shadow_source(xml, "print.pdf")?;
        let command = self.convert(&consumed, &pdf, xml, None)?;
        self.seal_rendered_pdf(scratch, live_input, consumed, pdf, xml, command)
    }

    fn seal_rendered_pdf(
        &self,
        scratch: Scratch,
        live_input: PathBuf,
        consumed: PathBuf,
        pdf: PathBuf,
        xml: &str,
        command: String,
    ) -> Option<DirectStage> {
        let source_sha256 = crate::sha256::hex(xml.as_bytes());
        if !pdf_is_readable(&pdf) || file_sha(&consumed).ok()? != source_sha256 {
            return None;
        }
        let pdf_sha256 = file_sha(&pdf).ok()?;
        Some(DirectStage {
            _scratch: scratch,
            profile: self.clone(),
            live_input,
            consumed,
            source_sha256,
            pdf,
            pdf_sha256,
            command,
        })
    }
}

fn observe_direct_pdf(input: &Path, pdf: &Path) -> Option<(String, &'static str, String)> {
    for candidate in discover_renderer_candidates() {
        let Some(executable) = validate_renderer_executable(
            &strip_optional_quotes(&candidate.executable),
            candidate.source,
        ) else {
            continue;
        };
        if let RenderAttempt::Success {
            command_label,
            command_text,
            exit_code,
            ..
        } = try_render_with_candidate(&executable, candidate.source, input, pdf, None)
        {
            // The final renderer also stops at the first produced PDF, even
            // when the process exit does not qualify it for H3 admission.
            return (exit_code == Some(0)).then_some((executable, command_label, command_text));
        }
    }
    None
}

fn verified_identity(executable: &str, expected: &str) -> bool {
    expected.contains("; fnv64=") && renderer_executable_identity(executable) == expected
}

fn stock_version(executable: &str) -> bool {
    let arguments = ["--version".to_owned()];
    run_renderer_command(executable, &arguments, None).is_ok_and(|run| {
        let response = format!("{}\n{}", run.stdout, run.stderr).to_ascii_lowercase();
        run.code == Some(0)
            && response
                .split_ascii_whitespace()
                .any(|token| matches!(token, "musescore" | "musescore4"))
            && response
                .split_ascii_whitespace()
                .any(|token| token == "4.7.5")
    })
}

fn child<'a, 'input>(
    node: roxmltree::Node<'a, 'input>,
    tag: &str,
) -> Option<roxmltree::Node<'a, 'input>> {
    let mut matching = node.children().filter(|child| child.has_tag_name(tag));
    let first = matching.next()?;
    matching.next().is_none().then_some(first)
}

fn beam_slot(style: roxmltree::Node<'_, '_>) -> Option<f64> {
    let width: f64 = child(style, "beamWidth")?.text()?.trim().parse().ok()?;
    // Stock 4.7.5 BeamTremoloLayout derives the band center pitch from
    // useWideBeams in units of quarter-spatia. The open band gap is this
    // pitch minus beamWidth. Binding both style fields excludes defaults
    // guessed independently of the consumer.
    let center_pitch = match child(style, "useWideBeams")?.text()?.trim() {
        "0" | "false" => 3.0 / 4.0,
        "1" | "true" => 1.0,
        _ => return None,
    };
    (width.is_finite() && width > 0.0 && width < center_pitch).then_some(center_pitch)
}

fn read_beam_slot(mscx: &Path) -> Option<f64> {
    let xml = fs::read_to_string(mscx).ok()?;
    let doc = roxmltree::Document::parse(&xml).ok()?;
    let root = doc.root_element();
    if !root.has_tag_name("museScore") {
        return None;
    }
    let score = child(root, "Score")?;
    let sidecar = mscx.with_file_name("score_style.mss");
    let embedded = score.children().any(|node| node.has_tag_name("Style"));
    let external = sidecar.try_exists().ok()?;
    match (embedded, external) {
        (true, false) => beam_slot(child(score, "Style")?),
        (false, true) => {
            let xml = fs::read_to_string(sidecar).ok()?;
            let doc = roxmltree::Document::parse(&xml).ok()?;
            let root = doc.root_element();
            if !root.has_tag_name("museScore") {
                return None;
            }
            beam_slot(child(root, "Style")?)
        }
        _ => None,
    }
}

fn pdf_is_readable(path: &Path) -> bool {
    let structure = pdf_structure_probe_v1110(path);
    structure.header_valid && structure.eof_marker_present && structure.page_count.is_some()
}

fn file_sha(path: &Path) -> std::io::Result<String> {
    fs::read(path).map(|bytes| crate::sha256::hex(&bytes))
}

pub(in crate::pipeline) struct DirectStage {
    _scratch: Scratch,
    profile: DirectProfile,
    live_input: PathBuf,
    consumed: PathBuf,
    source_sha256: String,
    pdf: PathBuf,
    pdf_sha256: String,
    command: String,
}

impl DirectStage {
    pub(in crate::pipeline) fn matches_preview(&self, preview: &PhraseSvgPreview) -> bool {
        preview.slur_paint_plan().is_none()
            && self.profile.still_bound()
            && match &preview.renderer {
                Some((executable, label, identity)) => {
                    executable == &self.profile.executable
                        && label == self.profile.label
                        && identity == &self.profile.identity
                }
                // A failed read-only observation cannot bind a converter.
                // Any adopted layout or phrase edit still requires its proof.
                None => !preview.adopted,
            }
    }

    pub(in crate::pipeline) fn pdf(&self) -> &Path {
        &self.pdf
    }

    pub(in crate::pipeline) fn renderer_identity(&self) -> &str {
        &self.profile.identity
    }

    pub(in crate::pipeline) fn command_label(&self) -> &str {
        self.profile.label
    }

    fn verify(&self, input: &Path) -> Result<()> {
        ensure!(
            self.profile.still_bound(),
            "H3: der gebundene direkte Renderer hat sich geändert"
        );
        ensure!(
            absolute_path(input) == self.live_input
                && file_sha(input)? == self.source_sha256
                && file_sha(&self.consumed)? == self.source_sha256,
            "H3: der gestufte Direktdruck gehört nicht zur gebundenen MusicXML-Quelle"
        );
        ensure!(
            file_sha(&self.pdf)? == self.pdf_sha256,
            "H3: die gestuften PDF-Bytes haben sich geändert"
        );
        Ok(())
    }

    pub(in crate::pipeline) fn publish_bound_direct_print(
        self,
        input: &Path,
        output: &Path,
        admit: impl FnOnce() -> Result<()>,
    ) -> Result<RenderResult> {
        self.verify(input)?;
        let output = absolute_path(output);
        let parent = output.parent().context("H3: PDF-Ausgabeordner fehlt")?;
        // A user-specified output can be on another filesystem. Prepare its
        // promotion in the destination directory before any admission effect.
        let remote_parent = self.live_input.parent() != Some(parent);
        let relocated = remote_parent.then(|| Scratch::create(parent)).transpose()?;
        let promotion = if let Some(scratch) = &relocated {
            let copy = scratch.0.join("print.pdf");
            fs::copy(&self.pdf, &copy)?;
            ensure!(
                file_sha(&copy)? == self.pdf_sha256,
                "H3: die PDF-Promotion änderte die Bytes"
            );
            copy
        } else {
            self.pdf.clone()
        };
        admit()?;
        self.verify(input)?;
        ensure!(
            file_sha(&promotion)? == self.pdf_sha256,
            "H3: die PDF-Promotion änderte die Bytes"
        );
        fs::rename(&promotion, &output)?;
        Ok(RenderResult {
            message: format!(
                "PDF: {} geschrieben. Renderer: '{}'. Aufruf: {}. ExitCode 0.",
                output.display(),
                self.profile.executable,
                self.profile.label,
            ),
            status: RenderStatus::Written,
            probe_identity: Some(RendererProbeIdentity {
                executable: self.profile.executable.clone(),
                command: self.command.clone(),
                native: None,
                direct_stage: Some(DirectPdfStageBinding {
                    published: output,
                    consumed: self.pdf.clone(),
                    pdf_sha256: self.pdf_sha256.clone(),
                    consumed_input: Some((self.consumed.clone(), self.source_sha256.clone())),
                }),
            }),
        })
    }
}
