//! Preserve the reference print state across stock MuseScore's native serialization.
//!
//! Markers establish authored-note custody in an independent import. The two
//! layout readbacks identify the effective owner and printed direction separately;
//! an authored direction does not supersede a direction already resolved by import.

use crate::pipeline::H3MixedGroup;
use crate::pipeline::svg_notation_geometry::h3_mixed::GroupMarks;
use roxmltree::{Document, Node, ParsingOptions};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

const STEM_MARKER_RED: u8 = 0x71;
const NATIVE_VOICES_PER_STAFF: usize = 4;
const PARTWISE_DOCTYPE: &str = concat!(
    "<!DOCTYPE score-partwise PUBLIC \"-//Recordare//DTD MusicXML 4.0 Partwise//EN\" ",
    "\"http://www.musicxml.org/dtds/partwise.dtd\">",
);

/// Native absolute offset in spatium. Measures are one-based; the tempo ordinal
/// is zero-based among direct Tempo events in that measure, in native voice order.
#[derive(Clone, Copy, Debug)]
pub(super) struct TempoOffset {
    pub(super) native_staff: usize,
    pub(super) measure: usize,
    pub(super) ordinal: usize,
    pub(super) x: f64,
    pub(super) y: f64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Direction {
    Up,
    Down,
}

impl Direction {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "up" => Some(Self::Up),
            "down" => Some(Self::Down),
            _ => None,
        }
    }

    fn as_xml(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct ChordKey {
    staff: usize,
    measure: usize,
    voice: usize,
    ordinal: usize,
}

#[derive(Clone, Copy, Debug)]
struct AuthoredStem {
    direction: Direction,
    pitch: i32,
    grace: bool,
    position: ScorePosition,
    chord_head: usize,
    hidden: bool,
    pitched_note: (usize, usize),
}

#[derive(Clone)]
struct NativeInkNote {
    chord: ChordKey,
    pitch: i32,
    tpc: Option<String>,
}

/// Source pitched ordinals carried through the existing marked stock import.
/// Native element IDs are deliberately not part of this binding.
#[derive(Clone, Default)]
pub(super) struct NativeInkCustody(BTreeMap<(usize, usize), NativeInkNote>);

#[derive(Debug, Eq, PartialEq)]
struct NativeChord<'a> {
    duration: Option<&'a str>,
    duration_type: Option<&'a str>,
    dots: Option<&'a str>,
    notes: Vec<(i32, Option<&'a str>)>,
    grace: Option<&'a str>,
    stemless: bool,
}

#[derive(Debug, Eq, PartialEq)]
struct LayoutChord {
    notes: Vec<i32>,
    grace: bool,
    onset: (i64, i64),
    duration: (i64, i64),
    direction: Option<Direction>,
    beams: BTreeSet<(u8, String)>,
}

struct Edit {
    range: Range<usize>,
    replacement: String,
}

pub(super) fn parse_xml(xml: &str) -> Result<Document<'_>, String> {
    // The pinned stock MusicXML exporter writes this external declaration. It
    // needs no external data. Other declarations are left to the strict parser.
    let allow_dtd = xml.matches("<!DOCTYPE").count() == 1 && xml.contains(PARTWISE_DOCTYPE);
    Document::parse_with_options(
        xml,
        ParsingOptions {
            allow_dtd,
            ..ParsingOptions::default()
        },
    )
    .map_err(|error| error.to_string())
}

fn children_named<'a, 'input>(
    parent: Node<'a, 'input>,
    name: &'static str,
) -> impl Iterator<Item = Node<'a, 'input>> {
    parent
        .children()
        .filter(move |node| node.has_tag_name(name))
}

fn child<'a, 'input>(parent: Node<'a, 'input>, name: &'static str) -> Option<Node<'a, 'input>> {
    children_named(parent, name).next()
}

fn child_text<'a>(parent: Node<'a, '_>, name: &'static str) -> Option<&'a str> {
    child(parent, name)
        .and_then(|node| node.text())
        .map(str::trim)
}

fn required_child<'a, 'input>(
    parent: Node<'a, 'input>,
    name: &'static str,
) -> Result<Node<'a, 'input>, String> {
    let mut matching = children_named(parent, name);
    let node = matching.next().ok_or_else(|| format!("missing {name}"))?;
    if matching.next().is_some() {
        return Err(format!(
            "ambiguous {name} under {}",
            parent.tag_name().name()
        ));
    }
    Ok(node)
}

fn number<T: std::str::FromStr>(value: Option<&str>, context: &str) -> Result<T, String> {
    value
        .and_then(|text| text.parse().ok())
        .ok_or_else(|| format!("invalid {context}"))
}

fn edits_applied(xml: &str, mut edits: Vec<Edit>) -> Result<String, String> {
    edits.sort_unstable_by_key(|edit| (edit.range.start, edit.range.end));
    let mut output = String::with_capacity(xml.len());
    let mut previous_end = 0;
    for edit in edits {
        let Some(untouched) = xml.get(previous_end..edit.range.start)
            .filter(|_| xml.get(edit.range.clone()).is_some())
        else {
            return Err("overlapping or invalid native XML spans".into());
        };
        output.push_str(untouched);
        output.push_str(&edit.replacement);
        previous_end = edit.range.end;
    }
    output.push_str(&xml[previous_end..]);
    Ok(output)
}

fn one_part<'a, 'input>(doc: &'a Document<'input>) -> Result<Node<'a, 'input>, String> {
    let root = doc.root_element();
    if !root.has_tag_name("score-partwise") {
        return Err("expected score-partwise MusicXML".into());
    }
    required_child(root, "part")
}

fn authored_direction(note: Node<'_, '_>) -> Result<Option<Direction>, String> {
    let Some(value) = child_text(note, "stem") else {
        return Ok(None);
    };
    if value == "none" {
        return Ok(None);
    }
    Direction::parse(value)
        .map(Some)
        .ok_or_else(|| format!("unsupported authored stem direction {value}"))
}

