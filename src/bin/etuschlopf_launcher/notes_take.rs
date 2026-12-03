//! Binds the staged score snapshot to the parent bootstrap's canonical Take decision.

use super::console_presentation_contract::{Attention, Emphasis, PresentationRole};
use super::{
    ExecutionRequest, Launcher, notes_journal, notes_pair_evidence, public_artifact_recovery,
};
use std::fs::{self, File, Metadata};
use std::io::{self, Read};
use std::path::Path;
use std::time::SystemTime;

const TAKE_PENDING: &str = "etuschlopf_take_transaction_pending.txt";
const TRANSACTION_ROOT: &str = "etuschlopf_take_transactions";
const ATTEMPT_ROOT: &str = "etuschlopf_take_rejection_evidence_v1";
const ACCEPTANCE_ROOT: &str = "etuschlopf_take_rejection_ledger_v1";

struct TakeAttempt {
    revision: u32,
    sha: String,
    from_version: String,
}

pub(super) fn prepare_take_predecessor(launcher: &Launcher, root: &Path) -> Result<bool, String> {
    if !active_take() {
        return Ok(false);
    }
    let Some(staged) = notes_journal::staged_identity(root)? else {
        return Ok(false);
    };
    let attempt = attempt_identity(root, &launcher.version)?;
    promote_accepted_predecessor(root, &launcher.version, &attempt, staged)
}

fn promote_accepted_predecessor(
    root: &Path,
    version: &str,
    attempt: &TakeAttempt,
    (revision, sha): (u32, String),
) -> Result<bool, String> {
    let previous = transaction_predecessor(root, version, attempt)?;
    if revision == previous && accepted(root, &attempt.from_version, revision, &sha)? {
        return notes_journal::activate_snapshot(root, revision, &sha);
    }
    if revision != previous
        && revision <= attempt.revision
        && sha != attempt.sha
        && rejected_draft(root, &attempt.from_version, version, revision, &sha)?
        && !accepted(root, version, revision, &sha)?
    {
        // A later successful stage owns replacement of this rejected draft.
        return Ok(false);
    }
    Err(format!(
        "Noten/ ist nicht eindeutig an den angenommenen unmittelbaren Vorgänger r{previous} gebunden"
    ))
}

// The bootstrap's backup attests to the installed parent. A candidate's
// declared parent is not evidence of what was installed before this Take.
fn transaction_predecessor(root: &Path, version: &str, attempt: &TakeAttempt) -> Result<u32, String> {
    let marker = read_identity(root, &Path::new("target").join(TAKE_PENDING))?;
    let transaction = Path::new(marker.trim());
    let transaction_root = Path::new("target").join(TRANSACTION_ROOT);
    let transaction_name = transaction
        .strip_prefix(root.join(&transaction_root))
        .ok()
        .filter(|relative| relative.components().count() == 1)
        .and_then(Path::file_name)
        .and_then(|name| name.to_str())
        .filter(|name| name.starts_with("transaction_"))
        .ok_or("Kein gebundener Take-Transaktionspfad für Noten/")?;
    let transaction = transaction_root.join(transaction_name);
    let state = read_identity(root, &transaction.join("state.txt"))?;
    let metadata = read_identity(root, &transaction.join("candidate_metadata.txt"))?;
    if state.trim() != "reexec"
        || field(&metadata, "schema") != Some("2")
        || field(&metadata, "from_version") != Some(attempt.from_version.as_str())
        || field(&metadata, "to_version") != Some(version)
        || field(&metadata, "take_revision").and_then(|value| value.parse().ok())
            != Some(attempt.revision)
        || field(&metadata, "zip_sha256") != Some(attempt.sha.as_str())
    {
        return Err("Die offene Transaktion ist nicht an den laufenden Take gebunden".into());
    }
    let backup = read_identity(root, &transaction.join("backup/root_files/ZIP_KIND.txt"))?;
    let previous = revision_from_identity(&backup, &attempt.from_version)?;
    if previous >= attempt.revision {
        return Err("Der gesicherte Noten-Vorgänger liegt nicht vor dem laufenden Take".into());
    }
    Ok(previous)
}

