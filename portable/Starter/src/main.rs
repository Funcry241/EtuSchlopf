//! Distribution bootstrap: private runtime extraction and fresh per-run input copies.
//! Musical decoding and writing remain exclusively in the embedded accepted engine.
#![forbid(unsafe_code)]
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    time::{SystemTime, UNIX_EPOCH},
};

const BUNDLE: &[u8] = include_bytes!(env!("ETUSCHLOPF_BUNDLE_ZIP"));

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

struct Runtime(PathBuf);
impl Drop for Runtime {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn fresh_directory(parent: &Path, prefix: &str) -> Result<PathBuf> {
    fs::create_dir_all(parent)?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
    for attempt in 0..1000 {
        let p = parent.join(format!("{prefix}-{stamp}-{}-{attempt}", std::process::id()));
        match fs::create_dir(&p) {
            Ok(()) => return Ok(p),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        }
    }
    Err("Ein neuer Arbeitsordner konnte nicht angelegt werden.".into())
}

fn runtime() -> Result<Runtime> {
    let dir = Runtime(fresh_directory(&env::temp_dir(), "EtuSchlopf")?);
    let mut zip = zip::ZipArchive::new(io::Cursor::new(BUNDLE))?;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        let relative = entry.enclosed_name().ok_or("Ungueltiger Paketpfad")?;
        let path = dir.0.join(relative);
        if entry.is_dir() {
            fs::create_dir_all(path)?;
        } else {
            fs::create_dir_all(path.parent().ok_or("Paketordner fehlt")?)?;
            let mut output = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)?;
            io::copy(&mut entry, &mut output)?;
            #[cfg(unix)]
            if path.ends_with("etuschlopf_engine.exe") {
                use std::os::unix::fs::PermissionsExt;
                output.set_permissions(fs::Permissions::from_mode(0o700))?;
            }
        }
    }
    Ok(dir)
}

fn midi_input(input: &Path) -> Result<(PathBuf, Option<PathBuf>, String)> {
    let full = if input.is_absolute() {
        input.to_path_buf()
    } else {
        env::current_dir()?.join(input)
    };
    let parent = full.parent().ok_or("Eingabeordner fehlt")?;
    let stem = full
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("Dateiname fehlt")?
        .to_string();
    let explicit = full
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|s| s.eq_ignore_ascii_case("mid") || s.eq_ignore_ascii_case("midi"));
    if !explicit {
        return Err("Bitte eine MIDI-Datei mit der Endung .mid oder .midi waehlen.".into());
    }
    if !full.is_file() {
        return Err(format!("MIDI-Datei fehlt: {}", full.display()).into());
    }
    let mut wavs = Vec::new();
    for item in fs::read_dir(parent)? {
        let p = item?.path();
        if p.is_file()
            && p.file_stem()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.eq_ignore_ascii_case(&stem))
            && p.extension()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.eq_ignore_ascii_case("wav"))
        {
            wavs.push(p);
        }
    }
    if wavs.len() > 1 {
        return Err(format!(
            "Zu '{}' wurden mehrere gleichnamige WAV-Dateien gefunden. Bitte nur eine davon neben der MIDI-Datei lassen.",
            full.display()
        ).into());
    }
    Ok((full, wavs.pop(), stem))
}

fn revision() -> &'static str {
    include_str!("../../../ZIP_KIND.txt")
        .lines()
        .find_map(|s| s.strip_prefix("revision="))
        .expect("Revision im Quellpaket fehlt")
}

fn run(args: &[String]) -> Result<i32> {
    if args.len() == 1 && matches!(args[0].as_str(), "--help" | "-h") {
        println!(
            "EtuSchlopf {} fuer Windows · PDF-Druck ohne Zusatzprogramme\n\nZiehe deine .mid- oder .midi-Datei auf diese EXE.\nEine gleichnamige WAV-Datei daneben ist optional.\nOhne Argument fragt das Programm nach dem Dateipfad.\n\nEtuSchlopf.exe \"Mein Stueck.mid\" [--no-pdf]\n--no-pdf erzeugt die Notendateien ohne PDF.\n--version zeigt die Programmversion.\nJeder Lauf legt einen neuen Ordner unter EtuSchlopf-Ergebnisse an.", revision()
        );
        return Ok(0);
    }
    if args.len() == 1 && args[0] == "--version" {
        println!("EtuSchlopf {} · Windows x64 · eigener PDF-Druck", revision());
        let rt = runtime()?;
        return Ok(Command::new(rt.0.join("etuschlopf_engine.exe"))
            .current_dir(&rt.0)
            .arg(&args[0])
            .status()?
            .code()
            .unwrap_or(1));
    }
    if args.len() > 2 || (args.len() == 2 && args[1] != "--no-pdf") {
        return Err("Aufruf: EtuSchlopf.exe \"Mein Stueck.mid\" [--no-pdf]".into());
    }
    let input = if args.is_empty() {
        println!("EtuSchlopf - aus MIDI zu einer Klavierfassung");
        println!("Du kannst deine MIDI-Datei auch direkt auf diese EXE ziehen.");
        print!("Pfad zur MIDI-Datei: ");
        io::stdout().flush()?;
        let mut s = String::new();
        io::stdin().read_line(&mut s)?;
        s.trim().trim_matches('"').to_string()
    } else {
        args[0].clone()
    };
    let (midi, wav, stem) = midi_input(Path::new(&input))?;
    let output_root = midi
        .parent()
        .ok_or("Eingabeordner fehlt")?
        .join("EtuSchlopf-Ergebnisse");
    let output = fresh_directory(&output_root, "Lauf")?;
    let project = output.join(&stem);
    fs::copy(&midi, output.join(format!("{stem}.mid")))?;
    if let Some(wav) = wav {
        fs::copy(wav, output.join(format!("{stem}.wav")))?;
    }
    println!("Ergebnisse dieses Laufs: {}", output.display());
    println!("Deine Originaldateien und bisherige Ergebnisordner bleiben erhalten.");
    let rt = runtime()?;
    let mut child = Command::new(rt.0.join("etuschlopf_engine.exe"));
    child.current_dir(&rt.0).arg(&project);
    if args.get(1).is_some_and(|s| s == "--no-pdf") {
        child.arg("--no-pdf");
    }
    let status = child.status()?.code().unwrap_or(1);
    println!("\nErgebnisordner: {}", output.display());
    if status == 0 {
        check_outputs(&output, &stem, args.len() == 2)?;
    } else {
        eprintln!(
            "Der Lauf ist fehlgeschlagen. Die Meldung oben beschreibt die Ursache. Fruehere Ergebnisse bleiben erhalten."
        );
    }
    Ok(status)
}