fn musicxml_pitch(note: Node<'_, '_>) -> Result<i32, String> {
    let pitch = required_child(note, "pitch")?;
    let step = match child_text(pitch, "step") {
        Some("C") => 0,
        Some("D") => 2,
        Some("E") => 4,
        Some("F") => 5,
        Some("G") => 7,
        Some("A") => 9,
        Some("B") => 11,
        _ => return Err("invalid diatonic pitch step".into()),
    };
    let octave: i32 = number(child_text(pitch, "octave"), "pitch octave")?;
    let alter: i32 = number(child_text(pitch, "alter").or(Some("0")), "pitch alter")?;
    let midi = (i64::from(octave) + 1) * 12 + i64::from(alter) + step;
    if !(0..=127).contains(&midi) {
        return Err("pitch outside the native MIDI range".into());
    }
    Ok(midi as i32)
}

type ScorePosition = (usize, i64);

#[derive(Clone, Copy)]
struct NoteTime {
    position: ScorePosition,
    divisions: i64,
    duration: i64,
    chord_head: usize,
}

#[derive(Clone, Copy)]
enum OctaveBoundary {
    Start(i32),
    Stop,
}

#[derive(Default)]
struct ScoreTiming {
    notes: BTreeMap<usize, NoteTime>,
    octave_shifts: BTreeMap<usize, BTreeMap<ScorePosition, i32>>,
}

impl ScoreTiming {
    fn note(&self, node: Node<'_, '_>) -> Result<NoteTime, String> {
        self.notes
            .get(&node.range().start)
            .copied()
            .ok_or_else(|| "missing MusicXML note time".into())
    }

    fn stored_pitch(
        &self,
        pitch: i32,
        staff: usize,
        position: ScorePosition,
    ) -> Result<i32, String> {
        let shift = self
            .octave_shifts
            .get(&staff)
            .and_then(|timeline| timeline.range(..=position).next_back())
            .map_or(0, |(_, shift)| *shift);
        pitch
            .checked_add(shift)
            .filter(|value| (0..=127).contains(value))
            .ok_or_else(|| "octave-adjusted pitch outside the native MIDI range".into())
    }
}

fn octave_boundary(shift: Node<'_, '_>) -> Result<Option<OctaveBoundary>, String> {
    match shift.attribute("type") {
        Some("continue") => Ok(None),
        Some("stop") => Ok(Some(OctaveBoundary::Stop)),
        Some(kind @ ("up" | "down")) => {
            let magnitude = match shift.attribute("size").unwrap_or("8") {
                "8" => 12,
                "15" => 24,
                "22" => 36,
                _ => return Err("unsupported MusicXML octave-shift size".into()),
            };
            let semitones = if kind == "up" { magnitude } else { -magnitude };
            Ok(Some(OctaveBoundary::Start(semitones)))
        }
        _ => Err("unrecognized MusicXML octave-shift boundary".into()),
    }
}

fn timed_part(part: Node<'_, '_>) -> Result<ScoreTiming, String> {
    let mut timing = ScoreTiming::default();
    let mut octave_events = BTreeMap::<(usize, usize), Vec<(ScorePosition, OctaveBoundary)>>::new();
    let mut divisions = 1_i64;
    for (bar, measure) in children_named(part, "measure").enumerate() {
        let mut cursor = 0_i64;
        let mut clock_used = false;
        let mut head = None;
        for element in measure.children().filter(Node::is_element) {
            match element.tag_name().name() {
                "attributes" if child(element, "divisions").is_some() => {
                    let updated = number(child_text(element, "divisions"), "MusicXML divisions")?;
                    if updated <= 0 || (clock_used && updated != divisions) {
                        return Err(
                            "unsupported MusicXML divisions change inside the measure".into()
                        );
                    }
                    divisions = updated;
                }
                "backup" | "forward" => {
                    let ticks: i64 =
                        number(child_text(element, "duration"), "MusicXML cursor move")?;
                    if ticks < 0 {
                        return Err("negative MusicXML cursor movement".into());
                    }
                    let delta = if element.has_tag_name("backup") {
                        -ticks
                    } else {
                        ticks
                    };
                    cursor = cursor
                        .checked_add(delta)
                        .filter(|time| *time >= 0)
                        .ok_or("invalid MusicXML cursor")?;
                    clock_used |= ticks != 0;
                    head = None;
                }
                "direction" => {
                    for shift in children_named(element, "direction-type")
                        .flat_map(|direction| children_named(direction, "octave-shift"))
                    {
                        let Some(event) = octave_boundary(shift)? else {
                            continue;
                        };
                        let staff = number(
                            child_text(element, "staff").or(Some("1")),
                            "octave-shift staff",
                        )?;
                        let level = number(
                            shift.attribute("number").or(Some("1")),
                            "octave-shift number",
                        )?;
                        if staff == 0 || level == 0 {
                            return Err("invalid MusicXML octave-shift identity".into());
                        }
                        // Stock 4.7.5 pairs ottavas at the rhythmic cursor; its
                        // pitch-import pass does not use a direction's offset.
                        octave_events
                            .entry((staff, level))
                            .or_default()
                            .push(((bar, cursor), event));
                    }
                }
                "note" => {
                    let grace = child(element, "grace").is_some();
                    let duration: i64 = if grace {
                        0
                    } else {
                        number(child_text(element, "duration"), "MusicXML duration")?
                    };
                    if duration < 0 {
                        return Err("negative MusicXML note duration".into());
                    }
                    let id = element.range().start;
                    let (onset, chord_head) = if child(element, "chord").is_some() {
                        head.ok_or("MusicXML chord without preceding note")?
                    } else {
                        let onset = cursor;
                        cursor = cursor
                            .checked_add(duration)
                            .ok_or("MusicXML time overflow")?;
                        clock_used |= duration != 0;
                        (onset, id)
                    };
                    // Stock times chord members from the previous head's
                    // onset even when that head is a rest. Layout readbacks
                    // still require a pitched chord owner separately.
                    head = Some((onset, chord_head));
                    if child(element, "rest").is_none() {
                        timing.notes.insert(
                            id,
                            NoteTime {
                                position: (bar, onset),
                                divisions,
                                duration,
                                chord_head,
                            },
                        );
                    }
                }
                _ => {}
            }
        }
    }

    for ((staff, _), mut events) in octave_events {
        events.sort_by_key(|(position, event)| {
            (*position, matches!(event, OctaveBoundary::Start(_)))
        });
        let timeline = timing.octave_shifts.entry(staff).or_default();
        let mut open = None;
        for (position, event) in events {
            match event {
                OctaveBoundary::Start(shift) => {
                    if open.replace(shift).is_some() {
                        return Err("overlapping MusicXML octave-shift number".into());
                    }
                    *timeline.entry(position).or_default() += shift;
                }
                OctaveBoundary::Stop => {
                    let shift = open
                        .take()
                        .ok_or("MusicXML octave-shift stop without start")?;
                    *timeline.entry(position).or_default() -= shift;
                }
            }
        }
        if open.is_some() {
            return Err("MusicXML octave-shift start without stop".into());
        }
    }
    for timeline in timing.octave_shifts.values_mut() {
        let mut current = 0_i32;
        for change in timeline.values_mut() {
            current = current
                .checked_add(*change)
                .ok_or("MusicXML octave-shift overflow")?;
            *change = current;
        }
    }
    Ok(timing)
}

