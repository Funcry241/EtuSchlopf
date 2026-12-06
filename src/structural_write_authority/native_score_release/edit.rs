//! Byte-preserving edits to a stock MuseScore native score for a proved rest placement.

use crate::audit_only::renderer_system_break_readback::NativePageInkOwner;
use roxmltree::{Document, Node};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::ops::Range;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Rational {
    numerator: i64,
    denominator: i64,
}

impl Rational {
    const ZERO: Self = Self {
        numerator: 0,
        denominator: 1,
    };

    fn new(numerator: i128, denominator: i128) -> Result<Self, String> {
        if denominator <= 0 {
            return Err("nonpositive native rhythm denominator".into());
        }
        let mut a = numerator.unsigned_abs();
        let mut b = denominator as u128;
        while b != 0 {
            (a, b) = (b, a % b);
        }
        let divisor = a as i128;
        let out_of_range = |_| "native rhythm exceeds exact integer range".to_owned();
        Ok(Self {
            numerator: (numerator / divisor).try_into().map_err(out_of_range)?,
            denominator: (denominator / divisor).try_into().map_err(out_of_range)?,
        })
    }

    fn plus(self, other: Self) -> Result<Self, String> {
        Self::new(
            i128::from(self.numerator) * i128::from(other.denominator)
                + i128::from(other.numerator) * i128::from(self.denominator),
            i128::from(self.denominator) * i128::from(other.denominator),
        )
    }

    fn scaled(self, numerator: i64, denominator: i64) -> Result<Self, String> {
        Self::new(
            i128::from(self.numerator) * i128::from(numerator),
            i128::from(self.denominator) * i128::from(denominator),
        )
    }
}

impl Ord for Rational {
    fn cmp(&self, other: &Self) -> Ordering {
        (i128::from(self.numerator) * i128::from(other.denominator))
            .cmp(&(i128::from(other.numerator) * i128::from(self.denominator)))
    }
}

impl PartialOrd for Rational {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum RestKind {
    Whole,
    Half,
    Quarter,
    Eighth,
    Sixteenth,
    Other,
}

#[derive(Clone, Debug)]
pub(super) struct NativeRest {
    pub(super) id: usize,
    pub(super) staff: usize,
    pub(super) measure: usize,
    pub(super) voice: usize,
    /// Absolute notated onset, in quarter notes from the first measure.
    pub(super) tick: Rational,
    pub(super) end: Rational,
    pub(super) primary: [u8; 3],
    pub(super) dot_colors: Vec<[u8; 3]>,
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) autoplace: bool,
    pub(super) align: bool,
    pub(super) visible: bool,
    pub(super) kind: RestKind,
    pub(super) displayed_staff: Option<usize>,
}

impl NativeRest {
    pub(super) fn eligible(&self) -> bool {
        self.visible && self.kind != RestKind::Other
    }

    pub(super) fn previously_eligible(&self) -> bool {
        self.voice > 1
            && matches!(
                self.kind,
                RestKind::Quarter | RestKind::Eighth | RestKind::Sixteenth
            )
    }
}

