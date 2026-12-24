//! Read back the source that actually supplied a completed PDF.

use super::corpus_run_manifest::{CorpusRunProjectEvidence, project_evidence};
use super::{fnv1a_update, public_artifact_recovery, sha256};
use std::fs::{self, File, Metadata};
use std::io::Read;
use std::path::{Component, Path};
use std::time::SystemTime;

const MAX_FILE_BYTES: u64 = 256 * 1024 * 1024;
const MAX_EVIDENCE_BYTES: u64 = 64 * 1024;
const PDF_FINGERPRINT: &str = "PDF-Datei-Fingerprint: PdfFileSha256 ";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum SourceKind {
    NativeMscx,
    MasterMusicXml,
    RenderMusicXml,
}

impl SourceKind {
    pub(super) const fn extension(self) -> &'static str {
        match self {
            Self::NativeMscx => "mscx",
            Self::MasterMusicXml | Self::RenderMusicXml => "musicxml",
        }
    }

    pub(super) const fn as_str(self) -> &'static str {
        match self {
            Self::NativeMscx => "native_mscx",
            Self::MasterMusicXml => "master_musicxml",
            Self::RenderMusicXml => "render_musicxml",
        }
    }
}

pub(super) struct VerifiedPair {
    pub(super) source: SourceKind,
    pub(super) pdf: Vec<u8>,
    pub(super) score: Vec<u8>,
}

/// Reads the exact pair described by a row in the caller's validated,
/// complete current corpus manifest.
pub(super) fn read_corpus_pair(
    project_root: &Path,
    row: &CorpusRunProjectEvidence,
    expected_version: &str,
    started: SystemTime,
) -> Result<VerifiedPair, String> {
    let project = &row.project;
    if !valid_project_stem(project) {
        return Err(format!(
            "Ungültiger Projektstamm für die Notenausgabe: {project:?}"
        ));
    }
    let report_path = super::project_output_root(project_root).join(format!("{project}.result.txt"));
    let report = read_text(&report_path, MAX_FILE_BYTES, Some(started))?;
    if row.pipeline_exit_code != Some(0)
        || !row.outputs_complete
        || !row.renderer_outcome_observed
        || !row.writer_outcome_observed
        || project_evidence(project, &report_path, &report, Some(0), true) != *row
    {
        return Err(format!(
            "{project}: Bericht entspricht dem frischen Korpusbeleg nicht"
        ));
    }
    let pdf_path = super::project_output_root(project_root).join(format!("{project}.pdf"));
    let pdf = read_file(&pdf_path, MAX_FILE_BYTES, None)?;
    validate_release_report(&report, &pdf, project, expected_version)?;
    let evidence = read_legacy_evidence(project_root, project, started)?;

    if public_artifact_recovery::native_mscx_release_hash(&report)?.is_some() {
        if evidence.is_some() {
            return Err(format!(
                "{project}: nativer Satzquellenbeleg widerspricht dem aktuellen XML-Rendererbeleg"
            ));
        }
        let native_path = super::project_output_root(project_root).join(format!("{project}.mscx"));
        let _ = real_file_metadata(&native_path)?;
        let score = public_artifact_recovery::read_bound_native_mscx(
            &report,
            &pdf,
            &native_path,
            project,
            expected_version,
        )?
        .ok_or_else(|| format!("{project}: nativer Satzquellenbeleg fehlt"))?;
        return Ok(VerifiedPair {
            source: SourceKind::NativeMscx,
            pdf,
            score,
        });
    }

    if !field(&report, "PDF: ").is_some_and(|line| {
        line.contains(" geschrieben. Renderer: ") && line.ends_with(". ExitCode 0.")
    }) {
        return Err(format!(
            "{project}: erfolgreicher XML-PDF-Export nicht belegt"
        ));
    }
    let (source, suffix) = match (row.direct_master_source, row.selected_render_source) {
        (true, false) => (SourceKind::MasterMusicXml, "musicxml"),
        (false, true) => (SourceKind::RenderMusicXml, "render.musicxml"),
        _ => {
            return Err(format!(
                "{project}: XML-Satzquelle im Korpusbeleg nicht eindeutig"
            ));
        }
    };
    let score_path = super::project_output_root(project_root).join(format!("{project}.{suffix}"));
    let score = read_file(&score_path, MAX_FILE_BYTES, None)?;
    if !snapshot_contains_score(&report, source, &score)
        || !std::str::from_utf8(&score)
            .ok()
            .and_then(|xml| roxmltree::Document::parse(xml).ok())
            .is_some_and(|doc| doc.root_element().tag_name().name() == "score-partwise")
    {
        return Err(format!(
            "{project}: MusicXML entspricht dem finalen Satzquellenbeleg nicht"
        ));
    }
    if let Some(evidence) = evidence
        && (legacy_source_kind(&evidence, expected_version, project_root, &pdf_path, &pdf) != Some(source)
            || !renderer_path_matches(project_root, field(&evidence, "InputMusicXmlPath: "), &score_path)
            || field(&evidence, "InputMusicXmlExists: ") != Some("ja")
            || field(&evidence, "InputMusicXmlBytes: ").and_then(|value| value.parse::<u64>().ok())
                != Some(score.len() as u64)
            || field(&evidence, "InputMusicXmlFnv64: ") != Some(fnv64(&score).as_str()))
    {
        return Err(format!(
            "{project}: aktueller Rendererbeleg widerspricht dem Korpusbeleg"
        ));
    }
    Ok(VerifiedPair { source, pdf, score })
}

