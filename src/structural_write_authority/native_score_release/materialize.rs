//! Preserve the reference print state across stock MuseScore's native serialization.
//!
//! Markers establish authored-note custody in an independent import. The two
//! layout readbacks identify the effective owner and printed direction separately;
//! an authored direction does not supersede a direction already resolved by import.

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
}

#[derive(Debug, Eq, PartialEq)]
struct NativeChord<'a> {
    duration: Option<&'a str>,
    duration_type: Option<&'a str>,
    dots: Option<&'a str>,
    notes: Vec<(i32, Option<&'a str>)>,
    grace: Option<&'a str>,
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

fn parse_xml(xml: &str) -> Result<Document<'_>, String> {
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

fn read_authored_markers(doc: &Document<'_>) -> Result<BTreeMap<u32, AuthoredStem>, String> {
    let part = one_part(doc)?;
    let mut marks = BTreeMap::new();
    for measure in children_named(part, "measure") {
        for note in children_named(measure, "note") {
            let Some(direction) = authored_direction(note)? else {
                continue;
            };
            let marker = note
                .attribute("color")
                .and_then(parse_marker)
                .ok_or("authored stem without custody marker")?;
            let old = marks.insert(
                marker,
                AuthoredStem {
                    direction,
                    pitch: musicxml_pitch(note)?,
                    grace: child(note, "grace").is_some(),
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
    Ok(NativeChord {
        duration: child_text(chord, "duration"),
        duration_type: child_text(chord, "durationType"),
        dots: child_text(chord, "dots"),
        notes,
        grace,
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
) -> Result<BTreeMap<ChordKey, Direction>, String> {
    let mut owners = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for (&key, &chord) in marked_chords {
        let signature = native_signature(chord)?;
        for note in children_named(chord, "Note") {
            let Some(marker) = native_marker(note)? else {
                continue;
            };
            let stem = marks
                .get(&marker)
                .ok_or("unknown native stem custody marker")?;
            let pitch: i32 = number(child_text(note, "pitch"), "marked native note pitch")?;
            if pitch != stem.pitch
                || signature.grace.is_some() != stem.grace
                || !seen.insert(marker)
            {
                return Err(format!(
                    "native stem marker lacks unique note custody at {key:?}"
                ));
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
    if seen.len() != marks.len() {
        return Err(format!(
            "stock import retained {}/{} authored stem markers",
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
    let mut chords = BTreeMap::new();
    let mut divisions = 1_i64;
    for (bar, measure) in children_named(part, "measure").enumerate() {
        let mut cursor = 0_i64;
        let mut previous = None;
        let mut ordinals = BTreeMap::<(usize, usize), usize>::new();
        for element in measure.children().filter(Node::is_element) {
            match element.tag_name().name() {
                "attributes" if child(element, "divisions").is_some() => {
                    let updated = number(child_text(element, "divisions"), "MusicXML divisions")?;
                    if updated <= 0 || (cursor != 0 && updated != divisions) {
                        return Err(
                            "unsupported MusicXML divisions change inside the measure".into()
                        );
                    }
                    divisions = updated;
                }
                "forward" | "backup" => {
                    let ticks: i64 =
                        number(child_text(element, "duration"), "MusicXML cursor move")?;
                    if ticks < 0 {
                        return Err("negative MusicXML cursor movement".into());
                    }
                    cursor = if element.has_tag_name("forward") {
                        cursor.checked_add(ticks)
                    } else {
                        cursor.checked_sub(ticks)
                    }
                    .filter(|cursor| *cursor >= 0)
                    .ok_or("invalid MusicXML cursor")?;
                    previous = None;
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
                    let joins_chord = child(element, "chord").is_some();
                    let onset = cursor;
                    if !joins_chord {
                        cursor = cursor
                            .checked_add(duration)
                            .ok_or("MusicXML time overflow")?;
                    }
                    if child(element, "rest").is_some() {
                        previous = None;
                        continue;
                    }
                    let staff: usize =
                        number(child_text(element, "staff").or(Some("1")), "layout staff")?;
                    let track: usize = number(child_text(element, "voice"), "layout track")?;
                    let voice = staff
                        .checked_sub(1)
                        .and_then(|staff| staff.checked_mul(NATIVE_VOICES_PER_STAFF))
                        .and_then(|first| first.checked_add(1))
                        .and_then(|first| track.checked_sub(first))
                        .filter(|voice| *voice < NATIVE_VOICES_PER_STAFF)
                        .ok_or("layout track is not bound to a native voice")?;
                    let direction = authored_direction(element)?;
                    let pitch = musicxml_pitch(element)?;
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
                    let duration = fraction(duration, divisions);
                    if joins_chord {
                        let key: ChordKey =
                            previous.ok_or("layout chord without preceding note")?;
                        if key.staff != staff || key.voice != voice {
                            return Err(
                                "layout chord crosses native staff or voice without identity proof"
                                    .into(),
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
                                onset: fraction(onset, divisions),
                                duration,
                                direction,
                                beams,
                            },
                        );
                        previous = Some(key);
                    }
                }
                _ => {}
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

/// Writes only the native bridge. Its successful output is still a proposal
/// until the caller has checked stock direct vs native A/A and all print gates.
pub(super) fn materialize(
    marked_source_xml: &str,
    marked_import_mscx: &str,
    native_mscx: &str,
    direct_layout_xml: &str,
    reopened_layout_xml: &str,
    effective_style_mss: &str,
    tempo_offsets: &[TempoOffset],
) -> Result<String, String> {
    let source = parse_xml(marked_source_xml)?;
    let marked_import = parse_xml(marked_import_mscx)?;
    let native_doc = parse_xml(native_mscx)?;
    let native_score = native_score(&native_doc)?;
    let marked = native_chords(self::native_score(&marked_import)?)?;
    let native = native_chords(native_score)?;
    let authored = bind_stems(&read_authored_markers(&source)?, &marked)?;
    let direct = layout_part(&parse_xml(direct_layout_xml)?)?;
    let reopened = layout_part(&parse_xml(reopened_layout_xml)?)?;
    let mut edits = plan_stem_edits(&marked, &native, &authored, &direct, &reopened)?;
    edits.extend(tempo_edits(native_score, native_mscx, tempo_offsets)?);
    let style = embedded_style(&source, effective_style_mss)?;
    let range = if let Some(existing) = child(native_score, "Style") {
        existing.range()
    } else {
        let insertion = native_score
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