pub(super) struct NativeNotehead {
    /// Displayed staff, when the native chord's staff displacement is valid.
    pub(super) staff: Option<usize>,
    pub(super) owner_staff: usize,
    pub(super) voice: usize,
    pub(super) measure: usize,
    pub(super) tick: Rational,
    pub(super) color: [u8; 3],
    owner: ElementSpan,
    color_span: Option<Range<usize>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum RelativeSide {
    Above,
    Below,
    Ambiguous,
}

struct NativeChord {
    displayed_staff: Option<usize>,
    measure: usize,
    start: Rational,
    end: Rational,
    pitches: Option<(i32, i32)>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct NativeSegment {
    pub(super) measure: usize,
    pub(super) tick: Rational,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct NativeMeasure {
    pub(super) measure: usize,
    pub(super) tick: Rational,
    pub(super) duration: Rational,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct RestEdit {
    pub(super) id: usize,
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) autoplace: bool,
    pub(super) align: bool,
    pub(super) following: Option<SegmentReservation>,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct SegmentReservation {
    pub(super) amount: f64,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct StaffGap {
    pub(super) staff: usize,
    pub(super) measure: usize,
    pub(super) gap: f64,
}

pub(super) struct NativeScore<'source> {
    source: &'source str,
    rests: Vec<NativeRest>,
    rest_tags: Vec<RestTags>,
    rest_runs: Vec<Option<(Rational, Rational)>>,
    noteheads: Vec<NativeNotehead>,
    chords_by_voice: BTreeMap<(usize, usize), Vec<NativeChord>>,
    segments: Vec<NativeSegment>,
    segment_tags: BTreeMap<(usize, Rational), SegmentTags>,
    measures: Vec<NativeMeasure>,
    measure_tags: BTreeMap<(usize, usize), MeasureTags>,
}

struct RestTags {
    owner: ElementSpan,
    dots: Vec<DotTags>,
    color: Option<Range<usize>>,
    offset: Option<Range<usize>>,
    autoplace: Option<Range<usize>>,
    align: Option<Range<usize>>,
}

struct DotTags {
    owner: ElementSpan,
    color: Option<Range<usize>>,
}

#[derive(Default)]
struct SegmentTags {
    /// A native Segment property's XML follows its Chord/Rest rather than preceding it.
    event_ends: BTreeMap<(usize, usize), usize>,
    reserved: bool,
}

struct MeasureTags {
    head: usize,
    has_spacing: bool,
}

struct ElementSpan {
    end: usize,
    inline_close: Option<usize>,
}

impl ElementSpan {
    fn read(node: Node<'_, '_>, source: &str) -> Self {
        let span = node.range();
        let element = &source[span.clone()];
        let inline_close = (!element.ends_with("/>")).then(|| {
            span.start
                + element
                    .rfind("</")
                    .expect("roxmltree validated the closing tag")
        });
        Self {
            end: span.end,
            inline_close,
        }
    }

    fn append(&self, patches: &mut Patches, tag: &str, content: &str) -> Result<(), String> {
        match self.inline_close {
            Some(close) => patches.write(close..close, content),
            None => patches.write(self.end - 2..self.end, &format!(">{content}</{tag}>")),
        }
    }
}

#[derive(Default)]
struct Patches(BTreeMap<(usize, usize), String>);

impl Patches {
    fn write(&mut self, range: Range<usize>, value: &str) -> Result<(), String> {
        let entry = self.0.entry((range.start, range.end)).or_default();
        if range.start != range.end && !entry.is_empty() {
            return Err("ambiguous repeat edit of the same native bytes".into());
        }
        entry.push_str(value);
        Ok(())
    }

    fn finish(self, source: &str) -> Result<String, String> {
        let mut output = String::with_capacity(source.len());
        let mut previous_end = 0;
        for ((start, end), text) in self.0 {
            let unchanged = source
                .get(previous_end..start)
                .ok_or_else(|| "overlapping native score edits".to_owned())?;
            output.push_str(unchanged);
            output.push_str(&text);
            previous_end = end;
        }
        output.push_str(&source[previous_end..]);
        Ok(output)
    }
}

struct MarkColors {
    present: BTreeSet<[u8; 3]>,
    sequence: u32,
}

impl MarkColors {
    fn new(doc: &Document<'_>) -> Self {
        let present = doc
            .descendants()
            .filter_map(|node| {
                let red = node.attribute("r")?.parse().ok()?;
                let green = node.attribute("g")?.parse().ok()?;
                let blue = node.attribute("b")?.parse().ok()?;
                Some([red, green, blue])
            })
            .collect();
        Self {
            present,
            sequence: 0,
        }
    }

    fn next(&mut self) -> Result<[u8; 3], String> {
        // Step through opaque RGB values by a permutation, leaving neutral ink alone.
        while self.sequence < (1 << 24) {
            let rgb = self.sequence.wrapping_mul(0x9e_37_79).to_be_bytes();
            self.sequence += 1;
            let color = [rgb[1], rgb[2], rgb[3]];
            if (color[0] != color[1] || color[1] != color[2]) && self.present.insert(color) {
                return Ok(color);
            }
        }
        Err("native score marker colors exhausted".into())
    }
}

fn children<'a, 'xml: 'a>(
    node: Node<'a, 'xml>,
    name: &str,
) -> impl Iterator<Item = Node<'a, 'xml>> {
    node.children()
        .filter(move |child| child.has_tag_name(name))
}

fn property<'a, 'xml: 'a>(
    node: Node<'a, 'xml>,
    name: &str,
) -> Result<Option<Node<'a, 'xml>>, String> {
    let mut matching = children(node, name);
    let child = matching.next();
    if matching.next().is_some() {
        return Err(format!(
            "repeated native {} property {name}",
            node.tag_name().name()
        ));
    }
    Ok(child)
}

fn property_text<'a, 'xml: 'a>(
    node: Node<'a, 'xml>,
    name: &str,
) -> Result<Option<&'a str>, String> {
    property(node, name)?
        .map(|child| {
            child
                .text()
                .map(str::trim)
                .ok_or_else(|| format!("empty native {name}"))
        })
        .transpose()
}

fn required_text<'a, 'xml: 'a>(node: Node<'a, 'xml>, name: &str) -> Result<&'a str, String> {
    property_text(node, name)?.ok_or_else(|| format!("missing native {name}"))
}

fn displayed_staff(node: Node<'_, '_>, staff: usize) -> Result<Option<usize>, String> {
    Ok(match property(node, "staffMove")? {
        None => Some(staff),
        Some(displacement) => displacement
            .text()
            .and_then(|value| value.trim().parse::<isize>().ok())
            .and_then(|displacement| staff.checked_add_signed(displacement)),
    })
}

fn positive_integer(value: &str) -> Result<i64, String> {
    value
        .parse()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| format!("invalid native positive integer: {value}"))
}

fn whole_note_fraction(value: &str) -> Result<Rational, String> {
    let (numerator, denominator) = value.split_once('/').unwrap_or((value, "1"));
    let numerator: i64 = numerator
        .parse()
        .map_err(|_| format!("invalid native fraction: {value}"))?;
    Rational::new(
        i128::from(numerator) * 4,
        i128::from(positive_integer(denominator)?),
    )
}

fn optional_flag(node: Node<'_, '_>, name: &str, default: bool) -> Result<bool, String> {
    match property_text(node, name)? {
        None => Ok(default),
        Some("0") => Ok(false),
        Some("1") => Ok(true),
        Some(_) => Err(format!("invalid native Boolean property {name}")),
    }
}

