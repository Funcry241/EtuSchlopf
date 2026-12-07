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
use crate::pipeline::H3MixedGroup;
use crate::pipeline::svg_notation_geometry::h3_mixed::GroupMarks;
use crate::audit_only::renderer_system_break_readback::{
    PageCompactionClearance, PageCompactionStaffProfile, page_compaction_clearance_with_native_labels,
};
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
#[path = "native_score_release/proof_jobs.rs"]
mod proof_jobs;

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

#[derive(Clone, Eq, PartialEq)]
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
        self.convert_selected(input, output, None)
    }

    fn convert_selected(
        &self,
        input: &Path,
        output: &Path,
        page_zero_based: Option<usize>,
    ) -> Result<CommandRun> {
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
        let mut args = Vec::new();
        if let Some(page) = page_zero_based {
            let page_number = page.checked_add(1).context("ungültige Druckseite")?;
            args.extend(["--page".to_owned(), page_number.to_string()]);
        }
        args.extend(variant.args);
        let run = run_renderer_command(&self.executable, &args, input.parent())?;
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
        Self::read_svg_pages(folder, stem)
    }

    fn read_svg_pages(folder: &Path, stem: &str) -> Result<Vec<String>> {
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
    use super::{
        NATIVE_SCHEME, PDF_SCHEME, Scratch, SourcePlan, StagedNativePrint, StockRenderer,
        absolute_path, archive_unbound_native, check_native_output_archiveability, file_sha, fs,
        publish_pair, publish_staged_native_print, recorded_hash, renderer_executable_identity,
    };

    fn archive_fixture() -> (Scratch, SourcePlan) {
        let scratch = Scratch::create(&std::env::temp_dir()).unwrap();
        let project = scratch.0.join("Probe");
        fs::write(project.with_extension("mid"), b"fixture midi").unwrap();
        fs::write(project.with_extension("wav"), b"fixture wav").unwrap();
        let source = crate::source::resolve_source_plan(Some(&project), None, None, None).unwrap();
        (scratch, source)
    }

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

    #[test]
    fn archives_foreign_native_exactly_without_replacing_an_existing_backup() {
        let (scratch, source) = archive_fixture();
        let native = source.pdf_out.with_extension("mscx");
        let foreign = b"<Score>ungebundene Datei\r\n</Score>";
        let sha256 = crate::sha256::hex(foreign);
        fs::write(&native, foreign).unwrap();
        let first = scratch.0.join(format!("MSCX-Sicherung-{}", &sha256[..16]));
        fs::create_dir(&first).unwrap();
        let prior = first.join(native.file_name().unwrap());
        fs::write(&prior, b"bereits archiviert").unwrap();

        check_native_output_archiveability(&source).unwrap();
        assert_eq!(fs::read(&native).unwrap(), foreign);
        let archive = archive_unbound_native(&source).unwrap().unwrap();
        assert_ne!(archive.path, prior);
        assert_eq!(fs::read(&archive.path).unwrap(), foreign);
        assert_eq!(fs::read(prior).unwrap(), b"bereits archiviert");
        assert!(archive.report_line().contains(&archive.path.display().to_string()));
        assert!(archive.report_line().contains(&sha256));
        assert!(!native.exists());
        assert!(archive_unbound_native(&source).unwrap().is_none());
    }

    #[test]
    fn retains_foreign_native_archive_during_late_publication_rollback() {
        let (scratch, source) = archive_fixture();
        let native = source.pdf_out.with_extension("mscx");
        let foreign = b"ungebundene MSCX";
        fs::write(&native, foreign).unwrap();
        fs::write(&source.pdf_out, b"bisheriges PDF").unwrap();
        let archive = archive_unbound_native(&source).unwrap().unwrap();

        let staging = scratch.child("staging").unwrap();
        let staged_native = staging.join("Probe.mscx");
        let missing_pdf = staging.join("Probe.pdf");
        fs::write(&staged_native, b"neue native Ausgabe").unwrap();
        let backup = scratch.child("previous").unwrap();
        assert!(publish_pair(&source, &native, &source.pdf_out, &staged_native, &missing_pdf, &backup, None).is_err());
        assert!(!native.exists());
        assert_eq!(fs::read(&source.pdf_out).unwrap(), b"bisheriges PDF");
        assert_eq!(fs::read(&archive.path).unwrap(), foreign);

        fs::write(&native, b"inzwischen angelegte fremde Datei").unwrap();
        fs::write(&staged_native, b"neue native Ausgabe").unwrap();
        assert!(publish_pair(&source, &native, &source.pdf_out, &staged_native, &missing_pdf, &backup, None).is_err());
        assert_eq!(fs::read(&native).unwrap(), b"inzwischen angelegte fremde Datei");
        assert_eq!(fs::read(&archive.path).unwrap(), foreign);
    }

    #[test]
    fn refuses_to_archive_non_regular_native_output() {
        let (_scratch, source) = archive_fixture();
        let native = source.pdf_out.with_extension("mscx");
        fs::create_dir(&native).unwrap();
        assert!(check_native_output_archiveability(&source).is_err());
        assert!(archive_unbound_native(&source).is_err());
        assert!(native.is_dir());
    }

    #[test]
    fn refuses_stale_staged_native_without_replacing_the_previous_pdf() {
        let (scratch, source) = archive_fixture();
        let pdf = absolute_path(&source.pdf_out);
        let native = absolute_path(&source.checked_native_score_output().unwrap());
        let canonical = absolute_path(&source.musicxml_out);
        let other_source = scratch.0.join("other.musicxml");
        let executable = scratch.0.join("renderer");
        let bytes = b"gebundene MusicXML";
        fs::write(&pdf, b"vorheriges PDF").unwrap();
        fs::write(&canonical, bytes).unwrap();
        fs::write(&other_source, bytes).unwrap();
        fs::write(&executable, b"renderer identity").unwrap();
        let executable = executable.to_str().unwrap();

        for (input, replace_native) in [(&other_source, false), (&canonical, true)] {
            let trial = Scratch::create(&scratch.0).unwrap();
            let staged_native = trial.0.join("trial.mscx");
            let staged_pdf = trial.0.join("trial.pdf");
            fs::write(&staged_native, b"native candidate").unwrap();
            fs::write(&staged_pdf, b"PDF candidate").unwrap();
            let stage = StagedNativePrint {
                renderer: StockRenderer {
                    executable: executable.to_owned(),
                    label: "-o <pdf> <input>".to_owned(),
                    identity: renderer_executable_identity(executable),
                },
                scratch: trial,
                input: canonical.clone(),
                source_bytes: bytes.as_slice().into(),
                native: native.clone(),
                pdf: pdf.clone(),
                native_sha: file_sha(&staged_native).unwrap(),
                pdf_sha: file_sha(&staged_pdf).unwrap(),
                staged_native: staged_native.clone(),
                staged_pdf,
                svg: Vec::new(),
                ink_custody: Default::default(),
                beam_slot_sp: None,
                page_spacing: None,
                page_clearance: None,
            };
            if replace_native {
                fs::write(staged_native, b"changed native candidate").unwrap();
            }
            let error = publish_staged_native_print(stage, input, &source, None, None)
                .err().expect("a stale native stage must not publish");
            let expected = if replace_native { "native Druck" } else { "MusicXML-Quelle" };
            assert!(error.to_string().contains(expected), "{error}");
            assert_eq!(fs::read(&pdf).unwrap(), b"vorheriges PDF");
            assert!(!native.exists());
        }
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

pub(in crate::pipeline) fn check_native_output_ownership(
    source: &SourcePlan,
    previous_native: Option<&str>,
) -> Result<()> {
    let native = source.pdf_out.with_extension("mscx");
    if native_output_exists(&native).with_context(|| format!("MSCX-Ziel nicht prüfbar: {}", native.display()))? {
        ensure!(
            previous_native.is_some() && owned_previous_native(source).as_deref() == previous_native,
            "das MSCX-Ziel ist nicht an eine frühere eigene Ausgabe gebunden: {}",
            native.display()
        );
    }
    Ok(())
}

pub(in crate::pipeline) fn check_native_output_archiveability(source: &SourcePlan) -> Result<()> {
    let native = source.pdf_out.with_extension("mscx");
    if native_output_exists(&native).with_context(|| format!("MSCX-Ziel nicht prüfbar: {}", native.display()))? {
        source.checked_native_score_output().with_context(|| {
            format!("Ungebundene MSCX kann nicht sicher gesichert werden: {}", native.display())
        })?;
    }
    Ok(())
}

pub(super) struct ArchivedNativeOutput {
    path: PathBuf,
    sha256: String,
}

impl ArchivedNativeOutput {
    pub(super) fn report_line(&self) -> String {
        format!("Ungebundene MSCX gesichert: {} | SHA-256 {}", self.path.display(), self.sha256)
    }
}

pub(super) fn archive_unbound_native(source: &SourcePlan) -> Result<Option<ArchivedNativeOutput>> {
    let path = absolute_path(&source.pdf_out.with_extension("mscx"));
    if !native_output_exists(&path).with_context(|| format!("MSCX-Ziel nicht prüfbar: {}", path.display()))? {
        return Ok(None);
    }
    source.checked_native_score_output()?;
    let original = fs::read(&path).with_context(|| format!("Ungebundene MSCX nicht lesbar: {}", path.display()))?;
    let sha256 = crate::sha256::hex(&original);
    let parent = path.parent().context("MSCX-Ausgabeordner fehlt")?;
    let filename = path.file_name().context("MSCX-Ausgabename fehlt")?;
    let archive_name = format!("MSCX-Sicherung-{}", &sha256[..16]);
    // Reserve a sibling directory exclusively so another run's backup cannot be replaced.
    let mut version = 1_u64;
    let slot = loop {
        let slot = if version == 1 {
            parent.join(&archive_name)
        } else {
            parent.join(format!("{archive_name}-{version}"))
        };
        match fs::create_dir(&slot) {
            Ok(()) => break slot,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => version += 1,
            Err(error) => return Err(error).with_context(|| format!(
                "MSCX-Sicherungsordner nicht anlegbar: {}", slot.display()
            )),
        }
    };

    let archive = slot.join(filename);
    let move_result = (|| {
        ensure!(!native_output_exists(&archive)?, "MSCX-Sicherungspfad ist bereits belegt: {}", archive.display());
        fs::rename(&path, &archive)?;
        Ok::<_, anyhow::Error>(())
    })();
    if let Err(error) = move_result {
        let _ = fs::remove_dir(&slot);
        return Err(error).with_context(|| format!(
            "Ungebundene MSCX konnte nicht von {} nach {} gesichert werden",
            path.display(), archive.display(),
        ));
    }

    let proof = (|| {
        ensure!(fs::symlink_metadata(&archive)?.is_file(), "MSCX-Sicherung ist keine reguläre Datei");
        ensure!(fs::read(&archive)? == original, "MSCX-Sicherung stimmt nicht bytegenau mit dem Ausgangsstand überein");
        ensure!(!native_output_exists(&path)?, "MSCX-Ausgabepfad wurde erneut belegt: {}", path.display());
        Ok::<_, anyhow::Error>(())
    })();
    proof.with_context(|| format!(
        "MSCX-Sicherung bleibt unter {} erhalten; Freigabe des Ausgabepfads verweigert",
        archive.display(),
    ))?;
    Ok(Some(ArchivedNativeOutput { path: archive, sha256 }))
}

fn displace(source: &Path, backup: &Path) -> std::io::Result<bool> {
    match fs::rename(source, backup) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

fn native_output_exists(native: &Path) -> std::io::Result<bool> {
    match fs::symlink_metadata(native) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

fn restore_displaced_native(backup: &Path, native: &Path) -> Result<()> {
    ensure!(
        !native_output_exists(native)?,
        "die MSCX-Datei wurde während des Rückzugs neu angelegt: {}",
        native.display()
    );
    fs::rename(backup, native)?;
    Ok(())
}

// Both staged files and destinations are siblings on the same filesystem.
// The enclosing launcher journal retains the previous successful artifact set
// even if the process is interrupted between the two promotions.
fn publish_pair(
    source: &SourcePlan,
    native: &Path,
    pdf: &Path,
    staged_native: &Path,
    staged_pdf: &Path,
    backup: &Path,
    previous_native: Option<&str>,
) -> Result<()> {
    let staged_native_hash = file_sha(staged_native)?;
    check_native_output_ownership(source, previous_native)?;
    let old_native = backup.join("previous-score.mscx");
    let old_pdf = backup.join("previous-score.pdf");
    let had_native = previous_native.is_some() && displace(native, &old_native)?;
    if had_native && (!fs::symlink_metadata(&old_native)?.is_file()
        || file_sha(&old_native).ok().as_deref() != previous_native)
    {
        restore_displaced_native(&old_native, native)?;
        anyhow::bail!("die MSCX-Datei hat sich vor dem Ersetzen geändert: {}", native.display());
    }
    let had_pdf = match displace(pdf, &old_pdf) {
        Ok(existed) => existed,
        Err(error) => {
            if had_native {
                restore_displaced_native(&old_native, native)?;
            }
            return Err(error.into());
        }
    };
    let mut native_promoted = false;
    let promotion = (|| -> std::io::Result<()> {
        if native_output_exists(native)? {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                format!("eine MSCX-Datei wurde vor dem Ersetzen angelegt: {}", native.display()),
            ));
        }
        fs::rename(staged_native, native)?;
        native_promoted = true;
        fs::rename(staged_pdf, pdf)
    })();
    if let Err(error) = promotion {
        if native_promoted && file_sha(native).ok().as_deref() == Some(staged_native_hash.as_str()) {
            fs::remove_file(native)?;
        }
        if had_pdf {
            fs::rename(old_pdf, pdf)?;
        }
        if had_native {
            restore_displaced_native(&old_native, native)?;
        }
        return Err(error.into());
    }
    Ok(())
}

pub(in crate::pipeline) fn withdraw_previous_native(source: &SourcePlan, previous_hash: &str) -> Result<()> {
    if owned_previous_native(source).as_deref() != Some(previous_hash) {
        return Ok(());
    }
    let native = source.checked_native_score_output()?;
    if file_sha(&native).ok().as_deref() == Some(previous_hash) {
        fs::remove_file(native)?;
    }
    Ok(())
}

fn write_prepared_native_pdf(
    renderer: &StockRenderer,
    score: &str,
    expected_svg: &[String],
    native: &Path,
    pdf: &Path,
    page_zero_based: Option<usize>,
) -> Result<Vec<u8>> {
    fs::write(native, score.as_bytes())?;
    renderer.convert_selected(native, pdf, page_zero_based)?;
    let structure = pdf_structure_probe_v1110(pdf);
    ensure!(
        structure.header_valid && structure.eof_marker_present && structure.page_count == Some(expected_svg.len()),
        "das PDF bestätigt den zuvor gebundenen nativen Seitenumfang nicht"
    );
    let pdf_bytes = fs::read(pdf)?;
    ensure!(
        crate::pipeline::svg_notation_geometry::rests::native_observe::stock_pdf_stroke_evidence(expected_svg, &pdf_bytes),
        "das PDF bestätigt die an die native Wiederöffnung gebundenen Strichbreiten"
    );
    Ok(pdf_bytes)
}

/// Establishes physical PDF evidence for one specified stock output path.
pub(super) fn probe_stem_pdf(
    xml: &str,
    native: bool,
    observe: impl FnOnce(&Path) -> bool,
) -> Option<(String, String)> {
    let renderer = StockRenderer::from_preview(&PhraseSvgPreview::default())?;
    let scratch = Scratch::create(&std::env::temp_dir()).ok()?;
    let folder = scratch
        .0
        .join("target")
        .join("etuschlopf_renderer_feasibility_shadow")
        .join("stem-pdf");
    let pdf = folder.join("proof.pdf");
    if native {
        let prepared = placement_plan::prepare(&renderer, &scratch, xml.as_bytes(), false).ok()??;
        fs::create_dir_all(&folder).ok()?;
        write_prepared_native_pdf(&renderer, &prepared.score, &prepared.svg, &folder.join("proof.mscx"), &pdf, None).ok()?;
    } else {
        let input = folder.join("constraint_candidate.musicxml");
        crate::structural_write_authority::write_renderer_feasibility_shadow_candidate_authorized(
            &input, xml,
        )
        .ok()?;
        renderer.convert(&input, &pdf).ok()?;
        let structure = pdf_structure_probe_v1110(&pdf);
        if !(structure.header_valid
            && structure.eof_marker_present
            && structure.page_count.is_some())
        {
            return None;
        }
    }
    (observe(&pdf) && renderer.still_bound()).then_some((renderer.identity, renderer.label))
}

pub(in crate::pipeline) fn probe_native_page_compaction(
    xml: &str,
    direct: &RendererProbeIdentity,
    direct_input: &Path,
    direct_pdf: &Path,
    observe: impl FnOnce(&Path) -> bool,
) -> bool {
    let Some(renderer) = StockRenderer::from_preview(&PhraseSvgPreview::default()) else { return false; };
    if renderer.identity != renderer_executable_identity(&direct.executable)
        || direct.command_at_bound_paths(direct_input, direct_pdf) != Some(renderer.label.as_str()) {
        return false;
    }
    let verify = (|| -> Result<bool> {
        let scratch = Scratch::create(&std::env::temp_dir())?;
        let Some(prepared) = placement_plan::prepare(&renderer, &scratch, xml.as_bytes(), false)? else {
            // The ordinary release uses the already verified direct route.
            return Ok(renderer.still_bound());
        };
        let folder = scratch.child("page-layout")?;
        let pdf = folder.join("trial.pdf");
        write_prepared_native_pdf(&renderer, &prepared.score, &prepared.svg, &folder.join("trial.mscx"), &pdf, None)?;
        Ok(observe(&pdf) && renderer.still_bound())
    })();
    verify.unwrap_or(false)
}

#[derive(Clone)]
pub(in crate::pipeline) struct NativePageSpacing {
    profiles: Vec<PageCompactionStaffProfile>,
    system_gap: f64,
}

fn stock_page_system_gap(score: &str) -> Option<f64> {
    let document = roxmltree::Document::parse(score).ok()?;
    let style = document.root_element().children().find(|node| node.has_tag_name("Score"))?
        .children().find(|node| node.has_tag_name("Style"))?;
    let field = |name| style.children().find(|node| node.has_tag_name(name))?.text();
    if field("enableVerticalSpread")? != "1" {
        return None;
    }
    let value = field("minSystemSpread")?.parse::<f64>().ok()?;
    (value.is_finite() && value > 0.0).then_some(value)
}

fn prepare_fixed_page_spacing(
    renderer: &StockRenderer,
    folder: &Path,
    prepared: placement_plan::Prepared,
    spacing: &NativePageSpacing,
) -> Result<placement_plan::Prepared> {
    ensure!(stock_page_system_gap(&prepared.score) == Some(spacing.system_gap),
        "PageCeiling: active native page style changed");
    let mut gaps = Vec::new();
    for (index, system) in spacing.profiles.iter().enumerate() {
        gaps.push(edit::StaffGap { staff: 1, measure: system.start, gap: system.inner_gap_sp });
        if index + 1 < spacing.profiles.len() {
            gaps.push(edit::StaffGap { staff: 2, measure: system.start, gap: spacing.system_gap });
        }
    }
    let native = edit::NativeScore::parse(&prepared.score).map_err(anyhow::Error::msg)?;
    let score = native.apply(&[], &gaps).map_err(anyhow::Error::msg)?;
    let path = folder.join("spaced.mscx");
    fs::write(&path, &score)?;
    let svg = renderer.svg(&path, folder, "spaced")?;
    Ok(placement_plan::Prepared { score, svg, ink_custody: prepared.ink_custody })
}

fn bound_spaced_page_clearance(
    renderer: &StockRenderer,
    xml: &str,
    score: &str,
    pdf: &Path,
    folder: &Path,
    spacing: &NativePageSpacing,
) -> Result<PageCompactionClearance> {
    let native = edit::NativeScore::parse(score).map_err(anyhow::Error::msg)?;
    let (marked, labels) = native.marked_for_page_clearance().map_err(anyhow::Error::msg)?;
    let marked_score = folder.join("staff-marked.mscx");
    let marked_pdf = folder.join("staff-marked.pdf");
    fs::write(&marked_score, marked)?;
    renderer.convert(&marked_score, &marked_pdf)?;
    let observed = page_compaction_clearance_with_native_labels(xml, pdf, &marked_pdf, &labels)?;
    ensure!(observed.has_reserve(), "PageCeiling: marked native PDF has insufficient visible clearance");
    let rows = crate::audit_only::renderer_system_break_readback::page_compaction_staff_profiles(xml, pdf)?;
    use crate::audit_only::engraving_native_export_proof::PDF_POINT_RESERVE;
    // Both observed gaps use the existing PDF stroke readback precision.
    ensure!(spacing.profiles.iter().all(|wanted| rows.iter().any(|actual| {
        actual.start == wanted.start && actual.inner_gap_sp * actual.spatium_pt
            + PDF_POINT_RESERVE >= wanted.inner_gap_sp * wanted.spatium_pt
    })), "PageCeiling: native PDF compressed a bound grand staff");
    Ok(observed)
}

pub(in crate::pipeline) fn probe_native_spaced_page_compaction(
    xml: &str,
    direct: &RendererProbeIdentity,
    direct_input: &Path,
    direct_pdf: &Path,
    profiles: Vec<PageCompactionStaffProfile>,
) -> Result<(NativePageSpacing, PageCompactionClearance)> {
    let renderer = StockRenderer::from_preview(&PhraseSvgPreview::default())
        .context("PageCeiling: stock native renderer unavailable")?;
    ensure!(renderer.identity == renderer_executable_identity(&direct.executable)
        && direct.command_at_bound_paths(direct_input, direct_pdf) == Some(renderer.label.as_str()),
        "PageCeiling: native probe is not bound to the shadow consumer");
    let scratch = Scratch::create(&std::env::temp_dir())?;
    let prepared = placement_plan::prepare(&renderer, &scratch, xml.as_bytes(), true)?
        .context("PageCeiling: native notation preparation unavailable")?;
    let system_gap = stock_page_system_gap(&prepared.score)
        .context("PageCeiling: no supported native vertical distribution")?;
    ensure!(profiles.len() >= 2, "PageCeiling: empty or unsupported page partition");
    let spacing = NativePageSpacing { profiles, system_gap };
    let folder = scratch.child("page-layout")?;
    let prepared = prepare_fixed_page_spacing(&renderer, &folder, prepared, &spacing)?;
    let pdf = folder.join("trial.pdf");
    write_prepared_native_pdf(&renderer, &prepared.score, &prepared.svg, &folder.join("trial.mscx"), &pdf, None)?;
    let observed = bound_spaced_page_clearance(&renderer, xml, &prepared.score, &pdf, &folder, &spacing)?;
    ensure!(renderer.still_bound(), "PageCeiling: stock renderer changed during the native trial");
    Ok((spacing, observed))
}

/// The ordinary native print route, completely staged beside the real products.
/// Dropping the stage only discards scratch files. The score was materialized
/// from the supplied MusicXML; neither the probe nor publication writes it.
pub(in crate::pipeline) struct StagedNativePrint {
    renderer: StockRenderer,
    scratch: Scratch,
    input: PathBuf,
    source_bytes: Box<[u8]>,
    native: PathBuf,
    pdf: PathBuf,
    staged_native: PathBuf,
    staged_pdf: PathBuf,
    native_sha: String,
    pdf_sha: String,
    svg: Vec<String>,
    ink_custody: materialize::NativeInkCustody,
    beam_slot_sp: Option<f64>,
    page_spacing: Option<NativePageSpacing>,
    page_clearance: Option<PageCompactionClearance>,
}

pub(in crate::pipeline) struct NativePrintObservation<'a> {
    pub(in crate::pipeline) input: &'a Path,
    pub(in crate::pipeline) source_bytes: &'a [u8],
    pub(in crate::pipeline) pdf: &'a Path,
    pub(in crate::pipeline) svg: &'a [String],
    pub(in crate::pipeline) beam_slot_sp: Option<f64>,
    pub(in crate::pipeline) renderer_identity: &'a str,
    pub(in crate::pipeline) command_label: &'a str,
}

impl StagedNativePrint {
    pub(in crate::pipeline) fn matches_page_spacing(
        &self,
        spacing: Option<&NativePageSpacing>,
    ) -> bool {
        match (&self.page_spacing, spacing) {
            (None, None) => true,
            (Some(staged), Some(selected)) => {
                staged.system_gap.to_bits() == selected.system_gap.to_bits()
                    && staged.profiles.len() == selected.profiles.len()
                    && staged.profiles.iter().zip(&selected.profiles).all(|(a, b)| {
                        a.start == b.start
                            && a.inner_gap_sp.to_bits() == b.inner_gap_sp.to_bits()
                            && a.spatium_pt.to_bits() == b.spatium_pt.to_bits()
                    })
            }
            _ => false,
        }
    }

    pub(in crate::pipeline) fn matches_preview(&self, preview: &PhraseSvgPreview) -> bool {
        if preview.slur_paint_plan().is_some() || !self.renderer.still_bound() {
            return false;
        }
        if let Some((executable, command, identity)) = &preview.renderer {
            return self.renderer.executable == *executable
                && self.renderer.label == *command
                && self.renderer.identity == *identity;
        }
        !preview.adopted
            && StockRenderer::from_preview(preview).as_ref() == Some(&self.renderer)
    }

    pub(in crate::pipeline) fn print_observation(&self) -> NativePrintObservation<'_> {
        NativePrintObservation {
            input: &self.input,
            source_bytes: &self.source_bytes,
            pdf: &self.staged_pdf,
            svg: &self.svg,
            beam_slot_sp: self.beam_slot_sp,
            renderer_identity: &self.renderer.identity,
            command_label: &self.renderer.label,
        }
    }

    pub(in crate::pipeline) fn mixed_marked_svg(
        &self,
        groups: &[&H3MixedGroup],
        marks: &[GroupMarks],
    ) -> Option<Vec<String>> {
        let (scratch, source) = self.mixed_marked_native(groups, marks, None)?;
        let svg = self.renderer.svg(&source, &scratch.0, "marked").ok()?;
        self.renderer.still_bound().then_some(svg)
    }

    pub(in crate::pipeline) fn mixed_marked_svg_page(
        &self,
        groups: &[&H3MixedGroup],
        marks: &[GroupMarks],
        page_zero_based: usize,
    ) -> Option<String> {
        let (scratch, source) = self.mixed_marked_native(groups, marks, Some(page_zero_based))?;
        let output = scratch.0.join("marked.svg");
        self.renderer.convert_selected(&source, &output, Some(page_zero_based)).ok()?;
        let svg = fs::read_to_string(output).ok()?;
        self.renderer.still_bound().then_some(svg)
    }

    fn mixed_marked_native(
        &self,
        groups: &[&H3MixedGroup],
        marks: &[GroupMarks],
        page_zero_based: Option<usize>,
    ) -> Option<(Scratch, PathBuf)> {
        let expected_svg = match page_zero_based {
            Some(page) => std::slice::from_ref(self.svg.get(page)?),
            None => self.svg.as_slice(),
        };
        let native = fs::read_to_string(&self.staged_native).ok()?;
        if crate::sha256::hex(native.as_bytes()) != self.native_sha || !self.renderer.still_bound() {
            return None;
        }
        let marked = materialize::with_h3_ink_marks(&native, &self.ink_custody, groups, marks).ok()?;
        let scratch = Scratch::create(&self.scratch.0).ok()?;
        let source = scratch.0.join("marked.mscx");
        // The native converter checks the mark-only trial against the same
        // unmarked stroke geometry before reopening it for SVG inspection.
        write_prepared_native_pdf(
            &self.renderer, &marked, expected_svg, &source, &scratch.0.join("marked.pdf"),
            page_zero_based,
        ).ok()?;
        Some((scratch, source))
    }
}