pub(super) fn stage_corpus(
    launcher: &Launcher,
    root: &Path,
    request: &ExecutionRequest,
    started: SystemTime,
) -> Result<bool, String> {
    if !active_take() || request.program_args.iter().any(|arg| arg == "--no-pdf") {
        return Ok(false);
    }
    let TakeAttempt { revision, sha, .. } = attempt_identity(root, &launcher.version)?;
    if let Some((previous_revision, previous_sha)) = notes_journal::staged_identity(root)?
        && (previous_revision != revision || previous_sha != sha)
        && accepted(root, &launcher.version, previous_revision, &previous_sha)?
    {
        return Err(format!(
            "Noten/ aus dem bereits angenommenen Take r{previous_revision} wartet auf einen regulären Start"
        ));
    }
    let corpus = super::validate_corpus_run_manifest(root, &launcher.version);
    if !corpus.valid || !corpus.manifest.full_corpus || corpus.manifest.projects.is_empty() {
        return Err(format!(
            "Kein vollständiger Korpusbeleg für Noten/: {}",
            corpus.reason
        ));
    }
    let pairs = corpus
        .manifest
        .projects
        .iter()
        .map(|project| {
            let pair =
                notes_pair_evidence::read_corpus_pair(root, project, &launcher.version, started)?;
            Ok((project.project.clone(), pair))
        })
        .collect::<Result<Vec<_>, String>>()?;
    notes_journal::stage_snapshot(root, revision, &sha, &pairs)?;
    Ok(true)
}

pub(super) fn finish_on_regular_start(launcher: &mut Launcher, root: &Path) {
    match finish_accepted_take(root, &launcher.version) {
        Ok(Some(revision)) => {
            for (action, path) in [
                ("Ansehen/Drucken", "PDF"),
                ("Bearbeiten", "MSCX oder MusicXML"),
            ] {
                launcher.line(
                    PresentationRole::Artifact,
                    None,
                    Attention::Neutral,
                    Emphasis::Primary,
                    &format!("[EtuSchlopf r{revision}] Noten/ · {action} · {path}"),
                );
            }
        }
        Ok(None) => {}
        Err(error) => launcher.line(
            PresentationRole::Artifact,
            None,
            Attention::Warning,
            Emphasis::Primary,
            &format!("[EtuSchlopf] Noten/ wartet auf Übernahme: {error}"),
        ),
    }
}

fn finish_accepted_take(root: &Path, version: &str) -> Result<Option<u32>, String> {
    if active_take()
        || exists_without_following(&root.join("target").join(TAKE_PENDING))?
        || exists_without_following(
            &root.join(public_artifact_recovery::PUBLIC_ARTIFACT_MARKER_RELATIVE_PATH),
        )?
        || exists_without_following(
            &super::project_output_root(root)
                .join(public_artifact_recovery::PUBLIC_ARTIFACT_MARKER_RELATIVE_PATH),
        )?
    {
        return Ok(None);
    }
    let Some((revision, sha)) = notes_journal::staged_identity(root)? else {
        return Ok(None);
    };
    if installed_revision(root, version)? != revision || !accepted(root, version, revision, &sha)? {
        return Ok(None);
    }
    notes_journal::activate_snapshot(root, revision, &sha)
        .map(|changed| changed.then_some(revision))
}

fn active_take() -> bool {
    std::env::var_os("ETUSCHLOPF_TAKE_TRANSACTION_ACTIVE").is_some_and(|value| value == "1")
}

fn installed_revision(root: &Path, version: &str) -> Result<u32, String> {
    let text = read_identity(root, Path::new("ZIP_KIND.txt"))?;
    if field(&text, "kind") != Some("EtuSchlopfTake") || field(&text, "version") != Some(version) {
        return Err("Die installierte Take-Identität passt nicht zum Launcher".into());
    }
    field(&text, "revision")
        .and_then(|value| value.strip_prefix('r'))
        .and_then(|value| value.parse::<u32>().ok())
        .filter(|value| *value > 0)
        .ok_or_else(|| "Die installierte Take-Revision ist ungültig".into())
}

fn revision_from_identity(text: &str, version: &str) -> Result<u32, String> {
    if field(text, "kind") != Some("EtuSchlopfTake") || field(text, "version") != Some(version) {
        return Err("Der Take-Identitätsbeleg passt nicht zur erwarteten Version".into());
    }
    field(text, "revision")
        .and_then(|value| value.strip_prefix('r'))
        .and_then(|value| value.parse::<u32>().ok())
        .filter(|value| *value > 0)
        .ok_or_else(|| "Die installierte Take-Revision ist ungültig".into())
}

