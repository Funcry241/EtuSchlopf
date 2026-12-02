//! Stock native engraving as an additional, bound PDF source.
//!
//! The selected MusicXML and its existing release witness stay authoritative
//! for the score data. A qualified native rendition owns only its print layout.

use super::{
    CommandRun, PhraseSvgPreview, RenderResult, RenderStatus, RendererProbeIdentity,
    absolute_path, discover_renderer_candidates, format_command, pdf_structure_probe_v1110,
    render_command_variants, renderer_executable_identity,
    run_renderer_command, run_local_renderer_winning_command, strip_optional_quotes,
    validate_renderer_executable,
};
use crate::source::SourcePlan;
use anyhow::{Context, Result, ensure};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[path = "native_score_release/edit.rs"]
mod edit;
#[path = "native_score_release/materialize.rs"]
mod materialize;
#[path = "native_score_release/placement_plan.rs"]
mod placement_plan;

const STOCK_VERSION: &str = "4.7.5";
const NATIVE_SCHEME: &str = "NativeMscxFileSha256 ";
const PDF_SCHEME: &str = "PDF-Datei-Fingerprint: PdfFileSha256 ";

#[derive(Clone, PartialEq, Eq)]
pub(super) struct PublishedNative {
    xml: PathBuf,
    native: PathBuf,
    pdf: PathBuf,
    consumed_native: PathBuf,
    consumed_pdf: PathBuf,
    native_sha: String,
    pdf_sha: String,
}

impl PublishedNative {
    pub(super) fn consumed_paths(&self, xml: &Path, pdf: &Path) -> Option<(PathBuf, PathBuf)> {
        if self.xml != absolute_path(xml)
            || self.pdf != absolute_path(pdf)
            || file_sha(&self.native).ok()? != self.native_sha
            || file_sha(&self.pdf).ok()? != self.pdf_sha
        {
            return None;
        }
        Some((self.consumed_native.clone(), self.consumed_pdf.clone()))
    }
}

fn file_sha(path: &Path) -> std::io::Result<String> {
    fs::read(path).map(|bytes| crate::sha256::hex(&bytes))
}

struct Scratch(PathBuf);