fn snapshot_contains_score(report: &str, source: SourceKind, score: &[u8]) -> bool {
    const SNAPSHOT: &str = "Stage final_report_generation_after_final_notation_layout_snapshot_close_and_renderer; PersistedBytesObserved yes; ";
    let Some(line) = field(report, "ArtifactSnapshotProvenance: ") else {
        return false;
    };
    let Some(fields) = line.strip_prefix(SNAPSHOT) else {
        return false;
    };
    let fields = fields.split("; ").collect::<Vec<_>>();
    let [
        master_count,
        master_sha,
        render_count,
        render_sha,
        "SnapshotQualified yes.",
    ] = fields.as_slice()
    else {
        return false;
    };
    let (count, sha) = match source {
        SourceKind::MasterMusicXml => (
            master_count.strip_prefix("MasterBytes "),
            master_sha.strip_prefix("MasterSha256 "),
        ),
        SourceKind::RenderMusicXml => (
            render_count.strip_prefix("RenderBytes "),
            render_sha.strip_prefix("RenderSha256 "),
        ),
        SourceKind::NativeMscx => return false,
    };
    count.and_then(|value| value.parse::<usize>().ok()) == Some(score.len())
        && sha == Some(sha256::hex(score).as_str())
}

fn validate_release_report(
    report: &str,
    pdf: &[u8],
    project: &str,
    version: &str,
) -> Result<(), String> {
    let header = report.lines().take(24).collect::<Vec<_>>().join("\n");
    let fingerprint = format!(
        "{}; PdfBytes {}; Scope file-bytes-metadata-sensitive.",
        sha256::hex(pdf),
        pdf.len(),
    );
    if report.lines().next() != Some("ETUSCHLOPF-ERGEBNIS")
        || field(&header, "Werkzeug: etuschlopf ") != Some(version)
        || field(&header, "Partitur: ") != Some(project)
        || !etuschlopf::formal_green_contract::report_header_is_formally_green(report)
        || field(report, PDF_FINGERPRINT) != Some(fingerprint.as_str())
        || !pdf.starts_with(b"%PDF-")
        || pdf[pdf.len().saturating_sub(2048)..]
            .trim_ascii_end()
            .strip_suffix(b"%%EOF")
            .is_none_or(|prefix| !matches!(prefix.last(), Some(b'\r' | b'\n')))
    {
        return Err(format!(
            "{project}: grüner Ergebnisbericht und vollständiges PDF sind nicht gebunden"
        ));
    }
    Ok(())
}

fn read_legacy_evidence(
    project_root: &Path,
    project: &str,
    started: SystemTime,
) -> Result<Option<String>, String> {
    let directory = super::renderer_freshness_evidence_dir(project_root);
    let current_work_dir = directory.parent().expect("renderer evidence has a work directory");
    for path in [current_work_dir, directory.as_path()] {
        let metadata = match fs::symlink_metadata(path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(io_error(path, error)),
        };
        if !metadata.is_dir() || is_link(&metadata) {
            return Err(format!(
                "Rendererbeleg-Verzeichnis ist kein regulärer Ordner: {}",
                path.display()
            ));
        }
    }

    let mut matched = None;
    for entry in fs::read_dir(&directory).map_err(|error| io_error(&directory, error))? {
        let entry = entry.map_err(|error| io_error(&directory, error))?;
        let name = entry.file_name();
        if !name
            .to_str()
            .is_some_and(|name| name.starts_with("pdf_output_freshness_") && name.ends_with(".txt"))
        {
            continue;
        }
        let path = entry.path();
        let metadata = real_file_metadata(&path)?;
        if !is_current(&path, &metadata, Some(started))? {
            continue;
        }
        let evidence = read_text(&path, MAX_EVIDENCE_BYTES, Some(started))?;
        if !evidence
            .lines()
            .any(|line| line.strip_prefix("Project: ") == Some(project))
        {
            continue;
        }
        // The renderer writes identical copies for its ASCII filename aliases.
        if field(&evidence, "Project: ") != Some(project)
            || matched
                .as_ref()
                .is_some_and(|previous| previous != &evidence)
        {
            return Err(format!("{project}: widersprüchliche XML-Rendererbelege"));
        }
        matched = Some(evidence);
    }
    Ok(matched)
}