fn real_number(value: &str) -> Result<f64, String> {
    value
        .parse()
        .ok()
        .filter(|number: &f64| number.is_finite())
        .ok_or_else(|| format!("invalid finite native layout number: {value}"))
}

fn measure_duration(
    measure: Node<'_, '_>,
    current_meter: &mut Rational,
) -> Result<Rational, String> {
    let signatures: Vec<_> = children(measure, "voice")
        .flat_map(|voice| children(voice, "TimeSig"))
        .collect();
    if let Some(signature) = signatures.first() {
        if signatures.len() != 1
            || property(*signature, "stretchN")?.is_some()
            || property(*signature, "stretchD")?.is_some()
        {
            return Err("ambiguous native time signature".into());
        }
        let numerator = positive_integer(required_text(*signature, "sigN")?)?;
        let denominator = positive_integer(required_text(*signature, "sigD")?)?;
        *current_meter = Rational::new(i128::from(numerator) * 4, i128::from(denominator))?;
    }
    let duration = measure
        .attribute("len")
        .map(whole_note_fraction)
        .transpose()?
        .unwrap_or(*current_meter);
    if duration <= Rational::ZERO {
        return Err("empty native measure".into());
    }
    Ok(duration)
}

fn rhythmic_duration(
    event: Node<'_, '_>,
    measure_duration: Rational,
    tuplets: &[(i64, i64)],
) -> Result<(Rational, RestKind, usize), String> {
    let (whole_fraction, kind) = match required_text(event, "durationType")? {
        "measure" => (None, RestKind::Other),
        "long" | "longa" => (Some("4"), RestKind::Other),
        "breve" => (Some("2"), RestKind::Other),
        "whole" => (Some("1"), RestKind::Whole),
        "half" => (Some("1/2"), RestKind::Half),
        "quarter" => (Some("1/4"), RestKind::Quarter),
        "eighth" => (Some("1/8"), RestKind::Eighth),
        "16th" => (Some("1/16"), RestKind::Sixteenth),
        "32nd" => (Some("1/32"), RestKind::Other),
        "64th" => (Some("1/64"), RestKind::Other),
        "128th" => (Some("1/128"), RestKind::Other),
        "256th" => (Some("1/256"), RestKind::Other),
        "512th" => (Some("1/512"), RestKind::Other),
        "1024th" => (Some("1/1024"), RestKind::Other),
        name => return Err(format!("unsupported native duration {name}")),
    };
    let dots = property_text(event, "dots")?
        .unwrap_or("0")
        .parse::<usize>()
        .ok()
        .filter(|dots| *dots <= 4)
        .ok_or_else(|| "invalid native augmentation dot count".to_owned())?;
    let duration = match (property_text(event, "duration")?, whole_fraction) {
        (Some(text), _) => whole_note_fraction(text)?,
        (None, Some(fraction)) => {
            let denominator = 1_i64 << dots;
            whole_note_fraction(fraction)?.scaled(2 * denominator - 1, denominator)?
        }
        (None, None) => measure_duration,
    };
    if duration <= Rational::ZERO {
        return Err("nonpositive native Chord/Rest duration".into());
    }
    let duration = tuplets
        .iter()
        .try_fold(duration, |duration, &(normal, actual)| {
            duration.scaled(normal, actual)
        })?;
    Ok((duration, kind, dots))
}

fn is_grace(event: Node<'_, '_>) -> bool {
    event.children().filter(Node::is_element).any(|child| {
        matches!(
            child.tag_name().name(),
            "acciaccatura"
                | "appoggiatura"
                | "grace4"
                | "grace8"
                | "grace16"
                | "grace32"
                | "grace8after"
                | "grace16after"
                | "grace32after"
        )
    })
}

fn color_element([r, g, b]: [u8; 3]) -> String {
    format!("<color r=\"{r}\" g=\"{g}\" b=\"{b}\" a=\"255\"/>")
}

fn replace_or_append(
    patches: &mut Patches,
    existing: &Option<Range<usize>>,
    append: &mut String,
    tag_xml: &str,
) -> Result<(), String> {
    if let Some(existing) = existing {
        patches.write(existing.clone(), tag_xml)?;
    } else {
        append.push_str(tag_xml);
    }
    Ok(())
}