fn parse_marker(color: &str) -> Option<u32> {
    let rgb = color.strip_prefix('#')?;
    if rgb.len() != 6 {
        return None;
    }
    let value = u32::from_str_radix(rgb, 16).ok()?;
    (value.to_be_bytes()[1] == STEM_MARKER_RED).then_some(value)
}

/// Returns an intermediate import input, not a document to deliver.
pub(super) fn mark_stems(render_xml: &str) -> Result<String, String> {
    let doc = parse_xml(render_xml)?;
    let part = one_part(&doc)?;
    let mut edits = Vec::new();
    for measure in children_named(part, "measure") {
        for note in children_named(measure, "note") {
            if note.attribute("color").and_then(parse_marker).is_some() {
                return Err("existing MusicXML color collides with stem custody markers".into());
            }
            if authored_direction(note)?.is_none() {
                continue;
            }
            musicxml_pitch(note)?;
            if note.attribute("color").is_some() {
                return Err("cannot replace an authored note color for stem custody".into());
            }
            let marker_index = u16::try_from(edits.len())
                .map_err(|_| "too many authored stems to bind")?;
            let [green, blue] = marker_index.to_be_bytes();
            let marker = u32::from_be_bytes([0, STEM_MARKER_RED, green, blue]);
            let start = note.range().start;
            if !render_xml[start..].starts_with("<note") {
                return Err("noncanonical MusicXML note tag".into());
            }
            edits.push(Edit {
                range: start + 5..start + 5,
                replacement: format!(" color=\"#{marker:06x}\""),
            });
        }
    }
    edits_applied(render_xml, edits)
}

fn read_authored_markers(
    part: Node<'_, '_>,
    timing: &ScoreTiming,
) -> Result<BTreeMap<u32, AuthoredStem>, String> {
    let mut marks = BTreeMap::new();
    for (bar, measure) in children_named(part, "measure").enumerate() {
        let mut pitched_ordinal = 0;
        for note in children_named(measure, "note") {
            let pitched_note = (bar + 1, pitched_ordinal);
            pitched_ordinal += usize::from(child(note, "pitch").is_some());
            let Some(direction) = authored_direction(note)? else {
                continue;
            };
            let marker = note
                .attribute("color")
                .and_then(parse_marker)
                .ok_or("authored stem without custody marker")?;
            let time = timing.note(note)?;
            let old = marks.insert(
                marker,
                AuthoredStem {
                    direction,
                    pitch: musicxml_pitch(note)?,
                    grace: child(note, "grace").is_some(),
                    position: time.position,
                    chord_head: time.chord_head,
                    hidden: note.attribute("print-object") == Some("no"),
                    pitched_note,
                },
            );
            if old.is_some() {
                return Err("duplicate authored stem custody marker".into());
            }
        }
    }
    Ok(marks)
}

fn native_score<'a, 'input>(doc: &'a Document<'input>) -> Result<Node<'a, 'input>, String> {
    let root = doc.root_element();
    if !root.has_tag_name("museScore") {
        return Err("expected MuseScore XML".into());
    }
    required_child(root, "Score")
}

fn native_chords<'a, 'input>(
    score: Node<'a, 'input>,
) -> Result<BTreeMap<ChordKey, Node<'a, 'input>>, String> {
    let mut chords = BTreeMap::new();
    let mut staffs = BTreeSet::new();
    for staff in children_named(score, "Staff") {
        let id = number(staff.attribute("id"), "native staff id")?;
        if id == 0 || !staffs.insert(id) {
            return Err("invalid or duplicate native staff id".into());
        }
        for (measure, bar) in children_named(staff, "Measure").enumerate() {
            for (voice, layer) in children_named(bar, "voice").enumerate() {
                if voice >= NATIVE_VOICES_PER_STAFF {
                    return Err("native voice range exceeds stock MuseScore slots".into());
                }
                for (ordinal, chord) in children_named(layer, "Chord").enumerate() {
                    chords.insert(
                        ChordKey {
                            staff: id,
                            measure: measure + 1,
                            voice,
                            ordinal,
                        },
                        chord,
                    );
                }
            }
        }
    }
    if staffs.is_empty() {
        return Err("no native staves in the stock import".into());
    }
    Ok(chords)
}