fn attempt_identity(root: &Path, version: &str) -> Result<TakeAttempt, String> {
    let revision = installed_revision(root, version)?;
    let writeahead = super::take_attempt_evidence_dir()
        .ok_or("Der Take-Bootstrap hat keinen Vorlaufbeleg geliefert")?;
    let attempt = writeahead
        .parent()
        .ok_or("Take-Vorlaufbeleg hat keinen Elternordner")?;
    let attempt_name = attempt
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("Ungültiger Take-Vorlaufbeleg")?;
    let relative = Path::new("target").join(ATTEMPT_ROOT).join(attempt_name);
    let evidence = read_identity(root, &relative.join("CANDIDATE_IDENTITY.txt"))?;
    let sha = field(&evidence, "candidate_sha256")
        .filter(|sha| valid_sha(sha))
        .ok_or("Take-Prüfsumme fehlt")?;
    let from_version = field(&evidence, "from_version")
        .filter(|version| valid_version(version))
        .ok_or("Take-Vorlaufbeleg hat keine gültige Vorgängerversion")?;
    if attempt_name != format!("rejected-r{revision}-{}", &sha[..16])
        || field(&evidence, "schema") != Some("1")
        || field(&evidence, "to_version") != Some(version)
        || field(&evidence, "take_revision").and_then(|value| value.parse().ok()) != Some(revision)
        || attempt.canonicalize().map_err(|error| error.to_string())?
            != root
                .join(relative)
                .canonicalize()
                .map_err(|error| error.to_string())?
    {
        return Err("Take-Vorlaufbeleg gehört zu einem anderen Kandidaten".into());
    }
    Ok(TakeAttempt {
        revision,
        sha: sha.to_owned(),
        from_version: from_version.to_owned(),
    })
}

fn accepted(root: &Path, version: &str, revision: u32, sha: &str) -> Result<bool, String> {
    if !valid_sha(sha) || !valid_version(version) {
        return Err("Ungültige Identität im vorbereiteten Noten-Ordner".into());
    }
    let ledger = Path::new("target").join(ACCEPTANCE_ROOT);
    if !exists_without_following(&root.join(&ledger))? {
        return Ok(false);
    }
    let suffix = format!("__{version}");
    let prefix = format!("accepted-r{revision:02}-");
    let mut accepted_sha = None;
    for entry in fs::read_dir(root.join(&ledger)).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let name = entry.file_name();
        let Some(from) = name.to_str().and_then(|name| name.strip_suffix(&suffix)) else {
            continue;
        };
        if !valid_version(from) {
            continue;
        }
        let metadata = fs::symlink_metadata(entry.path()).map_err(|error| error.to_string())?;
        if !metadata.is_dir() || linked(&metadata) {
            return Err("Der kanonische Take-Annahmeordner ist kein regulärer Belegpfad".into());
        }
        for item in fs::read_dir(entry.path()).map_err(|error| error.to_string())? {
            let item = item.map_err(|error| error.to_string())?;
            let filename = item.file_name();
            let Some(recorded_sha) = filename.to_str()
                .and_then(|name| name.strip_prefix(&prefix))
                .and_then(|name| name.strip_suffix(".txt"))
            else {
                continue;
            };
            let text = read_identity(root, &ledger.join(&name).join(&filename))?;
            if accepted_sha.is_some()
                || !valid_sha(recorded_sha)
                || field(&text, "schema") != Some("2")
                || field(&text, "from_version") != Some(from)
                || field(&text, "to_version") != Some(version)
                || field(&text, "take_revision").and_then(|value| value.parse::<u32>().ok()) != Some(revision)
                || field(&text, "accepted_zip_sha256") != Some(recorded_sha)
                || field(&text, "prior_rejections")
                    .and_then(|value| value.parse::<usize>().ok())
                    .is_none()
                || field(&text, "accepted_epoch_millis")
                    .and_then(|value| value.parse::<u128>().ok())
                    .is_none()
            {
                return Err(
                    "Der kanonische Take-Annahmebeleg ist mehrdeutig oder passt nicht zum Noten-Ordner"
                        .into(),
                );
            }
            accepted_sha = Some(recorded_sha.to_owned());
        }
    }
    Ok(accepted_sha.as_deref() == Some(sha))
}

