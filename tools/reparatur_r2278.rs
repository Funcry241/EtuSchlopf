// Einmalige, explizite Migration nach dem Handeinbau r2277.
// Nur ausfuehren, wenn kein anderer Lauf aktiv ist.
#![allow(dead_code)]
mod sha256 {
    include!(concat!(env!("ETU_ROOT"), "/src/build_gate/sha256.rs"));
}
mod ledger {
    include!(concat!(
        env!("ETU_ROOT"),
        "/src/build_gate/multi_revision_evasion.rs"
    ));
}
use std::{
    collections::BTreeSet,
    error::Error,
    fs,
    path::{Path, PathBuf},
};
type R<T> = Result<T, Box<dyn Error>>;
const V: &str = "0.10.1839";
const OLD: &str = "4e62a54c903691801efcccb494cadb6305a536c75820eb3fdfb9307ca034d13e";
fn require(ok: bool, msg: &str) -> R<()> {
    if !ok {
        return Err(msg.into());
    }
    Ok(())
}
fn regular(p: &Path, dir: bool) -> R<()> {
    let m = fs::symlink_metadata(p)?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        require(m.file_attributes() & 0x400 == 0, "Verknuepfter Pfad")?;
    }
    require(
        if dir { m.is_dir() } else { m.is_file() },
        &format!("Unerwarteter Typ: {}", p.display()),
    )
}
fn read(p: &Path) -> R<String> {
    regular(p, false)?;
    Ok(fs::read_to_string(p)?)
}
fn absent(p: &Path) -> R<()> {
    match fs::symlink_metadata(p) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        _ => Err(format!("Pfad belegt oder nicht pruefbar: {}", p.display()).into()),
    }
}
fn same(a: &Path, b: &Path) -> R<()> {
    regular(a, false)?;
    regular(b, false)?;
    require(
        fs::read(a)? == fs::read(b)?,
        &format!("Abweichung zur Sicherung: {}", a.display()),
    )
}
fn entries(p: &Path) -> R<BTreeSet<std::ffi::OsString>> {
    regular(p, true)?;
    Ok(fs::read_dir(p)?
        .map(|e| e.map(|x| x.file_name()))
        .collect::<Result<_, _>>()?)
}
fn compare(a: &Path, b: &Path) -> R<()> {
    let list = entries(a)?;
    require(
        list == entries(b)?,
        &format!("Dateiliste weicht ab: {}", a.display()),
    )?;
    for f in list {
        let (x, y) = (a.join(&f), b.join(&f));
        if fs::symlink_metadata(&x)?.is_dir() {
            compare(&x, &y)?
        } else {
            same(&x, &y)?
        }
    }
    Ok(())
}
fn value<'a>(s: &'a str, k: &str) -> R<&'a str> {
    let mut vs = s
        .lines()
        .filter_map(|l| l.split_once('='))
        .filter(|(name, _)| *name == k)
        .map(|(_, v)| v);
    let v = vs.next().ok_or_else(|| format!("Beleg fehlt: {k}"))?;
    require(vs.next().is_none(), "Mehrdeutiger Beleg")?;
    Ok(v)
}
fn run() -> R<()> {
    let root = std::env::current_dir()?;
    let project = read(&root.join("ZIP_KIND.txt"))?;
    require(
        value(&project, "revision")? == "r2277"
            && value(&project, "version")? == V
            && value(&project, "parent_revision")? == "r2276",
        "Erwartet wird r2277 aus r2276",
    )?;
    let target = root.join("target");
    regular(&target, true)?;
    absent(&target.join("etuschlopf_public_artifact_transaction_pending.txt"))?;
    let marker = target.join("etuschlopf_take_transaction_pending.txt");
    let path = PathBuf::from(read(&marker)?.trim());
    let parent = target.join("etuschlopf_take_transactions");
    regular(&parent, true)?;
    regular(&path, true)?;
    require(
        path.canonicalize()?.parent() == Some(parent.canonicalize()?.as_path())
            && path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .starts_with("transaction_"),
        "Fremde Transaktion",
    )?;
    let state = path.join("state.txt");
    require(
        read(&state)?.trim() == "rolled_back",
        "Rollback nicht abgeschlossen",
    )?;
    let meta = read(&path.join("candidate_metadata.txt"))?;
    for (k, v) in [
        ("schema", "2"),
        ("from_version", V),
        ("to_version", V),
        ("take_revision", "2278"),
        ("zip_sha256", OLD),
    ] {
        require(value(&meta, k)? == v, "Andere Take-Transaktion")?;
    }
    let rejected = ledger::load_rejected_revisions(&root, V, V)?;
    require(
        rejected.iter().any(|r| {
            r.take_revision == Some(2278)
                && r.zip_sha256 == OLD
                && r.rejection_stage == ledger::REJECTION_STAGE_REEXEC_EXIT
        }),
        "Ablehnung fehlt oder andere Abbruchphase",
    )?;
    for rev in [2277, 2278] {
        require(
            ledger::load_accepted_zip_sha256(&root, V, V, rev)?.is_empty(),
            "Neuere Annahme vorhanden",
        )?;
    }
    let backup = path.join("backup");
    regular(&backup, true)?;
    for dir in ["src", "tests", "docs", "tools"] {
        compare(&root.join(dir), &backup.join(dir))?;
    }
    let files = backup.join("root_files");
    regular(&files, true)?;
    for f in [
        "Cargo.toml",
        "Cargo.lock",
        "README.md",
        "ZIP_KIND.txt",
        "run.cmd",
        "strict.cmd",
        "rust-toolchain.toml",
        "rustfmt.toml",
        "clippy.toml",
    ] {
        let (a, b) = (root.join(f), files.join(f));
        if b.try_exists()? {
            same(&a, &b)?
        } else {
            absent(&a)?
        }
    }
    let notes = target.join("etuschlopf_notes");
    regular(&notes, true)?;
    absent(&notes.join("pending.txt"))?;
    absent(&notes.join("old"))?;
    let lock = notes.join("publish.lock");
    regular(&lock, false)?;
    let mut op = fs::OpenOptions::new();
    op.read(true).write(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        op.share_mode(0);
    }
    let _lock = op.open(lock)?;
    let next = notes.join("next");
    let saved = notes.join("next.vor-r2278");
    let archived = path.join("pending.vor-r2278.txt");
    absent(&archived)?;
    let resume = !next.try_exists()?;
    let source = if resume {
        &saved
    } else {
        absent(&saved)?;
        &next
    };
    regular(source, true)?;
    let snapshot = read(&source.join(".etuschlopf-noten.txt"))?;
    let prior = ledger::read_unique_current_acceptance_record_exact(&root, V, 2276)?;
    require(
        value(&snapshot, "EtuschlopfNoten")? == "1"
            && value(&snapshot, "revision")? == "2276"
            && value(&snapshot, "take_sha256")? == prior.zip_sha256,
        "Zwischenstand nicht an die Annahme r2276 gebunden",
    )?;
    println!("Geprueft: Rollback r2277, Ablehnung r2278, vorbereitete Noten r2276.");
    if std::env::args().nth(1).as_deref() != Some("--anwenden") {
        return Ok(());
    }
    require(
        read(&state)?.trim() == "rolled_back" && Path::new(read(&marker)?.trim()) == path,
        "Transaktion wurde veraendert",
    )?;
    let zip = PathBuf::from(std::env::args_os().nth(2).ok_or("Paket fehlt")?);
    let hash = std::env::args().nth(3).ok_or("Pruefsumme fehlt")?;
    regular(&zip, false)?;
    require(
        ledger::sha256_file(&zip)? == hash && !rejected.iter().any(|r| r.zip_sha256 == hash),
        "Ersatzpaket ungueltig oder abgelehnt",
    )?;
    let dst = root.join("EtuSchlopf_v0_10_1839_r2278_PauseneinsaetzeReparatur_unbuilt_source.zip");
    if !dst.try_exists()? {
        let mut input = fs::File::open(&zip)?;
        let mut out = fs::File::create_new(&dst)?;
        std::io::copy(&mut input, &mut out)?;
        out.sync_all()?;
    }
    regular(&dst, false)?;
    require(
        ledger::sha256_file(&dst)? == hash,
        "Abweichendes Paket im Projekt",
    )?;
    if !resume {
        fs::rename(&next, &saved)?;
    }
    if let Err(e) = fs::rename(&marker, &archived) {
        if !resume {
            fs::rename(&saved, &next)?;
        }
        return Err(e.into());
    }
    println!("Gesichert: {} und {}", saved.display(), archived.display());
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("STOPP: {e}");
        std::process::exit(1)
    }
}