fn native_signature<'a>(chord: Node<'a, '_>) -> Result<NativeChord<'a>, String> {
    let mut notes = Vec::new();
    for note in children_named(chord, "Note") {
        notes.push((
            number(child_text(note, "pitch"), "native note pitch")?,
            child_text(note, "tpc"),
        ));
    }
    if notes.is_empty() {
        return Err("native chord without pitches".into());
    }
    notes.sort_unstable();
    let grace = chord
        .children()
        .filter(Node::is_element)
        .map(|child| child.tag_name().name())
        .find(|tag| {
            matches!(
                *tag,
                "acciaccatura"
                    | "appoggiatura"
                    | "grace4"
                    | "grace16"
                    | "grace32"
                    | "grace8after"
                    | "grace16after"
                    | "grace32after"
            )
        });
    let duration_type = child_text(chord, "durationType");
    let no_stem = match child_text(chord, "noStem") {
        None | Some("0") => false,
        Some("1") => true,
        _ => return Err("invalid native noStem property".into()),
    };
    Ok(NativeChord {
        duration: child_text(chord, "duration"),
        duration_type,
        dots: child_text(chord, "dots"),
        notes,
        grace,
        // Stock's TDuration has stems on half notes and on longa.
        stemless: no_stem || matches!(duration_type, Some("whole" | "breve")),
    })
}

fn native_marker(note: Node<'_, '_>) -> Result<Option<u32>, String> {
    let Some(color) = child(note, "color") else {
        return Ok(None);
    };
    let r: u8 = number(color.attribute("r"), "native note color red")?;
    let g: u8 = number(color.attribute("g"), "native note color green")?;
    let b: u8 = number(color.attribute("b"), "native note color blue")?;
    let marker = (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b);
    if r != STEM_MARKER_RED {
        return Ok(None);
    }
    if color.attribute("a").is_some_and(|alpha| alpha != "255") {
        return Err("non-opaque native stem custody marker".into());
    }
    Ok(Some(marker))
}

fn bind_stems(
    marks: &BTreeMap<u32, AuthoredStem>,
    marked_chords: &BTreeMap<ChordKey, Node<'_, '_>>,
    timing: &ScoreTiming,
    ink_custody: &mut NativeInkCustody,
) -> Result<BTreeMap<ChordKey, Direction>, String> {
    let mut owners = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut source_chords = BTreeMap::new();
    let mut visible_owners = BTreeMap::new();
    for (&key, &chord) in marked_chords {
        let signature = native_signature(chord)?;
        let chord_visible = matches!(child_text(chord, "visible"), None | Some("1"));
        let mut source_head = None;
        for note in children_named(chord, "Note") {
            let Some(marker) = native_marker(note)? else {
                continue;
            };
            let stem = marks
                .get(&marker)
                .ok_or("unknown native stem custody marker")?;
            let pitch: i32 = number(child_text(note, "pitch"), "marked native note pitch")?;
            // The marker identifies the imported voice, whose owning staff
            // can differ from the displayed staff in a cross-staff chording.
            let expected = timing.stored_pitch(stem.pitch, key.staff, stem.position)?;
            if pitch != expected || signature.grace.is_some() != stem.grace || !seen.insert(marker)
            {
                return Err(format!(
                    "native stem marker lacks unique note custody at {key:?}"
                ));
            }
            if source_head
                .replace(stem.chord_head)
                .is_some_and(|head| head != stem.chord_head)
                || source_chords
                    .insert(stem.chord_head, key)
                    .is_some_and(|owner| owner != key)
            {
                return Err(format!(
                    "native stem marker changed chord custody at {key:?}"
                ));
            }
            if chord_visible && !stem.hidden
                && matches!(child_text(note, "visible"), None | Some("1"))
            {
                visible_owners.insert(stem.chord_head, stem.direction);
                let old = ink_custody.0.insert(stem.pitched_note, NativeInkNote {
                    chord: key,
                    pitch,
                    tpc: child_text(note, "tpc").map(str::to_owned),
                });
                if old.is_some() {
                    return Err("duplicate native ink custody".into());
                }
            }
            if owners
                .insert(key, stem.direction)
                .is_some_and(|old| old != stem.direction)
            {
                return Err(format!(
                    "conflicting authored stem directions in chord {key:?}"
                ));
            }
        }
    }
    let unbound = marks
        .iter()
        .filter(|(marker, stem)| {
            !seen.contains(*marker)
                && (!stem.hidden || visible_owners.get(&stem.chord_head) != Some(&stem.direction))
        })
        .count();
    if unbound != 0 {
        return Err(format!(
            "stock import retained {}/{} authored stem markers; {unbound} without chord custody",
            seen.len(),
            marks.len()
        ));
    }
    Ok(owners)
}

fn fraction(numerator: i64, denominator: i64) -> (i64, i64) {
    let (mut a, mut b) = (numerator, denominator);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    (numerator / a, denominator / a)
}

fn layout_part(doc: &Document<'_>) -> Result<BTreeMap<ChordKey, LayoutChord>, String> {
    let part = one_part(doc)?;
    let timing = timed_part(part)?;
    let mut chords = BTreeMap::new();
    for (bar, measure) in children_named(part, "measure").enumerate() {
        let mut chord_heads = BTreeMap::new();
        let mut ordinals = BTreeMap::<(usize, usize), usize>::new();
        for element in children_named(measure, "note").filter(|note| child(*note, "rest").is_none())
        {
            let time = timing.note(element)?;
            let grace = child(element, "grace").is_some();
            let staff: usize = number(child_text(element, "staff").or(Some("1")), "layout staff")?;
            let track: usize = number(child_text(element, "voice"), "layout track")?;
            let voice = staff
                .checked_sub(1)
                .and_then(|staff| staff.checked_mul(NATIVE_VOICES_PER_STAFF))
                .and_then(|first| first.checked_add(1))
                .and_then(|first| track.checked_sub(first))
                .filter(|voice| *voice < NATIVE_VOICES_PER_STAFF)
                .ok_or("layout track is not bound to a native voice")?;
            let direction = authored_direction(element)?;
            // Stock MusicXML re-export writes playback pitch, so use the same
            // ottava normalization as for the original MusicXML import.
            let pitch = timing.stored_pitch(musicxml_pitch(element)?, staff, time.position)?;
            let mut beams = BTreeSet::new();
            for beam in children_named(element, "beam") {
                let level = number(beam.attribute("number").or(Some("1")), "beam level")?;
                let kind = beam
                    .text()
                    .ok_or("missing stock beam kind")?
                    .trim()
                    .to_owned();
                beams.insert((level, kind));
            }
            let duration = fraction(time.duration, time.divisions);
            if child(element, "chord").is_some() {
                let key: ChordKey = *chord_heads
                    .get(&time.chord_head)
                    .ok_or("layout chord without preceding note")?;
                if key.staff != staff || key.voice != voice {
                    return Err(
                        "layout chord crosses native staff or voice without identity proof".into(),
                    );
                }
                let chord: &mut LayoutChord = chords
                    .get_mut(&key)
                    .ok_or("missing preceding layout chord")?;
                if chord.grace != grace
                    || chord.duration != duration
                    || chord.direction != direction
                {
                    return Err(format!("layout chord members disagree at {key:?}"));
                }
                chord.notes.push(pitch);
                chord.beams.extend(beams);
            } else {
                let ordinal = ordinals.entry((staff, voice)).or_default();
                let key = ChordKey {
                    staff,
                    measure: bar + 1,
                    voice,
                    ordinal: *ordinal,
                };
                *ordinal += 1;
                chords.insert(
                    key,
                    LayoutChord {
                        notes: vec![pitch],
                        grace,
                        onset: fraction(time.position.1, time.divisions),
                        duration,
                        direction,
                        beams,
                    },
                );
                chord_heads.insert(time.chord_head, key);
            }
        }
    }
    for chord in chords.values_mut() {
        chord.notes.sort_unstable();
    }
    Ok(chords)
}