impl<'source> NativeScore<'source> {
    pub(super) fn parse(source: &'source str) -> Result<Self, String> {
        let doc =
            Document::parse(source).map_err(|error| format!("invalid native MSCX: {error}"))?;
        let root = doc.root_element();
        if !root.has_tag_name("museScore") {
            return Err("missing native museScore root".into());
        }
        let score = property(root, "Score")?.ok_or_else(|| "missing native Score".to_owned())?;
        if property(score, "Score")?.is_some() {
            return Err("native score contains separate parts with independent layout".into());
        }
        let division = positive_integer(required_text(score, "Division")?)?;
        let mut result = Self {
            source,
            rests: Vec::new(),
            rest_tags: Vec::new(),
            rest_runs: Vec::new(),
            noteheads: Vec::new(),
            chords_by_voice: BTreeMap::new(),
            segments: Vec::new(),
            segment_tags: BTreeMap::new(),
            measures: Vec::new(),
            measure_tags: BTreeMap::new(),
        };
        let mut colors = MarkColors::new(&doc);
        let mut staff_count = 0;
        for (index, staff) in children(score, "Staff").enumerate() {
            let ordinal = index + 1;
            if staff.attribute("id").and_then(|id| id.parse().ok()) != Some(ordinal) {
                return Err("ambiguous native staff numbering".into());
            }
            result.read_staff(staff, ordinal, division, &mut colors)?;
            staff_count = ordinal;
        }
        if result.measures.is_empty() {
            return Err("missing native score measures".into());
        }
        let rest_onsets: BTreeSet<_> = result
            .rests
            .iter()
            .filter(|rest| rest.eligible())
            .map(|rest| (rest.measure, rest.tick))
            .collect();
        result
            .noteheads
            .retain(|head| rest_onsets.contains(&(head.measure, head.tick)));
        // Keep the rest and dot inventory unchanged. Head colors follow it,
        // in score order, both in the neutral score and after reopening.
        for head in &mut result.noteheads {
            head.staff = head.staff.filter(|staff| (1..=staff_count).contains(staff));
            head.color = colors.next()?;
        }
        for rest in &mut result.rests {
            rest.displayed_staff = rest
                .displayed_staff
                .filter(|staff| (1..=staff_count).contains(staff));
        }
        result.rest_runs = result.contiguous_rest_runs();
        result.segments = result
            .segment_tags
            .keys()
            .map(|&(measure, tick)| NativeSegment { measure, tick })
            .collect();
        Ok(result)
    }

    fn read_staff(
        &mut self,
        staff: Node<'_, '_>,
        staff_ordinal: usize,
        division: i64,
        colors: &mut MarkColors,
    ) -> Result<(), String> {
        let mut meter = whole_note_fraction("1")?;
        let mut onset = Rational::ZERO;
        let mut measure_count = 0;
        for measure in children(staff, "Measure") {
            measure_count += 1;
            let duration = measure_duration(measure, &mut meter)?;
            let info = NativeMeasure {
                measure: measure_count,
                tick: onset,
                duration,
            };
            if staff_ordinal == 1 {
                self.measures.push(info);
            } else if self.measures.get(measure_count - 1) != Some(&info) {
                return Err(format!(
                    "native staves disagree on measure {measure_count} rhythm"
                ));
            }
            let insertion = measure
                .first_child()
                .ok_or_else(|| "empty native measure element".to_owned())?
                .range()
                .start;
            self.measure_tags.insert(
                (staff_ordinal, measure_count),
                MeasureTags {
                    head: insertion,
                    has_spacing: measure.children().any(|child| {
                        child.is_element()
                            && matches!(
                                child.tag_name().name(),
                                "vspacerUp" | "vspacerDown" | "vspacerFixed"
                            )
                    }),
                },
            );
            for (voice_index, voice) in children(measure, "voice").enumerate() {
                let staff_voice = (staff_ordinal, voice_index + 1);
                self.read_voice(voice, staff_voice, info, division, colors)?;
            }
            onset = onset.plus(duration)?;
        }
        if measure_count != self.measures.len() {
            return Err("native staves have different measure counts".into());
        }
        Ok(())
    }

    fn read_voice(
        &mut self,
        voice: Node<'_, '_>,
        (staff, voice_ordinal): (usize, usize),
        measure: NativeMeasure,
        division: i64,
        colors: &mut MarkColors,
    ) -> Result<(), String> {
        let mut tick = measure.tick;
        let end = measure.tick.plus(measure.duration)?;
        let mut tuplets = Vec::new();
        let mut previous = None;
        for event in voice.children().filter(Node::is_element) {
            match event.tag_name().name() {
                "location" => {
                    if event
                        .children()
                        .any(|child| child.is_element() && !child.has_tag_name("fractions"))
                    {
                        return Err("unsupported native cursor location".into());
                    }
                    tick = tick.plus(whole_note_fraction(required_text(event, "fractions")?)?)?;
                    previous = None;
                }
                "tick" => {
                    let value: i64 = event
                        .text()
                        .unwrap_or("")
                        .trim()
                        .parse()
                        .map_err(|_| "invalid native absolute tick".to_owned())?;
                    tick = Rational::new(i128::from(value), i128::from(division))?;
                    previous = None;
                }
                "Tuplet" => {
                    tuplets.push((
                        positive_integer(required_text(event, "normalNotes")?)?,
                        positive_integer(required_text(event, "actualNotes")?)?,
                    ));
                    previous = None;
                }
                "endTuplet" => {
                    tuplets
                        .pop()
                        .ok_or_else(|| "unmatched native endTuplet".to_owned())?;
                    previous = None;
                }
                "Segment" => {
                    let key = previous.ok_or_else(|| {
                        "native segment property has ambiguous Chord/Rest ownership".to_owned()
                    })?;
                    self.segment_tags.entry(key).or_default().reserved = true;
                }
                "Chord" | "Rest" => {
                    if is_grace(event) {
                        previous = None;
                        continue;
                    }
                    let (duration, kind, dots) =
                        rhythmic_duration(event, measure.duration, &tuplets)?;
                    let next = tick.plus(duration)?;
                    if tick < measure.tick || tick >= end || next > end {
                        return Err(format!(
                            "native rhythmic event escapes measure {} staff {staff} voice {voice_ordinal}",
                            measure.measure
                        ));
                    }
                    let key = (measure.measure, tick);
                    let segment = self.segment_tags.entry(key).or_default();
                    if segment
                        .event_ends
                        .insert((staff, voice_ordinal), event.range().end)
                        .is_some()
                    {
                        return Err(
                            "ambiguous native events at the same staff, voice and tick".into()
                        );
                    }
                    previous = Some(key);
                    if event.has_tag_name("Rest") {
                        self.read_rest(
                            event,
                            (staff, measure.measure, voice_ordinal),
                            (tick, next),
                            (kind, dots),
                            colors,
                        )?;
                    } else {
                        self.read_noteheads(
                            event,
                            (staff, measure.measure, voice_ordinal),
                            (tick, next),
                        )?;
                    }
                    tick = next;
                }
                _ => {}
            }
        }
        if !tuplets.is_empty() {
            return Err("unterminated native tuplet".into());
        }
        Ok(())
    }