fn check_outputs(dir: &Path, stem: &str, no_pdf: bool) -> Result<()> {
    use std::io::Read;
    let xml = dir.join(format!("{stem}.musicxml"));
    if fs::metadata(&xml)?.len() == 0 {
        return Err("Leere MusicXML-Datei.".into());
    }
    if !no_pdf {
        let pdf = dir.join(format!("{stem}.pdf"));
        let mut header = [0; 5];
        fs::File::open(&pdf)?.read_exact(&mut header)?;
        if &header != b"%PDF-" {
            return Err("Ungültige PDF-Datei.".into());
        }
        println!("PDF zum Lesen: {}", pdf.display());
    }
    println!("MusicXML zum Bearbeiten: {}", xml.display());
    Ok(())
}

fn main() -> ExitCode {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let interactive = args.is_empty();
    let code = match run(&args) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("EtuSchlopf: {e}");
            1
        }
    };
    if interactive {
        println!("Zum Schliessen Eingabetaste druecken.");
        let mut s = String::new();
        let _ = io::stdin().read_line(&mut s);
    }
    if code == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn workspaces_are_new_and_existing_results_are_preserved() {
        let root = Runtime(fresh_directory(&env::temp_dir(), "distribution-test").unwrap());
        let a = fresh_directory(&root.0, "Lauf").unwrap();
        fs::write(a.join("old.pdf"), b"old").unwrap();
        let b = fresh_directory(&root.0, "Lauf").unwrap();
        assert_ne!(a, b);
        assert_eq!(fs::read(a.join("old.pdf")).unwrap(), b"old");
    }
    #[test]
    fn long_midi_extension_resolves_real_wav_without_modifying_inputs() {
        let root = Runtime(fresh_directory(&env::temp_dir(), "distribution-test").unwrap());
        let midi = root.0.join("Example Ü.midi");
        let wav = root.0.join("Example Ü.WAV");
        fs::write(&midi, b"midi bytes").unwrap();
        fs::write(&wav, b"wav bytes").unwrap();
        let (resolved, matched_wav, stem) = midi_input(&midi).unwrap();
        assert_eq!(resolved, midi);
        assert_eq!(matched_wav.as_deref(), Some(wav.as_path()));
        assert_eq!(stem, "Example Ü");
        assert_eq!(fs::read(midi).unwrap(), b"midi bytes");
        assert_eq!(fs::read(wav).unwrap(), b"wav bytes");
    }
    #[test]
    fn midi_without_matching_wav_resolves_without_creating_output_workspaces() {
        let root = Runtime(fresh_directory(&env::temp_dir(), "distribution-test").unwrap());
        let midi = root.0.join("Example.mid");
        fs::write(&midi, b"source").unwrap();
        fs::write(root.0.join("Other.wav"), b"audio").unwrap();
        let (resolved, wav, stem) = midi_input(&midi).unwrap();
        assert_eq!(resolved, midi);
        assert_eq!(wav, None);
        assert_eq!(stem, "Example");
        assert!(!root.0.join("EtuSchlopf-Ergebnisse").exists());
        assert_eq!(fs::read(midi).unwrap(), b"source");
    }

    #[test]
    fn missing_or_broken_pdf_fails_unless_skipped() {
        let dir = Runtime(fresh_directory(&env::temp_dir(), "probe").unwrap());
        assert!(check_outputs(&dir.0, "Test", true).is_err());
        fs::write(dir.0.join("Test.musicxml"), b"<score-partwise/>").unwrap();
        assert!(check_outputs(&dir.0, "Test", true).is_ok());
        assert!(check_outputs(&dir.0, "Test", false).is_err());
        fs::write(dir.0.join("Test.pdf"), b"broken").unwrap();
        assert!(check_outputs(&dir.0, "Test", false).is_err());
    }
}