impl Scratch {
    fn create(parent: &Path) -> Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = absolute_path(parent).join(format!(
            ".etuschlopf-native-{}-{}-{}",
            std::process::id(),
            super::unix_ms_now_string_v1110(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }

    fn child(&self, name: &str) -> Result<PathBuf> {
        let path = self.0.join(name);
        fs::create_dir(&path)?;
        Ok(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct StockRenderer {
    executable: String,
    label: String,
    identity: String,
}

impl StockRenderer {
    fn from_preview(preview: &PhraseSvgPreview) -> Option<Self> {
        if let Some((executable, label, identity)) = &preview.renderer {
            return Self::stock(executable.to_owned(), label.to_owned(), Some(identity));
        }
        discover_renderer_candidates().into_iter().find_map(|candidate| {
            let executable = validate_renderer_executable(
                &strip_optional_quotes(&candidate.executable),
                candidate.source,
            )?;
            let label = run_local_renderer_winning_command(&executable)
                .unwrap_or_else(|| "-o <pdf> <input>".to_owned());
            Self::stock(executable, label, None)
        })
    }

    fn stock(executable: String, label: String, bound: Option<&String>) -> Option<Self> {
        let identity = renderer_executable_identity(&executable);
        if !identity.contains("; fnv64=") || bound.is_some_and(|expected| identity != *expected) {
            return None;
        }
        let version = run_renderer_command(&executable, &["--version".to_owned()], None).ok()?;
        let text = format!("{}\n{}", version.stdout, version.stderr).to_ascii_lowercase();
        if version.code != Some(0)
            || !text.split_ascii_whitespace().any(|token| token == "musescore4" || token == "musescore")
            || !text.split_ascii_whitespace().any(|token| token == STOCK_VERSION)
        {
            return None;
        }
        Some(Self { executable, label, identity })
    }

    fn convert(&self, input: &Path, output: &Path) -> Result<CommandRun> {
        ensure!(
            super::super::persisted_schema_validation::shadow_renderer_paths_outside_products(input, output)
                && !output.try_exists()?,
            "native Vorschauziel ist nicht exklusiv"
        );
        let before = fs::read(input)?;
        let variant = render_command_variants(input, output)
            .into_iter()
            .find(|candidate| candidate.label == self.label)
            .context("gebundener Renderer-Aufruf fehlt")?;
        let run = run_renderer_command(&self.executable, &variant.args, input.parent())?;
        ensure!(run.code == Some(0), "Stock-Renderer-Export fehlgeschlagen: {}", output.display());
        ensure!(fs::read(input)? == before, "Stock-Renderer hat seine Eingabe verändert");
        Ok(run)
    }

    fn command_at(&self, input: &Path, output: &Path) -> Result<String> {
        let command = render_command_variants(input, output)
            .into_iter()
            .find(|candidate| candidate.label == self.label)
            .context("gebundener PDF-Aufruf fehlt")?;
        Ok(format_command(&self.executable, &command.args))
    }

    fn svg(&self, input: &Path, folder: &Path, stem: &str) -> Result<Vec<String>> {
        self.convert(input, &folder.join(format!("{stem}.svg")))?;
        let mut pages = std::collections::BTreeMap::new();
        for entry in fs::read_dir(folder)? {
            let path = entry?.path();
            if path.extension().and_then(std::ffi::OsStr::to_str) != Some("svg") {
                continue;
            }
            let Some(name) = path.file_stem().and_then(std::ffi::OsStr::to_str) else {
                continue;
            };
            let index = if name == stem {
                Some(1)
            } else {
                name.strip_prefix(stem)
                    .and_then(|tail| tail.strip_prefix('-'))
                    .and_then(|tail| tail.parse::<usize>().ok())
            };
            if let Some(index) = index {
                ensure!(pages.insert(index, fs::read_to_string(path)?).is_none(), "doppelte SVG-Seite");
            }
        }
        ensure!(
            !pages.is_empty() && pages.keys().copied().eq(1..=pages.len()),
            "Stock-Renderer hat keine lückenlose SVG-Seitenfolge geliefert"
        );
        Ok(pages.into_values().collect())
    }

    fn still_bound(&self) -> bool {
        renderer_executable_identity(&self.executable) == self.identity
    }
}

fn recorded_hash<'a>(report: &'a str, prefix: &str) -> Option<&'a str> {
    let mut values = report.lines().filter_map(|line| line.strip_prefix(prefix));
    let field = values.next()?;
    let value = if prefix == PDF_SCHEME {
        field.split_once(';')?.0
    } else {
        field
    };
    (values.next().is_none()
        && value.len() == 64
        && value.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')))
        .then_some(value)
}

#[cfg(test)]
mod tests {
    use super::{NATIVE_SCHEME, PDF_SCHEME, recorded_hash};

    #[test]
    fn reads_both_artifact_hashes_in_project_report_format() {
        let hash = "0123456789abcdef".repeat(4);
        let report = format!(
            "{PDF_SCHEME}{hash}; PdfBytes 123; Scope file-bytes-metadata-sensitive.\n{NATIVE_SCHEME}{hash}\n"
        );
        assert_eq!(recorded_hash(&report, PDF_SCHEME), Some(hash.as_str()));
        assert_eq!(recorded_hash(&report, NATIVE_SCHEME), Some(hash.as_str()));
        assert_eq!(recorded_hash(&format!("{report}{report}"), PDF_SCHEME), None);
        assert_eq!(recorded_hash(&format!("{NATIVE_SCHEME}{hash};"), NATIVE_SCHEME), None);
    }
}

pub(in crate::pipeline) fn owned_previous_native(source: &SourcePlan) -> Option<String> {
    let native = source.checked_native_score_output().ok()?;
    let report = fs::read_to_string(&source.report_out).ok()?;
    let native_hash = recorded_hash(&report, NATIVE_SCHEME)?;
    let pdf_hash = recorded_hash(&report, PDF_SCHEME)?;
    (file_sha(&native).ok()? == native_hash && file_sha(&source.pdf_out).ok()? == pdf_hash)
        .then(|| native_hash.to_owned())
}

fn displace(source: &Path, backup: &Path) -> std::io::Result<bool> {
    match fs::rename(source, backup) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

// Both staged files and destinations are siblings on the same filesystem.
// The enclosing launcher journal retains the previous successful artifact set
// even if the process is interrupted between the two promotions.
fn publish_pair(
    native: &Path,
    pdf: &Path,
    staged_native: &Path,
    staged_pdf: &Path,
    backup: &Path,
) -> Result<()> {
    let old_native = backup.join("previous-score.mscx");
    let old_pdf = backup.join("previous-score.pdf");
    let had_native = displace(native, &old_native)?;
    let had_pdf = match displace(pdf, &old_pdf) {
        Ok(existed) => existed,
        Err(error) => {
            if had_native {
                fs::rename(old_native, native)?;
            }
            return Err(error.into());
        }
    };
    let mut native_promoted = false;
    let promotion = (|| -> std::io::Result<()> {
        fs::rename(staged_native, native)?;
        native_promoted = true;
        fs::rename(staged_pdf, pdf)
    })();
    if let Err(error) = promotion {
        if native_promoted {
            fs::remove_file(native)?;
        }
        if had_native {
            fs::rename(old_native, native)?;
        }
        if had_pdf {
            fs::rename(old_pdf, pdf)?;
        }
        return Err(error.into());
    }
    Ok(())
}

pub(in crate::pipeline) fn withdraw_previous_native(source: &SourcePlan, previous_hash: &str) -> Result<()> {
    let native = source.checked_native_score_output()?;
    if file_sha(&native).ok().as_deref() == Some(previous_hash) {
        fs::remove_file(native)?;
    }
    Ok(())
}

pub(super) fn render_native(
    input: &Path,
    bytes: &[u8],
    source: &SourcePlan,
    preview: &PhraseSvgPreview,
    previous_native: Option<&str>,
) -> Result<Option<RenderResult>> {
    let Some(renderer) = StockRenderer::from_preview(preview) else {
        return Ok(None);
    };
    let pdf = absolute_path(&source.pdf_out);
    let parent = pdf.parent().context("PDF-Ausgabeordner fehlt")?;
    let scratch = Scratch::create(parent)?;
    let Some(prepared) = placement_plan::prepare(&renderer, &scratch, bytes)? else {
        return Ok(None);
    };
    let native = absolute_path(&source.checked_native_score_output()?);
    ensure!(
        if native.try_exists()? {
            file_sha(&native).ok().as_deref() == previous_native && previous_native.is_some()
        } else {
            true
        },
        "das MSCX-Ziel ist nicht an eine frühere eigene Ausgabe gebunden"
    );
    let release = scratch.child("print")?;
    let staged_native = release.join(native.file_name().context("MSCX-Ausgabename fehlt")?);
    let staged_pdf = release.join(pdf.file_name().context("PDF-Ausgabename fehlt")?);
    fs::write(&staged_native, prepared.score.as_bytes())?;
    renderer.convert(&staged_native, &staged_pdf)?;
    let structure = pdf_structure_probe_v1110(&staged_pdf);
    ensure!(
        structure.header_valid && structure.eof_marker_present && structure.page_count == Some(prepared.svg.len()),
        "das PDF bestätigt den zuvor gebundenen nativen Seitenumfang nicht"
    );
    let staged_pdf_bytes = fs::read(&staged_pdf)?;
    ensure!(
        crate::pipeline::svg_notation_geometry::rests::native_observe::stock_pdf_stroke_evidence(&prepared.svg, &staged_pdf_bytes),
        "das PDF bestätigt die an die native Wiederöffnung gebundenen Strichbreiten"
    );
    ensure!(renderer.still_bound(), "der gebundene Stock-Renderer hat sich geändert");
    ensure!(fs::read(input)? == bytes, "die MusicXML-Quelle hat sich geändert");
    let input = absolute_path(input);
    let native_sha = file_sha(&staged_native)?;
    let pdf_sha = crate::sha256::hex(&staged_pdf_bytes);
    let command = renderer.command_at(&staged_native, &staged_pdf)?;
    publish_pair(&native, &pdf, &staged_native, &staged_pdf, &scratch.child("previous")?)?;
    let message = format!(
        "PDF: {} aus der gebundenen nativen Satzquelle {} geschrieben (MuseScore {STOCK_VERSION}).\n{NATIVE_SCHEME}{native_sha}",
        pdf.display(),
        native.display(),
    );
    Ok(Some(RenderResult {
        message,
        status: RenderStatus::Written,
        probe_identity: Some(RendererProbeIdentity {
            command,
            executable: renderer.executable,
            native: Some(PublishedNative {
                xml: input,
                native,
                pdf,
                consumed_native: staged_native,
                consumed_pdf: staged_pdf,
                native_sha,
                pdf_sha,
            }),
        }),
    }))
}
