//! Publish only the verified scene. No external process, retry or substitute output.
#[path = "rust_pdf_probe.rs"]
mod rust_pdf;
use super::{RenderResult, absolute_path};
use anyhow::{Context, Result, ensure};
use etuschlopf::satz_druck::zulassung::Sheet;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

struct Stage(PathBuf);
impl Stage {
    fn new(parent: &Path) -> Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        for _ in 0..32 {
            let path = parent.join(format!(
                ".ets-print-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
        }
        anyhow::bail!("Kein freies Druckverzeichnis")
    }
}
impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
pub(super) fn publish(
    sheet: Sheet,
    input: &Path,
    source: &[u8],
    out: &Path,
) -> Result<RenderResult> {
    let output = absolute_path(out);
    let parent = output.parent().context("missing output folder")?;

    ensure!(input != output, "Druckziel ist die Quelle");
    ensure!(
        super::load_musicxml_bytes_for_renderer_guard(input).as_deref() == Some(source),
        "Druckquelle verändert"
    );
    let (sheet,z) = sheet.regel_z()?;
    let prepared = sheet.prepared();
    let pages = prepared.scene().pages.len();
    let paths = prepared
        .scene()
        .pages
        .iter()
        .map(|p| p.paths.len())
        .sum::<usize>();
    let (pdf, coordinates) = rust_pdf::render(&sheet)?;
    let staging = Stage::new(parent)?;
    staging.persist(&pdf)?;
    staging.promote(&output, input, source, &pdf, pages)?;
    let hash = crate::sha256::hex(&pdf);
    let trace = format!(
        "{z}\nSourcePlanPrint: pages={pages} paths={paths} coordinates={coordinates} groups={} scene_sha256={} render_sha256={} pdf_sha256={hash} launches=0 after_owner_writes=0 renderer=rust\nRustPdfPrint: status=verified pages={pages} paths={paths} coordinates={coordinates} sha256={hash}",
        sheet.groups,
        crate::sha256::hex(prepared.snapshot()),
        crate::sha256::hex(source)
    );
    eprintln!("{trace}");
    Ok(RenderResult {
        pages,
        message: format!(
            "PDF: {} geschrieben. Renderer: 'EtuSchlopf Rust' (intern, keine externen Prozesse). ExitCode 0.\n{trace}",
            output.display()
        ),
    })
}

impl Stage {
    fn persist(&self, bytes: &[u8]) -> Result<()> {
        let mut file = fs::File::create_new(self.0.join("score.pdf"))?;
        file.write_all(bytes)?;
        file.sync_all()?;
        Ok(())
    }

    fn promote(
        &self,
        output: &Path,
        input: &Path,
        source: &[u8],
        pdf: &[u8],
        pages: usize,
    ) -> Result<()> {
        let staged = self.0.join("score.pdf");
        ensure!(
            fs::symlink_metadata(&staged)?.is_file()
                && super::load_musicxml_bytes_for_renderer_guard(input).as_deref() == Some(source)
                && super::count_pdf_pages(pdf) == Some(pages)
                && fs::read(&staged)? == pdf,
            "promotion"
        );
        fs::rename(&staged, output)?;
        ensure!(fs::read(output)? == pdf, "published bytes");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn direct_sheet_rechecks_layout_and_persisted_bytes() -> Result<()> {
        use super::super::{
            check_sheet_source, direct_sheet_after_layout, final_pdf_source_commit,
        };
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/synthetic/cross_staff_tail_structural_invariant.xml");
        let pre = fs::read_to_string(&path)?;
        let prior =
            final_pdf_source_commit::bind_committed_master_source_before_renderer_authorized(&path);
        let post = pre.replacen("<measure ", "<measure width='900' ", 1);
        assert_ne!(pre, post);
        etuschlopf::satz_druck::zulassung::verify_master_layout(&pre, &post)?;
        assert!(check_sheet_source(&prior, Some(post.as_bytes())).is_err());
        let bind = |before, adopted, persisted| {
            direct_sheet_after_layout(&path, &prior, before, adopted, persisted)
        };
        assert!(bind("foreign", &pre, &pre).is_err());
        assert!(bind(&pre, &post, &pre).is_err());
        // Both in-memory witnesses agree, but disk has the earlier bytes.
        assert!(bind(&pre, &post, &post).is_err());
        let current = bind(&pre, &pre, &pre)?;
        check_sheet_source(&current, Some(pre.as_bytes()))?;
        assert!(check_sheet_source(&current, None).is_err());
        assert!(check_sheet_source(&current, Some(post.as_bytes())).is_err());
        assert_eq!(prior.committed_xml(), Some(pre.as_str()));
        Ok(())
    }

    #[test]
    fn native_stage_rejects_reuse_and_keeps_old_pdf_on_failure() -> Result<()> {
        let root = Stage::new(&std::env::temp_dir())?;
        let source = root.0.join("score.musicxml");
        let target = root.0.join("published.pdf");
        fs::write(&source, b"bound")?;
        fs::write(&target, b"previous")?;
        let pdf = b"%PDF-1.4\n/Type /Page\n%%EOF";
        let stage = Stage::new(&root.0)?;
        stage.persist(pdf)?;
        assert!(stage.persist(b"replacement").is_err());
        assert!(stage.promote(&target, &source, b"changed", pdf, 1).is_err());
        assert!(stage.promote(&target, &source, b"bound", pdf, 2).is_err());
        fs::write(stage.0.join("score.pdf"), b"foreign")?;
        assert!(stage.promote(&target, &source, b"bound", pdf, 1).is_err());
        assert_eq!(fs::read(&target)?, b"previous");
        let dir = stage.0.clone();
        drop(stage);
        assert!(!dir.exists());
        Ok(())
    }

    #[test]
    fn internal_page_count_requires_complete_page_names() {
        use super::super::count_pdf_pages;
        assert_eq!(count_pdf_pages(b"/Type /Pages /Type /PageExtra"), None);
        assert_eq!(count_pdf_pages(b"/Type /Page>>\n/Type /Pages /Type /Page"), Some(2));
    }

    #[test]
    fn native_stage_promotes_only_bound_bytes() -> Result<()> {
        let root = Stage::new(&std::env::temp_dir())?;
        let source = root.0.join("score.musicxml");
        let target = root.0.join("published.pdf");
        let pdf = b"%PDF-1.4\n/Type /Page\n%%EOF";
        fs::write(&source, b"bound")?;
        let stage = Stage::new(&root.0)?;
        stage.persist(pdf)?;
        stage.promote(&target, &source, b"bound", pdf, 1)?;
        assert_eq!(fs::read(target)?, pdf);
        Ok(())
    }
}