/// A stock invocation selected once for all comparisons of one print source.
/// It becomes working evidence only after staging the exact incumbent.
pub(in crate::pipeline) struct NativePrintProfile(StockRenderer);

pub(in crate::pipeline) fn resolve_native_print_profile(
    preview: &PhraseSvgPreview,
) -> Option<NativePrintProfile> {
    if preview.slur_paint_plan().is_some() {
        return None;
    }
    StockRenderer::from_preview(preview).map(NativePrintProfile)
}

impl NativePrintProfile {
    pub(in crate::pipeline) fn stage_bound_native_print(
        &self,
        input: &Path,
        bytes: &[u8],
        source: &SourcePlan,
        page_spacing: Option<&NativePageSpacing>,
    ) -> Result<Option<StagedNativePrint>> {
        let renderer = &self.0;
        ensure!(renderer.still_bound(), "der gebundene Stock-Renderer hat sich geändert");
        let pdf = absolute_path(&source.pdf_out);
        let parent = pdf.parent().context("PDF-Ausgabeordner fehlt")?;
        let scratch = Scratch::create(parent)?;
        let Some(mut prepared) =
            placement_plan::prepare(renderer, &scratch, bytes, page_spacing.is_some())?
        else {
            return Ok(None);
        };
        if let Some(spacing) = page_spacing {
            prepared = prepare_fixed_page_spacing(
                renderer, &scratch.child("page-layout")?, prepared, spacing,
            )?;
        }
        let native = absolute_path(&source.checked_native_score_output()?);
        let release = scratch.child("print")?;
        let staged_native = release.join(native.file_name().context("MSCX-Ausgabename fehlt")?);
        let staged_pdf = release.join(pdf.file_name().context("PDF-Ausgabename fehlt")?);
        let staged_pdf_bytes = write_prepared_native_pdf(
            renderer, &prepared.score, &prepared.svg, &staged_native, &staged_pdf, None,
        )?;
        let page_clearance = page_spacing
            .map(|spacing| {
                bound_spaced_page_clearance(
                    renderer,
                    std::str::from_utf8(bytes)?,
                    &prepared.score,
                    &staged_pdf,
                    &scratch.child("page-layout-proof")?,
                    spacing,
                )
            })
            .transpose()?;
        ensure!(renderer.still_bound(), "der gebundene Stock-Renderer hat sich geändert");
        let native_sha = file_sha(&staged_native)?;
        let pdf_sha = crate::sha256::hex(&staged_pdf_bytes);
        let beam_slot_sp = materialize::beam_slot_sp(&prepared.score);
        Ok(Some(StagedNativePrint {
            renderer: renderer.clone(),
            scratch,
            input: absolute_path(input),
            source_bytes: bytes.into(),
            native,
            pdf,
            staged_native,
            staged_pdf,
            native_sha,
            pdf_sha,
            svg: prepared.svg,
            ink_custody: prepared.ink_custody,
            beam_slot_sp,
            page_spacing: page_spacing.cloned(),
            page_clearance,
        }))
    }
}