fn rejected_draft(
    root: &Path,
    from: &str,
    to: &str,
    revision: u32,
    sha: &str,
) -> Result<bool, String> {
    if !valid_version(from) || !valid_version(to) || !valid_sha(sha) {
        return Err("Ungültige Identität im abgewiesenen Notenentwurf".into());
    }
    let path = Path::new("target")
        .join(ACCEPTANCE_ROOT)
        .join(format!("{from}__{to}"))
        .join(sha)
        .join("metadata.txt");
    if !exists_without_following(&root.join(&path))? {
        return Ok(false);
    }
    let text = read_identity(root, &path)?;
    if field(&text, "schema") != Some("2")
        || field(&text, "from_version") != Some(from)
        || field(&text, "to_version") != Some(to)
        || field(&text, "take_revision").and_then(|value| value.parse().ok()) != Some(revision)
        || field(&text, "zip_sha256") != Some(sha)
        || field(&text, "verdict") != Some("rejected")
        || field(&text, "attempt_epoch_millis")
            .and_then(|value| value.parse::<u128>().ok())
            .is_none()
        || !matches!(field(&text, "rejection_stage"), Some("reexec_exit" | "crash_recovery"))
    {
        return Err("Ablehnungsbeleg passt nicht zum vorbereiteten Notenentwurf".into());
    }
    Ok(true)
}

fn field<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let mut values = text
        .lines()
        .filter_map(|line| line.split_once('='))
        .filter_map(|(name, value)| (name == key).then_some(value));
    let value = values.next()?;
    values.next().is_none().then_some(value)
}

fn valid_sha(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn valid_version(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit() || byte == b'.')
}