fn legacy_source_kind(
    evidence: &str,
    expected_version: &str,
    project_root: &Path,
    pdf_path: &Path,
    pdf: &[u8],
) -> Option<SourceKind> {
    if evidence.lines().next() != Some("ETUSCHLOPF PDF OUTPUT FRESHNESS RUNTIME ARTIFACT")
        || field(evidence, "Version: ") != Some(expected_version)
        || !renderer_path_matches(project_root, field(evidence, "OutputPdfPath: "), pdf_path)
        || field(evidence, "RendererFinalStatus: ") != Some("Written")
        || field(evidence, "RendererWinningExitCode: ") != Some("0")
        || field(evidence, "FreshnessStatus: ")
            != Some("green_renderer_wrote_fresh_output_after_delete")
        || !pdf_snapshot_matches(field(evidence, "SnapshotAfterRender: ")?, pdf)
    {
        return None;
    }
    match field(evidence, "InputMusicXmlKind: ")? {
        "master_musicxml" => Some(SourceKind::MasterMusicXml),
        "render_musicxml" => Some(SourceKind::RenderMusicXml),
        _ => None,
    }
}

fn renderer_path_matches(project_root: &Path, claimed: Option<&str>, expected: &Path) -> bool {
    let Some(claimed) = claimed.map(Path::new) else {
        return false;
    };
    if claimed.is_absolute() {
        return claimed == expected;
    }
    claimed
        .components()
        .all(|component| matches!(component, Component::CurDir | Component::Normal(_)))
        && project_root.join(claimed) == expected
}

fn pdf_snapshot_matches(snapshot: &str, pdf: &[u8]) -> bool {
    let expected = format!(
        "exists ja is_file ja bytes {} fnv64 {} modified_unix_ms ",
        pdf.len(),
        fnv64(pdf),
    );
    snapshot
        .strip_prefix(&expected)
        .is_some_and(|value| !value.is_empty())
}

fn field<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let mut values = text.lines().filter_map(|line| line.strip_prefix(prefix));
    let value = values.next()?;
    values.next().is_none().then_some(value)
}

fn fnv64(bytes: &[u8]) -> String {
    let mut hash = 0xcbf2_9ce4_8422_2325;
    fnv1a_update(&mut hash, bytes);
    format!("fnv64:{hash:016x}")
}

fn valid_project_stem(project: &str) -> bool {
    !project.is_empty()
        && project.trim() == project
        && project.chars().count() <= 180
        && !project.ends_with('.')
        && !project
            .chars()
            .any(|character| character.is_control() || "\\/:*?\"<>|".contains(character))
}

fn read_text(
    path: &Path,
    max_bytes: u64,
    not_before: Option<SystemTime>,
) -> Result<String, String> {
    String::from_utf8(read_file(path, max_bytes, not_before)?)
        .map_err(|error| format!("{} ist kein UTF-8: {error}", path.display()))
}

fn read_file(
    path: &Path,
    max_bytes: u64,
    not_before: Option<SystemTime>,
) -> Result<Vec<u8>, String> {
    let _ = real_file_metadata(path)?;
    let file = File::open(path).map_err(|error| io_error(path, error))?;
    let metadata = file.metadata().map_err(|error| io_error(path, error))?;
    if metadata.len() > max_bytes {
        return Err(format!(
            "Datei überschreitet die Prüfgröße: {}",
            path.display()
        ));
    }
    if !is_current(path, &metadata, not_before)? {
        return Err(format!(
            "Datei stammt aus einem früheren Lauf: {}",
            path.display()
        ));
    }
    let mut bytes = Vec::new();
    file.take(max_bytes + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| io_error(path, error))?;
    if bytes.len() as u64 != metadata.len() {
        return Err(format!("Datei änderte sich beim Lesen: {}", path.display()));
    }
    Ok(bytes)
}

fn is_current(
    path: &Path,
    metadata: &Metadata,
    not_before: Option<SystemTime>,
) -> Result<bool, String> {
    let Some(not_before) = not_before else {
        return Ok(true);
    };
    let modified = metadata.modified().map_err(|error| io_error(path, error))?;
    Ok(modified >= not_before)
}

