// v0.10.725 FoundationIoRealModuleSplitNoBehaviorChange.
// Real crate-root module split from the former mechanical IO grouping.
// Preserves original module path `cli` and behavior; no wrapper/include shell.

// --- mechanical module boundary: former src/cli.rs ---
use clap::Parser;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "etuschlopf")]
#[command(version)]
#[command(about = "Aus MIDI und optionaler WAV-Referenz Klavierfassungen erzeugen und Korpus-Emergenz auswerten", long_about = None)]
pub struct Cli {
    /// Projektname oder MIDI-Pfad. Ohne WAV muss die Notationszeit aus MIDI bestimmbar sein. Für Ordner-Batch run.cmd --all verwenden.
    pub input: Option<PathBuf>,

    /// Ordner-Batch für MIDI-Projekte mit oder ohne WAV. Prüft alle Eingaben vor der Ausgabe und schreibt corpus_emergence.result.txt.
    #[arg(long)]
    pub all: bool,

    /// Korpusmodus: liest vorhandene *.result.txt-Dateien und schreibt corpus_emergence.result.txt mit PassOrder-/Obstruction-Audit. Keine Musikmutation.
    #[arg(long)]
    pub corpus_emergence: bool,

    /// Ausgabedatei für den Korpus-/Mathematikbericht.
    #[arg(long, default_value = "corpus_emergence.result.txt")]
    pub corpus_out: PathBuf,

    /// Einzellauf darf eine vorhandene corpus_emergence.result.txt als audit-only Cache lesen. Standard: ignorieren.
    #[arg(long)]
    pub use_corpus_cache: bool,

    /// Schreibt die Ergebnisdatei. Ohne Angabe automatisch: <Projekt>.result.txt
    #[arg(long)]
    pub out: Option<PathBuf>,

    /// Interne MusicXML-Zwischendatei für den PDF-Renderer. Nicht als Input/Quelle verwenden. Ohne Angabe automatisch: <Projekt>.musicxml
    #[arg(long)]
    pub musicxml_out: Option<PathBuf>,

    /// Schreibt die PDF-Ausgabe, sofern ein MuseScore-/mscore-Renderer gefunden wird. Ohne Angabe automatisch: <Projekt>.pdf
    #[arg(long)]
    pub pdf_out: Option<PathBuf>,

    /// Explizite WAV-Referenz. Ohne Angabe gehört die gleichnamige WAV im Eingabeordner zum Projekt, falls vorhanden.
    #[arg(long)]
    pub reference_wav: Option<PathBuf>,

    /// Internal corpus admission. Reject a WAV that appeared after batch preflight.
    #[arg(long, hide = true, conflicts_with = "reference_wav")]
    pub internal_expect_no_wav: bool,


    /// PDF-Erzeugung überspringen.
    #[arg(long)]
    pub no_pdf: bool,

    /// Internal distribution startup query; exits before project preparation.
    #[arg(long, hide = true)]
    pub renderer_available: bool,

    /// Private distribution workspace for intermediate renderer evidence.
    #[arg(long, hide = true)]
    pub internal_work_dir: Option<PathBuf>,

    /// Ablage aller Standardausgaben (Bericht, MusicXML, PDF, MSCX, Snapshot, Korpusdateien).
    /// Ohne Angabe: der Eingabeordner. Der Launcher setzt im Quellprojekt target/etuschlopf_outputs.
    #[arg(long)]
    pub output_dir: Option<PathBuf>,

    /// Optionale feste Ziel-Seitenzahl. Ohne Angabe entscheidet EtuSchlopf automatisch nach Dichte.
    #[arg(long)]
    pub layout_pages: Option<usize>,

    /// Notensatz-Politur überspringen. Dann wird nur geprüft und keine MusicXML-Ausgabe geschrieben.
    #[arg(long)]
    pub no_polish: bool,

    /// Milde Variante: unterfüllte Nebenstimmen nur warnen statt blockieren. Standard ist streng.
    #[arg(long)]
    pub lenient_partial_voices: bool,

    /// Anzahl der wichtigsten Warnungen/Hotspots im Bericht.
    #[arg(long, default_value_t = 12)]
    pub top: usize,

    /// Optionaler, report-only Render-Writer-Trace und ausfuehrliche Balken-Diagnosen. Ohne Wert fuer alle Takte; mit --writer-trace=5,7 nur fuer diese Takte. Writer-Snapshots zeigen kompakte Vorher-/Nachher-Zustaende; Balken-Auffaelligkeiten und Summen bleiben immer sichtbar.
    #[arg(long, num_args = 0..=1, require_equals = true, default_missing_value = "all", value_name = "TAKTE")]
    pub writer_trace: Option<String>,

    /// Gesamtbudget für Rechenparallelität. Im Einzelprojekt steuert es Solver-Threads; bei --all wird es auf höchstens drei gleichzeitige Projekte aufgeteilt. Die Kandidatenbreite bleibt separat erhalten. Im Vollkorpus berücksichtigt auto zusätzlich verfügbaren Speicher. Ein Projekt mit einem Worker: --jobs 1. Volle Parallelität: --jobs max.
    #[arg(long, default_value = "auto")]
    pub jobs: String,

    /// Entfallener interner Schalter; wird mit einer Fehlermeldung zurueckgewiesen. --jobs steuert nur Parallelitaet; Suchumfang ist fest 192/5.
    #[arg(long, hide = true)]
    pub candidate_budget_jobs: Option<usize>,
}

impl Cli {
    pub fn normalized_from_env() -> Self {
        let mut args: Vec<String> = std::env::args().collect();
        // Rückwärtskompatibilität nur für das alte Präfix: etuschlopf.exe check "Etüde Nr. 6" ...
        if args.get(1).map(String::as_str) == Some("check") {
            args.remove(1);
        }

        // Windows-Nutzer tippen für den Ordnerlauf leicht `-all` statt `--all`.
        // Clap interpretiert `-all` als Kurzoptionen -a -l -l und bricht vor unserem Batchcode ab.
        // Darum normalisieren wir den Alias bewusst vor dem Parser.
        for arg in args.iter_mut().skip(1) {
            if arg.eq_ignore_ascii_case("-all") || arg.eq_ignore_ascii_case("/all") {
                *arg = "--all".to_string();
            }
        }

        let cli = Self::parse_from(args);
        // A2: der Ausgabeort wird genau einmal beim Einlesen der Aufrufparameter festgelegt.
        if let Err(error) = crate::source::register_output_dir(cli.output_dir.as_deref()) {
            eprintln!("EtuSchlopf: {error:#}");
            std::process::exit(2);
        }
        cli
    }}