pub(in crate::pipeline) fn stage_native_print(
    input: &Path,
    bytes: &[u8],
    source: &SourcePlan,
    preview: &PhraseSvgPreview,
    page_spacing: Option<&NativePageSpacing>,
) -> Result<Option<StagedNativePrint>> {
    let Some(profile) = resolve_native_print_profile(preview) else {
        return Ok(None);
    };
    profile.stage_bound_native_print(input, bytes, source, page_spacing)
}

pub(in crate::pipeline) fn publish_staged_native_print(
    stage: StagedNativePrint,
    input: &Path,
    source: &SourcePlan,
    previous_native: Option<&str>,
    h3_proof: Option<&super::H3PrintProof>,
) -> Result<RenderResult> {
    let StagedNativePrint {
        renderer, scratch, input: staged_input, source_bytes, native, pdf, staged_native, staged_pdf,
        native_sha, pdf_sha, page_clearance, ..
    } = stage;
    ensure!(
        absolute_path(&source.pdf_out) == pdf && absolute_path(&source.checked_native_score_output()?) == native,
        "der gebundene native Druck gehört zu anderen Ausgabezielen"
    );
    check_native_output_ownership(source, previous_native)?;
    ensure!(renderer.still_bound(), "der gebundene Stock-Renderer hat sich geändert");
    ensure!(
        absolute_path(input) == staged_input && fs::read(input)? == source_bytes.as_ref(),
        "die gebundene MusicXML-Quelle hat sich geändert"
    );
    ensure!(
        file_sha(&staged_native)? == native_sha && file_sha(&staged_pdf)? == pdf_sha,
        "der gebundene native Druck hat sich vor der Veröffentlichung geändert"
    );
    let h3_evidence = super::validate_h3_staged_pdf(
        h3_proof,
        input,
        &staged_pdf,
        Some(&staged_native),
        &renderer.identity,
        &renderer.label,
    )?;
    let input = absolute_path(input);
    let command = renderer.command_at(&staged_native, &staged_pdf)?;
    let backup = scratch.child("previous")?;
    if let Err(error) = publish_pair(source, &native, &pdf, &staged_native, &staged_pdf, &backup, previous_native) {
        if backup.join("previous-score.mscx").exists() || backup.join("previous-score.pdf").exists() {
            // Both paths are absent after a complete rollback. Keep a remaining
            // displaced file if reinstallation failed, including on Scratch drop.
            std::mem::forget(scratch);
            return Err(error).with_context(|| format!("Frühere Dateien gesichert unter {}", backup.display()));
        }
        return Err(error);
    }
    let mut message = format!(
        "PDF: {} aus der gebundenen nativen Satzquelle {} geschrieben (MuseScore {STOCK_VERSION}).\n{NATIVE_SCHEME}{native_sha}",
        pdf.display(),
        native.display(),
    );
    if let Some(evidence) = h3_evidence {
        message.push('\n');
        message.push_str(&evidence);
    }
    if let Some(proof) = page_clearance {
        use std::fmt::Write as _;
        let _ = write!(message,
            "\nRendererPageCeilingNative: Pages {} | BetweenSystemsSp {:?} | BetweenStavesSp {:.3}",
            proof.geometry.gaps.len(), proof.min_inter_system_spatium, proof.min_intra_system_spatium);
    }
    Ok(RenderResult {
        message,
        status: RenderStatus::Written,
        probe_identity: Some(RendererProbeIdentity {
            command,
            executable: renderer.executable,
            direct_stage: None,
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
    })
}

pub(super) fn render_native(
    input: &Path,
    bytes: &[u8],
    source: &SourcePlan,
    preview: &PhraseSvgPreview,
    previous_native: Option<&str>,
    h3_proof: Option<&super::H3PrintProof>,
    page_spacing: Option<&NativePageSpacing>,
) -> Result<Option<RenderResult>> {
    let Some(stage) = stage_native_print(input, bytes, source, preview, page_spacing)? else {
        return Ok(None);
    };
    publish_staged_native_print(stage, input, source, previous_native, h3_proof).map(Some)
}