    fn read_rest(
        &mut self,
        node: Node<'_, '_>,
        (staff, measure, voice): (usize, usize, usize),
        (tick, end): (Rational, Rational),
        (kind, dots): (RestKind, usize),
        colors: &mut MarkColors,
    ) -> Result<(), String> {
        let offset = property(node, "offset")?;
        let (x, y) = match offset {
            Some(offset) => (
                real_number(
                    offset
                        .attribute("x")
                        .ok_or_else(|| "missing native rest offset x".to_owned())?,
                )?,
                real_number(
                    offset
                        .attribute("y")
                        .ok_or_else(|| "missing native rest offset y".to_owned())?,
                )?,
            ),
            None => (0.0, 0.0),
        };
        let mut dot_tags = Vec::new();
        for dot in children(node, "NoteDot") {
            dot_tags.push(DotTags {
                owner: ElementSpan::read(dot, self.source),
                color: property(dot, "color")?.map(|child| child.range()),
            });
        }
        if dot_tags.len() > dots {
            return Err("more native NoteDot elements than rhythmic dots".into());
        }
        self.rests.push(NativeRest {
            id: self.rests.len(),
            staff,
            measure,
            voice,
            tick,
            end,
            primary: colors.next()?,
            dot_colors: (0..dots).map(|_| colors.next()).collect::<Result<_, _>>()?,
            x,
            y,
            autoplace: optional_flag(node, "autoplace", true)?,
            align: optional_flag(node, "alignWithOtherRests", true)?,
            visible: optional_flag(node, "visible", true)?,
            kind,
            displayed_staff: displayed_staff(node, staff)?,
        });
        self.rest_tags.push(RestTags {
            owner: ElementSpan::read(node, self.source),
            dots: dot_tags,
            color: property(node, "color")?.map(|child| child.range()),
            offset: offset.map(|child| child.range()),
            autoplace: property(node, "autoplace")?.map(|child| child.range()),
            align: property(node, "alignWithOtherRests")?.map(|child| child.range()),
        });
        Ok(())
    }

    fn read_noteheads(
        &mut self,
        chord: Node<'_, '_>,
        (staff, measure, voice): (usize, usize, usize),
        (tick, end): (Rational, Rational),
    ) -> Result<(), String> {
        if !optional_flag(chord, "visible", true)? {
            return Ok(());
        }
        let displayed_staff = displayed_staff(chord, staff)?;
        let mut pitches = None::<(i32, i32)>;
        let mut missing_pitch = false;
        let first = self.noteheads.len();
        for note in children(chord, "Note") {
            if optional_flag(note, "visible", true)? {
                if let Some(pitch) =
                    property_text(note, "pitch")?.and_then(|value| value.parse::<i32>().ok())
                {
                    pitches = Some(pitches.map_or((pitch, pitch), |(low, high)| {
                        (low.min(pitch), high.max(pitch))
                    }));
                } else {
                    missing_pitch = true;
                }
                self.noteheads.push(NativeNotehead {
                    staff: displayed_staff,
                    owner_staff: staff,
                    measure,
                    tick,
                    voice,
                    color: [0; 3],
                    owner: ElementSpan::read(note, self.source),
                    color_span: property(note, "color")?.map(|child| child.range()),
                });
            }
        }
        if self.noteheads.len() > first {
            self.chords_by_voice
                .entry((staff, voice))
                .or_default()
                .push(NativeChord {
                    displayed_staff,
                    measure,
                    start: tick,
                    end,
                    pitches: if missing_pitch { None } else { pitches },
                });
        }
        Ok(())
    }

    fn contiguous_rest_runs(&self) -> Vec<Option<(Rational, Rational)>> {
        let mut tracks = BTreeMap::<_, Vec<_>>::new();
        for rest in &self.rests {
            tracks
                .entry((rest.staff, rest.voice))
                .or_default()
                .push(rest);
        }
        let mut runs = vec![None; self.rests.len()];
        for track in tracks.values_mut() {
            track.sort_by_key(|rest| rest.tick);
            if track.windows(2).any(|pair| pair[0].end > pair[1].tick) {
                continue;
            }
            for run in track.chunk_by(|a, b| {
                a.visible && b.visible && a.displayed_staff == b.displayed_staff && a.end == b.tick
            }) {
                if let (Some(first), Some(last)) = (run.first(), run.last())
                    && first.visible
                {
                    for rest in run {
                        runs[rest.id] = Some((first.tick, last.end));
                    }
                }
            }
        }
        runs
    }

