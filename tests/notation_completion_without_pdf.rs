//! Exercise the real MIDI entry and serialized Render result with no PDF request.
//! All intervals are generated here. The two repeated phrases are independent.
use roxmltree::{Document, Node};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

struct Sandbox(PathBuf);
impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn midi(boundary: &[(u16, u8, u16)]) -> Vec<u8> {
    let mut events = Vec::new();
    let phrase = [
        (0, 55, 96),
        (96, 58, 96),
        (192, 60, 96),
        (288, 64, 72),
        (480, 64, 96),
        (576, 60, 96),
        (672, 55, 96),
    ];
    for origin in [0, 768] {
        for &(start, pitch, duration) in phrase.iter().chain(boundary) {
            events.push((origin + start, [0x90, pitch, 80]));
            events.push((origin + start + duration, [0x80, pitch, 0]));
        }
    }
    // End the phrase with a separate closing note after the second copy.
    events.push((1536, [0x90, 69, 80]));
    events.push((1632, [0x80, 69, 0]));
    events.sort_unstable(); // Note-off before a simultaneous reattack.
    let mut track = vec![
        0, 0xff, 0x58, 4, 4, 2, 24, 8, 0, 0xff, 0x51, 3, 7, 0xa1, 0x20,
    ];
    let mut previous = 0;
    for (time, event) in events {
        let delta = time - previous;
        if delta > 127 {
            track.push(0x80 | u8::try_from(delta >> 7).unwrap());
        }
        track.push(u8::try_from(delta & 127).unwrap());
        track.extend(event);
        previous = time;
    }
    track.extend([0, 0xff, 0x2f, 0]);
    let mut file = b"MThd\0\0\0\x06\0\0\0\x01\0\x60MTrk".to_vec();
    file.extend(u32::try_from(track.len()).unwrap().to_be_bytes());
    file.extend(track);
    file
}

fn score(boundary: &[(u16, u8, u16)]) -> String {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "etu-notation-{}-{}-{}",
        NEXT.fetch_add(1, Ordering::Relaxed),
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let _sandbox = Sandbox(dir.clone());
    let schema = "docs/normative_sources/musicxml/4.0/schema";
    fs::create_dir_all(dir.join(schema)).unwrap();
    for file in ["musicxml.xsd", "xlink.xsd", "xml.xsd"] {
        let path = PathBuf::from(schema).join(file);
        fs::copy(&path, dir.join(&path)).unwrap();
    }
    fs::write(dir.join("synthetic_phrase.mid"), midi(boundary)).unwrap();
    let output = "target/etuschlopf_outputs/synthetic_phrase.result.txt";
    fs::create_dir_all(dir.join("target/etuschlopf_outputs")).unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_etuschlopf"))
        .current_dir(&dir)
        .env("ETUSCHLOPF_PERFORMANCE_TRACE", "1")
        .env("ETUSCHLOPF_PDF_RENDERER", dir.join("absent"))
        .args([
            "synthetic_phrase",
            "--no-pdf",
            "--jobs",
            "1",
            "--out",
            output,
        ])
        .output()
        .unwrap();
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(run.status.success(), "{log}");
    assert!(!log.contains("RendererProcessInput:"));
    assert!(!dir.join("synthetic_phrase.pdf").exists());
    fs::read_to_string(dir.join("synthetic_phrase.render.musicxml")).unwrap()
}

fn child<'a>(node: Node<'a, '_>, tag: &str) -> Option<&'a str> {
    node.children().find(|c| c.has_tag_name(tag))?.text()
}

