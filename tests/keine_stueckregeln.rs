//! Leitlinie: keine etüden-, stück- oder taktspezifische Logik im Programm.
//!
//! Bewusst klein. Geprüft werden nur zwei Spuren im Produktcode unter `src/`:
//! Stücknamen und Vergleiche einer Taktnummer mit einer festen Zahl. Testmodule
//! und Kommentarzeilen zählen nicht. Eine Regel, die ein Stück ohne diese
//! Spuren erkennt, findet diese Prüfung nicht; das bleibt Aufgabe des Lesens.

use std::{collections::BTreeMap, fs, path::Path};

const NAMEN: &[&str] = &[
    "chopin",
    "mozart",
    "schubert",
    "mendelssohn",
    "bach",
    "etude",
    "etuede",
    "etüde",
];

/// Bekannte, harmlose Fundzeilen je Datei: Hilfetexte, Berichtssätze und
/// Verbotslisten. Wer hier etwas ändert, begründet es im Take.
const BEKANNT: &[(&str, usize)] = &[
    ("src/bin/etuschlopf_launcher.rs", 4),
    ("src/bin/etuschlopf_launcher/launcher_visual_audit.rs", 1),
    (
        "src/pipeline_shards/key_signature_enharmonic_report_core.rs",
        1,
    ),
    (
        "src/pipeline_shards/rest_glyph_retention_batch_corpus_tail.rs",
        1,
    ),
    (
        "src/render/silent_voice_visible_measure_coverage_render_writer.rs",
        1,
    ),
    ("src/source.rs", 1),
    (
        "src/structural_write_authority/renderer_direction_relocation_plan.rs",
        1,
    ),
    ("src/structural_write_authority/writer_entry_boundary.rs", 1),
    ("src/visual_preflight.rs", 1),
];

fn nennt_stueck(zeile: &str) -> bool {
    let klein = zeile.to_lowercase();
    NAMEN.iter().any(|name| {
        klein.match_indices(name).any(|(start, _)| {
            // "bach" nur als ganzes Wort, sonst träfe es zum Beispiel "Nachbach".
            *name != "bach"
                || (!klein[..start].ends_with(char::is_alphabetic)
                    && !klein[start + name.len()..].starts_with(char::is_alphabetic))
        })
    })
}

fn vergleicht_festen_takt(zeile: &str) -> bool {
    [" == ", " != "].iter().any(|zeichen| {
        zeile.match_indices(zeichen).any(|(start, _)| {
            let links = zeile[..start]
                .rsplit(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.'))
                .next()
                .unwrap_or("")
                .to_lowercase();
            // Nur das letzte Glied zählt: `measure.denominator` ist keine Taktnummer.
            let links = links.rsplit('.').next().unwrap_or("");
            let rechts = zeile[start + zeichen.len()..].trim_start_matches('"');
            (links.contains("measure") || links.contains("takt"))
                && !links.contains("count")
                && rechts.starts_with(|c: char| ('1'..='9').contains(&c))
        })
    })
}

/// Zeilen ohne Kommentare und ohne `#[cfg(test)] mod … { … }`.
fn produktzeilen(text: &str) -> Vec<(usize, &str)> {
    let zeilen: Vec<&str> = text.lines().collect();
    let mut ergebnis = Vec::new();
    let mut i = 0;
    while i < zeilen.len() {
        let kurz = zeilen[i].trim();
        let folgt = zeilen.get(i + 1).map_or("", |z| z.trim());
        if kurz == "#[cfg(test)]" && folgt.starts_with("mod ") && folgt.ends_with('{') {
            let einzug = zeilen[i + 1].len() - zeilen[i + 1].trim_start().len();
            let ende = format!("{}}}", " ".repeat(einzug));
            i += 2;
            while i < zeilen.len() && zeilen[i] != ende {
                i += 1;
            }
        } else if !kurz.starts_with("//") {
            ergebnis.push((i + 1, zeilen[i]));
        }
        i += 1;
    }
    ergebnis
}

fn pruefe(
    wurzel: &Path,
    ordner: &Path,
    namen: &mut BTreeMap<String, Vec<String>>,
    takte: &mut Vec<String>,
) {
    for eintrag in fs::read_dir(ordner).expect("Quellordner lesbar") {
        let pfad = eintrag.expect("Eintrag lesbar").path();
        if pfad.is_dir() {
            pruefe(wurzel, &pfad, namen, takte);
            continue;
        }
        let relativ = pfad
            .strip_prefix(wurzel)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if !relativ.ends_with(".rs")
            || relativ.ends_with("tests.rs")
            || relativ.starts_with("src/build_gate/")
        {
            continue;
        }
        let text = fs::read_to_string(&pfad).expect("Quelle lesbar");
        for (nummer, zeile) in produktzeilen(&text) {
            let fund = format!("{relativ}:{nummer}: {}", zeile.trim());
            if nennt_stueck(zeile) {
                namen.entry(relativ.clone()).or_default().push(fund.clone());
            }
            if vergleicht_festen_takt(zeile) {
                takte.push(fund);
            }
        }
    }
}

#[test]
fn produktcode_kennt_keine_einzelnen_stuecke_und_takte() {
    let wurzel = Path::new(env!("CARGO_MANIFEST_DIR"));
    let (mut namen, mut takte) = (BTreeMap::new(), Vec::new());
    pruefe(wurzel, &wurzel.join("src"), &mut namen, &mut takte);
    let neu: Vec<&String> = namen
        .iter()
        .filter(|(datei, funde)| {
            let erlaubt = BEKANNT
                .iter()
                .find(|(d, _)| *d == datei.as_str())
                .map_or(0, |(_, n)| *n);
            funde.len() > erlaubt
        })
        .flat_map(|(_, funde)| funde)
        .collect();
    assert!(neu.is_empty(), "Stückname im Produktcode: {neu:#?}");
    assert!(takte.is_empty(), "fester Takt im Produktcode: {takte:#?}");
}

#[test]
fn die_beiden_spuren_werden_erkannt() {
    assert!(nennt_stueck("if title.contains(\"Chopin\") {"));
    assert!(nennt_stueck("fn etude_6_rest()"));
    assert!(!nennt_stueck("let nachbach = 1;"));
    assert!(vergleicht_festen_takt("if event.measure == 33 {"));
    assert!(vergleicht_festen_takt("measure_number != \"7\""));
    assert!(!vergleicht_festen_takt("if fragment.measure == 0 {"));
    assert!(!vergleicht_festen_takt("if measure_count == 1 {"));
    assert!(!vergleicht_festen_takt("measure.expected.denominator == 1"));
}