fn plan_stem_edits(
    marked: &BTreeMap<ChordKey, Node<'_, '_>>,
    native: &BTreeMap<ChordKey, Node<'_, '_>>,
    authored: &BTreeMap<ChordKey, Direction>,
    direct: &BTreeMap<ChordKey, LayoutChord>,
    reopened: &BTreeMap<ChordKey, LayoutChord>,
) -> Result<Vec<Edit>, String> {
    if !native.keys().eq(marked.keys())
        || !native.keys().eq(direct.keys())
        || !native.keys().eq(reopened.keys())
    {
        return Err(
            "marked import, native import and layout readbacks disagree on chord occurrences"
                .into(),
        );
    }
    let mut edits = Vec::new();
    for (&key, &chord) in native {
        let marked_chord = marked.get(&key).ok_or("missing marked native chord")?;
        let before = direct.get(&key).ok_or("missing direct layout chord")?;
        let after = reopened.get(&key).ok_or("missing reopened layout chord")?;
        let signature = native_signature(chord)?;
        let pitches: Vec<_> = signature.notes.iter().map(|note| note.0).collect();
        if signature != native_signature(*marked_chord)?
            || before.notes != pitches
            || after.notes != pitches
            || before.grace != signature.grace.is_some()
            || before.grace != after.grace
            || before.onset != after.onset
            || before.duration != after.duration
            || before.beams != after.beams
        {
            return Err(format!(
                "native timing, pitch or beam identity is not bound at {key:?}"
            ));
        }
        if signature.stemless && authored.contains_key(&key) {
            if before.direction.is_some() || after.direction.is_some() || !before.beams.is_empty() {
                return Err(format!(
                    "native stemless chord does not match the layout at {key:?}"
                ));
            }
            continue;
        }
        if !authored.contains_key(&key) || !before.beams.is_empty() {
            if before.direction != after.direction {
                return Err(format!(
                    "effective direction changed without native chord authority at {key:?}"
                ));
            }
            continue;
        }
        let expected = before
            .direction
            .ok_or_else(|| format!("missing effective standalone stem direction at {key:?}"))?;
        if let Some(existing) = child(chord, "StemDirection") {
            if child_text(chord, "StemDirection") != Some("auto") {
                if before.direction != after.direction {
                    return Err(format!(
                        "existing native stem direction changed the layout at {key:?}"
                    ));
                }
                continue;
            }
            edits.push(Edit {
                range: existing.range(),
                replacement: format!("<StemDirection>{}</StemDirection>", expected.as_xml()),
            });
        } else {
            let insertion = child(chord, "Note")
                .ok_or("missing native chord note")?
                .range()
                .start;
            edits.push(Edit {
                range: insertion..insertion,
                replacement: format!("<StemDirection>{}</StemDirection>", expected.as_xml()),
            });
        }
    }
    Ok(edits)
}

fn positive_number(parent: Node<'_, '_>, name: &'static str) -> Result<f64, String> {
    let value: f64 = number(child_text(parent, name), name)?;
    if !value.is_finite() || value <= 0.0 {
        return Err(format!("invalid physical MusicXML length {name}"));
    }
    Ok(value)
}

fn style_value(style: Node<'_, '_>, name: &'static str, value: f64) -> Result<Edit, String> {
    if !value.is_finite() {
        return Err(format!("nonfinite native style value {name}"));
    }
    let element = required_child(style, name)?;
    let text = element
        .children()
        .find(Node::is_text)
        .ok_or_else(|| format!("missing numeric native style value {name}"))?;
    Ok(Edit {
        range: text.range(),
        replacement: format!("{value:.17}"),
    })
}

fn margin(parent: Node<'_, '_>, name: &'static str) -> Result<f64, String> {
    let value: f64 = number(child_text(parent, name), name)?;
    if !value.is_finite() || value < 0.0 {
        return Err(format!("invalid physical MusicXML margin {name}"));
    }
    Ok(value)
}