fn check_course(xml: &str, expected: [(i32, i32, Option<&str>); 2]) {
    let document = Document::parse(xml).unwrap();
    let mut trace = Vec::new();
    let mut voices = Vec::new();
    let mut divisions = 0;
    for (index, measure) in document
        .descendants()
        .filter(|n| n.has_tag_name("measure"))
        .enumerate()
    {
        let mut cursor = 0;
        let mut onset = 0;
        for node in measure.children().filter(Node::is_element) {
            if let Some(value) = child(node, "divisions") {
                divisions = value.parse::<i32>().unwrap();
            }
            let Some(duration) = child(node, "duration") else {
                continue;
            };
            let length = duration.parse::<i32>().unwrap();
            match node.tag_name().name() {
                "backup" => cursor -= length,
                "forward" => cursor += length,
                "note" => {
                    if !node.children().any(|c| c.has_tag_name("chord")) {
                        onset = cursor;
                        cursor += length;
                    }
                    let Some(pitch) = node.children().find(|c| c.has_tag_name("pitch")) else {
                        continue;
                    };
                    if child(pitch, "step") != Some("G") || child(pitch, "octave") != Some("4") {
                        continue;
                    }
                    assert_eq!(child(pitch, "alter").unwrap_or("0"), "0");
                    assert_ne!(node.attribute("print-object"), Some("no"));
                    let ties = |name| {
                        node.descendants()
                            .filter(|n| n.has_tag_name(name))
                            .map(|n| n.attribute("type").unwrap())
                            .collect::<Vec<_>>()
                    };
                    let sound = ties("tie");
                    assert_eq!(sound, ties("tied"));
                    assert!(sound.len() <= 1);
                    assert_eq!(divisions, 96);
                    trace.push((
                        i32::try_from(index).unwrap() * 4 * divisions + onset,
                        length,
                        sound.first().copied(),
                    ));
                    voices.push((child(node, "voice").unwrap(), child(node, "staff").unwrap()));
                }
                _ => {}
            }
        }
    }
    assert_eq!(trace.len(), 4);
    for (copy, actual) in trace.chunks_exact(2).enumerate() {
        assert_eq!(
            actual,
            expected.map(|(at, d, tie)| (at + i32::try_from(copy).unwrap() * 768, d, tie))
        );
        if expected[0].2.is_some() {
            assert_eq!(voices[copy * 2], voices[copy * 2 + 1]);
        }
    }
}

#[test]
fn repeated_crossings_preserve_each_original_duration_without_printing() {
    check_course(
        &score(&[(360, 67, 48)]),
        [(360, 24, Some("start")), (384, 24, Some("stop"))],
    );
}

#[test]
fn a_new_attack_or_a_gap_never_becomes_a_tie_without_printing() {
    for delay in [0, 24] {
        let start = 384 + delay;
        let length = 96 - delay;
        check_course(
            &score(&[(360, 67, 24), (start, 67, length)]),
            [(360, 24, None), (i32::from(start), i32::from(length), None)],
        );
    }
}

/// Notes are (start, length, pitch) in ticks, 96 to the quarter.
fn piece(title: Option<&str>, notes: &[(u16, u16, u8)]) -> Vec<u8> {
    let mut events = Vec::new();
    for &(start, length, pitch) in notes {
        events.push((start, [0x90, pitch, 80]));
        events.push((start + length, [0x80, pitch, 0]));
    }
    events.sort_unstable();
    let mut track = Vec::new();
    if let Some(title) = title {
        track.extend([0, 0xff, 3, u8::try_from(title.len()).unwrap()]);
        track.extend(title.as_bytes());
    }
    track.extend([0, 0xff, 0x58, 4, 4, 2, 24, 8, 0, 0xff, 0x51, 3, 7, 0xa1, 0x20]);
    let mut previous = 0;
    for (time, event) in events {
        let delta = time - previous;
        track.push(0x80 | u8::try_from(delta >> 7).unwrap());
        track.push(u8::try_from(delta & 0x7f).unwrap());
        track.extend(event);
        previous = time;
    }
    track.extend([0, 0xff, 0x2f, 0]);
    let mut file = b"MThd\0\0\0\x06\0\0\0\x01\0\x60MTrk".to_vec();
    file.extend(u32::try_from(track.len()).unwrap().to_be_bytes());
    file.extend(track);
    file
}

fn melody(length: u16, pitches: &[u8]) -> Vec<(u16, u16, u8)> {
    (0..).step_by(length.into()).zip(pitches).map(|(start, &pitch)| (start, length, pitch)).collect()
}

fn scale(title: Option<&str>) -> Vec<u8> {
    let mut notes = melody(48, &[60, 62, 64, 65, 67, 65, 64, 62].repeat(2));
    notes.extend(melody(384, &[48, 43]));
    piece(title, &notes)
}

