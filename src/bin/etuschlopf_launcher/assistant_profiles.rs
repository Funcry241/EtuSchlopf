//! Transport projections only. The acceptance writer still owns latest/ and its verdict.
use super::{AppResult, sha256, zip_directory_flat};
use std::{
    collections::BTreeMap,
    fs,
    io::{Cursor, Read},
    path::Path,
};

fn one<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    let mut it = s.lines().filter_map(|l| l.strip_prefix(prefix));
    let value = it.next()?.trim();
    it.next().is_none().then_some(value)
}

fn healthy(name: &str, text: &str) -> bool {
    one(text, "Partitur:") == Some(name)
        && one(text, "Ergebnis:") == Some("OK")
        && one(text, "Blocker:").is_some_and(|s| s.starts_with("0 | Warnungen: 0 |"))
        && one(text, "SourcePlanThree:").is_some_and(|s| s.starts_with("sealed "))
        && one(text, "SourceCensusEnd\t").is_some_and(|s| {
            let f = s.split('\t').collect::<Vec<_>>();
            f.len() == 5 && f[1] == "vorbereitet" && f[3] == "equal" && f[4] == "authority=none"
        })
}

fn hashes(data: &[u8]) -> AppResult<BTreeMap<String, String>> {
    let mut archive = zip::ZipArchive::new(Cursor::new(data))?;
    let mut out = BTreeMap::new();
    for i in 0..archive.len() {
        let mut f = archive.by_index(i)?;
        anyhow::ensure!(
            f.enclosed_name().is_some() && f.is_file() && f.size() <= 128 * 1024 * 1024
        );
        let mut bytes = Vec::new();
        f.read_to_end(&mut bytes)?;
        anyhow::ensure!(
            out.insert(f.name().to_owned(), sha256::hex(&bytes))
                .is_none()
        );
    }
    anyhow::ensure!(out.contains_key("Cargo.toml") && out.contains_key("ZIP_KIND.txt"));
    Ok(out)
}

fn difference(base: &[u8], snapshot: &[u8]) -> AppResult<Option<Vec<u8>>> {
    let old = hashes(base)?;
    let mut new = hashes(snapshot)?;
    let mut lock = None;
    if !old.contains_key("Cargo.lock") && new.remove("Cargo.lock").is_some() {
        let mut bytes = Vec::new();
        zip::ZipArchive::new(Cursor::new(snapshot))?
            .by_name("Cargo.lock")?
            .read_to_end(&mut bytes)?;
        lock = Some(bytes);
    }
    anyhow::ensure!(old == new, "different source tree");
    Ok(lock)
}

struct Reference {
    path: String,
    sha: String,
    lock: Option<Vec<u8>>,
}

fn reference(root: &Path, dir: &Path, handoff: &str) -> Option<Reference> {
    let rev = one(handoff, "SourceTreeRevision:")?.split(';').next()?;
    rev.strip_prefix('r')?.parse::<u64>().ok()?;
    let sha = match one(handoff, "TakeTransactionAtGeneration:")? {
        "true" if one(handoff, "CandidateAtGeneration:") == Some(rev) => {
            one(handoff, "CandidateSha256AtGeneration:")?
        }
        "false" if one(handoff, "CanonicalHeadAtGeneration:") == Some(rev) => {
            one(handoff, "CanonicalHeadSha256AtGeneration:")?
        }
        _ => return None,
    };
    if sha.len() != 64 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let meta = fs::read_to_string(dir.join("source_snapshot/SOURCE_SNAPSHOT.txt")).ok()?;
    let file = one(&meta, "SourceArchive=")?;
    if file.contains(['/', '\\', ':']) || !file.ends_with(".zip") {
        return None;
    }
    let path = format!("source_snapshot/{file}");
    let snapshot = fs::read(dir.join(&path)).ok()?;
    if one(&meta, "SourceZipSha256=sha256:")? != sha256::hex(&snapshot) {
        return None;
    }
    let downloads =
        std::env::var_os("USERPROFILE").map(|v| std::path::PathBuf::from(v).join("Downloads"));
    for folder in std::iter::once(root).chain(downloads.as_deref()) {
        let Ok(entries) = fs::read_dir(folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if !name.starts_with("etuschlopf_v")
                || !name.contains(&format!("_{rev}_"))
                || !name.ends_with(".zip")
                || !entry.file_type().is_ok_and(|t| t.is_file())
                || !entry.metadata().is_ok_and(|m| m.len() <= 128 * 1024 * 1024)
            {
                continue;
            }
            let Ok(bytes) = fs::read(entry.path()) else {
                continue;
            };
            if sha256::hex(&bytes) == sha {
                return Some(Reference {
                    path,
                    sha: sha.into(),
                    lock: difference(&bytes, &snapshot).ok()?,
                });
            }
        }
    }
    None
}

