//! Austauschtypen für sechs parallel gebaute Proben. Im Produkt bleiben die vorhandenen
//! Quellen und Bindungen maßgeblich. Eine ID ist nur in ihrem jeweiligen Plan gültig.
pub type Id = u64;
pub type Outcome<T> = Result<T, Stop>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    Missing(&'static str),
    Unresolved(String),
    Invalid(String),
}

/// Zeit in Viertelnoten. Absolut ab Stückbeginn, vollständig gekürzt, den > 0.
/// Keine Gleitkommawerte. Vergleiche mit geprüfter Kreuzmultiplikation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Time {
    pub num: i64,
    pub den: u64,
}
impl Time {
    pub fn new(num: i64, den: u64) -> Outcome<Self> {
        if den == 0 {
            return Err(Stop::Invalid("Nenner null".into()));
        }
        let (mut a, mut b) = (num.unsigned_abs(), den);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        Ok(Self {
            num: (i128::from(num) / i128::from(a)) as i64,
            den: den / a,
        })
    }
}
/// Kompakter Adapter für zwei Darstellungen. source enthält auch inaktive Einträge.
/// Die Verweise kommen vom ursprünglichen Schreiber und dürfen nie aus Tonhöhe allein folgen.
#[derive(Clone, Debug)]
pub struct Input {
    pub master_xml: String,
    pub print_xml: String,
    pub source: Vec<Source>,
    pub bindings: Vec<Binding>,
    pub warnings: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub id: Id,
    pub onset: Time,
    pub end: Time,
    pub midi: u8,
    pub inactive: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    pub source: Id,
    pub master_notes: Vec<usize>,
    pub print_notes: Vec<usize>,
}
/// Note-Ordinale in Dokumentreihenfolge ab 0 einschließlich Pausen und Vorschlägen.
/// heads darf mehrere Quell-IDs enthalten, wenn die vorhandenen Belege das erlauben.
#[derive(Clone, Debug)]
pub struct Plan {
    /// Rule T: guest ID -> (host ID, original voice, printed voice). Then the
    /// exchanged voices of rule X and the double stems of rule D.
    pub shared_stems: SharedStems,
    pub source: Vec<Source>,
    pub bindings: Vec<Binding>,
    pub measures: Vec<Bar>,
    pub events: Vec<Event>,
    pub links: Vec<Link>,
    pub warnings: Vec<String>,
    pub master_xml: String,
    pub print_xml: String,
}
#[derive(Clone, Copy, Debug)]
pub struct Bar {
    pub id: Id,
    pub start: Time,
    pub end: Time,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventKind {
    Head { midi: u8, written: String },
    Rest,
    Clef(String),
    Key(String),
    Meter(String),
    Text(String),
    Tempo(String),
    Barline,
    Other(String),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub id: Id,
    pub heads: Vec<Id>,
    pub bar: Id,
    pub staff: u8,
    pub voice: String,
    pub at: Time,
    pub end: Time,
    pub kind: EventKind,
    pub print_note: Option<usize>,
    pub visible: bool,
    pub grace: Option<(Id, u32)>,
    pub chord: Option<Id>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkKind {
    Beam(u8),
    Tie,
    Slur,
    Octave(i8),
    Tuplet(u32, u32),
    Other(String),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub id: Id,
    pub kind: LinkKind,
    pub events: Vec<Id>,
}
/// Geometrie in Notenlinienabständen (sp), Ursprung links oben, x rechts, y unten.
/// Alle Größen endlich. Seite und System ab 0, Notenzeile ab 1. Keine stillen Füllwerte.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub paper_mm: [f64; 2],
    pub sp_mm: f64,
    pub margins_sp: [f64; 4], // links, oben, rechts, unten
    pub gap_sp: f64,
    pub staff_gap_sp: f64,
    pub system_gap_sp: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Move(Point),
    Line(Point),
    Cubic(Point, Point, Point),
    Close,
}
/// Z2 liefert lokale Pfade relativ zum Ereignisanker, Z3 vollständige Pfade im Seitenraum.
/// RGB, Strichbreite in sp. Bei Füllung gilt die von null verschiedene Windungszahl.
#[derive(Clone, Debug, PartialEq)]
pub struct Path {
    pub owners: Vec<Id>,
    pub link: Option<Id>,
    pub commands: Vec<Command>,
    pub rgb: [u8; 3],
    pub fill: bool,
    pub stroke_sp: Option<f64>,
}
#[derive(Clone, Debug)]
pub struct Metric {
    pub event: Id,
    pub offset: Point,
    pub bounds: Bounds,
    pub ink: Vec<Path>,
}
#[derive(Clone, Debug)]
pub struct Column {
    pub id: Id,
    pub bar: Id,
    pub at: Time,
    pub events: Vec<Id>,
    pub left: f64,
    pub right: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Distance {
    pub from: Id,
    pub to: Id,
    pub min: f64,
    pub preferred: f64,
}
#[derive(Clone, Debug)]
pub struct BarSize {
    pub bar: Id,
    pub min: f64,
    pub preferred: f64,
    pub initial_extra: f64,
    pub above: f64,
    pub below: f64,
}
#[derive(Clone, Debug)]
pub struct Metrics {
    pub signs: Vec<Metric>,
    pub columns: Vec<Column>,
    pub distances: Vec<Distance>,
    pub bars: Vec<BarSize>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct System {
    pub id: usize,
    pub page: usize,
    pub bars: Vec<Id>,
    pub bounds: Bounds,
    pub staff_mid_y: Vec<f64>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor {
    pub event: Id,
    pub system: usize,
    pub point: Point,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub systems: Vec<System>,
    pub anchors: Vec<Anchor>,
}
/// ColumnGap bezieht sich auf Spalten-IDs. Andere Varianten beziehen sich auf Takt-IDs.
/// Immer eine belegte lokale Bedingung, keine bekannte Werkposition als Auswahlregel.
#[derive(Clone, Debug, PartialEq)]
pub enum Need {
    OctaveInset { bar: Id, link: Id },
    ColumnGap { from: Id, to: Id, min: f64 },
    StaffGap { bar: Id, min: f64 },
    Above { bar: Id, min: f64 },
    Below { bar: Id, min: f64 },
    NoBreakAfter(Id),
    BreakBefore(Id),
    PageBefore(Id),
    ExcludeSystem(Vec<Id>),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub paths: Vec<Path>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub layout: Layout,
    pub pages: Vec<Page>,
}
#[derive(Clone, Debug)]
pub enum Inspection {
    Complete(Scene),
    Revise(Vec<Need>),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Launch {
    BeforePlan,
    FinalPdf,
    Version,
    Auxiliary,
    Retry,
    Child,
    Unknown,
}
/// Einträge stammen aus unabhängiger Beobachtung. None bedeutet fehlende Erfassung.
#[derive(Clone, Debug)]
pub struct Evidence {
    pub launches: Option<Vec<Launch>>,
    pub pdf: Option<Vec<u8>>,
    pub warnings: Vec<String>,
    pub plan_with_pdf: Option<Vec<u8>>,
    pub plan_without_pdf: Option<Vec<u8>>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Audit {
    pub failures: Vec<String>,
    pub unverified: Vec<String>,
}

impl Path {
    /// Local glyphs retain one owner. A shared printed path must still
    /// reproduce the individual source's complete translated contour.
    pub(crate) fn reproduces(&self,local:&Self)->bool{
        if self==local{return true}
        self.owners.len()>1 && local.owners.len()==1 && self.owners.contains(&local.owners[0])
            && self.fill && local.fill && self.link.is_none() && local.link.is_none()
            && self.stroke_sp==local.stroke_sp && self.rgb==local.rgb && self.commands==local.commands
    }
}

/// Only the engraving library can record a shared stem.
#[derive(Clone, Debug, Default)]
pub struct SharedStems(
    pub(crate) std::collections::BTreeMap<Id, (Id, String, String)>,
    /// Voice before and after an exchange of first chords (rule X).
    pub(crate) std::collections::BTreeMap<Id, (String, String)>,
    /// Held heads which also open the figure above them (rule D).
    pub(crate) std::collections::BTreeSet<Id>,
);

impl Plan {
    /// A chord alone never authorizes switching the voice of a tie.
    pub(crate) fn tie_voices_match(&self, a: &Event, b: &Event) -> bool {
        fn original<'a>(p: &'a Plan, e: &'a Event) -> Option<&'a str> {
            let voice = match p.shared_stems.0.get(&e.id) {
                None => Some(e.voice.as_str()),
                Some((host, before, after)) if e.chord == Some(*host)
                    && *host != e.id && before != after && &e.voice == after => Some(before.as_str()),
                _ => None,
            }?;
            match p.shared_stems.1.get(&e.id) {
                None => Some(voice),
                Some((before, after)) if before != after && voice == after => Some(before),
                _ => None,
            }
        }
        matches!((original(self, a), original(self, b)), (Some(x), Some(y)) if x == y)
    }
}