fn real_file_metadata(path: &Path) -> Result<Metadata, String> {
    let metadata = fs::symlink_metadata(path).map_err(|error| io_error(path, error))?;
    if !metadata.is_file() || is_link(&metadata) {
        return Err(format!("Keine reguläre Datei: {}", path.display()));
    }
    Ok(metadata)
}

fn is_link(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const REPARSE_POINT: u32 = 0x400;
        metadata.file_attributes() & REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

fn io_error(path: &Path, error: std::io::Error) -> String {
    format!("{}: {error}", path.display())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn renderer_evidence(kind: &str, pdf: &[u8]) -> String {
        format!(
            "ETUSCHLOPF PDF OUTPUT FRESHNESS RUNTIME ARTIFACT\n\
             Version: 1.0.0\n\
             OutputPdfPath: Probe.pdf\n\
             RendererFinalStatus: Written\n\
             RendererWinningExitCode: 0\n\
             FreshnessStatus: green_renderer_wrote_fresh_output_after_delete\n\
             SnapshotAfterRender: exists ja is_file ja bytes {} fnv64 {} modified_unix_ms 1\n\
             InputMusicXmlKind: {kind}\n",
            pdf.len(),
            fnv64(pdf),
        )
    }

    #[test]
    fn release_requires_a_terminal_pdf_marker_on_its_own_line() {
        let accepts = |end: &str| {
            let text = format!("%PDF-1.6\n{end}");
            let bytes = text.as_bytes();
            let report = format!(
                "ETUSCHLOPF-ERGEBNIS\nWerkzeug: etuschlopf 1\nPartitur: Probe\nErgebnis: OK\nBlocker: 0 | Warnungen: 0 | Hinweise: 0\n{PDF_FINGERPRINT}{}; PdfBytes {}; Scope file-bytes-metadata-sensitive.\n",
                sha256::hex(bytes),
                bytes.len()
            );
            validate_release_report(&report, bytes, "Probe", "1").is_ok()
        };
        assert!(accepts("%%EOF"));
        assert!(accepts("%%EOF\r\n\t"));
        assert!(!accepts("%%EOFX"));
        assert!(!accepts("% prior %%EOF"));
        assert!(!accepts("%%EOF\n3 0 obj\nstream"));
    }

    #[test]
    fn xml_renderer_consumption_distinguishes_master_and_render() {
        let pdf = b"%PDF-1.6\n%%EOF";
        let root = Path::new("project");
        let path = root.join("Probe.pdf");
        let master = renderer_evidence("master_musicxml", pdf);
        let render = renderer_evidence("render_musicxml", pdf);
        assert_eq!(
            legacy_source_kind(&master, "1.0.0", root, &path, pdf),
            Some(SourceKind::MasterMusicXml)
        );
        assert_eq!(
            legacy_source_kind(&render, "1.0.0", root, &path, pdf),
            Some(SourceKind::RenderMusicXml)
        );
    }

    #[test]
    fn xml_renderer_consumption_rejects_mixed_pairs_and_ambiguous_evidence() {
        let pdf = b"%PDF-1.6\n%%EOF";
        let root = Path::new("project");
        let path = root.join("Probe.pdf");
        let mut evidence = renderer_evidence("render_musicxml", pdf);
        assert_eq!(
            legacy_source_kind(&evidence, "1.0.0", root, &path, b"%PDF-1.7\n%%EOF"),
            None
        );
        evidence.push_str("InputMusicXmlKind: master_musicxml\n");
        assert_eq!(legacy_source_kind(&evidence, "1.0.0", root, &path, pdf), None);
    }

    #[test]
    fn renderer_paths_allow_root_relative_filenames_and_reject_traversal() {
        let root = std::env::current_dir().unwrap().join("project");
        let relative = super::super::output_relative("Probe.pdf");
        let expected = root.join(&relative);
        assert!(renderer_path_matches(&root, Some("./Probe.pdf"), &root.join("Probe.pdf")));
        assert!(renderer_path_matches(&root, expected.to_str(), &expected));
        assert!(renderer_path_matches(&root, relative.to_str(), &expected));
        assert!(!renderer_path_matches(&root, Some("./Probe.pdf"), &expected));
        assert!(!renderer_path_matches(
            &root,
            Some("another/../Probe.pdf"),
            &expected
        ));
        assert!(!renderer_path_matches(&root, Some("../Probe.pdf"), &expected));
        assert!(!renderer_path_matches(&root, Some("another/Probe.pdf"), &expected));
    }
}