fn publish(dir: &Path, name: &str) -> AppResult<()> {
    let parent = dir.parent().unwrap();
    let tmp = parent.join(format!("{name}.pending"));
    if tmp.try_exists()? {
        fs::remove_file(&tmp)?
    }
    zip_directory_flat(dir, &tmp)?;
    fs::rename(tmp, parent.join(name))?;
    Ok(())
}

fn eligible(manifest: &str, delta: &str, exit: i32) -> bool {
    exit == 0
        && one(manifest, "FinalExit:") == Some("0")
        && one(manifest, "ManifestValid:") == Some("true")
        && one(manifest, "FullCorpus:") == Some("true")
        && one(manifest, "ReportEvidenceValid:") == Some("true")
        && one(manifest, "SourceSnapshotComplete:") == Some("true")
        && delta.contains("\"schema\":2")
        && delta.contains("\"build_clippy_test_exit\":[\"0\",\"0\",\"0\",\"0\"]")
        && delta.contains("\"clippy_warnings\":\"0\"")
}

fn audit_line(name: &str, bytes: &[u8]) -> String {
    format!("{}\t{}\t{}\n", sha256::hex(bytes), bytes.len(), name)
}

fn summary(s: &str) -> String {
    s.lines()
        .filter(|l| {
            l.starts_with("KorpusExecutionTiming:")
                || l.starts_with("RendererProcesses=")
                || l.starts_with("Quellanschläge")
                || l.starts_with("LauncherProcessTiming:")
                || l.starts_with("SourcePlanThree:")
                || l.starts_with("SourceTimeProof:")
                || l.starts_with("Ergebnis:")
                || l.starts_with("Blocker:")
                || l.starts_with("SourceCensusEnd\t")
                || l.starts_with("Partitur:")
                || l.starts_with("error:")
                || l.starts_with("warning:")
        })
        .filter(|l| l.len() < 1024)
        .take(100)
        .collect::<Vec<_>>()
        .join("\n")
}