fn embedded_style(source: &Document<'_>, effective_style_mss: &str) -> Result<String, String> {
    let doc = parse_xml(effective_style_mss)?;
    let root = doc.root_element();
    if !root.has_tag_name("museScore") {
        return Err("expected effective MuseScore style".into());
    }
    let style = required_child(child(root, "Score").unwrap_or(root), "Style")?;
    let Some(defaults) = child(source.root_element(), "defaults") else {
        return Ok(effective_style_mss[style.range()].to_owned());
    };
    let Some(scaling) = child(defaults, "scaling") else {
        return Ok(effective_style_mss[style.range()].to_owned());
    };
    let mm = positive_number(scaling, "millimeters")?;
    let tenths = positive_number(scaling, "tenths")?;
    let mut edits = vec![style_value(style, "spatium", mm * 10.0 / tenths)?];
    if let Some(page) = child(defaults, "page-layout") {
        let px_to_inches = |value: f64| value * mm / tenths / 25.4;
        let h = positive_number(page, "page-height")?;
        let w = positive_number(page, "page-width")?;
        let margins = required_child(page, "page-margins")?;
        if margins.attribute("type").is_some_and(|kind| kind != "both") {
            return Err(
                "separate odd/even geometry has no exact shared page-invariant binding".into(),
            );
        }
        let left = margin(margins, "left-margin")?;
        let right = margin(margins, "right-margin")?;
        let top = margin(margins, "top-margin")?;
        let bottom = margin(margins, "bottom-margin")?;
        if left + right >= w || top + bottom >= h {
            return Err("invalid MusicXML printable area".into());
        }
        for (name, value) in [
            ("pageWidth", w),
            ("pageHeight", h),
            ("pagePrintableWidth", w - left - right),
            ("pageEvenLeftMargin", left),
            ("pageOddLeftMargin", left),
            ("pageEvenTopMargin", top),
            ("pageOddTopMargin", top),
            ("pageEvenBottomMargin", bottom),
            ("pageOddBottomMargin", bottom),
        ] {
            edits.push(style_value(style, name, px_to_inches(value))?);
        }
    }
    let range = style.range();
    for edit in &mut edits {
        edit.range.start -= range.start;
        edit.range.end -= range.start;
    }
    edits_applied(&effective_style_mss[range], edits)
}

fn tempo_edits(
    score: Node<'_, '_>,
    xml: &str,
    offsets: &[TempoOffset],
) -> Result<Vec<Edit>, String> {
    let mut edits = Vec::new();
    let mut seen = BTreeSet::new();
    for offset in offsets {
        if !offset.x.is_finite()
            || !offset.y.is_finite()
            || !seen.insert((offset.native_staff, offset.measure, offset.ordinal))
        {
            return Err("invalid or duplicate bound native tempo offset".into());
        }
        let staff = children_named(score, "Staff")
            .find(|staff| {
                staff.attribute("id").and_then(|id| id.parse().ok()) == Some(offset.native_staff)
            })
            .ok_or("bound native tempo staff is missing")?;
        let measure = children_named(staff, "Measure")
            .nth(
                offset
                    .measure
                    .checked_sub(1)
                    .ok_or("invalid native tempo measure")?,
            )
            .ok_or("bound native tempo measure is missing")?;
        let tempo = children_named(measure, "voice")
            .flat_map(|voice| children_named(voice, "Tempo"))
            .nth(offset.ordinal)
            .ok_or("bound native tempo occurrence is missing")?;
        let span = if let Some(previous) = child(tempo, "offset") {
            previous.range()
        } else {
            let range = tempo.range();
            let closing = xml[range.clone()]
                .rfind("</")
                .ok_or("native Tempo has no body")?;
            let position = range.start + closing;
            position..position
        };
        edits.push(Edit {
            range: span,
            replacement: format!("<offset x=\"{:.17}\" y=\"{:.17}\"/>", offset.x, offset.y),
        });
    }
    Ok(edits)
}

/// The chord maps borrow the exact plain and marked imports used to prove custody.
/// Layout exports are only needed after this binding succeeds.
pub(super) struct BoundNativeImport<'a, 'input> {
    source: &'a Document<'input>,
    score: Node<'a, 'input>,
    marked: BTreeMap<ChordKey, Node<'a, 'input>>,
    native: BTreeMap<ChordKey, Node<'a, 'input>>,
    authored: BTreeMap<ChordKey, Direction>,
    ink_custody: NativeInkCustody,
}

impl<'a, 'input> BoundNativeImport<'a, 'input> {
    pub(super) fn bind(
        source: &'a Document<'input>,
        marked_import: &'a Document<'input>,
        native_doc: &'a Document<'input>,
    ) -> Result<Self, String> {
        let score = native_score(native_doc)?;
        let marked = native_chords(native_score(marked_import)?)?;
        let native = native_chords(score)?;
        let part = one_part(source)?;
        let timing = timed_part(part)?;
        let mut ink_custody = NativeInkCustody::default();
        let authored = bind_stems(
            &read_authored_markers(part, &timing)?, &marked, &timing, &mut ink_custody,
        )?;
        Ok(Self { source, score, marked, native, authored, ink_custody })
    }

    pub(super) fn into_ink_custody(self) -> NativeInkCustody {
        self.ink_custody
    }

    /// Writes only the native bridge. The caller still checks the direct and
    /// reopened print geometry and all final print gates.
    pub(super) fn materialize(
        &self,
        direct_layout_xml: &str,
        reopened_layout_xml: &str,
        effective_style_mss: &str,
        tempo_offsets: &[TempoOffset],
    ) -> Result<String, String> {
        let direct = layout_part(&parse_xml(direct_layout_xml)?)?;
        let reopened = layout_part(&parse_xml(reopened_layout_xml)?)?;
        let mut edits = plan_stem_edits(&self.marked, &self.native, &self.authored, &direct, &reopened)?;
        let native_mscx = self.score.document().input_text();
        edits.extend(tempo_edits(self.score, native_mscx, tempo_offsets)?);
        let style = embedded_style(self.source, effective_style_mss)?;
        let range = if let Some(existing) = child(self.score, "Style") {
            existing.range()
        } else {
            let insertion = self.score
                .children()
                .find(Node::is_element)
                .ok_or("empty native score")?
                .range()
                .start;
            insertion..insertion
        };
        edits.push(Edit {
            range,
            replacement: style,
        });
        let output = edits_applied(native_mscx, edits)?;
        parse_xml(&output)?;
        Ok(output)
    }
}