fn exists_without_following(path: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if linked(&metadata) => {
            Err(format!("Verknüpfung am Belegpfad {}", path.display()))
        }
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

fn read_identity(root: &Path, relative: &Path) -> Result<String, String> {
    let mut location = root.to_path_buf();
    let mut parts = relative.components().peekable();
    while let Some(part) = parts.next() {
        let std::path::Component::Normal(part) = part else {
            return Err("Ungültiger Identitätspfad".into());
        };
        location.push(part);
        let metadata = fs::symlink_metadata(&location)
            .map_err(|error| format!("{}: {error}", location.display()))?;
        if linked(&metadata)
            || if parts.peek().is_some() {
                !metadata.is_dir()
            } else {
                !metadata.is_file() || metadata.len() > 8192
            }
        {
            return Err(format!(
                "Kein regulärer Identitätsbeleg unter {}",
                location.display()
            ));
        }
    }
    let mut text = String::new();
    File::open(&location)
        .and_then(|file| file.take(8193).read_to_string(&mut text))
        .map_err(|error| format!("{}: {error}", location.display()))?;
    if text.len() > 8192 {
        return Err("Identitätsbeleg ist zu groß".into());
    }
    Ok(text)
}

fn linked(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_type().is_symlink() || metadata.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::UNIX_EPOCH;

    const FROM: &str = "1.2.3";
    const TO: &str = "1.2.4";
    const PARENT: u32 = 17;
    const CHILD: u32 = 20;
    const PARENT_SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const CHILD_SHA: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    struct TakeFixture {
        root: PathBuf,
        transaction: PathBuf,
        attempt: TakeAttempt,
    }

    impl TakeFixture {
        fn new() -> Self {
            let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
            let root = std::env::temp_dir()
                .join(format!("etuschlopf-noten-predecessor-{}-{nonce}", std::process::id()));
            let target = root.join("target");
            let transaction = target.join(TRANSACTION_ROOT).join("transaction_1_2");
            let backup = transaction.join("backup/root_files");
            fs::create_dir_all(&backup).unwrap();
            let root = fs::canonicalize(root).unwrap();
            let transaction = fs::canonicalize(transaction).unwrap();
            fs::write(root.join("target").join(TAKE_PENDING), transaction.to_str().unwrap()).unwrap();
            fs::write(transaction.join("state.txt"), "reexec\n").unwrap();
            fs::write(
                transaction.join("candidate_metadata.txt"),
                format!(
                    "schema=2\nfrom_version={FROM}\nto_version={TO}\ntake_revision={CHILD}\nzip_sha256={CHILD_SHA}\n"
                ),
            ).unwrap();
            fs::write(
                backup.join("ZIP_KIND.txt"),
                format!("kind=EtuSchlopfTake\nversion={FROM}\nrevision=r{PARENT}\n"),
            ).unwrap();
            fs::write(
                root.join("ZIP_KIND.txt"),
                format!("kind=EtuSchlopfTake\nversion={TO}\nrevision=r{CHILD}\nparent_revision=r{PARENT}\n"),
            ).unwrap();
            Self {
                root,
                transaction,
                attempt: TakeAttempt { revision: CHILD, sha: CHILD_SHA.into(), from_version: FROM.into() },
            }
        }

        fn stage(&self, revision: u32, sha: &str, data: &[u8]) {
            let pair = notes_pair_evidence::VerifiedPair {
                source: notes_pair_evidence::SourceKind::RenderMusicXml,
                pdf: data.into(),
                score: data.into(),
            };
            notes_journal::stage_snapshot(&self.root, revision, sha, &[("Example".into(), pair)])
                .unwrap();
        }

        fn record_parent_acceptance(&self, sha: &str) {
            let directory = self.root.join("target").join(ACCEPTANCE_ROOT).join(format!("{FROM}__{FROM}"));
            fs::create_dir_all(&directory).unwrap();
            fs::write(
                directory.join(format!("accepted-r{PARENT:02}-{sha}.txt")),
                format!(
                    "schema=2\nfrom_version={FROM}\nto_version={FROM}\ntake_revision={PARENT}\naccepted_zip_sha256={sha}\nprior_rejections=0\naccepted_epoch_millis=1\n"
                ),
            ).unwrap();
        }

        fn promote(&self) -> Result<bool, String> {
            let staged = notes_journal::staged_identity(&self.root)?.expect("test predecessor");
            promote_accepted_predecessor(&self.root, TO, &self.attempt, staged)
        }
    }

    impl Drop for TakeFixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.root).unwrap();
        }
    }

    #[test]
    fn accepted_parent_is_promoted_and_remains_public_if_successor_is_rejected() {
        let fixture = TakeFixture::new();
        fixture.stage(PARENT, PARENT_SHA, b"parent pair");
        fixture.record_parent_acceptance(PARENT_SHA);
        assert!(fixture.promote().unwrap());
        assert!(notes_journal::staged_identity(&fixture.root).unwrap().is_none());
        assert_eq!(fs::read(fixture.root.join("Noten/Example.pdf")).unwrap(), b"parent pair");

        fixture.stage(CHILD, CHILD_SHA, b"child pair");
        assert!(!accepted(&fixture.root, TO, CHILD, CHILD_SHA).unwrap());
        assert_eq!(fs::read(fixture.root.join("Noten/Example.pdf")).unwrap(), b"parent pair");
        assert_eq!(notes_journal::staged_identity(&fixture.root).unwrap(), Some((CHILD, CHILD_SHA.into())));
    }

    #[test]
    fn a_rejected_draft_waits_for_the_next_successful_stage() {
        let fixture = TakeFixture::new();
        fixture.stage(PARENT, PARENT_SHA, b"parent pair");
        fixture.record_parent_acceptance(PARENT_SHA);
        assert!(fixture.promote().unwrap());
        // A short accepted Take may advance the source without staging new notes.
        let rejected_revision = PARENT - 1;
        let rejected_sha = "c".repeat(64);
        fixture.stage(rejected_revision, &rejected_sha, b"rejected pair");
        assert!(fixture.promote().is_err());
        let rejection = fixture.root.join("target")
            .join(ACCEPTANCE_ROOT)
            .join(format!("{FROM}__{TO}"))
            .join(&rejected_sha);
        fs::create_dir_all(&rejection).unwrap();
        fs::write(
            rejection.join("metadata.txt"),
            format!(
                "schema=2\nfrom_version={FROM}\nto_version={TO}\ntake_revision={rejected_revision}\nzip_sha256={rejected_sha}\nrejection_stage=crash_recovery\nverdict=rejected\nattempt_epoch_millis=1\n"
            ),
        ).unwrap();
        assert!(!fixture.promote().unwrap());
        assert_eq!(notes_journal::staged_identity(&fixture.root).unwrap(), Some((rejected_revision, rejected_sha)));
        assert_eq!(fs::read(fixture.root.join("Noten/Example.pdf")).unwrap(), b"parent pair");

        fixture.stage(CHILD, CHILD_SHA, b"child pair");
        assert_eq!(notes_journal::staged_identity(&fixture.root).unwrap(), Some((CHILD, CHILD_SHA.into())));
        assert_eq!(fs::read(fixture.root.join("Noten/Example.pdf")).unwrap(), b"parent pair");
    }

    #[test]
    fn unbound_parent_is_preserved_in_staging() {
        let fixture = TakeFixture::new();
        fixture.stage(PARENT, PARENT_SHA, b"parent pair");
        assert!(fixture.promote().is_err());
        assert!(!fixture.root.join("Noten").exists());
        assert_eq!(notes_journal::staged_identity(&fixture.root).unwrap(), Some((PARENT, PARENT_SHA.into())));
    }

    #[test]
    fn two_canonical_records_for_parent_revision_are_ambiguous() {
        let fixture = TakeFixture::new();
        fixture.stage(PARENT, PARENT_SHA, b"parent pair");
        fixture.record_parent_acceptance(PARENT_SHA);
        fixture.record_parent_acceptance(CHILD_SHA);
        assert!(fixture.promote().unwrap_err().contains("mehrdeutig"));
        assert!(!fixture.root.join("Noten").exists());
    }

    #[test]
    fn candidate_identity_cannot_replace_the_actual_transaction_backup() {
        let fixture = TakeFixture::new();
        fixture.stage(PARENT, PARENT_SHA, b"parent pair");
        fixture.record_parent_acceptance(PARENT_SHA);
        fs::write(
            fixture.transaction.join("backup/root_files/ZIP_KIND.txt"),
            format!("kind=EtuSchlopfTake\nversion={FROM}\nrevision=r{}\n", PARENT - 1),
        ).unwrap();
        assert!(fixture.promote().is_err());
        assert!(!fixture.root.join("Noten").exists());
    }

    #[test]
    fn pending_transaction_must_belong_to_running_candidate() {
        let fixture = TakeFixture::new();
        fixture.stage(PARENT, PARENT_SHA, b"parent pair");
        fixture.record_parent_acceptance(PARENT_SHA);
        let metadata = fixture.transaction.join("candidate_metadata.txt");
        let content = fs::read_to_string(&metadata).unwrap().replace(CHILD_SHA, PARENT_SHA);
        fs::write(metadata, content).unwrap();
        assert!(fixture.promote().unwrap_err().contains("laufenden Take"));
        assert!(!fixture.root.join("Noten").exists());
    }

    #[test]
    fn take_decision_requires_matching_unambiguous_canonical_record() {
        let root =
            std::env::temp_dir().join(format!("etuschlopf-notes-decision-{}", std::process::id()));
        let first = root
            .join("target")
            .join(ACCEPTANCE_ROOT)
            .join("0.10.1839__0.10.1839");
        fs::create_dir_all(&first).unwrap();
        let sha = "e".repeat(64);
        let version = "0.10.1839";
        let name = format!("accepted-r2079-{sha}.txt");
        let content = |from: &str| {
            format!(
                "schema=2\nfrom_version={from}\nto_version={version}\ntake_revision=2079\naccepted_zip_sha256={sha}\nprior_rejections=0\naccepted_epoch_millis=1\n"
            )
        };
        assert!(!accepted(&root, version, 2079, &sha).unwrap());
        fs::write(first.join(&name), content(version)).unwrap();
        assert!(accepted(&root, version, 2079, &sha).unwrap());
        assert!(!accepted(&root, version, 2079, &"f".repeat(64)).unwrap());
        assert!(!accepted(&root, version, 2080, &sha).unwrap());
        let second = first.with_file_name("0.10.1838__0.10.1839");
        fs::create_dir(&second).unwrap();
        fs::write(second.join(&name), content("0.10.1838")).unwrap();
        assert!(accepted(&root, version, 2079, &sha).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