pub(super) fn stage(root: &Path, dir: &Path, exit: i32) -> AppResult<()> {
    let parent = dir.parent().unwrap();
    for name in ["full.zip", "visual.zip"] {
        let file = parent.join(name);
        if file.try_exists()? {
            fs::remove_file(file)?
        }
    }
    let read = |file: &str| fs::read_to_string(dir.join(file));
    let manifest = read("manifest.txt")?;
    let delta = read("assistant_delta.json").unwrap_or_default();
    if !eligible(&manifest, &delta, exit) {
        return Ok(());
    }
    let handoff = read("assistant_handoff_latest.txt")?;
    let source = reference(root, dir, &handoff);
    // Finish a complete independent copy before reducing anything.
    publish(dir, "full.zip")?;
    let mut index = String::from("sha256\tbytes\tlocal_full_only\n");
    let mut short = String::new();
    let mut pdf = Vec::new();
    let mut files = fs::read_dir(dir)?.collect::<Result<Vec<_>, _>>()?;
    files.sort_by_key(|e| e.file_name());
    for f in files {
        let name = f.file_name().to_string_lossy().into_owned();
        if name.ends_with(".pdf") {
            pdf.push(name);
            continue;
        }
        let result = name
            .strip_suffix(".result.txt")
            .filter(|p| *p != "corpus_emergence");
        if result.is_none()
            && !matches!(
                name.as_str(),
                "transition_history.json" | "etuschlopf.console.txt"
            )
        {
            continue;
        }
        let bytes = fs::read(f.path())?;
        let Ok(text) = std::str::from_utf8(&bytes) else {
            continue;
        };
        if let Some(project) = result
            && !healthy(project, text)
        {
            continue;
        }
        if name != "transition_history.json" {
            short.push_str(&format!("[{name}]\n{}\n", summary(text)));
        }
        index.push_str(&audit_line(&name, &bytes));
        fs::remove_file(f.path())?;
    }
    let mut binding = "embedded".to_string();
    if let Some(reference) = source {
        binding = format!(
            "sha256:{} + source_snapshot/Cargo.lock if present",
            reference.sha
        );
        if let Some(lock) = reference.lock {
            fs::write(dir.join("source_snapshot/Cargo.lock"), lock)?
        }
        for name in [
            reference.path.as_str(),
            "source_snapshot/SOURCE_SNAPSHOT.txt",
        ] {
            index.push_str(&audit_line(name, &fs::read(dir.join(name))?));
            fs::remove_file(dir.join(name))?;
        }
        fs::write(
            dir.join("source_snapshot/REFERENCE.txt"),
            format!(
                "base={binding}\ncomparison=all_entry_names_and_content_sha256_equal_except_added_lock\n"
            ),
        )?;
    }
    let kind = read("ZIP_KIND.txt")?
        .lines()
        .filter(|l| binding == "embedded" || !l.starts_with("source_snapshot_"))
        .collect::<Vec<_>>()
        .join("\n");
    let context = read("assistant_context.json")?
        .replace("\"current_exported\":", "\"local_full_exported\":")
        .replace(
            "embedded_source_snapshot_in_same_assistant_export_latest.zip",
            "see_EXPORT_PROFILE.txt",
        );
    fs::write(dir.join("assistant_context.json"), context)?;
    fs::write(dir.join("assistant_run_excerpt.txt"), short)?;
    fs::write(
        dir.join("manifest.txt"),
        format!(
            "Transport: EXPORT_PROFILE.txt and local_full_only.tsv override the following full-run inventory.\n{manifest}"
        ),
    )?;
    fs::write(dir.join("assistant_handoff_latest.txt"),handoff
        .replace("SourceSnapshotBinding: assistant_context.json -> embedded current source snapshot","SourceSnapshotBinding: EXPORT_PROFILE.txt")
        .replace("Default: this handoff, final lifecycle handover and hash-bound acceptance record when present","Default: tools/assistant_diagnostics/tokenmessung.py --kurz on finalized ZIP, or assistant_delta.json and verified lifecycle/acceptance pair. Full-run references are scoped by EXPORT_PROFILE.txt."))?;
    let write_profile = |profile: &str, index: &str| -> AppResult<()> {
        fs::write(
            dir.join("ZIP_KIND.txt"),
            format!("{kind}\ntransport={profile}\nsource_binding={binding}\n"),
        )?;
        fs::write(dir.join("local_full_only.tsv"), index)?;
        fs::write(
            dir.join("EXPORT_PROFILE.txt"),
            format!(
                "profile={profile}\nsource={binding}\nlocal=target/etuschlopf_assistant_export/full.zip + visual.zip\nManifest and context describe the full run. See local_full_only.tsv for omitted originals. Local companions are run evidence before final acceptance. Only the finalized latest ZIP carries the authoritative acceptance pair. No take authority.\n"
            ),
        )?;
        Ok(())
    };
    write_profile("visual", &index)?;
    publish(dir, "visual.zip")?;
    for name in pdf {
        index.push_str(&audit_line(&name, &fs::read(dir.join(&name))?));
        fs::remove_file(dir.join(name))?;
    }
    write_profile("standard", &index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    fn archive(rows: &[(&str, &str)]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for &(name, text) in rows {
            writer
                .start_file(name, zip::write::FileOptions::default())
                .unwrap();
            writer.write_all(text.as_bytes()).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }
    #[test]
    fn exact_take_plus_lock_roundtrips() {
        let base = archive(&[("ZIP_KIND.txt", "kind"), ("Cargo.toml", "a")]);
        let actual = archive(&[
            ("Cargo.toml", "a"),
            ("Cargo.lock", "b"),
            ("ZIP_KIND.txt", "kind"),
        ]);
        assert_eq!(difference(&base, &actual).unwrap(), Some(b"b".to_vec()));
        assert_eq!(difference(&base, &base).unwrap(), None);
    }
    #[test]
    fn never_drop_an_unverified_source() {
        let base = archive(&[("ZIP_KIND.txt", "kind"), ("Cargo.toml", "a")]);
        for extra in [("Cargo.toml", "a"), ("x", "b"), ("Cargo.lock/other", "a")] {
            let altered = archive(&[("ZIP_KIND.txt", "kind"), ("Cargo.toml", "a"), extra]);
            assert!(difference(&base, &altered).is_err());
        }
        let changed = archive(&[("ZIP_KIND.txt", "other"), ("Cargo.toml", "a")]);
        assert!(difference(&base, &changed).is_err());
        assert!(difference(&base, &[]).is_err());
    }
    #[test]
    fn keep_unknown_blocked_and_ambiguous_reports() {
        let s = "Partitur: x\nErgebnis: OK\nBlocker: 0 | Warnungen: 0 | Hinweise: 1\nSourcePlanThree: sealed evidence\nSourceCensusEnd\th\tvorbereitet\t1\tequal\tauthority=none\n";
        assert!(healthy("x", s));
        assert!(!healthy("y", s));
        assert!(!healthy("x", &s.repeat(2)));
        for key in [
            "Ergebnis: OK",
            "Warnungen: 0",
            "sealed",
            "vorbereitet",
            "equal",
            "SourceCensusEnd",
        ] {
            assert!(!healthy("x", &s.replace(key, "unknown")));
        }
    }
    #[test]
    fn failed_and_partial_runs_keep_everything() {
        let m = "FinalExit: 0\nManifestValid: true\nFullCorpus: true\nReportEvidenceValid: true\nSourceSnapshotComplete: true";
        let d = r#"{"schema":2,"build_clippy_test_exit":["0","0","0","0"],"clippy_warnings":"0"}"#;
        assert!(eligible(m, d, 0));
        assert!(!eligible(m, d, 2));
        assert!(!eligible(&m.replace("true", "false"), d, 0));
        assert!(!eligible(m, "", 0));
    }
    #[test]
    fn long_status_spam_does_not_hide_time_errors() {
        let text = "Status: unused\n".repeat(900) + "SourceTimeProof: target=print unresolved\n";
        assert_eq!(summary(&text), "SourceTimeProof: target=print unresolved");
    }
}