pub(super) fn beam_slot_sp(native_xml: &str) -> Option<f64> {
    let doc = parse_xml(native_xml).ok()?;
    let style = required_child(native_score(&doc).ok()?, "Style").ok()?;
    let width: f64 = required_child(style, "beamWidth").ok()?.text()?.trim().parse().ok()?;
    let distance = match required_child(style, "useWideBeams").ok()?.text()?.trim() {
        "0" => 0.75,
        "1" => 1.0,
        _ => return None,
    };
    // Stock 4.7.5 BeamLayout sets the ordinary beam center distance to
    // 3/4 or 4/4 of a spatium, then applies the same staff scale to both.
    (width.is_finite() && width > 0.0 && width < distance).then_some(distance)
}

fn ink_color(color: &str, red: u8, seen: &mut BTreeSet<u32>) -> Result<String, String> {
    let raw = color.strip_prefix('#')
        .filter(|value| value.len() == 6)
        .and_then(|value| u32::from_str_radix(value, 16).ok())
        .ok_or("invalid native H3 diagnostic color")?;
    let [_, r, g, b] = raw.to_be_bytes();
    if r != red || !seen.insert(raw) {
        return Err("unbound or repeated native H3 diagnostic color".into());
    }
    Ok(format!(r#"<color r="{r}" g="{g}" b="{b}" a="255"/>"#))
}

fn ink_insertion(node: Node<'_, '_>, xml: &str) -> Result<Range<usize>, String> {
    if child(node, "color").is_some() {
        return Err("native H3 ink already has an authored color".into());
    }
    let owned = node.range();
    let closing = xml[owned.clone()].rfind("</").ok_or("native H3 ink has no element body")?;
    let insertion = owned.start + closing;
    Ok(insertion..insertion)
}

pub(super) fn with_h3_ink_marks(
    native_xml: &str,
    custody: &NativeInkCustody,
    groups: &[&H3MixedGroup],
    marks: &[GroupMarks],
) -> Result<String, String> {
    if groups.is_empty() || groups.len() != marks.len() {
        return Err("native H3 group markers are incomplete".into());
    }
    let doc = parse_xml(native_xml)?;
    let chords = native_chords(native_score(&doc)?)?;
    if doc.descendants().any(|node| node.has_tag_name("color")
        && matches!(node.attribute("r"), Some("49" | "50")))
    {
        return Err("native score already uses the H3 witness colors".into());
    }
    let mut edits = Vec::new();
    let mut seen_colors = BTreeSet::new();
    let mut seen_chords = BTreeSet::new();
    for (group, marks) in groups.iter().zip(marks) {
        if group.attacks.is_empty() || group.attacks.len() != marks.len() {
            return Err("native H3 attack markers are incomplete".into());
        }
        for (attack, marks) in group.attacks.iter().zip(marks) {
            let Some(first) = attack.pitched_ordinals.first() else {
                return Err("native H3 attack has no source note".into());
            };
            if attack.pitched_ordinals.len() != marks.heads.len() {
                return Err("native H3 notehead markers are incomplete".into());
            }
            let key = custody.0.get(&(group.print.measure, *first))
                .ok_or("native H3 attack lost marked import custody")?.chord;
            if key.staff != usize::from(group.print.staff)
                || key.measure != group.print.measure
                || !seen_chords.insert(key)
            {
                return Err("native H3 chord is ambiguous or has moved to another staff".into());
            }
            let chord = *chords.get(&key).ok_or("native H3 chord missing from staged score")?;
            let signature = native_signature(chord)?;
            if signature.grace.is_some() || signature.stemless
                || child_text(chord, "visible") == Some("0")
                || !matches!(child_text(chord, "staffMove"), None | Some("0"))
                || signature.notes.len() != attack.pitched_ordinals.len()
            {
                return Err("native H3 chord no longer has the bound visible heads and stem".into());
            }
            let mut seen_heads = BTreeSet::new();
            for (&ordinal, color) in attack.pitched_ordinals.iter().zip(&marks.heads) {
                let locate = custody.0.get(&(group.print.measure, ordinal))
                    .ok_or("native H3 head lost marked import custody")?;
                if locate.chord != key {
                    return Err("native H3 source attack spans competing chords".into());
                }
                let mut matching = children_named(chord, "Note").filter(|note| {
                    child_text(*note, "pitch").and_then(|pitch| pitch.parse().ok()) == Some(locate.pitch)
                        && child_text(*note, "tpc") == locate.tpc.as_deref()
                });
                let note = matching.next().ok_or("native H3 pitch missing from staged chord")?;
                if matching.next().is_some() || !seen_heads.insert(note.range().start)
                    || child_text(note, "visible") == Some("0")
                {
                    return Err("ambiguous or hidden native H3 notehead".into());
                }
                edits.push(Edit {
                    range: ink_insertion(note, native_xml)?,
                    replacement: ink_color(color, 0x31, &mut seen_colors)?,
                });
            }
            let color = ink_color(&marks.stem, 0x32, &mut seen_colors)?;
            let stem = child(chord, "Stem");
            let (range, replacement) = if let Some(stem) = stem {
                (ink_insertion(stem, native_xml)?, color)
            } else {
                let start = child(chord, "Note").ok_or("native H3 chord has no Note")?
                    .range().start;
                (start..start, format!("<Stem>{color}</Stem>"))
            };
            edits.push(Edit { range, replacement });
        }
    }
    edits_applied(native_xml, edits)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn musicxml(body: &str) -> String {
        format!("<score-partwise><part>{body}</part></score-partwise>")
    }

    fn stock_xml(body: &str) -> String {
        format!(
            r#"<museScore><Score><Staff id="1"><Measure><voice>{body}</voice></Measure></Staff></Score></museScore>"#
        )
    }

    fn ottava(kind: &str, size: u32, staff: u32) -> String {
        format!(
            r#"<direction><direction-type><octave-shift type="{kind}" size="{size}"/></direction-type><staff>{staff}</staff></direction>"#
        )
    }

    fn note(stem: &str, step: &str, prefix: &str, attributes: &str) -> String {
        format!(
            "<note{attributes}>{prefix}<pitch><step>{step}</step><octave>6</octave></pitch><duration>1</duration><voice>1</voice><stem>{stem}</stem></note>"
        )
    }

    #[test]
    fn stock_ottavas_follow_their_staff_and_apply_the_post_boundary_state() {
        let c = note("up", "C", "", "");
        let lower_c = c.replace("<voice>1</voice>", "<voice>5</voice><staff>2</staff>");
        let first = ottava("down", 15, 1);
        let stop_first = ottava("stop", 15, 1);
        let replacement = ottava("down", 8, 1);
        let continued = ottava("continue", 8, 1);
        let stop = ottava("stop", 8, 1);
        let lower_start = ottava("up", 8, 2);
        let lower_stop = ottava("stop", 8, 2);
        let raw = musicxml(&format!(
            "<measure>{first}{c}{replacement}{stop_first}{c}{continued}
            <backup><duration>2</duration></backup>{lower_start}{lower_c}{lower_stop}{lower_c}</measure>
            <measure>{continued}{c}{stop}{c}</measure>",
        ));
        let doc = parse_xml(&raw).unwrap();
        let layout = layout_part(&doc).unwrap();
        let pitches: Vec<_> = layout.values().map(|chord| chord.notes[0]).collect();
        assert_eq!(pitches, [60, 72, 72, 84, 96, 84]);
    }

    fn bind_test_stems(
        source: &str,
        native: &str,
    ) -> Result<BTreeMap<ChordKey, Direction>, String> {
        let source = mark_stems(source)?;
        let doc = parse_xml(&source)?;
        let native_doc = parse_xml(native)?;
        Ok(BoundNativeImport::bind(&doc, &native_doc, &native_doc)?.authored)
    }

    #[test]
    fn stock_can_bind_a_source_chord_member_timed_by_a_rest() {
        let start = ottava("down", 8, 1);
        let stop = ottava("stop", 8, 1);
        let pitched = note("up", "C", "<chord/>", "");
        let source = musicxml(&format!(
            "<measure><forward><duration>1</duration></forward>{start}<note><rest/><duration>1</duration></note>{pitched}{stop}</measure>"
        ));
        let native = stock_xml(
            r#"<Chord><durationType>quarter</durationType><Note><pitch>72</pitch><color r="113" g="0" b="0"/></Note></Chord>"#,
        );
        assert_eq!(bind_test_stems(&source, &native).unwrap().len(), 1);
        assert!(layout_part(&parse_xml(&source).unwrap()).is_err());
    }

    #[test]
    fn bound_import_still_checks_the_reopened_layout_before_applying_the_stem() {
        let source = musicxml(&format!("<measure>{}</measure>", note("up", "C", "", "")));
        let marked_source = mark_stems(&source).unwrap();
        let plain = stock_xml("<Chord><durationType>quarter</durationType><Note><pitch>84</pitch></Note></Chord>");
        let marked = plain.replace("</pitch>", r#"</pitch><color r="113" g="0" b="0"/>"#);
        let source_doc = parse_xml(&marked_source).unwrap();
        let marked_doc = parse_xml(&marked).unwrap();
        let plain_doc = parse_xml(&plain).unwrap();
        let import = BoundNativeImport::bind(&source_doc, &marked_doc, &plain_doc).unwrap();
        let style = "<museScore><Style/></museScore>";
        let expected = plain.replace("<Staff", "<Style/><Staff")
            .replace("<Note>", "<StemDirection>up</StemDirection><Note>");
        assert_eq!(import.materialize(&source, &source, style, &[]).unwrap(), expected);
        let wrong_pitch = source.replace("<step>C</step>", "<step>D</step>");
        assert!(import.materialize(&source, &wrong_pitch, style, &[]).is_err());
    }

    #[test]
    fn missing_hidden_marker_needs_a_visible_bound_carrier_in_its_own_chord() {
        let head = note("up", "C", "", "");
        let hidden = note("up", "E", "<chord/>", r#" print-object="no""#);
        let source = musicxml(&format!("<measure>{head}{hidden}</measure>"));
        let native = stock_xml(
            r#"<Chord><durationType>quarter</durationType><Note><pitch>84</pitch><color r="113" g="0" b="0"/></Note></Chord>"#,
        );
        assert_eq!(bind_test_stems(&source, &native).unwrap().len(), 1);
        assert_eq!(
            bind_test_stems(&source.replace(" print-object=\"no\"", ""), &native).unwrap_err(),
            "stock import retained 1/2 authored stem markers; 1 without chord custody"
        );
        assert!(bind_test_stems(&source.replace("<chord/>", ""), &native).is_err());
        assert!(
            bind_test_stems(
                &source.replace(&hidden, &hidden.replace("up", "down")),
                &native
            )
            .is_err()
        );
        assert!(bind_test_stems(&source, &native.replace("<pitch>84", "<pitch>72")).is_err());
        assert!(
            bind_test_stems(
                &source,
                &native.replace("<Note>", "<Note><visible>0</visible>")
            )
            .is_err()
        );
    }

    #[test]
    fn a_stemless_whole_does_not_authorize_an_unbound_half_note() {
        let source = musicxml(&format!("<measure>{}</measure>", note("none", "C", "", "")));
        let doc = parse_xml(&source).unwrap();
        let layout = layout_part(&doc).unwrap();
        let key = *layout.keys().next().unwrap();
        let authored = BTreeMap::from([(key, Direction::Down)]);
        let native_xml = stock_xml(
            "<Chord><durationType>whole</durationType><Note><pitch>84</pitch></Note></Chord>",
        );
        let doc = parse_xml(&native_xml).unwrap();
        let native = native_chords(native_score(&doc).unwrap()).unwrap();
        assert!(
            plan_stem_edits(&native, &native, &authored, &layout, &layout)
                .unwrap()
                .is_empty()
        );
        let half_xml = native_xml.replace("whole", "half");
        let doc = parse_xml(&half_xml).unwrap();
        let native = native_chords(native_score(&doc).unwrap()).unwrap();
        assert!(matches!(
            plan_stem_edits(&native, &native, &authored, &layout, &layout),
            Err(error) if error.contains("missing effective standalone stem direction")
        ));
    }
}