    pub(super) fn relative_side(
        &self,
        rest: &NativeRest,
        head: &NativeNotehead,
    ) -> Option<RelativeSide> {
        let staff = rest.displayed_staff?;
        let voice = (rest.staff, rest.voice);
        let peer_voice = (head.owner_staff, head.voice);
        if head.staff != Some(staff)
            || head.measure != rest.measure
            || head.tick != rest.tick
            || voice == peer_voice
        {
            return None;
        }
        let Some((start, end)) = self.rest_runs[rest.id] else {
            return Some(RelativeSide::Ambiguous);
        };
        let own = self.chords_by_voice.get(&voice)?;
        let peer = self.chords_by_voice.get(&peer_voice)?;
        if own
            .iter()
            .any(|chord| chord.start < end && start < chord.end)
        {
            return Some(RelativeSide::Ambiguous);
        }
        let mut side = None;
        for before in [true, false] {
            let mut adjacent = own.iter().filter(|chord| {
                if before {
                    chord.end == start
                } else {
                    chord.start == end
                }
            });
            let Some(chord) = adjacent.next() else {
                continue;
            };
            if adjacent.next().is_some() || chord.displayed_staff != Some(staff) {
                return Some(RelativeSide::Ambiguous);
            }
            // Compare the same two lines while they actually sound together,
            // not the pitches of two events from different onsets.
            let mut sounding = peer
                .iter()
                .filter(|other| other.start <= chord.start && chord.start < other.end);
            let Some(other) = sounding.next() else {
                continue;
            };
            if sounding.next().is_some()
                || other.displayed_staff != Some(staff)
                || other.measure != chord.measure
            {
                return Some(RelativeSide::Ambiguous);
            }
            let (Some((low, high)), Some((other_low, other_high))) = (chord.pitches, other.pitches)
            else {
                return Some(RelativeSide::Ambiguous);
            };
            let witness = if low > other_high {
                RelativeSide::Above
            } else if high < other_low {
                RelativeSide::Below
            } else {
                // Interleaved head pitches warrant neither side at this
                // endpoint. Another strict witness may establish the order.
                continue;
            };
            if side.is_some_and(|old| old != witness) {
                return Some(RelativeSide::Ambiguous);
            }
            side = Some(witness);
        }
        side
    }

    pub(super) fn rests(&self) -> &[NativeRest] {
        &self.rests
    }

    pub(super) fn in_same_measure_rest_run(&self, left: usize, right: usize) -> bool {
        let a = &self.rests[left];
        let b = &self.rests[right];
        a.measure == b.measure
            && (a.staff, a.voice, a.displayed_staff) == (b.staff, b.voice, b.displayed_staff)
            && self.rest_runs[left].is_some()
            && self.rest_runs[left] == self.rest_runs[right]
    }

    pub(super) fn noteheads(&self) -> &[NativeNotehead] {
        &self.noteheads
    }

    pub(super) fn segments(&self) -> &[NativeSegment] {
        &self.segments
    }

    pub(super) fn measures(&self) -> &[NativeMeasure] {
        &self.measures
    }

    fn mark_visible_rests(&self, patches: &mut Patches) -> Result<(), String> {
        for (rest, tags) in self
            .rests
            .iter()
            .zip(&self.rest_tags)
            .filter(|(rest, _)| rest.visible)
        {
            let mut add_to_rest = String::new();
            replace_or_append(
                patches,
                &tags.color,
                &mut add_to_rest,
                &color_element(rest.primary),
            )?;
            for (ordinal, color) in rest.dot_colors.iter().copied().enumerate() {
                let xml = color_element(color);
                if let Some(dot) = tags.dots.get(ordinal) {
                    let mut add_to_dot = String::new();
                    replace_or_append(patches, &dot.color, &mut add_to_dot, &xml)?;
                    if !add_to_dot.is_empty() {
                        dot.owner.append(patches, "NoteDot", &add_to_dot)?;
                    }
                } else {
                    write!(&mut add_to_rest, "<NoteDot>{xml}</NoteDot>")
                        .expect("writing to String is infallible");
                }
            }
            if !add_to_rest.is_empty() {
                tags.owner.append(patches, "Rest", &add_to_rest)?;
            }
        }
        Ok(())
    }

    pub(super) fn marked(&self) -> Result<String, String> {
        let mut patches = Patches::default();
        self.mark_visible_rests(&mut patches)?;
        for head in &self.noteheads {
            let mut add_to_note = String::new();
            replace_or_append(
                &mut patches,
                &head.color_span,
                &mut add_to_note,
                &color_element(head.color),
            )?;
            if !add_to_note.is_empty() {
                head.owner.append(&mut patches, "Note", &add_to_note)?;
            }
        }
        patches.finish(self.source)
    }