fn corpus_directory(name: &str) -> (PathBuf, Sandbox) {
    let dir = std::env::temp_dir().join(format!("etu-{name}-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let sandbox = Sandbox(dir.clone());
    let schema = "docs/normative_sources/musicxml/4.0/schema";
    fs::create_dir_all(dir.join(schema)).unwrap();
    for file in ["musicxml.xsd", "xlink.xsd", "xml.xsd"] {
        let path = PathBuf::from(schema).join(file);
        fs::copy(&path, dir.join(&path)).unwrap();
    }
    (dir, sandbox)
}

#[test]
fn pieces_without_beams_or_with_a_silent_hand_are_printed() {
    let (dir, _sandbox) = corpus_directory("plain-pieces");
    let tune = [72, 74, 76, 77, 79, 77, 76, 74];
    let bass = melody(384, &[48, 43]);
    let with_bass = |upper: Vec<_>| [upper, bass.clone()].concat();
    // Name, notes, whether eighths are beamed anywhere.
    let pieces = [
        ("quarters", with_bass(melody(96, &tune)), false),
        ("halves", with_bass(melody(192, &[72, 76, 74, 77])), false),
        ("right hand alone", melody(96, &tune), false),
        ("left hand alone", melody(48, &[48, 50, 52, 53, 55, 53, 52, 50].repeat(2)), true),
        ("bass stops early", with_bass(melody(96, &tune.repeat(2))), false),
    ];
    for (name, notes, _) in &pieces {
        fs::write(dir.join(format!("{name}.mid")), piece(None, notes)).unwrap();
    }
    let output = "target/etuschlopf_outputs";
    let run = Command::new(env!("CARGO_BIN_EXE_etuschlopf"))
        .current_dir(&dir)
        .args(["--all", "--output-dir", output])
        .args(["--corpus-out", &format!("{output}/corpus_emergence.result.txt")])
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stdout));
    for (name, notes, beamed) in pieces {
        let synthetic_score = dir.join(output).join(name);
        assert!(synthetic_score.with_extension("pdf").is_file(), "{name}");
        let xml = fs::read_to_string(synthetic_score.with_extension("render.musicxml")).unwrap();
        let document = Document::parse(&xml).unwrap();
        let count = |tag| document.descendants().filter(|node| node.has_tag_name(tag)).count();
        assert_eq!(count("beam") > 0, beamed, "{name}");
        assert_eq!(count("pitch"), notes.len(), "{name}");
    }
}

#[test]
fn printed_titles_never_replace_the_project_identity_of_a_corpus() {
    let (dir, _sandbox) = corpus_directory("corpus-identity");
    let titled = "A. Author: Piece in C, op. 5";
    let projects = [
        ("Author_op5", Some(titled), titled),
        ("Author_op5_no2_p01", None, "Author op. 5 Nr. 2 (p01)"),
        ("Plain Name", None, "Plain Name"),
    ];
    for (project, sequence, _) in projects {
        fs::write(dir.join(format!("{project}.mid")), scale(sequence)).unwrap();
    }
    let output = "target/etuschlopf_outputs";
    let corpus = format!("{output}/corpus_emergence.result.txt");
    let run = Command::new(env!("CARGO_BIN_EXE_etuschlopf"))
        .current_dir(&dir)
        .args(["--all", "--output-dir", output, "--corpus-out", &corpus])
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stdout));

    let synthetic_output = dir.join(output);
    for (project, _, title) in projects {
        let report = fs::read_to_string(synthetic_output.join(format!("{project}.result.txt"))).unwrap();
        let labels: Vec<_> = report.lines().filter_map(|l| l.strip_prefix("Partitur: ")).collect();
        assert_eq!(labels, [project]);
        for line in report.lines().filter(|l| l.contains("; SourcePath ")) {
            assert!(line.contains(&format!("SourcePath {project}.musicxml;")), "{line}");
        }
        for extension in ["musicxml", "render.musicxml"] {
            let xml = fs::read_to_string(synthetic_output.join(format!("{project}.{extension}"))).unwrap();
            let document = Document::parse(&xml).unwrap();
            assert_eq!(child(document.root_element(), "movement-title"), Some(title));
        }
        assert!(synthetic_output.join(format!("{project}.pdf")).is_file());
    }
    let corpus = fs::read_to_string(dir.join(corpus)).unwrap();
    for row in [
        "FullCorpus: ja",
        "ProjectCount: 3",
        "Projects: Author_op5, Author_op5_no2_p01, Plain Name",
        "MissingProjects: none",
    ] {
        assert!(corpus.lines().any(|line| line == row), "{row}");
    }
}
