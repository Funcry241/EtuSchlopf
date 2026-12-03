//! Accepted full-corpus projection, using fixed staging and recovery paths.

use super::{
    notes_pair_evidence::{SourceKind, VerifiedPair},
    sha256,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

const STATE_DIR: &str = "etuschlopf_notes";
const MANIFEST: &str = ".etuschlopf-noten.txt";
const MAX_RESULT_BYTES: usize = 256 * 1024 * 1024;
const MAX_MANIFEST_BYTES: usize = 128 * 1024;
type NotesResult<T> = Result<T, String>;

#[derive(Debug, Eq, PartialEq)]
struct Pair {
    project: String,
    source: SourceKind,
    pdf_hash: String,
    score_hash: String,
}

impl Pair {
    fn files(&self) -> [(String, &str); 2] {
        [
            (format!("{}.pdf", self.project), &self.pdf_hash),
            (
                format!("{}.{}", self.project, self.source.extension()),
                &self.score_hash,
            ),
        ]
    }
}

#[derive(Debug, Eq, PartialEq)]
struct Snapshot {
    revision: u32,
    take_sha: String,
    pairs: Vec<Pair>,
}

impl Snapshot {
    fn serialize(&self) -> String {
        use std::fmt::Write as _;
        let mut text = format!(
            "EtuschlopfNoten=1\nrevision={}\ntake_sha256={}\n",
            self.revision, self.take_sha
        );
        for pair in &self.pairs {
            writeln!(
                text,
                "pair={}\t{}\t{}\t{}",
                pair.project,
                pair.source.as_str(),
                pair.pdf_hash,
                pair.score_hash
            )
            .expect("writing to String cannot fail");
        }
        text
    }

    fn parse(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        if lines.next()? != "EtuschlopfNoten=1" {
            return None;
        }
        let revision = lines.next()?.strip_prefix("revision=")?.parse().ok()?;
        let take_sha = lines.next()?.strip_prefix("take_sha256=")?.to_owned();
        if revision == 0 || !valid_hash(&take_sha) {
            return None;
        }
        let pairs = lines
            .map(|line| {
                let fields = line.strip_prefix("pair=")?.split('\t').collect::<Vec<_>>();
                let [project, source, pdf_hash, score_hash] = fields.as_slice() else {
                    return None;
                };
                if !valid_project(project) || !valid_hash(pdf_hash) || !valid_hash(score_hash) {
                    return None;
                }
                let source = match *source {
                    "native_mscx" => SourceKind::NativeMscx,
                    "master_musicxml" => SourceKind::MasterMusicXml,
                    "render_musicxml" => SourceKind::RenderMusicXml,
                    _ => return None,
                };
                Some(Pair {
                    project: (*project).into(),
                    source,
                    pdf_hash: (*pdf_hash).into(),
                    score_hash: (*score_hash).into(),
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let snapshot = Self {
            revision,
            take_sha,
            pairs,
        };
        (snapshot.valid_footprint() && snapshot.serialize() == text).then_some(snapshot)
    }

    fn valid_footprint(&self) -> bool {
        if self.pairs.is_empty()
            || !self
                .pairs
                .windows(2)
                .all(|pair| pair[0].project < pair[1].project)
        {
            return false;
        }
        let mut names = BTreeSet::new();
        self.pairs
            .iter()
            .flat_map(Pair::files)
            .all(|(name, _)| names.insert(name.to_lowercase()))
    }

    fn files(&self) -> BTreeMap<String, &str> {
        self.pairs.iter().flat_map(Pair::files).collect()
    }

    fn identity(&self) -> (u32, String) {
        (self.revision, self.take_sha.clone())
    }
}

/// The unaccepted Take may write only the fixed technical staging slot.
pub(super) fn stage_snapshot(
    root: &Path,
    revision: u32,
    take_sha: &str,
    pairs: &[(String, VerifiedPair)],
) -> NotesResult<()> {
    if revision == 0 || !valid_hash(take_sha) {
        return Err("Ungültiger Take-Bezug für Noten".into());
    }
    let mut snapshot = Snapshot {
        revision,
        take_sha: take_sha.into(),
        pairs: Vec::new(),
    };
    for (project, pair) in pairs {
        if !valid_project(project)
            || pair.pdf.is_empty()
            || pair.score.is_empty()
            || pair.pdf.len() > MAX_RESULT_BYTES
            || pair.score.len() > MAX_RESULT_BYTES
        {
            return Err(format!("Ungültiges Notenpaar für {project:?}"));
        }
        snapshot.pairs.push(Pair {
            project: project.clone(),
            source: pair.source,
            pdf_hash: sha256::hex(&pair.pdf),
            score_hash: sha256::hex(&pair.score),
        });
    }
    snapshot
        .pairs
        .sort_unstable_by(|left, right| left.project.cmp(&right.project));
    if !snapshot.valid_footprint() || snapshot.serialize().len() > MAX_MANIFEST_BYTES {
        return Err("Notenpaare fehlen oder haben kollidierende Dateinamen".into());
    }
    let state = State::open(root, true)?.expect("staging creates technical workspace");
    if read_pending(&state)?.is_some() || checked_metadata(&state.old())?.is_some() {
        return Err("Eine bestätigte Notenübernahme wartet auf ihren Abschluss".into());
    }
    let next = state.next();
    if let Some(prior) = optional_snapshot(&next)? {
        if prior.identity() == snapshot.identity() && prior != snapshot {
            return Err(
                "Dieser Take ist bereits an einen anderen vollständigen Notensatz gebunden".into(),
            );
        }
        if prior != snapshot {
            state.remove_owned_folder(&next, &prior, false)?;
        }
    } else if directory_exists(&next)? && !directory_empty(&next)? {
        return Err("Vorbereiteter Ordner ohne Besitzbeleg bleibt erhalten".into());
    }
    ensure_directory(&next)?;
    let staging_marker = state.base.join("next-manifest.tmp");
    if directory_empty(&next)? && checked_metadata(&staging_marker)?.is_some() {
        let unfinished = read_text(&staging_marker, MAX_MANIFEST_BYTES)?;
        if Snapshot::parse(&unfinished).is_some_and(|prior| prior.identity() != snapshot.identity())
        {
            // An empty staging slot with only a prepared marker cannot have completed its Take.
            fs::remove_file(&staging_marker).map_err(|error| error.to_string())?;
        }
    }
    place_marker(
        &next.join(MANIFEST),
        &staging_marker,
        snapshot.serialize().as_bytes(),
        MAX_MANIFEST_BYTES,
    )?;
    for (project, pair) in pairs {
        write_once(
            &next.join(format!("{project}.pdf")),
            &pair.pdf,
            MAX_RESULT_BYTES,
        )?;
        write_once(
            &next.join(format!("{project}.{}", pair.source.extension())),
            &pair.score,
            MAX_RESULT_BYTES,
        )?;
    }
    verify_exact(&next, &snapshot)
}

/// Returns the exact candidate requiring a canonical Take acceptance check.
pub(super) fn staged_identity(root: &Path) -> NotesResult<Option<(u32, String)>> {
    let Some(state) = State::open(root, false)? else {
        return Ok(None);
    };
    if let Some(pending) = read_pending(&state)? {
        return Ok(Some(pending.next.identity()));
    }
    let next = state.next();
    Ok(optional_snapshot(&next)?.map(|snapshot| snapshot.identity()))
}

/// The caller checks exact canonical acceptance before every invocation, also
/// when resuming an interrupted switch.
pub(super) fn activate_snapshot(root: &Path, revision: u32, take_sha: &str) -> NotesResult<bool> {
    let Some(state) = State::open(root, false)? else {
        return Ok(false);
    };
    if let Some(pending) = read_pending(&state)? {
        require_identity(&pending.next, revision, take_sha)?;
        state.finish(&pending)?;
        return Ok(true);
    }
    let Some(next) = optional_snapshot(&state.next())? else {
        return Ok(false);
    };
    require_identity(&next, revision, take_sha)?;
    verify_exact(&state.next(), &next)?;
    let public = state.public();
    let old = optional_snapshot(&public)?;
    if let Some(old) = &old {
        verify_shape(&public, old, false)?;
        if *old == next {
            verify_exact(&public, old)?;
            state.remove_owned_folder(&state.next(), &next, false)?;
            return Ok(false);
        }
        if old.revision > next.revision
            || (old.revision == next.revision && old.take_sha != next.take_sha)
        {
            return Err("Ein neuerer oder abweichender Notenstand bleibt erhalten".into());
        }
    } else if directory_exists(&public)? {
        return Err("Vorhandener Notenordner ohne Besitzbeleg bleibt erhalten".into());
    }
    if checked_metadata(&state.old())?.is_some() {
        return Err("Ungebundener früherer Notenordner bleibt erhalten".into());
    }
    let pending = Pending { next, old };
    place_marker(
        &state.pending(),
        &state.base.join("pending.tmp"),
        pending.serialize().as_bytes(),
        MAX_MANIFEST_BYTES * 2 + 64,
    )?;
    state.finish(&pending)?;
    Ok(true)
}

fn require_identity(snapshot: &Snapshot, revision: u32, take_sha: &str) -> NotesResult<()> {
    if snapshot.revision != revision || snapshot.take_sha != take_sha {
        return Err(
            "Take-Annahme und vorbereiteter Notensatz gehören zu verschiedenen Takes".into(),
        );
    }
    Ok(())
}

struct Pending {
    next: Snapshot,
    old: Option<Snapshot>,
}

impl Pending {
    fn serialize(&self) -> String {
        let old = self
            .old
            .as_ref()
            .map(Snapshot::serialize)
            .unwrap_or_default();
        format!("{}\n{}{}", old.len(), old, self.next.serialize())
    }

    fn parse(text: &str) -> Option<Self> {
        let (old_length, body) = text.split_once('\n')?;
        let old_length = old_length.parse::<usize>().ok()?;
        let (old, next) = body.split_at_checked(old_length)?;
        let pending = Self {
            next: Snapshot::parse(next)?,
            old: if old.is_empty() {
                None
            } else {
                Some(Snapshot::parse(old)?)
            },
        };
        (pending.serialize() == text).then_some(pending)
    }
}

fn read_pending(state: &State) -> NotesResult<Option<Pending>> {
    let path = state.pending();
    if checked_metadata(&path)?.is_none() {
        return Ok(None);
    }
    let text = read_text(&path, MAX_MANIFEST_BYTES * 2 + 64)?;
    Pending::parse(&text)
        .map(Some)
        .ok_or_else(|| format!("Ungültige Notenübernahme: {}", path.display()))
}

struct State {
    root: PathBuf,
    base: PathBuf,
    _lock: File,
}

impl State {
    fn open(root: &Path, create: bool) -> NotesResult<Option<Self>> {
        require_directory(root)?;
        let root = root.canonicalize().map_err(|error| error.to_string())?;
        let target = root.join("target");
        let base = target.join(STATE_DIR);
        if create {
            ensure_directory(&target)?;
            ensure_directory(&base)?;
        } else if !directory_exists(&target)? || !directory_exists(&base)? {
            return Ok(None);
        }
        let lock_path = base.join("publish.lock");
        if checked_metadata(&lock_path)?.is_some_and(|metadata| !metadata.is_file()) {
            return Err("Notenlock ist keine reguläre Datei".into());
        }
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        // The Windows Take holds the lock by exclusive open, and the OS releases it on exit.
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.share_mode(0);
        }
        let lock = options
            .open(&lock_path)
            .map_err(|error| error.to_string())?;
        Ok(Some(Self {
            root,
            base,
            _lock: lock,
        }))
    }

    fn public(&self) -> PathBuf {
        self.root.join("Noten")
    }
    fn next(&self) -> PathBuf {
        self.base.join("next")
    }
    fn old(&self) -> PathBuf {
        self.base.join("old")
    }
    fn pending(&self) -> PathBuf {
        self.base.join("pending.txt")
    }

    fn finish(&self, pending: &Pending) -> NotesResult<()> {
        let public = self.public();
        let next = self.next();
        let old = self.old();
        if optional_snapshot(&public)?.as_ref() != Some(&pending.next) {
            let switch = (|| {
                verify_exact(&next, &pending.next)?;
                if let Some(previous) = &pending.old {
                    if directory_exists(&old)? {
                        if directory_exists(&public)? {
                            return Err(
                                "Ein fremder Notenordner verhindert die Wiederaufnahme".into()
                            );
                        }
                    } else {
                        self.back_up_edits(&public, previous)?;
                        rename_new(&public, &old)?;
                    }
                    self.back_up_edits(&old, previous)?;
                } else if directory_exists(&old)? || directory_exists(&public)? {
                    return Err("Ein vorhandener Ordner verhindert die erste Notenübernahme".into());
                }
                rename_new(&next, &public)
            })();
            if let Err(error) = switch {
                let restore = (|| {
                    if let Some(previous) = &pending.old
                        && checked_metadata(&public)?.is_none()
                        && directory_exists(&old)?
                    {
                        verify_shape(&old, previous, false)?;
                        rename_new(&old, &public)?;
                    }
                    Ok::<(), String>(())
                })();
                return match restore {
                    Ok(()) => Err(error),
                    Err(recovery) => Err(format!(
                        "{error}. Vorheriger Notenstand wartet auf Wiederherstellung: {recovery}"
                    )),
                };
            }
        }
        verify_exact(&public, &pending.next)?;
        if directory_exists(&next)? {
            self.remove_owned_folder(&next, &pending.next, false)?;
        }
        if directory_exists(&old)? {
            let previous = pending
                .old
                .as_ref()
                .ok_or("Früherer Notenordner hat keinen Besitzbeleg")?;
            self.remove_owned_folder(&old, previous, true)?;
        }
        fs::remove_file(self.pending()).map_err(|error| error.to_string())?;
        Ok(())
    }

    fn back_up_edits(&self, directory: &Path, snapshot: &Snapshot) -> NotesResult<()> {
        verify_shape(directory, snapshot, false)?;
        for (name, expected) in snapshot.files() {
            let bytes = read_regular(&directory.join(&name), MAX_RESULT_BYTES)?;
            if sha256::hex(&bytes) != expected {
                self.back_up(&name, &bytes)?;
            }
        }
        Ok(())
    }

    fn remove_owned_folder(
        &self,
        directory: &Path,
        snapshot: &Snapshot,
        save_edits: bool,
    ) -> NotesResult<()> {
        verify_shape(directory, snapshot, true)?;
        if !save_edits {
            for (name, expected) in snapshot.files() {
                let file = directory.join(name);
                if optional_hash(&file)?.is_some_and(|actual| actual != expected) {
                    return Err(format!(
                        "Veränderte Datei im technischen Notenordner bleibt erhalten: {}",
                        file.display()
                    ));
                }
            }
        }
        for (name, expected) in snapshot.files() {
            let file = directory.join(&name);
            if checked_metadata(&file)?.is_none() {
                continue;
            }
            let bytes = read_regular(&file, MAX_RESULT_BYTES)?;
            if sha256::hex(&bytes) != expected {
                if !save_edits {
                    return Err(format!(
                        "Veränderte Datei im technischen Notenordner bleibt erhalten: {}",
                        file.display()
                    ));
                }
                self.back_up(&name, &bytes)?;
            }
            if read_regular(&file, MAX_RESULT_BYTES)? != bytes {
                return Err(format!(
                    "Datei hat sich während der Übernahme verändert: {}",
                    file.display()
                ));
            }
            fs::remove_file(&file).map_err(|error| format!("{}: {error}", file.display()))?;
        }
        let receipt = directory.join(MANIFEST);
        if checked_metadata(&receipt)?.is_some() {
            fs::remove_file(&receipt).map_err(|error| error.to_string())?;
        }
        fs::remove_dir(directory).map_err(|error| format!("{}: {error}", directory.display()))
    }

    fn back_up(&self, name: &str, bytes: &[u8]) -> NotesResult<()> {
        let archive = self.root.join("Altstände");
        ensure_directory(&archive)?;
        let destination = archive.join(name);
        let ledger_path = self.base.join("backups.txt");
        let intent_path = self.base.join("backup-pending.txt");
        let mut ledger = read_backups(&ledger_path)?;
        let desired = sha256::hex(bytes);
        let actual = optional_hash(&destination)?;
        let recorded = ledger.get(name).map(String::as_str);
        if actual.as_deref() == Some(desired.as_str()) && recorded == Some(desired.as_str()) {
            if checked_metadata(&intent_path)?.is_some() {
                let (_, pending_name, pending_hash) = read_backup_intent(&intent_path)?;
                if pending_name == name && pending_hash == desired {
                    fs::remove_file(&intent_path).map_err(|error| error.to_string())?;
                }
            }
            return Ok(());
        }
        let prior_hash = if checked_metadata(&intent_path)?.is_some() {
            let (prior, pending_name, pending_hash) = read_backup_intent(&intent_path)?;
            if pending_name != name || pending_hash != desired {
                return Err("Ein anderer bearbeiteter Altstand wartet auf seine Sicherung".into());
            }
            prior
        } else {
            if actual.is_some() && actual.as_deref() != recorded {
                return Err(format!(
                    "Unbelegter oder veränderter Altstand bleibt erhalten: {}",
                    destination.display()
                ));
            }
            let prior = actual.clone();
            let intent = format!("{}\t{name}\t{desired}\n", prior.as_deref().unwrap_or("-"));
            place_marker(
                &intent_path,
                &self.base.join("backup-intent.tmp"),
                intent.as_bytes(),
                MAX_MANIFEST_BYTES,
            )?;
            prior
        };
        if actual.as_deref() != Some(desired.as_str()) {
            if actual != prior_hash {
                return Err(format!(
                    "Altstand hat sich während der Sicherung verändert: {}",
                    destination.display()
                ));
            }
            let temp = self.base.join("backup.tmp");
            write_temp(&temp, bytes, MAX_RESULT_BYTES)?;
            if optional_hash(&destination)? != prior_hash {
                return Err(format!("Kollision beim Sichern: {}", destination.display()));
            }
            fs::rename(&temp, &destination)
                .map_err(|error| format!("{}: {error}", destination.display()))?;
        }
        if optional_hash(&destination)?.as_deref() != Some(desired.as_str()) {
            return Err(format!(
                "Altstand stimmt nicht mit Sicherung überein: {}",
                destination.display()
            ));
        }
        ledger.insert(name.to_owned(), desired);
        let content = ledger
            .iter()
            .map(|(name, hash)| format!("{name}\t{hash}\n"))
            .collect::<String>();
        let ledger_temp = self.base.join("backups.tmp");
        write_temp(&ledger_temp, content.as_bytes(), MAX_MANIFEST_BYTES)?;
        fs::rename(&ledger_temp, &ledger_path).map_err(|error| error.to_string())?;
        fs::remove_file(&intent_path).map_err(|error| error.to_string())
    }
}

fn read_backups(path: &Path) -> NotesResult<BTreeMap<String, String>> {
    let mut ledger = BTreeMap::new();
    if checked_metadata(path)?.is_some() {
        for line in read_text(path, MAX_MANIFEST_BYTES)?.lines() {
            let (name, hash) = line.split_once('\t').ok_or("Ungültiger Sicherungsbeleg")?;
            if !valid_note_filename(name)
                || !valid_hash(hash)
                || ledger.insert(name.into(), hash.into()).is_some()
            {
                return Err("Ungültiger Sicherungsbeleg".into());
            }
        }
    }
    Ok(ledger)
}

fn read_backup_intent(path: &Path) -> NotesResult<(Option<String>, String, String)> {
    let text = read_text(path, MAX_MANIFEST_BYTES)?;
    let fields = text
        .strip_suffix('\n')
        .ok_or("Ungültiger Sicherungsvorlauf")?
        .split('\t')
        .collect::<Vec<_>>();
    let [prior, name, desired] = fields.as_slice() else {
        return Err("Ungültiger Sicherungsvorlauf".into());
    };
    if !(valid_hash(prior) || *prior == "-") || !valid_note_filename(name) || !valid_hash(desired) {
        return Err("Ungültiger Sicherungsvorlauf".into());
    }
    Ok((
        (*prior != "-").then(|| (*prior).to_owned()),
        (*name).into(),
        (*desired).into(),
    ))
}

fn verify_shape(directory: &Path, snapshot: &Snapshot, allow_missing: bool) -> NotesResult<()> {
    require_directory(directory)?;
    let files = snapshot.files();
    let mut found = 0;
    for entry in fs::read_dir(directory).map_err(|error| error.to_string())? {
        let path = entry.map_err(|error| error.to_string())?.path();
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        if !(name == MANIFEST || files.contains_key(name))
            || !checked_metadata(&path)?.is_some_and(|metadata| metadata.is_file())
        {
            return Err(format!(
                "Fremder Eintrag im Notenordner bleibt erhalten: {}",
                path.display()
            ));
        }
        found += 1;
    }
    let receipt = directory.join(MANIFEST);
    if checked_metadata(&receipt)?.is_some() {
        if read_text(&receipt, MAX_MANIFEST_BYTES)? != snapshot.serialize() {
            return Err(format!(
                "Notenordner gehört zu einem anderen Take: {}",
                directory.display()
            ));
        }
    } else if found != 0 {
        return Err(format!(
            "Notenordner ohne Besitzbeleg bleibt erhalten: {}",
            directory.display()
        ));
    }
    if !allow_missing && found != files.len() + 1 {
        return Err(format!(
            "Notenordner ist unvollständig: {}",
            directory.display()
        ));
    }
    Ok(())
}

fn verify_exact(directory: &Path, snapshot: &Snapshot) -> NotesResult<()> {
    verify_shape(directory, snapshot, false)?;
    for (name, hash) in snapshot.files() {
        let path = directory.join(name);
        if optional_hash(&path)?.as_deref() != Some(hash) {
            return Err(format!(
                "Prüfsumme des Notenpaars stimmt nicht: {}",
                path.display()
            ));
        }
    }
    Ok(())
}

fn optional_snapshot(directory: &Path) -> NotesResult<Option<Snapshot>> {
    let path = directory.join(MANIFEST);
    if !directory_exists(directory)? || checked_metadata(&path)?.is_none() {
        return Ok(None);
    }
    let text = read_text(&path, MAX_MANIFEST_BYTES)?;
    Snapshot::parse(&text)
        .map(Some)
        .ok_or_else(|| format!("Ungültiger Notenbeleg: {}", path.display()))
}

fn valid_note_filename(name: &str) -> bool {
    [".pdf", ".mscx", ".musicxml"]
        .iter()
        .any(|extension| name.strip_suffix(extension).is_some_and(valid_project))
}

fn valid_project(project: &str) -> bool {
    if project.is_empty()
        || project.trim() != project
        || project.ends_with('.')
        || project.chars().count() > 180
        || project
            .chars()
            .any(|character| character.is_control() || "\\/:*?\"<>|".contains(character))
    {
        return false;
    }
    let first = project
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    !matches!(
        first.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) && !["COM", "LPT"].into_iter().any(|prefix| {
        first.strip_prefix(prefix).is_some_and(|suffix| {
            matches!(
                suffix,
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
    })
}

fn valid_hash(hash: &str) -> bool {
    hash.len() == 64
        && hash
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn checked_metadata(path: &Path) -> NotesResult<Option<Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if linked(&metadata) => Err(format!(
            "Verknüpfung bleibt unangetastet: {}",
            path.display()
        )),
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

fn linked(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return true;
        }
    }
    metadata.file_type().is_symlink()
}

fn directory_exists(path: &Path) -> NotesResult<bool> {
    match checked_metadata(path)? {
        Some(metadata) if metadata.is_dir() => Ok(true),
        Some(_) => Err(format!("Kein reguläres Verzeichnis: {}", path.display())),
        None => Ok(false),
    }
}

fn require_directory(path: &Path) -> NotesResult<()> {
    if !directory_exists(path)? {
        return Err(format!("Verzeichnis fehlt: {}", path.display()));
    }
    Ok(())
}

fn ensure_directory(path: &Path) -> NotesResult<()> {
    match fs::create_dir(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => require_directory(path),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

fn directory_empty(path: &Path) -> NotesResult<bool> {
    Ok(fs::read_dir(path)
        .map_err(|error| error.to_string())?
        .next()
        .is_none())
}

fn rename_new(from: &Path, to: &Path) -> NotesResult<()> {
    if checked_metadata(to)?.is_some() {
        return Err(format!(
            "Bestehendes Ziel bleibt erhalten: {}",
            to.display()
        ));
    }
    fs::rename(from, to).map_err(|error| format!("{} -> {}: {error}", from.display(), to.display()))
}

fn read_regular(path: &Path, limit: usize) -> NotesResult<Vec<u8>> {
    let metadata =
        checked_metadata(path)?.ok_or_else(|| format!("Datei fehlt: {}", path.display()))?;
    if !metadata.is_file() || metadata.len() > limit as u64 {
        return Err(format!(
            "Keine reguläre Datei in zulässiger Größe: {}",
            path.display()
        ));
    }
    let file = File::open(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() > limit {
        return Err(format!(
            "Datei überschreitet die zulässige Größe: {}",
            path.display()
        ));
    }
    Ok(bytes)
}

fn read_text(path: &Path, limit: usize) -> NotesResult<String> {
    String::from_utf8(read_regular(path, limit)?).map_err(|error| error.to_string())
}

fn optional_hash(path: &Path) -> NotesResult<Option<String>> {
    if checked_metadata(path)?.is_none() {
        return Ok(None);
    }
    Ok(Some(sha256::hex(&read_regular(path, MAX_RESULT_BYTES)?)))
}

fn place_marker(path: &Path, temp: &Path, bytes: &[u8], limit: usize) -> NotesResult<()> {
    if checked_metadata(path)?.is_some() {
        return write_once(path, bytes, limit);
    }
    write_temp(temp, bytes, limit)?;
    rename_new(temp, path)
}

fn write_temp(path: &Path, bytes: &[u8], limit: usize) -> NotesResult<()> {
    if bytes.len() <= limit && checked_metadata(path)?.is_some() {
        let prefix = read_regular(path, limit)?;
        if prefix.len() < bytes.len() && bytes.starts_with(&prefix) {
            let mut file = OpenOptions::new()
                .append(true)
                .open(path)
                .map_err(|error| format!("{}: {error}", path.display()))?;
            file.write_all(&bytes[prefix.len()..])
                .and_then(|()| file.sync_all())
                .map_err(|error| format!("{}: {error}", path.display()))?;
        }
    }
    write_once(path, bytes, limit)
}

fn write_once(path: &Path, bytes: &[u8], limit: usize) -> NotesResult<()> {
    if bytes.len() > limit {
        return Err(format!("Schreibgrenze überschritten: {}", path.display()));
    }
    if checked_metadata(path)?.is_some() {
        return if read_regular(path, limit)? == bytes {
            Ok(())
        } else {
            Err(format!(
                "Abweichender Inhalt bleibt erhalten: {}",
                path.display()
            ))
        };
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|error| format!("{}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    const FIRST: &str = "0000000000000000000000000000000000000000000000000000000000000001";
    const SECOND: &str = "0000000000000000000000000000000000000000000000000000000000000002";
    const THIRD: &str = "0000000000000000000000000000000000000000000000000000000000000003";
    const FOURTH: &str = "0000000000000000000000000000000000000000000000000000000000000004";

    struct Root(PathBuf);

    impl Root {
        fn new() -> Self {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let root = std::env::temp_dir()
                .join(format!("etuschlopf-noten-{}-{nonce}", std::process::id()));
            fs::create_dir(&root).unwrap();
            Self(root)
        }

        fn stage(&self, revision: u32, take_sha: &str, source: SourceKind) {
            let pairs = [
                (
                    "Étude 1".into(),
                    VerifiedPair {
                        source,
                        pdf: b"pdf first".to_vec(),
                        score: b"score first".to_vec(),
                    },
                ),
                (
                    "Étude 2".into(),
                    VerifiedPair {
                        source: SourceKind::RenderMusicXml,
                        pdf: b"pdf second".to_vec(),
                        score: b"score second".to_vec(),
                    },
                ),
            ];
            stage_snapshot(&self.0, revision, take_sha, &pairs).unwrap();
        }

        fn activate(&self, revision: u32, take_sha: &str) -> bool {
            activate_snapshot(&self.0, revision, take_sha).unwrap()
        }
    }

    impl Drop for Root {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn complete_snapshot_is_staged_but_only_accepted_identity_can_activate() {
        let root = Root::new();
        root.stage(2079, FIRST, SourceKind::NativeMscx);
        assert_eq!(
            staged_identity(&root.0).unwrap(),
            Some((2079, FIRST.into()))
        );
        assert!(!root.0.join("Noten").exists());
        assert!(activate_snapshot(&root.0, 2079, SECOND).is_err());
        assert!(!root.0.join("Noten").exists());
        root.stage(2080, SECOND, SourceKind::MasterMusicXml);
        assert!(root.activate(2080, SECOND));
        assert!(!root.activate(2080, SECOND));
        assert_eq!(staged_identity(&root.0).unwrap(), None);
        assert_eq!(
            fs::read(root.0.join("Noten/Étude 1.musicxml")).unwrap(),
            b"score first"
        );
        assert_eq!(
            fs::read(root.0.join("Noten/Étude 2.pdf")).unwrap(),
            b"pdf second"
        );
        assert!(!root.0.join("Altstände").exists());
    }

    #[test]
    fn new_take_replaces_partial_staging_but_never_activates_it() {
        let root = Root::new();
        root.stage(2079, FIRST, SourceKind::NativeMscx);
        let missing = root.0.join("target/etuschlopf_notes/next/Étude 1.mscx");
        fs::remove_file(missing).unwrap();
        assert_eq!(
            staged_identity(&root.0).unwrap(),
            Some((2079, FIRST.into()))
        );
        assert!(activate_snapshot(&root.0, 2079, FIRST).is_err());
        assert!(!root.0.join("Noten").exists());
        root.stage(2080, SECOND, SourceKind::MasterMusicXml);
        assert!(root.activate(2080, SECOND));
        assert_eq!(
            fs::read(root.0.join("Noten/Étude 1.musicxml")).unwrap(),
            b"score first"
        );
    }

    #[test]
    fn empty_technical_marker_from_an_interrupted_stage_can_be_reused() {
        let root = Root::new();
        {
            let state = State::open(&root.0, true).unwrap().unwrap();
            fs::create_dir(state.next()).unwrap();
            File::create(state.base.join("next-manifest.tmp")).unwrap();
        }
        assert_eq!(staged_identity(&root.0).unwrap(), None);
        root.stage(2079, FIRST, SourceKind::NativeMscx);
        assert!(root.activate(2079, FIRST));
    }

    #[test]
    fn full_swap_replaces_old_extension_and_does_not_accumulate_backups() {
        let root = Root::new();
        root.stage(2079, FIRST, SourceKind::NativeMscx);
        root.activate(2079, FIRST);
        let public = root.0.join("Noten");
        let edit = public.join("Étude 2.musicxml");
        fs::write(&edit, b"edit one").unwrap();
        root.stage(2080, SECOND, SourceKind::MasterMusicXml);
        root.activate(2080, SECOND);
        let archive = root.0.join("Altstände");
        let backup = archive.join("Étude 2.musicxml");
        assert_eq!(fs::read(&backup).unwrap(), b"edit one");
        assert!(!public.join("Étude 1.mscx").exists());
        assert!(public.join("Étude 1.musicxml").is_file());
        fs::write(&edit, b"edit two").unwrap();
        root.stage(2081, THIRD, SourceKind::MasterMusicXml);
        root.activate(2081, THIRD);
        assert_eq!(fs::read(&backup).unwrap(), b"edit two");
        root.stage(2082, FOURTH, SourceKind::MasterMusicXml);
        root.activate(2082, FOURTH);
        assert_eq!(fs::read(&backup).unwrap(), b"edit two");
        assert_eq!(fs::read_dir(archive).unwrap().count(), 1);
        assert_eq!(fs::read_dir(public).unwrap().count(), 5);
    }

    #[test]
    fn unowned_public_folder_or_extra_file_stops_the_swap() {
        let root = Root::new();
        root.stage(2079, FIRST, SourceKind::RenderMusicXml);
        let public = root.0.join("Noten");
        fs::create_dir(&public).unwrap();
        let foreign = public.join("Eigene Noten.txt");
        fs::write(&foreign, b"keep me").unwrap();
        assert!(activate_snapshot(&root.0, 2079, FIRST).is_err());
        assert_eq!(fs::read(&foreign).unwrap(), b"keep me");
        fs::remove_dir_all(&public).unwrap();
        root.activate(2079, FIRST);
        fs::write(&foreign, b"keep me").unwrap();
        root.stage(2080, SECOND, SourceKind::MasterMusicXml);
        assert!(activate_snapshot(&root.0, 2080, SECOND).is_err());
        assert_eq!(fs::read(&foreign).unwrap(), b"keep me");
        assert_eq!(
            optional_snapshot(&public).unwrap().unwrap().identity(),
            (2079, FIRST.into())
        );
    }

    #[test]
    fn foreign_archive_collision_preserves_both_files() {
        let root = Root::new();
        root.stage(2079, FIRST, SourceKind::NativeMscx);
        root.activate(2079, FIRST);
        let edit = root.0.join("Noten/Étude 1.mscx");
        fs::write(&edit, b"new edits").unwrap();
        fs::create_dir(root.0.join("Altstände")).unwrap();
        let archive = root.0.join("Altstände/Étude 1.mscx");
        fs::write(&archive, b"foreign original").unwrap();
        root.stage(2080, SECOND, SourceKind::NativeMscx);
        assert!(activate_snapshot(&root.0, 2080, SECOND).is_err());
        assert_eq!(fs::read(&edit).unwrap(), b"new edits");
        assert_eq!(fs::read(&archive).unwrap(), b"foreign original");
    }

    #[test]
    fn recovery_resumes_between_directory_moves_and_after_install() {
        for already_installed in [false, true] {
            let root = Root::new();
            root.stage(2079, FIRST, SourceKind::NativeMscx);
            root.activate(2079, FIRST);
            fs::write(root.0.join("Noten/Étude 1.mscx"), b"new edits").unwrap();
            root.stage(2080, SECOND, SourceKind::MasterMusicXml);
            {
                let state = State::open(&root.0, false).unwrap().unwrap();
                let pending = Pending {
                    next: optional_snapshot(&state.next()).unwrap().unwrap(),
                    old: optional_snapshot(&state.public()).unwrap(),
                };
                write_once(
                    &state.pending(),
                    pending.serialize().as_bytes(),
                    MAX_MANIFEST_BYTES,
                )
                .unwrap();
                rename_new(&state.public(), &state.old()).unwrap();
                if already_installed {
                    rename_new(&state.next(), &state.public()).unwrap();
                }
            }
            assert_eq!(
                staged_identity(&root.0).unwrap(),
                Some((2080, SECOND.into()))
            );
            assert!(root.activate(2080, SECOND));
            assert_eq!(
                fs::read(root.0.join("Noten/Étude 1.musicxml")).unwrap(),
                b"score first"
            );
            assert_eq!(
                fs::read(root.0.join("Altstände/Étude 1.mscx")).unwrap(),
                b"new edits"
            );
            assert_eq!(staged_identity(&root.0).unwrap(), None);
        }
    }

    #[test]
    fn restores_previous_visible_snapshot_if_activation_cannot_continue() {
        let root = Root::new();
        root.stage(2079, FIRST, SourceKind::NativeMscx);
        root.activate(2079, FIRST);
        root.stage(2080, SECOND, SourceKind::MasterMusicXml);
        let staged_score;
        {
            let state = State::open(&root.0, false).unwrap().unwrap();
            let pending = Pending {
                next: optional_snapshot(&state.next()).unwrap().unwrap(),
                old: optional_snapshot(&state.public()).unwrap(),
            };
            write_once(
                &state.pending(),
                pending.serialize().as_bytes(),
                MAX_MANIFEST_BYTES,
            )
            .unwrap();
            rename_new(&state.public(), &state.old()).unwrap();
            staged_score = state.next().join("Étude 1.musicxml");
            fs::remove_file(&staged_score).unwrap();
        }
        assert!(activate_snapshot(&root.0, 2080, SECOND).is_err());
        assert_eq!(
            fs::read(root.0.join("Noten/Étude 1.mscx")).unwrap(),
            b"score first"
        );
        assert_eq!(
            staged_identity(&root.0).unwrap(),
            Some((2080, SECOND.into()))
        );
        fs::write(staged_score, b"score first").unwrap();
        assert!(root.activate(2080, SECOND));
        assert!(root.0.join("Noten/Étude 1.musicxml").is_file());
    }

    #[cfg(unix)]
    #[test]
    fn a_link_at_the_publication_boundary_is_rejected() {
        let root = Root::new();
        let foreign = Root::new();
        root.stage(2079, FIRST, SourceKind::NativeMscx);
        std::os::unix::fs::symlink(&foreign.0, root.0.join("Noten")).unwrap();
        assert!(activate_snapshot(&root.0, 2079, FIRST).is_err());
        assert_eq!(fs::read_dir(&foreign.0).unwrap().count(), 0);
    }
}