    pub(super) fn marked_for_page_clearance(
        &self,
    ) -> Result<(String, BTreeMap<[u8; 3], NativePageInkOwner>), String> {
        let doc = Document::parse(self.source).map_err(|error| error.to_string())?;
        let score = property(doc.root_element(), "Score")?
            .ok_or_else(|| "missing native Score for page ink ownership".to_owned())?;
        if children(score, "Staff").count() != 2 {
            return Err("page ink ownership requires a bound native grand staff".into());
        }
        let owner = |measure, display| {
            let staff = match display {
                Some(1) => 1,
                Some(2) => 2,
                _ => return Err("unbound displayed staff in native page ink".to_owned()),
            };
            Ok(NativePageInkOwner { measure, staff })
        };
        let mut patches = Patches::default();
        let mut owners = BTreeMap::new();
        let mut colors = MarkColors::new(&doc);
        self.mark_visible_rests(&mut patches)?;
        for rest in self.rests.iter().filter(|rest| rest.visible) {
            let ink = owner(rest.measure, rest.displayed_staff)?;
            for color in std::iter::once(rest.primary).chain(rest.dot_colors.iter().copied()) {
                colors.present.insert(color);
                owners.insert(color, ink);
            }
        }

        let mut mark = |node: Node<'_, '_>, ink| -> Result<(), String> {
            let color = colors.next()?;
            let mut append = String::new();
            let existing = property(node, "color")?.map(|child| child.range());
            replace_or_append(&mut patches, &existing, &mut append, &color_element(color))?;
            if !append.is_empty() {
                ElementSpan::read(node, self.source).append(
                    &mut patches,
                    node.tag_name().name(),
                    &append,
                )?;
            }
            owners.insert(color, ink);
            Ok(())
        };

        // The rest-placement inventory has heads only at eligible rest onsets.
        // Here every printed head and explicit accidental needs its own witness.
        for (index, staff) in children(score, "Staff").enumerate() {
            for (index_in_staff, measure) in children(staff, "Measure").enumerate() {
                for chord in children(measure, "voice").flat_map(|voice| children(voice, "Chord")) {
                    if !optional_flag(chord, "visible", true)? {
                        continue;
                    }
                    let ink = owner(index_in_staff + 1, displayed_staff(chord, index + 1)?)?;
                    for note in children(chord, "Note") {
                        if !optional_flag(note, "visible", true)? {
                            continue;
                        }
                        if property(note, "staffMove")?.is_some() {
                            return Err("unbound per-note staff move in native page ink".into());
                        }
                        mark(note, ink)?;
                        if let Some(accidental) = property(note, "Accidental")?
                            && optional_flag(accidental, "visible", true)?
                        {
                            mark(accidental, ink)?;
                        }
                    }
                }
            }
        }
        Ok((patches.finish(self.source)?, owners))
    }

    /// Keep a rest in the stock renderer's autoplace pass. An x adjustment in
    /// that pass also changes segment spacing, so reserve the same amount at
    /// the rest and release it at the next rhythmic segment in the same voice.
    /// Both deltas are in native staff spaces. The rendered trial must still
    /// prove the resulting displacement and preservation of foreign ink.
    pub(super) fn retained_autoplace_edit(
        &self,
        id: usize,
        dx: f64,
        dy: f64,
    ) -> Result<RestEdit, String> {
        let rest = self
            .rests
            .get(id)
            .ok_or_else(|| format!("unknown native rest {id}"))?;
        let x = rest.x + dx;
        let y = rest.y + dy;
        if !rest.eligible() || !rest.autoplace || !x.is_finite() || !y.is_finite() {
            return Err(format!("native rest {id} cannot retain autoplace"));
        }
        let following = (x != rest.x).then_some(SegmentReservation { amount: x - rest.x });
        Ok(RestEdit {
            id,
            x,
            y,
            autoplace: true,
            align: false,
            following,
        })
    }

    pub(super) fn apply(
        &self,
        rest_edits: &[RestEdit],
        gaps: &[StaffGap],
    ) -> Result<String, String> {
        let mut patches = Patches::default();
        let mut edited_rests = BTreeSet::new();
        let mut reserved_segments = BTreeSet::new();
        for edit in rest_edits {
            let rest = self
                .rests
                .get(edit.id)
                .ok_or_else(|| format!("unknown native rest {}", edit.id))?;
            if !rest.eligible()
                || !edited_rests.insert(edit.id)
                || !edit.x.is_finite()
                || !edit.y.is_finite()
            {
                return Err(format!(
                    "invalid or repeated native rest adjustment {}",
                    edit.id
                ));
            }
            let tags = &self.rest_tags[edit.id];
            let mut additional = String::new();
            if (edit.x, edit.y) != (rest.x, rest.y) {
                let offset = format!("<offset x=\"{}\" y=\"{}\"/>", edit.x, edit.y);
                replace_or_append(&mut patches, &tags.offset, &mut additional, &offset)?;
            }
            if edit.autoplace != rest.autoplace {
                let autoplace = format!("<autoplace>{}</autoplace>", u8::from(edit.autoplace));
                replace_or_append(&mut patches, &tags.autoplace, &mut additional, &autoplace)?;
            }
            if edit.align != rest.align {
                let align = format!(
                    "<alignWithOtherRests>{}</alignWithOtherRests>",
                    u8::from(edit.align)
                );
                replace_or_append(&mut patches, &tags.align, &mut additional, &align)?;
            }
            if !additional.is_empty() {
                tags.owner.append(&mut patches, "Rest", &additional)?;
            }
            if let Some(reservation) = edit.following {
                if !reservation.amount.is_finite() || reservation.amount == 0.0 {
                    return Err("invalid native segment reservation".into());
                }
                let current = (rest.measure, rest.tick);
                let measure = self.measures[rest.measure - 1];
                let measure_end = (rest.measure, measure.tick.plus(measure.duration)?);
                use std::ops::Bound::Excluded;
                let (&following, _) = self
                    .segment_tags
                    .range((Excluded(current), Excluded(measure_end)))
                    .next()
                    .ok_or_else(|| {
                        "native rest has no following segment in its measure".to_owned()
                    })?;
                for (key, amount) in [
                    (current, reservation.amount),
                    (following, -reservation.amount),
                ] {
                    let span = &self.segment_tags[&key];
                    if !reserved_segments.insert(key) || span.reserved {
                        return Err("existing or overlapping native segment reservation".into());
                    }
                    let anchor = if key == current {
                        tags.owner.end
                    } else {
                        *span
                            .event_ends
                            .get(&(rest.staff, rest.voice))
                            .ok_or_else(|| {
                                "following native segment has no event in the rest's own voice"
                                    .to_owned()
                            })?
                    };
                    patches.write(
                        anchor..anchor,
                        &format!("<Segment><leadingSpace>{amount}</leadingSpace></Segment>"),
                    )?;
                }
            }
        }
        let mut spaced_measures = BTreeSet::new();
        for gap in gaps {
            let key = (gap.staff, gap.measure);
            let measure = self
                .measure_tags
                .get(&key)
                .ok_or_else(|| "unknown native staff gap anchor".to_owned())?;
            if !spaced_measures.insert(key)
                || measure.has_spacing
                || !gap.gap.is_finite()
                || gap.gap < 0.0
            {
                return Err("invalid, existing or repeated native staff gap".into());
            }
            patches.write(
                measure.head..measure.head,
                &format!("<vspacerFixed>{}</vspacerFixed>", gap.gap),
            )?;
        }
        patches.finish(self.source)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_markers_bind_all_visible_glyph_sources_to_their_displayed_staff() {
        let fixture = r#"<museScore><Score><Division>480</Division>
            <Staff id="1"><Measure><voice>
                <Rest><durationType>quarter</durationType><dots>1</dots></Rest>
            </voice></Measure></Staff>
            <Staff id="2"><Measure><voice>
                <Chord><durationType>quarter</durationType><Note><pitch>60</pitch></Note></Chord>
                <Chord><durationType>quarter</durationType><staffMove>-1</staffMove><Note>
                    <pitch>62</pitch><Accidental><subtype>accidentalNatural</subtype></Accidental>
                </Note></Chord>
            </voice></Measure></Staff>
        </Score></museScore>"#;
        let score = NativeScore::parse(fixture).unwrap();
        assert_eq!(score.noteheads().len(), 1);
        let (marked, owners) = score.marked_for_page_clearance().unwrap();
        assert_eq!(owners.len(), 5);
        let doc = Document::parse(&marked).unwrap();
        let ink = |node| {
            let color = property(node, "color").unwrap().unwrap();
            owners[&["r", "g", "b"].map(|key| color.attribute(key).unwrap().parse().unwrap())]
        };
        let rest = doc
            .descendants()
            .find(|node| node.has_tag_name("Rest"))
            .unwrap();
        assert_eq!(ink(rest).staff, 1);
        assert_eq!(ink(property(rest, "NoteDot").unwrap().unwrap()), ink(rest));
        let mut notes = doc.descendants().filter(|node| node.has_tag_name("Note"));
        assert_eq!(ink(notes.next().unwrap()).staff, 2);
        let moved = notes.next().unwrap();
        assert_eq!(ink(moved).staff, 1);
        assert_eq!(
            ink(property(moved, "Accidental").unwrap().unwrap()),
            ink(moved)
        );
        let unsupported = fixture.replace(
            "<pitch>62</pitch>",
            "<pitch>62</pitch><staffMove>1</staffMove>",
        );
        assert!(
            NativeScore::parse(&unsupported)
                .unwrap()
                .marked_for_page_clearance()
                .is_err()
        );
    }

    #[test]
    fn interleaved_pitches_do_not_override_a_strict_voice_order_witness() {
        let chord = |pitches: &[i32]| {
            let mut xml = String::from("<Chord><durationType>quarter</durationType>");
            for pitch in pitches {
                write!(xml, "<Note><pitch>{pitch}</pitch></Note>").unwrap();
            }
            xml.push_str("</Chord>");
            xml
        };
        let side = |after| {
            let xml = format!(
                r#"<museScore><Score><Division>480</Division><Staff id="1"><Measure>
                <voice>{}{}{}</voice>
                <voice>{}<Rest><durationType>quarter</durationType></Rest>{}</voice>
                </Measure></Staff></Score></museScore>"#,
                chord(&[44]),
                chord(&[49]),
                chord(&[49, 52, 58]),
                chord(&[56]),
                chord(&[after]),
            );
            let score = NativeScore::parse(&xml).unwrap();
            score.relative_side(&score.rests()[0], &score.noteheads()[0])
        };
        assert_eq!(side(54), Some(RelativeSide::Above));
        assert_eq!(side(43), Some(RelativeSide::Ambiguous));
    }
}
