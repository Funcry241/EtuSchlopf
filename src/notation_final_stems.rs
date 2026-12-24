use crate::clef_readability_observation::{ClefPitchObservation, PianoClef, observe_written_pitch};
use roxmltree::{Document, Node};
use std::collections::{BTreeMap, BTreeSet};

#[path = "notation_final_stems_tie_chain.rs"]
mod tie_chain;

#[path = "notation_bounded_lines.rs"]
mod bounded_lines;
pub(crate) use bounded_lines::{timed_rest_clefs};


pub(super) type StemEdit = (usize, usize, &'static str);

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum Direction {
    Up,
    Down,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct H3PrintGroup {
    pub(crate) measure: usize,
    pub(crate) staff: u8,
    pub(crate) pitched_ordinals: Vec<usize>,
    pub(crate) direction: Direction,
    pub(crate) beamed: bool,
}

pub(super) struct H3StemProposal {
    pub(super) edits: Vec<StemEdit>,
    pub(super) groups: Vec<H3PrintGroup>,
}

impl Direction {
    fn xml(self) -> &'static str {
        match self {
            Self::Up => "<stem>up</stem>",
            Self::Down => "<stem>down</stem>",
        }
    }

    fn opposite(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
        }
    }

    fn outward(self, distance: i64) -> i64 {
        match self {
            Self::Up => distance,
            Self::Down => -distance,
        }
    }
}

struct Head {
    distance: i64,
    stem: Option<StemEdit>,
    written_pitch: Option<i64>,
    ties: Option<StemTies>,
    source: (usize, usize),
    ordinary_stem: bool,
    unflagged_stem: bool,
}

struct Attack<'a> {
    start: i64,
    end: i64,
    anchor_end: i64,
    staff: usize,
    voice: &'a str,
    beam: Option<&'a str>,
    beam_levels: Option<[Option<&'a str>; 8]>,
    flagged: bool,
    single_span: bool,
    ordinary_beam_levels: Option<i64>,
    tie: Option<TieEndpoint>,
    clef: Option<PianoClef>,
    h2b_clef: Option<PianoClef>,
    short_chord_member: bool,
    isolation_supported: bool,
    has_chord_members: bool,
    heads: Vec<Head>,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum TieEndpoint {
    Start(i32),
    Stop(i32),
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct TieSides {
    start: Option<u32>,
    stop: Option<u32>,
}

#[derive(Clone, Copy)]
struct StemTies {
    sides: TieSides,
    alteration: i32,
}

fn tie_sides<'a, 'input: 'a>(marks: impl Iterator<Item = Node<'a, 'input>>) -> Option<TieSides> {
    let mut sides = TieSides::default();
    for mark in marks {
        if mark.attribute("time-only").is_some() {
            return None;
        }
        let side = match mark.attribute("type")? {
            "start" => &mut sides.start,
            "stop" => &mut sides.stop,
            _ => return None,
        };
        let number = mark.attribute("number").unwrap_or("1").parse().ok()?;
        if side.replace(number).is_some() {
            return None;
        }
    }
    Some(sides)
}

fn stem_ties(note: Node<'_, '_>) -> Option<StemTies> {
    let sound = tie_sides(note.children().filter(|n| n.has_tag_name("tie")))?;
    let print = tie_sides(note.children().filter(|n| n.has_tag_name("notations"))
        .flat_map(|notations| notations.children().filter(|n| n.has_tag_name("tied"))))?;
    let empty = TieSides::default();
    if sound != empty && print != empty
        && (sound.start.is_some(), sound.stop.is_some()) != (print.start.is_some(), print.stop.is_some())
    {
        return None;
    }
    let sides = if print == empty { sound } else { print };
    let alteration = if sides == empty { 0 } else {
        field(child(note, "pitch")?, "alter").unwrap_or("0").parse().ok()?
    };
    Some(StemTies { sides, alteration })
}

struct Group<'a> {
    attacks: Vec<Attack<'a>>,
    complete: bool,
}

impl<'a> Group<'a> {
    fn staff(&self) -> usize {
        self.attacks[0].staff
    }
    fn voice(&self) -> &str {
        self.attacks[0].voice
    }

    fn single_unflagged_head(&self) -> Option<(&Attack<'a>, &Head)> {
        let [attack] = self.attacks.as_slice() else { return None };
        let [head] = attack.heads.as_slice() else { return None };
        (attack.beam.is_none() && head.ordinary_stem && head.unflagged_stem)
            .then_some((attack, head))
    }

    fn topology_writable(&self) -> bool {
        self.complete
            && self
                .attacks
                .windows(2)
                .all(|pair| pair[0].end == pair[1].start)
            && self.attacks.iter().all(|attack| {
                attack.start < attack.end && attack.beam_levels.is_some()
                    && attack.heads.iter().all(|head| head.stem.is_some() && head.written_pitch.is_some())
            })
    }

    fn writable(&self) -> bool {
        let clef = self.attacks[0].clef;
        clef.is_some() && self.topology_writable()
            && self.attacks.iter().all(|attack| attack.clef == clef)
    }

    fn h2b_writable(&self) -> bool {
        let clef = self.attacks[0].h2b_clef;
        self.complete && clef.is_some()
            && self.attacks.windows(2).all(|pair| pair[0].end == pair[1].start)
            && self.attacks.iter().all(|attack| {
                attack.start < attack.end && attack.h2b_clef == clef && attack.beam_levels.is_some()
                    && (!attack.short_chord_member || self.attacks.len() > 1)
                    && attack.heads.iter().all(|head| head.stem.is_some())
            })
    }
}

fn child<'a, 'input>(node: Node<'a, 'input>, name: &str) -> Option<Node<'a, 'input>> {
    node.children().find(|n| n.has_tag_name(name))
}

fn field<'a>(node: Node<'a, '_>, name: &str) -> Option<&'a str> {
    child(node, name)?.text().map(str::trim)
}

fn tie_endpoint(note: Node<'_, '_>) -> Option<TieEndpoint> {
    let mut ties = note.children().filter(|node| node.has_tag_name("tie"));
    let endpoint = ties.next()?.attribute("type")?;
    if ties.next().is_some() {
        return None;
    }
    let alteration = field(child(note, "pitch")?, "alter")
        .unwrap_or("0")
        .parse()
        .ok()?;
    match endpoint {
        "start" => Some(TieEndpoint::Start(alteration)),
        "stop" => Some(TieEndpoint::Stop(alteration)),
        _ => None,
    }
}

fn staff_index(staff: &str) -> Option<usize> {
    match staff {
        "1" => Some(0),
        "2" => Some(1),
        _ => None,
    }
}

fn staff_of(node: Node<'_, '_>) -> Option<usize> {
    let mut fields = node.children().filter(|n| n.has_tag_name("staff"));
    let Some(staff) = fields.next() else { return Some(0) };
    if fields.next().is_some() || staff.children().any(|n| n.is_element()) {
        return None;
    }
    let mut parts = staff.children().filter(Node::is_text)
        .filter_map(|n| n.text().map(str::trim)).filter(|s| !s.is_empty());
    let index = staff_index(parts.next()?)?;
    parts.next().is_none().then_some(index)
}

fn visible_voice_counts(measure: Node<'_, '_>) -> [usize; 2] {
    let mut voices = [BTreeSet::new(), BTreeSet::new()];
    for note in measure.children().filter(|node| {
        node.has_tag_name("note") && node.attribute("print-object") != Some("no")
    }) {
        if let Some(staff) = staff_of(note) {
            voices[staff].insert(field(note, "voice").unwrap_or("1"));
        }
    }
    voices.map(|staff| staff.len())
}

fn printed_clef(node: Node<'_, '_>) -> Option<PianoClef> {
    if !matches!(field(node, "clef-octave-change"), None | Some("0")) {
        return None;
    }
    match (field(node, "sign"), field(node, "line")) {
        (Some("G"), Some("2")) => Some(PianoClef::TrebleG2),
        (Some("F"), Some("4")) => Some(PianoClef::BassF4),
        _ => None,
    }
}

#[derive(Clone, Copy)]
struct OctaveSpan {
    start: i64,
    stop: i64,
    steps: i64,
}

struct OctaveEvent<'a, 'input> {
    node: Node<'a, 'input>,
    at: Option<i64>,
}

type ActiveOctaves = BTreeMap<String, Option<i64>>;

fn octave_diatonic_span(size: &str) -> Option<i64> {
    match size {
        "8" => Some(7),
        "15" => Some(14),
        "22" => Some(21),
        _ => None,
    }
}

fn known_octave_shift(active: &ActiveOctaves) -> Option<i64> {
    match active.len() {
        0 => Some(0),
        1 => active.values().next().copied().flatten(),
        _ => None,
    }
}

fn measure_octave_course(
    mut active: ActiveOctaves,
    events: &[OctaveEvent<'_, '_>],
) -> Option<Vec<OctaveSpan>> {
    let mut events = events.iter().collect::<Vec<_>>();
    events.sort_by_key(|event| (event.at, event.node.attribute("type") != Some("stop")));
    let mut course: Vec<OctaveSpan> = Vec::new();
    let mut start = 0;
    let mut steps = known_octave_shift(&active)?;
    for event in events {
        let at = event.at?;
        let number = event.node.attribute("number").unwrap_or("1");
        let size = event.node.attribute("size");
        match event.node.attribute("type")? {
            "stop" | "continue" => {
                let old = (*active.get(number)?)?;
                if size.is_some_and(|size| octave_diatonic_span(size) != Some(old.abs())) {
                    return None;
                }
                if event.node.attribute("type") == Some("stop") {
                    active.remove(number);
                }
            }
            kind @ ("up" | "down") => {
                let magnitude = octave_diatonic_span(size.unwrap_or("8"))?;
                let shift = if kind == "up" { magnitude } else { -magnitude };
                if active.insert(number.to_owned(), Some(shift)).is_some() {
                    return None;
                }
            }
            _ => return None,
        }
        let next = known_octave_shift(&active)?;
        if next != steps {
            if start < at {
                course.push(OctaveSpan { start, stop: at, steps });
            }
            start = at;
            steps = next;
        }
    }
    course.push(OctaveSpan { start, stop: i64::MAX, steps });
    Some(course)
}

struct StaffPrint {
    clefs: BTreeMap<i64, Option<PianoClef>>,
    octave: Vec<OctaveSpan>,
    has_octave_context: bool,
}

impl StaffPrint {
    fn clef_during(&self, start: i64, end: i64) -> Option<PianoClef> {
        use std::ops::Bound::Excluded;
        if start >= end || self.clefs.range((Excluded(start), Excluded(end))).next().is_some() {
            return None;
        }
        *self.clefs.range(..=start).next_back()?.1
    }
}

fn rhythmic_duration(node: Node<'_, '_>) -> Option<i64> {
    let mut durations = node.children().filter(|n| n.has_tag_name("duration"));
    let Some(duration) = durations.next() else {
        return node.has_tag_name("note").then_some(0);
    };
    if durations.next().is_some() || duration.children().enumerate().any(|(i, n)| {
        n.is_element() || i > 0 && n.is_text() && n.text().is_some_and(|text| !text.trim().is_empty())
    }) {
        return None;
    }
    duration.text()?.trim().parse().ok().filter(|&value| value >= 0)
}

fn rhythmic_cursor(node: Node<'_, '_>, cursor: i64) -> Option<i64> {
    let is_note = node.has_tag_name("note");
    let duration = rhythmic_duration(node)?;
    if is_note && child(node, "grace").is_some() {
        return (duration == 0).then_some(cursor);
    }
    let next = if is_note && child(node, "chord").is_some() {
        cursor
    } else if node.has_tag_name("backup") {
        cursor.checked_sub(duration)?
    } else {
        cursor.checked_add(duration)?
    };
    (next >= 0).then_some(next)
}

fn octave_markers<'a, 'input>(
    direction: Node<'a, 'input>,
) -> impl Iterator<Item = Node<'a, 'input>> {
    direction
        .children()
        .filter(|node| node.has_tag_name("direction-type"))
        .flat_map(|node| node.children())
        .filter(|node| node.has_tag_name("octave-shift"))
}

#[derive(Default)]
struct PrintContext {
    clefs: [Option<PianoClef>; 2],
    octave_shifts: [ActiveOctaves; 2],
}

impl PrintContext {
    fn for_measure(&mut self, measure: Node<'_, '_>) -> [Option<StaffPrint>; 2] {
        let carried = self.octave_shifts.clone();
        let mut events = [Vec::new(), Vec::new()];
        let mut clef_events: [BTreeMap<i64, Option<PianoClef>>; 2] = Default::default();
        let mut unpositioned_clef = [None; 2];
        let mut stable_divisions = true;
        let mut cursor = measure.children().any(|node|
            (node.has_tag_name("attributes") && child(node, "clef").is_some())
                || (node.has_tag_name("direction") && octave_markers(node).next().is_some())
        ).then_some(0);
        let mut sounding = false;
        for node in measure.children().filter(Node::is_element) {
            match node.tag_name().name() {
                "note" | "forward" | "backup" => {
                    sounding = true;
                    cursor = cursor.and_then(|at| rhythmic_cursor(node, at));
                }
                "attributes" => {
                    if sounding && child(node, "divisions").is_some() {
                        stable_divisions = false;
                    }
                    for clef in node.children().filter(|n| n.has_tag_name("clef")) {
                        if let Some(staff) = staff_index(clef.attribute("number").unwrap_or("1")) {
                            let next = printed_clef(clef);
                            let agreed = match cursor {
                                Some(at) => clef_events[staff].entry(at).or_insert(next),
                                None => unpositioned_clef[staff].get_or_insert(next),
                            };
                            // Parallel voices may restate the same boundary. Conflicting
                            // declarations leave it unresolved in either XML order.
                            if *agreed != next {
                                *agreed = None;
                            }
                        }
                    }
                }
                "direction" => {
                    let Some(staff) = staff_of(node) else {
                        // An unassigned octave mark may affect either staff, also across a barline.
                        for shift in octave_markers(node) {
                            let number = shift.attribute("number").unwrap_or("1");
                            for (lane, active) in events.iter_mut().zip(&mut self.octave_shifts) {
                                lane.push(OctaveEvent { node: shift, at: None });
                                if active.contains_key(number)
                                    || !matches!(shift.attribute("type"), Some("stop" | "continue"))
                                {
                                    active.insert(number.to_owned(), None);
                                }
                            }
                        }
                        continue;
                    };
                    for shift in octave_markers(node) {
                        let at = cursor.filter(|_| {
                            child(node, "offset").is_none() && child(node, "voice").is_none()
                        });
                        events[staff].push(OctaveEvent { node: shift, at });
                        if shift.attribute("type") == Some("stop") {
                            self.octave_shifts[staff]
                                .remove(shift.attribute("number").unwrap_or("1"));
                        } else {
                            if shift.attribute("type") == Some("continue") {
                                continue;
                            }
                            let amount = octave_diatonic_span(shift.attribute("size").unwrap_or("8"));
                            let steps = match shift.attribute("type") {
                                Some("up") => amount,
                                Some("down") => amount.map(|value| -value),
                                _ => None,
                            };
                            self.octave_shifts[staff].insert(
                                shift.attribute("number").unwrap_or("1").to_owned(),
                                at.and(steps),
                            );
                        }
                    }
                }
                _ => {}
            }
        }
        std::array::from_fn(|staff| {
            let mut clefs = std::mem::take(&mut clef_events[staff]);
            if !stable_divisions || unpositioned_clef[staff].is_some() {
                // If time positions cannot be compared, equal declarations still
                // determine the next measure's clef independently of their order.
                let mut declarations = clefs.values().copied().chain(unpositioned_clef[staff]);
                if let Some(first) = declarations.next() {
                    self.clefs[staff] = first.filter(|clef| declarations.all(|other| other == Some(*clef)));
                }
                return None;
            }
            clefs.entry(0).or_insert(self.clefs[staff]);
            let mut previous = None;
            clefs.retain(|_, value| {
                let changed = previous != *value;
                previous = *value;
                changed
            });
            self.clefs[staff] = previous;
            if clefs.is_empty() {
                return None;
            }
            let has_octave_context = !carried[staff].is_empty() || !events[staff].is_empty();
            let octave = measure_octave_course(carried[staff].clone(), &events[staff])?;
            Some(StaffPrint { clefs, octave, has_octave_context })
        })
    }
}

struct PositionedSymbol {
    staff: Option<usize>,
    onset: i64,
}

struct PrintedMeasure<'a> {
    attacks: Vec<Attack<'a>>,
    other_symbols: Vec<PositionedSymbol>,
}

fn stem_pitch(note: Node<'_, '_>) -> Option<ClefPitchObservation> {
    fn unique<'a, 'i>(parent: Node<'a, 'i>, name: &str) -> Option<Node<'a, 'i>> {
        let mut nodes = parent.children().filter(|n| n.has_tag_name(name));
        let node = nodes.next()?;
        nodes.next().is_none().then_some(node)
    }
    // Only the actual pitch supplies the head position, never example XML in comments.
    let pitch = unique(note, "pitch")?;
    let value = |name| {
        let field = unique(pitch, name)?;
        let mut parts = field.children().filter(|n| n.is_element() || n.is_text());
        let first = parts.next()?;
        if !first.is_text() || parts.next().is_some() { return None; }
        first.text().map(str::trim)
    };
    let octave = value("octave")?.parse::<i16>().ok()?;
    observe_written_pitch(value("step")?, i64::from(octave))
}

fn collect_attacks<'a>(
    xml: &str,
    measure: Node<'a, '_>,
    print: [Option<StaffPrint>; 2],
) -> Option<PrintedMeasure<'a>> {
    let mut attacks: Vec<Attack<'a>> = Vec::new();
    let mut other_symbols = Vec::new();
    let mut cursor = 0_i64;
    let mut attachment: Option<usize> = None;
    for node in measure.children().filter(Node::is_element) {
        let tag = node.tag_name().name();
        if matches!(tag, "forward" | "backup") {
            cursor = rhythmic_cursor(node, cursor)?;
            attachment = None;
        }
        if tag != "note" {
            continue;
        }
        let visible = node.attribute("print-object") != Some("no");
        if child(node, "grace").is_some() {
            if visible {
                other_symbols.push(PositionedSymbol {
                    staff: staff_of(node),
                    onset: cursor,
                });
            }
            attachment = None;
            continue;
        }
        let duration = rhythmic_duration(node)?;
        let is_chord = child(node, "chord").is_some();
        let start = cursor;
        if !is_chord {
            cursor = cursor.checked_add(duration)?;
            attachment = None;
        } else if let Some(index) = attachment {
            attacks[index].has_chord_members = true;
            if !visible {
                attacks[index].h2b_clef = None;
            }
        }
        if !visible {
            continue;
        }
        let staff = staff_of(node);
        if child(node, "pitch").is_none() {
            other_symbols.push(PositionedSymbol {
                staff,
                onset: start,
            });
            continue;
        }
        let staff = staff?;
        let voice = field(node, "voice").unwrap_or("1");
        let start = if is_chord {
            attacks[attachment?].start
        } else {
            start
        };
        let end = start.checked_add(duration)?;
        let pitch = stem_pitch(node);
        let printed = print[staff].as_ref().and_then(|context| {
            let clef = context.clef_during(start, end)?;
            let steps = context.octave.iter()
                .find(|span| span.start <= start && end <= span.stop)?.steps;
            Some((clef, clef.distance_from_middle_line(pitch?.shifted(steps))))
        });
        let stem = child(node, "stem").and_then(|stem| {
            let range = stem.range();
            let original = match xml.get(range.clone())? {
                "<stem>up</stem>" => Direction::Up.xml(),
                "<stem>down</stem>" => Direction::Down.xml(),
                _ => return None,
            };
            Some((range.start, range.end, original))
        });
        let mut beams = node.children().filter(|n| n.has_tag_name("beam"));
        let primary = beams
            .clone()
            .find(|n| n.attribute("number").unwrap_or("1") == "1");
        // An inward hook adds ink at one endpoint but no second span between stems.
        // Keep its full depth for clearance and both XML states for the print bands.
        let edge_hook = field(node, "type") == Some("16th")
            && beams.clone().count() == 2
            && matches!(
                (primary.and_then(|b| b.text()).map(str::trim),
                 beams.clone().find(|b| b.attribute("number") == Some("2"))
                     .and_then(|b| b.text()).map(str::trim)),
                (Some("begin"), Some("forward hook")) | (Some("end"), Some("backward hook"))
            );
        let single_span = primary.is_some() && (beams.clone().count() == 1 || edge_hook);
        let ordinary_beam_levels = if primary.is_some()
            && !node.children().any(|child| matches!(child.tag_name().name(),
                "tie" | "notations" | "time-modification" | "cue" | "notehead"))
        {
            match beams.clone().count() {
                1 => Some(1),
                2 if edge_hook => Some(2),
                2 if beams.clone().any(|beam| beam.attribute("number") == Some("2")
                    && matches!(beam.text().map(str::trim), Some("begin" | "continue" | "end"))) => Some(2),
                _ => None,
            }
        } else {
            None
        };
        let beam = match primary {
            Some(primary) => Some(primary.text()?.trim()),
            None if beams.next().is_some() => Some("unbound"),
            None => None,
        };
        let beam_levels = node.children().filter(|n| n.has_tag_name("beam")).try_fold(
            [None; 8],
            |mut levels, beam| {
                let level = beam.attribute("number").unwrap_or("1").parse::<usize>().ok()?;
                let entry = levels.get_mut(level.checked_sub(1)?)?;
                if beam.children().enumerate().any(|(i, n)| {
                    n.is_element() || i > 0 && n.is_text() && n.text().is_some_and(|v| !v.trim().is_empty())
                }) || entry.replace(beam.text()?.trim()).is_some() {
                    return None;
                }
                Some(levels)
            },
        );
        let source = node.range();
        let note_type = field(node, "type");
        let head = Head {
            distance: printed.map_or(0, |(_, distance)| distance),
            stem,
            written_pitch: pitch.map(|pitch| PianoClef::TrebleG2.distance_from_middle_line(pitch)),
            ties: stem_ties(node),
            source: (source.start, source.end),
            ordinary_stem: child(node, "cue").is_none()
                && child(node, "notehead").is_none_or(|head| head.text().map(str::trim) == Some("normal"))
                && matches!(note_type, Some("half" | "quarter" | "eighth" | "16th"
                    | "32nd" | "64th" | "128th" | "256th" | "512th" | "1024th")),
            unflagged_stem: matches!(note_type, Some("half" | "quarter")),
        };
        let clef = printed.map(|(clef, _)| clef);
        if is_chord {
            let i = attachment?;
            let attack = &mut attacks[i];
            // A shorter printed chord member may be carried by a complete
            // beam. Only H2b considers this shape, and only away from overlap.
            if attack.h2b_clef != clef || attack.staff != staff || attack.voice != voice
                || beam.is_some() || end <= start || end > attack.anchor_end
            {
                attack.h2b_clef = None;
            } else if end < attack.anchor_end {
                attack.short_chord_member = true;
            }
            if attack.clef != clef {
                attack.clef = None;
            }
            if attack.staff != staff || attack.voice != voice || attack.end != end || beam.is_some() {
                attack.clef = None;
                for head in &mut attack.heads {
                    head.written_pitch = None;
                }
            }
            attack.end = attack.end.max(end);
            attack.heads.push(head);
        } else {
            attachment = Some(attacks.len());
            attacks.push(Attack {
                start,
                end: cursor,
                anchor_end: cursor,
                staff,
                voice,
                beam,
                beam_levels,
                single_span,
                ordinary_beam_levels,
                flagged: beam.is_none() && matches!(note_type,
                    Some("eighth" | "16th" | "32nd" | "64th" | "128th" | "256th")),
                tie: tie_endpoint(node),
                clef,
                h2b_clef: clef,
                short_chord_member: false,
                isolation_supported: print[staff].as_ref().is_some_and(|context| !context.has_octave_context),
                has_chord_members: false,
                heads: vec![head],
            });
        }
    }
    Some(PrintedMeasure { attacks, other_symbols })
}

fn beam_groups(attacks: Vec<Attack<'_>>) -> Vec<Group<'_>> {
    let mut lanes = BTreeMap::<_, Vec<_>>::new();
    for attack in attacks {
        lanes
            .entry((attack.staff, attack.voice))
            .or_default()
            .push(attack);
    }
    let mut groups = Vec::new();
    for lane in lanes.into_values() {
        let mut pending = Vec::new();
        for attack in lane {
            match attack.beam {
                Some("continue" | "end") if !pending.is_empty() => {
                    let complete = attack.beam == Some("end");
                    pending.push(attack);
                    if complete {
                        groups.push(Group {
                            attacks: std::mem::take(&mut pending),
                            complete,
                        });
                    }
                }
                _ => {
                    if !pending.is_empty() {
                        groups.push(Group {
                            attacks: std::mem::take(&mut pending),
                            complete: false,
                        });
                    }
                    match attack.beam {
                        Some("begin") => pending.push(attack),
                        beam => groups.push(Group {
                            attacks: vec![attack],
                            complete: beam.is_none(),
                        }),
                    }
                }
            }
        }
        if !pending.is_empty() {
            groups.push(Group {
                attacks: pending,
                complete: false,
            });
        }
    }
    groups
}

#[derive(Default)]
struct Relation {
    neighbors: Vec<usize>,
    above: bool,
    below: bool,
    ambiguous: bool,
    strict_order: StrictOrder,
    distinct_timing: bool,
    flag_against_beam: bool,
}

#[derive(Clone, Copy, Default)]
enum StrictOrder {
    #[default]
    Unobserved,
    Ordered(Direction),
    Rejected(H2bRejection),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum H2bRejection {
    NoOverlap,
    IncompleteGroup,
    UnsupportedKind,
    ShortChordOverlap,
    InconsistentVoices,
    EqualHead,
    Crossing,
    MixedStaff,
}

impl StrictOrder {
    fn observe(&mut self, direction: Result<Direction, H2bRejection>) {
        *self = match (*self, direction) {
            (Self::Rejected(reason), _) | (_, Err(reason)) => Self::Rejected(reason),
            (Self::Unobserved, Ok(direction)) => Self::Ordered(direction),
            (Self::Ordered(previous), Ok(direction)) if previous == direction => *self,
            (Self::Ordered(_), Ok(_)) => Self::Rejected(H2bRejection::Crossing),
        };
    }

    fn direction(self) -> Result<Direction, H2bRejection> {
        match self {
            Self::Ordered(direction) => Ok(direction),
            Self::Unobserved => Err(H2bRejection::NoOverlap),
            Self::Rejected(reason) => Err(reason),
        }
    }
}

fn overlap(a: &Attack<'_>, b: &Attack<'_>) -> bool {
    a.start < b.end && b.start < a.end
}

fn entirely_above(a: &Attack<'_>, b: &Attack<'_>) -> bool {
    a.heads
        .iter()
        .all(|upper| b.heads.iter().all(|lower| upper.distance > lower.distance))
}

fn shared_head_height(a: &Attack<'_>, b: &Attack<'_>) -> bool {
    a.heads.iter().any(|x| b.heads.iter().any(|y| x.distance == y.distance))
}

fn mixed_stem_order(a: &Attack<'_>, b: &Attack<'_>) -> Option<Direction> {
    if shared_head_height(a, b) {
        return None;
    }
    let midpoint_twice = |attack: &Attack<'_>| {
        let distances = attack.heads.iter().map(|head| i128::from(head.distance));
        distances.clone().min().unwrap_or_default() + distances.max().unwrap_or_default()
    };
    match midpoint_twice(a).cmp(&midpoint_twice(b)) {
        std::cmp::Ordering::Greater => Some(Direction::Up),
        std::cmp::Ordering::Less => Some(Direction::Down),
        std::cmp::Ordering::Equal => None,
    }
}

fn compare_groups(groups: &[Group<'_>]) -> Vec<Relation> {
    let mut relations = (0..groups.len())
        .map(|_| Relation::default())
        .collect::<Vec<_>>();
    for (i, a) in groups.iter().enumerate() {
        for (j, b) in groups.iter().enumerate().skip(i + 1) {
            let same_staff = a.staff() == b.staff();
            let same_voice = a.voice() == b.voice();
            if !same_staff && !same_voice {
                continue;
            }
            for x in &a.attacks {
                for y in &b.attacks {
                    if !overlap(x, y) {
                        continue;
                    }
                    if same_staff && !same_voice {
                        let flag_against_beam = (x.flagged && b.attacks.len() > 1)
                            || (y.flagged && a.attacks.len() > 1);
                        let x_above = entirely_above(x, y);
                        let y_above = entirely_above(y, x);
                        let strict_order = if x.short_chord_member || y.short_chord_member {
                            Err(H2bRejection::ShortChordOverlap)
                        } else if x_above {
                            Ok(Direction::Up)
                        } else if y_above {
                            Ok(Direction::Down)
                        } else if shared_head_height(x, y) {
                            Err(H2bRejection::EqualHead)
                        } else {
                            Err(H2bRejection::Crossing)
                        };
                        relations[i].strict_order.observe(strict_order);
                        relations[j].strict_order.observe(strict_order.map(Direction::opposite));
                        let mixed_order = flag_against_beam.then(|| mixed_stem_order(x, y)).flatten();
                        if x_above || mixed_order == Some(Direction::Up) {
                            relations[i].above = true;
                            relations[j].below = true;
                        } else if y_above || mixed_order == Some(Direction::Down) {
                            relations[j].above = true;
                            relations[i].below = true;
                        } else {
                            relations[i].ambiguous = true;
                            relations[j].ambiguous = true;
                        }
                        if flag_against_beam {
                            relations[i].flag_against_beam = true;
                            relations[j].flag_against_beam = true;
                        }
                        if (x.start, x.end) != (y.start, y.end) {
                            relations[i].distinct_timing = true;
                            relations[j].distinct_timing = true;
                        }
                    } else {
                        // A same-voice overlap cannot establish two independent roles.
                        relations[i].ambiguous = true;
                        relations[j].ambiguous = true;
                        relations[i].strict_order.observe(Err(H2bRejection::InconsistentVoices));
                        relations[j].strict_order.observe(Err(H2bRejection::InconsistentVoices));
                    }
                    relations[i].neighbors.push(j);
                    relations[j].neighbors.push(i);
                }
            }
        }
    }
    for (index, pair) in groups.windows(2).enumerate() {
        let Some(boundary) = tied_boundary(&pair[0], &pair[1]) else {
            continue;
        };
        let (Some(left), Some(right)) = (
            relations[index].single_neighbor(),
            relations[index + 1].single_neighbor(),
        ) else {
            continue;
        };
        if relations[left].single_neighbor() == Some(index)
            && relations[right].single_neighbor() == Some(index + 1)
            && relations[index].ordered_role().is_some()
            && relations[index].ordered_role() == relations[index + 1].ordered_role()
            && groups[left].writable()
            && groups[right].writable()
            && pair.iter().all(Group::writable)
            && groups[left].attacks.len() > 1
            && groups[right].attacks.len() > 1
            && groups[left].voice() == groups[right].voice()
            // A continuation in a beam must already have independent timing.
            && (pair[1].attacks.len() == 1 || relations[index + 1].distinct_timing)
            && groups[left]
                .attacks
                .last()
                .is_some_and(|attack| attack.end == boundary)
            && groups[right].attacks[0].start == boundary
        {
            // The sustained attack crosses the other voice's beam boundary.
            // Decide both fragments and both opposing beams as one component.
            relations[index].distinct_timing = true;
            relations[index].neighbors.push(index + 1);
            relations[index + 1].neighbors.push(index);
        }
    }
    relations
}

fn tied_boundary(left: &Group<'_>, right: &Group<'_>) -> Option<i64> {
    let ([start], [stop, ..]) = (left.attacks.as_slice(), right.attacks.as_slice()) else {
        return None;
    };
    let ([first], [second]) = (start.heads.as_slice(), stop.heads.as_slice()) else {
        return None;
    };
    let Some(TieEndpoint::Start(alteration)) = start.tie else {
        return None;
    };
    let boundary = start.end;
    (stop.tie == Some(TieEndpoint::Stop(alteration))
        && start.beam.is_none()
        && matches!(stop.beam, None | Some("begin"))
        && start.staff == stop.staff
        && start.voice == stop.voice
        && boundary == stop.start
        && first.distance == second.distance)
        .then_some(boundary)
}

impl Relation {
    fn single_neighbor(&self) -> Option<usize> {
        let (&first, rest) = self.neighbors.split_first()?;
        rest.iter()
            .all(|&neighbor| neighbor == first)
            .then_some(first)
    }

    fn ordered_role(&self) -> Option<Direction> {
        match (self.above, self.below, self.ambiguous) {
            (true, false, false) => Some(Direction::Up),
            (false, true, false) => Some(Direction::Down),
            _ => None,
        }
    }
}

fn isolated_direction(group: &Group<'_>) -> Option<Direction> {
    // An octave line alone does not settle the stem of an isolated beam.
    if !group.attacks[0].isolation_supported {
        return None;
    }
    let heads = group.attacks.iter().flat_map(|a| &a.heads);
    let low = heads.clone().map(|head| head.distance).min()?;
    let high = heads.map(|head| head.distance).max()?;
    if low >= 0 && high > 0 {
        Some(Direction::Down)
    } else if high <= 0 && low < 0 {
        Some(Direction::Up)
    } else {
        None
    }
}

fn complete_beam_levels(group: &Group<'_>) -> bool {
    let mut open = [false; 8];
    for attack in &group.attacks {
        let Some(levels) = attack.beam_levels else { return false };
        for (marker, pending) in levels.into_iter().zip(&mut open) {
            match (marker, *pending) {
                (Some("begin"), false) => *pending = true,
                (Some("continue"), true) => {}
                (Some("end"), true) => *pending = false,
                (None | Some("forward hook" | "backward hook"), false) => {}
                _ => return false,
            }
        }
    }
    !open.into_iter().any(|pending| pending)
}

fn unambiguous_tie_carry(measure: Node<'_, '_>, staff: usize) -> bool {
    let Some(previous) = measure.prev_siblings().skip(1).find(|node| node.has_tag_name("measure"))
    else {
        return true;
    };
    let mut open = BTreeSet::new();
    for note in previous.children().filter(|node| node.has_tag_name("note")) {
        let lane = staff_of(note);
        if lane.is_some_and(|lane| lane != staff) {
            continue;
        }
        let Some(tie) = stem_ties(note) else { return false };
        if tie.sides == TieSides::default() {
            continue;
        }
        let Some(pitch) = child(note, "pitch") else { return false };
        let key = (
            field(note, "voice").unwrap_or("1"),
            field(pitch, "step"),
            field(pitch, "octave"),
            tie.alteration,
        );
        if let Some(number) = tie.sides.stop {
            open.remove(&(key, number));
        }
        if let Some(number) = tie.sides.start
            && !open.insert((key, number))
        {
            return false;
        }
    }
    open.is_empty()
}

fn isolated_h3_direction(
    measure: Node<'_, '_>,
    group: &Group<'_>,
    relation: &Relation,
    visible_voices: usize,
    clear_tie_boundary: bool,
    bound_ties: &BTreeSet<(usize, usize)>,
) -> Option<Direction> {
    if visible_voices != 1
        || !clear_tie_boundary
        || !relation.neighbors.is_empty()
        || !group.writable()
        || !complete_beam_levels(group)
    {
        return None;
    }
    let single_lane = measure.children().filter(|node| node.has_tag_name("note")).all(|note| {
        let visible = note.attribute("print-object") != Some("no");
        let pitched = child(note, "pitch").is_some();
        let same_voice = field(note, "voice").unwrap_or("1") == group.voice();
        match staff_of(note) {
            Some(staff) if staff == group.staff() => {
                if visible {
                    same_voice
                } else {
                    !pitched
                }
            }
            Some(_) => !same_voice || !(pitched || visible),
            None => !pitched && !visible,
        }
    });
    if !single_lane {
        return None;
    }
    let mut low = i64::MAX;
    let mut high = i64::MIN;
    let mut above = 0;
    let mut below = 0;
    for attack in &group.attacks {
        let mut positions = BTreeSet::new();
        for head in &attack.heads {
            if !head.ordinary_stem
                || head.ties?.sides != TieSides::default()
                || bound_ties.contains(&head.source)
                // A shared staff position does not identify the number of printed heads.
                || !positions.insert(head.distance)
            {
                return None;
            }
            low = low.min(head.distance);
            high = high.max(head.distance);
            above += usize::from(head.distance > 0);
            below += usize::from(head.distance < 0);
        }
    }
    use std::cmp::Ordering::{Equal, Greater, Less};
    match (i128::from(low) + i128::from(high)).cmp(&0) {
        Greater => Some(Direction::Down),
        Less => Some(Direction::Up),
        Equal => match above.cmp(&below) {
            Greater => Some(Direction::Down),
            Less => Some(Direction::Up),
            Equal => None,
        },
    }
}

// The middle-line rule alone cannot decide one fragment of a tie independently
// of its printed partner. Each endpoint binds by musical time and written pitch.
fn isolated_directions(groups: &[Group<'_>], relations: &[Relation]) -> Vec<Option<Direction>> {
    let mut directions: Vec<_> = groups.iter().zip(relations).map(|(group, relation)| {
        (relation.neighbors.is_empty() && group.writable()).then(|| isolated_direction(group)).flatten()
    }).collect();
    let mut endpoints = BTreeMap::new();
    for (index, group) in groups.iter().enumerate() {
        for attack in &group.attacks {
            for head in &attack.heads {
                let Some(tie) = head.ties else {
                    directions[index] = None;
                    continue;
                };
                for (number, at, start) in [
                    (tie.sides.start, attack.end, true),
                    (tie.sides.stop, attack.start, false),
                ] {
                    let Some(number) = number else { continue; };
                    let Some(pitch) = head.written_pitch else {
                        directions[index] = None;
                        continue;
                    };
                    let key = (attack.staff, attack.voice, at, pitch, tie.alteration, number);
                    let (starts, stops) = endpoints.entry(key).or_insert_with(|| (Vec::new(), Vec::new()));
                    if start { starts.push(index); } else { stops.push(index); }
                }
            }
        }
    }
    if endpoints.is_empty() {
        return directions;
    }
    let mut neighbors = vec![Vec::new(); groups.len()];
    for (starts, stops) in endpoints.into_values() {
        if let ([left], [right]) = (starts.as_slice(), stops.as_slice()) {
            neighbors[*left].push(*right);
            neighbors[*right].push(*left);
        } else {
            for index in starts.into_iter().chain(stops) {
                directions[index] = None;
            }
        }
    }
    let mut visited = vec![false; groups.len()];
    for root in 0..groups.len() {
        if visited[root] || neighbors[root].is_empty() { continue; }
        let mut pending = vec![root];
        let mut connected = Vec::new();
        while let Some(index) = pending.pop() {
            if std::mem::replace(&mut visited[index], true) { continue; }
            connected.push(index);
            pending.extend(&neighbors[index]);
        }
        if connected.iter().any(|&index| directions[index] != directions[root]) {
            for index in connected { directions[index] = None; }
        }
    }
    directions
}

fn overlapping_directions(
    groups: &[Group<'_>],
    relations: &[Relation],
    indices: &[usize],
) -> Option<Vec<Direction>> {
    if !indices.iter().any(|&i| relations[i].distinct_timing || relations[i].flag_against_beam) {
        return None;
    }
    let mut roles = BTreeMap::new();
    let mut result = Vec::new();
    for &i in indices {
        let direction = relations[i].ordered_role()?;
        let voice = groups[i].voice();
        if roles
            .insert(voice, direction)
            .is_some_and(|old| old != direction)
        {
            return None;
        }
        result.push(direction);
    }
    (roles.values().any(|role| *role == Direction::Up)
        && roles.values().any(|role| *role == Direction::Down)).then_some(result)
}

fn strict_component_directions(
    groups: &[Group<'_>],
    relations: &[Relation],
    indices: &[usize],
) -> Result<Vec<Direction>, H2bRejection> {
    let staff = groups[*indices.first().ok_or(H2bRejection::NoOverlap)?].staff();
    let mut upper_voice = None;
    let mut lower_voice = None;
    let mut has_chord_or_beam = false;
    let mut directions = Vec::with_capacity(indices.len());
    for &index in indices {
        let group = &groups[index];
        if group.staff() != staff {
            return Err(H2bRejection::MixedStaff);
        }
        if !group.h2b_writable() {
            return Err(H2bRejection::IncompleteGroup);
        }
        if !group.attacks.iter()
            .flat_map(|attack| &attack.heads)
            .all(|head| head.ordinary_stem)
        {
            return Err(H2bRejection::UnsupportedKind);
        }
        let direction = relations[index].strict_order.direction()?;
        let voice = match direction {
            Direction::Up => &mut upper_voice,
            Direction::Down => &mut lower_voice,
        };
        if voice.replace(group.voice()).is_some_and(|previous| previous != group.voice()) {
            return Err(H2bRejection::InconsistentVoices);
        }
        has_chord_or_beam |= group.attacks.len() > 1
            || group.attacks.iter().any(|attack| attack.heads.len() > 1);
        directions.push(direction);
    }
    if matches!((upper_voice, lower_voice), (Some(upper), Some(lower)) if upper != lower) {
        if has_chord_or_beam {
            return Ok(directions);
        }
        return Err(H2bRejection::UnsupportedKind);
    }
    Err(H2bRejection::InconsistentVoices)
}

struct BeamFootprint<'group, 'source> {
    attacks: &'group [Attack<'source>],
    start: i64,
    end: i64,
    direction: Direction,
    levels: i64,
    low: i64,
    high: i64,
}

impl<'group, 'source> BeamFootprint<'group, 'source> {
    const LEVEL_STEP: i64 = 2;

    fn new(group: &'group Group<'source>) -> Option<Self> {
        let [first, .., last] = group.attacks.as_slice() else {
            return None;
        };
        let direction = match first.heads[0].stem?.2 {
            "<stem>up</stem>" => Direction::Up,
            "<stem>down</stem>" => Direction::Down,
            _ => return None,
        };
        let mut low = i64::MAX;
        let mut high = i64::MIN;
        let mut levels = 1;
        for attack in &group.attacks {
            for head in &attack.heads {
                if head.stem?.2 != direction.xml() || !(-8..=8).contains(&head.distance) {
                    return None;
                }
                low = low.min(head.distance);
                high = high.max(head.distance);
            }
            levels = levels.max(attack.ordinary_beam_levels?);
        }
        Some(Self { attacks: &group.attacks, start: first.start, end: last.start,
            direction, levels, low, high })
    }

    fn outer_head(&self, direction: Direction) -> i64 {
        match direction {
            Direction::Up => self.high,
            Direction::Down => -self.low,
        }
    }

    fn crosses_other_stem(&self, other: &Self) -> bool {
        // Compare nominal beam heights in staff steps (half-line spaces).
        // A stem at an interior onset can run through the other voice's band
        // on its way to its own beam. Endpoint alignment alone is insufficient.
        const NOMINAL_REACH: i64 = 5;
        let height = self.outer_head(self.direction) + NOMINAL_REACH;
        let other_height = other.outer_head(self.direction) + NOMINAL_REACH;
        height - Self::LEVEL_STEP * (self.levels - 1) <= other_height
            && other.attacks.iter().any(|attack| {
                self.start < attack.start && attack.start < self.end
                    && attack.heads.iter().any(|head| self.direction.outward(head.distance) < height)
            })
    }

    fn clears(&self, other: &Self, direction: Direction) -> bool {
        // For an opposite-facing pair, a beam beyond every other head also
        // clears the other stems. Reserve room on the inward side for slope,
        // beam thickness and secondary levels of an ordinary beam.
        const PRIMARY_INNER_EDGE: i64 = 1;
        let inside_beam_edge = self.outer_head(direction) + PRIMARY_INNER_EDGE
            - Self::LEVEL_STEP * (self.levels - 1);
        // At a later onset the beam has already ended, even if that attack
        // and the beam's last note still sound together.
        other.attacks.iter().filter(|attack| (self.start..=self.end).contains(&attack.start))
            .flat_map(|attack| &attack.heads)
            .all(|head| inside_beam_edge > direction.outward(head.distance))
    }

    fn can_reverse(&self) -> bool {
        self.attacks.iter().all(|attack| attack.heads.len() == 1)
    }
}

fn separated_beam_directions(
    groups: &[Group<'_>],
    component: &[usize],
    other_symbols: &[PositionedSymbol],
) -> Option<Vec<Direction>> {
    let &[first, second] = component else { return None; };
    let left = &groups[first];
    let right = &groups[second];
    if left.staff() != right.staff() || left.voice() == right.voice()
        || left.attacks[0].clef != right.attacks[0].clef
    {
        return None;
    }
    let a = BeamFootprint::new(left)?;
    let b = BeamFootprint::new(right)?;
    let direction = a.direction;
    if direction != b.direction || !(a.crosses_other_stem(&b) || b.crosses_other_stem(&a)) {
        return None;
    }
    let occupied_span = a.start.min(b.start)..=a.end.max(b.end);
    if other_symbols.iter().any(|symbol| {
        symbol.staff.is_none_or(|staff| staff == left.staff()) && occupied_span.contains(&symbol.onset)
    }) {
        return None;
    }
    let opposite = direction.opposite();
    match (b.can_reverse() && a.clears(&b, direction) && b.clears(&a, opposite),
        a.can_reverse() && a.clears(&b, opposite) && b.clears(&a, direction))
    {
        (true, false) => Some(vec![direction, opposite]),
        (false, true) => Some(vec![opposite, direction]),
        _ => None,
    }
}

// If a larger component has no consistent pitch-role ordering, an explicit
// flag can still be separated from an adjacent beam of a different voice.
fn separate_flag_from_beam(
    groups: &[Group<'_>],
    edits: &[StemEdit],
    require_pitch_order: bool,
) -> Vec<StemEdit> {
    let mut separation = Vec::new();
    let planned: BTreeMap<_, _> = edits.iter().map(|&(start, _, value)| (start, value)).collect();
    let beam_directions = groups.iter().map(|group| {
        if group.attacks.len() < 2 || !group.topology_writable() {
            return None;
        }
        let mut directions = group.attacks.iter().filter_map(|attack| attack.heads[0].stem);
        let (mut up, mut down) = (0, 0);
        for (start, _, existing) in &mut directions {
            if planned.get(&start).copied().unwrap_or(existing) == Direction::Up.xml() {
                up += 1;
            } else {
                down += 1;
            }
        }
        if up > down { Some(Direction::Up) } else if down > up { Some(Direction::Down) } else { None }
    }).collect::<Vec<_>>();
    for group in groups {
        let [flag] = group.attacks.as_slice() else {
            continue;
        };
        if !flag.flagged || !group.writable()
            || flag.heads.iter().any(|head| head.stem.is_some_and(|(at, _, _)| planned.contains_key(&at)))
        {
            continue;
        }
        let Some((_, _, original)) = flag.heads[0].stem else {
            continue;
        };
        let mut directions = groups.iter().zip(&beam_directions).filter_map(|(beam, &direction)| {
            let direction = direction?;
            if beam.staff() != flag.staff || beam.voice() == flag.voice || !beam.writable() {
                return None;
            }
            let mut overlapping = beam.attacks.iter().filter(|attack| overlap(attack, flag)).peekable();
            if require_pitch_order && (overlapping.peek().is_none() || !overlapping.clone().all(|attack| {
                match direction {
                    Direction::Up => entirely_above(attack, flag),
                    Direction::Down => entirely_above(flag, attack),
                }
            })) {
                return None;
            }
            overlapping.any(|attack| flag.heads.iter().any(|head| {
                attack.heads.iter().any(|beam_head| {
                    head.written_pitch.zip(beam_head.written_pitch)
                        .is_some_and(|(a, b)| a.abs_diff(b) <= 7 && a != b)
                })
            })).then_some(direction)
        });
        let Some(direction) = directions.next() else { continue; };
        if original != direction.xml() || directions.any(|other| other != direction) {
            continue;
        }
        let opposite = match direction { Direction::Up => Direction::Down, Direction::Down => Direction::Up };
        separation.extend(flag.heads.iter().filter_map(|head| {
            let (start, end, _) = head.stem?;
            Some((start, end, opposite.xml()))
        }));
    }
    separation
}

// A horizontal primary beam lies on the stem side of its equal-height
// anchors. Compare other printed heads over the closed onset span, where
// their physical positions can interact with the beam. Earlier held notes
// still inform voice roles, but their heads are outside this footprint.
fn interleaved_beam_side(
    group_index: usize,
    groups: &[Group<'_>],
    other_symbols: &[PositionedSymbol],
) -> Option<Direction> {
    let group = &groups[group_index];
    let [left, .., right] = group.attacks.as_slice() else {
        return None;
    };
    let [anchor] = left.heads.as_slice() else {
        return None;
    };
    // The direction test is for one horizontal span. A hook on its inside
    // stays on the same side as that span. A second span or ledger line
    // would need a separate bound.
    if !group.writable()
        || !(-4..=4).contains(&anchor.distance)
        || !group.attacks.iter().all(|attack| {
            attack.isolation_supported && attack.single_span
                && matches!(attack.heads.as_slice(), [head] if head.distance == anchor.distance)
        })
        || other_symbols.iter().any(|symbol| {
            symbol.staff.is_none_or(|staff| staff == group.staff())
                && (left.start..=right.start).contains(&symbol.onset)
        })
    {
        return None;
    }

    let mut side = None;
    let mut near_interior_head = false;
    for (index, other) in groups.iter().enumerate() {
        if index == group_index || other.staff() != group.staff() {
            continue;
        }
        for attack in other.attacks.iter().filter(|attack| {
            (left.start..=right.start).contains(&attack.start)
        }) {
            if attack.clef.is_none() || other.voice() == group.voice() {
                return None;
            }
            for head in &attack.heads {
                let delta = head.distance.checked_sub(anchor.distance)?;
                let direction = match delta.cmp(&0) {
                    std::cmp::Ordering::Greater => Direction::Up,
                    std::cmp::Ordering::Less => Direction::Down,
                    std::cmp::Ordering::Equal => return None,
                };
                if side.is_some_and(|prior| prior != direction) {
                    return None;
                }
                side = Some(direction);
                // In staff steps (half-spaces), cover the observed beam height
                // plus its band and the head contour. This is a risk envelope;
                // the one-sided clearance after flipping is the invariant.
                near_interior_head |= left.start < attack.start && attack.start < right.start
                    && (4..=8).contains(&delta.unsigned_abs());
            }
        }
    }
    side.filter(|_| near_interior_head)
}

fn clear_interleaved_horizontal_beams(
    groups: &[Group<'_>],
    other_symbols: &[PositionedSymbol],
    edits: &mut Vec<StemEdit>,
) -> BTreeSet<usize> {
    let direction_candidates: Vec<_> = groups.iter().enumerate().filter_map(|(index, group)| {
        interleaved_beam_side(index, groups, other_symbols).map(|side| (group, side))
    }).collect();
    let claimed = direction_candidates.iter().flat_map(|(group, _)| {
        group.attacks.iter().flat_map(|attack| &attack.heads)
            .filter_map(|head| head.stem.map(|(start, _, _)| start))
    }).collect();
    if direction_candidates.is_empty() {
        return claimed;
    }
    let mut planned: BTreeMap<_, _> = edits.drain(..).map(|edit| (edit.0, edit)).collect();
    for (group, side) in direction_candidates {
        let affected = group.attacks.iter().filter_map(|attack| attack.heads[0].stem);
        if !affected.clone().all(|(start, _, old)| {
            planned.get(&start).map_or(old, |edit| edit.2) == side.xml()
        }) {
            continue;
        }
        let away = match side { Direction::Up => Direction::Down, Direction::Down => Direction::Up };
        for (start, end, old) in affected {
            if old == away.xml() {
                planned.remove(&start);
            } else {
                planned.insert(start, (start, end, away.xml()));
            }
        }
    }
    edits.extend(planned.into_values());
    claimed
}

struct SimultaneousHead {
    source: (usize, usize),
    edit: Option<StemEdit>,
    tied: bool,
}

pub(super) struct SimultaneousStemPair([SimultaneousHead; 2]);

fn simultaneous_stem_pair(
    groups: &[Group<'_>],
    component: &[usize],
) -> Option<SimultaneousStemPair> {
    let &[first, second] = component else {
        return None;
    };
    let (a, a_head) = groups[first].single_unflagged_head()?;
    let (b, b_head) = groups[second].single_unflagged_head()?;
    if a.staff != b.staff
        || a.voice == b.voice
        || a.clef != b.clef
        || (a.start, a.end) != (b.start, b.end)
    {
        return None;
    }
    let (upper, lower) = match a_head.distance.cmp(&b_head.distance) {
        std::cmp::Ordering::Greater => (a_head, b_head),
        std::cmp::Ordering::Less => (b_head, a_head),
        std::cmp::Ordering::Equal => return None,
    };
    let describe = |head: &Head, direction: Direction| -> Option<_> {
        let (start, end, existing) = head.stem?;
        let expected = direction.xml();
        Some(SimultaneousHead {
            source: head.source,
            edit: (existing != expected).then_some((start, end, expected)),
            tied: head.ties?.sides != TieSides::default(),
        })
    };
    Some(SimultaneousStemPair([
        describe(upper, Direction::Up)?,
        describe(lower, Direction::Down)?,
    ]))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum H2bReason {
    StrictOrder(H2bRejection),
    CrossStaffVoice,
    Haltekettenautoritaet,
    UnsupportedBeamPair,
    BeamDirection,
    EstablishedRule(&'static str),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum H2bDecision {
    Eligible { changes: usize },
    Rejected(H2bReason),
}

struct H2bComponent {
    groups: Vec<usize>,
    // Include heads already on the desired side in the conflict check.
    directions: Vec<(StemEdit, &'static str)>,
}

fn h2b_component(
    measure: Node<'_, '_>,
    groups: &[Group<'_>],
    relations: &[Relation],
    indices: &[usize],
    bound_ties: &BTreeSet<(usize, usize)>,
) -> Result<Vec<(StemEdit, &'static str)>, H2bReason> {
    let directions = strict_component_directions(groups, relations, indices)
        .map_err(H2bReason::StrictOrder)?;
    let is_anchor = |index: usize| {
        groups[index].attacks.iter().any(|attack| attack.short_chord_member)
    };
    if indices.iter().copied().zip(&directions).any(|(index, direction)| {
        is_anchor(index) && groups[index].attacks.iter().flat_map(|attack| &attack.heads)
            .any(|head| head.stem.is_none_or(|(_, _, old)| old != direction.xml()))
    }) {
        return Err(H2bReason::BeamDirection);
    }
    let [first, second] = indices else {
        return Err(H2bReason::UnsupportedBeamPair);
    };
    let anchor = match (is_anchor(*first), is_anchor(*second)) {
        (true, false) => 0,
        (false, true) => 1,
        _ => return Err(H2bReason::UnsupportedBeamPair),
    };
    let opposite = &groups[indices[1 - anchor]];
    let [single] = opposite.attacks.as_slice() else {
        return Err(H2bReason::UnsupportedBeamPair);
    };
    if single.beam.is_some() || single.heads.len() != 1 || single.has_chord_members {
        return Err(H2bReason::UnsupportedBeamPair);
    }
    let heads = indices.iter().flat_map(|&index| {
        groups[index].attacks.iter().flat_map(|attack| &attack.heads)
    });
    if heads.clone().any(|head| {
        bound_ties.contains(&head.source)
            || head.ties.is_none_or(|ties| ties.sides != TieSides::default())
    }) {
        return Err(H2bReason::Haltekettenautoritaet);
    }
    let staff = groups[indices[0]].staff();
    let mut measure_notes = measure.children().filter(|note| note.has_tag_name("note"));
    // E049 needs a voice present on both staves in the measure. A complete
    // same-staff H2b group cannot certify what E049 will do to that voice.
    if measure_notes.any(|note| {
        staff_of(note) != Some(staff)
            && indices.iter().any(|&index| {
                groups[index].voice() == field(note, "voice").unwrap_or("1")
            })
    }) {
        return Err(H2bReason::CrossStaffVoice);
    }
    Ok(indices.iter().zip(directions).flat_map(|(&index, direction)| {
        groups[index].attacks.iter().flat_map(|attack| &attack.heads).filter_map(move |head| {
            head.stem.map(|(start, end, existing)| ((start, end, direction.xml()), existing))
        })
    }).collect())
}

fn measure_edits(
    measure: Node<'_, '_>,
    groups: &[Group<'_>],
    other_symbols: &[PositionedSymbol],
    simultaneous_candidates: &mut Vec<SimultaneousStemPair>,
    bound_ties: &BTreeSet<(usize, usize)>,
    mut probe: impl FnMut(&[usize], H2bDecision),
) -> Vec<StemEdit> {
    let relations = compare_groups(groups);
    let isolated = isolated_directions(groups, &relations);
    let mut visited = vec![false; groups.len()];
    let mut edits = Vec::new();
    let mut h2b = Vec::new();
    let mut pending = Vec::new();
    for (root, &isolated_direction) in isolated.iter().enumerate() {
        if visited[root] {
            continue;
        }
        pending.push(root);
        let mut component = Vec::new();
        while let Some(i) = pending.pop() {
            if std::mem::replace(&mut visited[i], true) {
                continue;
            }
            component.push(i);
            pending.extend(relations[i].neighbors.iter().copied());
        }
        // Special rules retain the original input and precedence. H2b plans
        // compete with them before a single combined edit list is emitted.
        let mut h2b_plan = (component.len() > 1).then(|| {
            h2b_component(measure, groups, &relations, &component, bound_ties)
        });
        let writable = component.iter().all(|&i| groups[i].writable());
        let directions = if !writable {
            None
        } else if component.len() == 1 {
            isolated_direction.map(|direction| vec![direction])
        } else {
            overlapping_directions(groups, &relations, &component).or_else(|| {
                let separation = separated_beam_directions(groups, &component, other_symbols);
                if separation.is_some() && h2b_plan.as_ref().is_some_and(Result::is_ok) {
                    h2b_plan = Some(Err(H2bReason::EstablishedRule("separated_beam_directions")));
                }
                separation
            })
        };
        match h2b_plan {
            Some(Ok(directions)) => h2b.push(H2bComponent { groups: component.clone(), directions }),
            Some(Err(reason)) => probe(&component, H2bDecision::Rejected(reason)),
            None => {}
        }
        let Some(directions) = directions else {
            if writable {
                simultaneous_candidates.extend(simultaneous_stem_pair(groups, &component));
            }
            continue;
        };
        for (i, direction) in component.into_iter().zip(directions) {
            edits.extend(
                groups[i]
                    .attacks
                    .iter()
                    .flat_map(|attack| &attack.heads)
                    .filter_map(|head| {
                        let (start, end, existing) = head.stem?;
                        (existing != direction.xml()).then_some((start, end, direction.xml()))
                    }),
            );
        }
    }
    let interleaved = clear_interleaved_horizontal_beams(groups, other_symbols, &mut edits);
    let flag_edits = separate_flag_from_beam(groups, &edits, false);
    let flags: BTreeSet<_> = flag_edits.iter().map(|edit| edit.0).collect();
    edits.extend(flag_edits);
    if h2b.is_empty() {
        return edits;
    }
    let established: BTreeMap<_, _> = edits.iter().map(|&edit| (edit.0, edit)).collect();
    for component in h2b {
        let blocking_rule = component.directions.iter().find_map(|&(edit, _)| {
            if interleaved.contains(&edit.0) {
                Some("clear_interleaved_horizontal_beams")
            } else if flags.contains(&edit.0) {
                Some("separate_flag_from_beam")
            } else if established.get(&edit.0).is_some_and(|&other| other != edit) {
                Some("overlapping_directions")
            } else {
                None
            }
        });
        if let Some(rule) = blocking_rule {
            probe(&component.groups, H2bDecision::Rejected(H2bReason::EstablishedRule(rule)));
            continue;
        }
        let start = edits.len();
        edits.extend(component.directions.into_iter().filter_map(|(edit, existing)| {
            (edit.2 != existing && !established.contains_key(&edit.0)).then_some(edit)
        }));
        probe(&component.groups, H2bDecision::Eligible { changes: edits.len() - start });
    }
    edits
}

pub(super) fn plan_master_stem_directions(xml: &str, allow_direct_master: bool) -> Vec<StemEdit> {
    plan_stem_directions(xml, false, |_, measure, groups, _| {
        let mut edits = separate_flag_from_beam(groups, &[], true);
        edits.extend(bounded_lines::bounded_directions(measure, groups, &edits));
        if allow_direct_master {
            let voices = visible_voice_counts(measure);
            edits.extend(groups.iter().zip(compare_groups(groups)).filter_map(|(group, relation)| {
                if voices[group.staff()] != 1 || !relation.neighbors.is_empty() || !group.writable() {
                    return None;
                }
                let (attack, head) = group.single_unflagged_head()?;
                if attack.has_chord_members || head.ties?.sides != TieSides::default() {
                    return None;
                }
                let direction = isolated_direction(group)?.xml();
                let (start, end, existing) = head.stem?;
                (existing != direction).then_some((start, end, direction))
            }));
        }
        edits
    })
}

pub(super) fn plan_h3_stem_directions(
    xml: &str,
    authenticated_chains: &[Vec<std::ops::Range<usize>>],
    incumbent: &[StemEdit],
) -> Option<H3StemProposal> {
    let bound_ties = authenticated_chains.iter().flatten()
        .map(|range| (range.start, range.end)).collect();
    let established: BTreeMap<_, _> = incumbent.iter().map(|&edit| (edit.0, edit)).collect();
    let mut print_groups = Vec::new();
    let mut unbound = false;
    let mut edits = plan_stem_directions(xml, true, |ordinal, measure, groups, _| {
        let voices = visible_voice_counts(measure);
        let clear_boundary = [unambiguous_tie_carry(measure, 0), unambiguous_tie_carry(measure, 1)];
        // The PDF reader counts all serialized pitched notes before selecting the
        // visible, stem-bearing chord anchors used as occurrence keys.
        let ordinals: BTreeMap<_, _> = measure.children()
            .filter(|note| note.has_tag_name("note") && child(*note, "pitch").is_some())
            .enumerate().map(|(index, note)| (note.range().start, index)).collect();
        let mut edits = Vec::new();
        for (group, relation) in groups.iter().zip(compare_groups(groups)) {
            let staff = group.staff();
            let Some(direction) = isolated_h3_direction(
                measure, group, &relation, voices[staff], clear_boundary[staff], &bound_ties,
            ) else { continue };
            // A beamed line crossing the middle needs a clearance and phrasing
            // comparison beyond the present direction and beam readback.
            if group.attacks[0].beam.is_some() {
                let mut heads = group.attacks.iter().flat_map(|attack| &attack.heads);
                if heads.clone().any(|head| head.distance < 0)
                    && heads.any(|head| head.distance > 0)
                {
                    continue;
                }
            }
            let target = direction.xml();
            let mut changes = Vec::new();
            let mut conflict = false;
            for head in group.attacks.iter().flat_map(|attack| &attack.heads) {
                let Some((start, end, original)) = head.stem else { unbound = true; break };
                if let Some(&(_, incumbent_end, incumbent_direction)) = established.get(&start) {
                    if incumbent_end != end || incumbent_direction != target {
                        conflict = true;
                        break;
                    }
                } else if original != target {
                    changes.push((start, end, target));
                }
            }
            if conflict || changes.is_empty() {
                continue;
            }
            let Some(pitched_ordinals) = group.attacks.iter().map(|attack| {
                ordinals.get(&attack.heads.first()?.source.0).copied()
            }).collect::<Option<Vec<_>>>() else { unbound = true; break };
            print_groups.push(H3PrintGroup {
                measure: ordinal,
                staff: [1, 2][staff],
                pitched_ordinals,
                direction,
                beamed: group.attacks[0].beam.is_some(),
            });
            edits.extend(changes);
        }
        edits
    });
    if unbound || edits.is_empty() {
        return None;
    }
    edits.extend_from_slice(incumbent);
    edits.sort_unstable_by_key(|edit| edit.0);
    Some(H3StemProposal { edits, groups: print_groups })
}

pub(super) fn plan_final_stem_directions(
    xml: &str,
    authenticated_chains: &[Vec<std::ops::Range<usize>>],
) -> (Vec<StemEdit>, Vec<SimultaneousStemPair>) {
    plan_final_stem_directions_with_probe(xml, authenticated_chains, |_, _, _, _| {})
}

fn plan_final_stem_directions_with_probe(
    xml: &str,
    authenticated_chains: &[Vec<std::ops::Range<usize>>],
    mut probe: impl FnMut(Node<'_, '_>, &[Group<'_>], &[usize], H2bDecision),
) -> (Vec<StemEdit>, Vec<SimultaneousStemPair>) {
    let bound_ties = authenticated_chains.iter().flatten()
        .map(|range| (range.start, range.end)).collect();
    let mut simultaneous = Vec::default();
    let established = plan_stem_directions(xml, false, |_, measure, groups, other_symbols| {
        let mut edits = measure_edits(measure, groups, other_symbols, &mut simultaneous, &bound_ties,
            |indices, decision| probe(measure, groups, indices, decision));
        edits.extend(bounded_lines::bounded_directions(measure, groups, &edits));
        edits
    });
    (established, simultaneous)
}

pub(super) fn plan_bound_simultaneous_stem_directions(
    pairs: Vec<SimultaneousStemPair>,
    authenticated_chains: &[Vec<std::ops::Range<usize>>],
    established: &[StemEdit],
) -> Vec<StemEdit> {
    let touched = |(start, end)| {
        established
            .iter()
            .any(|&(first, last, _)| first < end && start < last)
    };
    let admissible: Vec<_> = pairs
        .into_iter()
        .filter_map(|SimultaneousStemPair(pair)| {
            if pair.iter().any(|head| touched(head.source)) {
                return None;
            }
            pair.iter()
                .filter_map(|head| head.edit.map(|edit| (head, edit)))
                .map(|(head, edit)| {
                    if !head.tied {
                        return Some((edit, None));
                    }
                    // The occurrence owner binds this entire chain. Only the member
                    // with a proven simultaneous role contributes an edit.
                    let mut matching = authenticated_chains.iter().enumerate().filter(|(_, chain)| {
                        chain.iter().any(|range| (range.start, range.end) == head.source)
                    });
                    let (index, chain) = matching.next()?;
                    if matching.next().is_some()
                        || chain.len() < 2
                        || chain.iter().any(|range| range.is_empty() || touched((range.start, range.end)))
                        || !chain.windows(2).all(|pair| pair[0].end <= pair[1].start)
                    {
                        return None;
                    }
                    Some((edit, Some(index)))
                })
                .collect::<Option<Vec<_>>>()
        })
        .collect();
    let mut chain_uses = vec![0; authenticated_chains.len()];
    for &(_, chain) in admissible.iter().flatten() {
        if let Some(index) = chain {
            chain_uses[index] += 1;
        }
    }
    admissible
        .into_iter()
        .filter(|pair| {
            pair.iter()
                .all(|&(_, chain)| chain.is_none_or(|index| chain_uses[index] == 1))
        })
        .flatten()
        .map(|(edit, _)| edit)
        .collect()
}

pub(super) fn plan_tied_stem_chains(
    xml: &str,
    authenticated_chains: &[Vec<std::ops::Range<usize>>],
) -> Vec<Vec<StemEdit>> {
    tie_chain::plan(xml, authenticated_chains)
}

pub(super) fn plan_productive_tied_stem_chains(
    xml: &str,
    authenticated_chains: &[Vec<std::ops::Range<usize>>],
) -> Vec<Vec<StemEdit>> {
    tie_chain::plan_productive(xml, authenticated_chains)
}

fn plan_stem_directions(
    xml: &str,
    single_part_only: bool,
    mut decide: impl FnMut(usize, Node<'_, '_>, &[Group<'_>], &[PositionedSymbol]) -> Vec<StemEdit>,
) -> Vec<StemEdit> {
    let Ok(document) = Document::parse(xml) else {
        return Vec::new();
    };
    let mut edits = Vec::new();
    let parts = document
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("part"));
    if single_part_only && parts.clone().nth(1).is_some() {
        return edits;
    }
    for part in parts {
        let mut context = PrintContext::default();
        for (index, measure) in part.children().filter(|n| n.has_tag_name("measure")).enumerate() {
            let print = context.for_measure(measure);
            if print.iter().any(Option::is_some)
                && let Some(printed) = collect_attacks(xml, measure, print)
            {
                edits.extend(decide(index + 1, measure, &beam_groups(printed.attacks), &printed.other_symbols));
            }
        }
    }
    edits.sort_unstable_by_key(|edit| edit.0);
    edits
}

pub(super) fn matches_planned_stem_edit(source: &str, post: &str, edits: &[StemEdit]) -> bool {
    let mut old = 0;
    let mut new = 0;
    for &(start, end, replacement) in edits {
        if start < old || source.get(start..end).is_none_or(str::is_empty) {
            return false;
        }
        let unchanged = start - old;
        if source.get(old..start) != post.get(new..new + unchanged) {
            return false;
        }
        new += unchanged;
        if post.get(new..new + replacement.len()) != Some(replacement) {
            return false;
        }
        new += replacement.len();
        old = end;
    }
    source.get(old..) == post.get(new..)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stem_edit_rejects_bad_ranges_even_when_text_matches() {
        assert!(!matches_planned_stem_edit("abc", "abXbc", &[(2, 1, "X")]));
        assert!(!matches_planned_stem_edit("abc", "aXbc", &[(1, 1, "X")]));
        assert!(!matches_planned_stem_edit("abc", "XY", &[(0, 2, "X"), (1, 3, "Y")]));
        assert!(!matches_planned_stem_edit("éa", "Xa", &[(0, 1, "X")]));
        assert!(!matches_planned_stem_edit("abc", "X", &[(0, usize::MAX, "X")]));
        assert!(matches_planned_stem_edit("éab", "éXY", &[(2, 3, "X"), (3, 4, "Y")]));
    }

    fn h2b_directions(body: &str) -> Result<Vec<&'static str>, H2bRejection> {
        let xml = score(body);
        let document = Document::parse(&xml).unwrap();
        let measure = document.descendants().find(|node| node.has_tag_name("measure")).unwrap();
        let print = PrintContext::default().for_measure(measure);
        let groups = beam_groups(collect_attacks(&xml, measure, print).unwrap().attacks);
        let relations = compare_groups(&groups);
        let component = (0..groups.len()).collect::<Vec<_>>();
        strict_component_directions(&groups, &relations, &component)
            .map(|directions| directions.into_iter().map(Direction::xml).collect())
    }

    #[test]
    fn h2b_strict_separation_checks_every_head_and_half_open_overlap() {
        let top = h2_quarter("G", 9, "down");
        let chord_head = |step| h2_quarter(step, 9, "down").replace("<note>", "<note><chord/>");
        let other = h2_quarter("D", 2, "up");
        let rewind = "<backup><duration>8</duration></backup>";
        let together = |step| format!("{top}{}{rewind}{other}", chord_head(step));
        assert_eq!(h2b_directions(&together("E")), Ok(vec!["<stem>down</stem>", "<stem>up</stem>"]));
        assert_eq!(h2b_directions(&together("D")), Err(H2bRejection::EqualHead));
        assert_eq!(h2b_directions(&together("C")), Err(H2bRejection::Crossing));

        let at_boundary = format!(
            "{top}{}{rewind}<forward><duration>8</duration></forward>{other}", chord_head("E"),
        );
        assert_eq!(h2b_directions(&at_boundary), Err(H2bRejection::NoOverlap));
    }

    #[test]
    fn h2b_keeps_both_roles_across_the_whole_beam() {
        let beamed = |step, marker| note(step, 4, 9, "down", &format!("<beam>{marker}</beam>"))
            .replace("<stem>", "<type>eighth</type><stem>");
        let start = beamed("G", "begin");
        let other = h2_quarter("D", 2, "up");
        let rewind = "<backup><duration>8</duration></backup>";
        let body = |step| format!("{start}{}{rewind}{other}", beamed(step, "end"));
        assert_eq!(h2b_directions(&body("E")), Ok(vec!["<stem>down</stem>", "<stem>up</stem>"]));
        assert_eq!(h2b_directions(&body("C")), Err(H2bRejection::Crossing));
        assert_eq!(h2b_directions(&body("D")), Err(H2bRejection::EqualHead));
    }

    fn h2b_short_chord_score(beam_stem: &str, opponent_start: usize, opponent_stem: &str) -> String {
        let first = note("D", 8, 1, beam_stem, "<beam number=\"1\">begin</beam>")
            .replace("<stem>", "<type>eighth</type><stem>");
        let short = note("A", 4, 1, beam_stem, "")
            .replace("<note>", "<note><chord/>")
            .replace("<stem>", "<type>16th</type><stem>");
        let last = note("F", 8, 1, beam_stem, "<beam number=\"1\">end</beam>")
            .replace("<stem>", "<type>eighth</type><stem>");
        let opponent = note("C", 8, 7, opponent_stem, "")
            .replace("<stem>", "<type>eighth</type><stem>");
        score(&format!("{first}{short}{last}<backup><duration>16</duration></backup>\
            <forward><duration>{opponent_start}</duration></forward>{opponent}"))
    }

    fn h2b_short_chord_decisions(xml: &str) -> Vec<H2bDecision> {
        let mut decisions = Vec::new();
        plan_final_stem_directions_with_probe(xml, &[], |_, _, _, decision| {
            decisions.push(decision);
        });
        decisions
    }

    #[test]
    fn final_owner_flips_only_the_standalone_flag_against_the_established_beam() {
        for label in ["1", "47"] {
            let input = h2b_short_chord_score("up", 8, "up").replace("synthetic", label);
            let expected = h2b_short_chord_score("up", 8, "down").replace("synthetic", label);
            assert_eq!(h2b_short_chord_decisions(&input), [H2bDecision::Eligible { changes: 1 }]);
            assert_eq!(preview(&input), expected);
            assert_eq!(h2b_short_chord_decisions(&expected), [H2bDecision::Eligible { changes: 0 }]);
            assert_eq!(preview(&expected), expected);
        }
    }

    #[test]
    fn final_owner_decides_independent_printed_components_without_ranking() {
        fn duplicate_measure(xml: &str) -> String {
            let start = xml.find("<measure").unwrap();
            let end = xml.find("</measure>").unwrap() + "</measure>".len();
            let second = xml[start..end].replace("synthetic", "47");
            format!("{}{second}{}", &xml[..end], &xml[end..])
        }

        let input = duplicate_measure(&h2b_short_chord_score("up", 8, "up"));
        let expected = duplicate_measure(&h2b_short_chord_score("up", 8, "down"));
        assert_eq!(h2b_short_chord_decisions(&input), [H2bDecision::Eligible { changes: 1 }; 2]);
        assert_eq!(preview(&input), expected);
    }

    #[test]
    fn final_owner_leaves_short_chord_overlap_and_unproved_beam_direction_to_the_established_plan() {
        let overlap = h2b_short_chord_score("up", 4, "up");
        assert_eq!(h2b_short_chord_decisions(&overlap), [H2bDecision::Rejected(
            H2bReason::StrictOrder(H2bRejection::ShortChordOverlap))]);
        assert_eq!(preview(&overlap), overlap);

        let reversed_beam = h2b_short_chord_score("down", 8, "up");
        assert_eq!(h2b_short_chord_decisions(&reversed_beam), [
            H2bDecision::Rejected(H2bReason::BeamDirection)]);
        assert_eq!(preview(&reversed_beam), reversed_beam);

        let tied = h2b_short_chord_score("up", 8, "up").replace(
            "<chord/><pitch><step>A</step><octave>5</octave></pitch><duration>4</duration>",
            "<chord/><pitch><step>A</step><octave>5</octave></pitch><duration>4</duration><tie type=\"start\"/>",
        );
        assert_eq!(h2b_short_chord_decisions(&tied), [
            H2bDecision::Rejected(H2bReason::Haltekettenautoritaet)]);
        assert_eq!(preview(&tied), tied);
    }

    fn score(body: &str) -> String {
        format!(
            "<score-partwise><part id=\"P\"><measure number=\"synthetic\"><attributes><divisions>8</divisions><clef number=\"1\"><sign>G</sign><line>2</line></clef></attributes>{body}</measure></part></score-partwise>"
        )
    }

    fn note(step: &str, duration: u8, voice: u8, stem: &str, beam: &str) -> String {
        format!(
            "<note><pitch><step>{step}</step><octave>5</octave></pitch><duration>{duration}</duration><voice>{voice}</voice><stem>{stem}</stem>{beam}</note>"
        )
    }

    fn preview(source: &str) -> String {
        super::super::project_final_stem_directions(source, &[]).unwrap()
            .map_or_else(|| source.to_owned(), |(output, receipt)| {
                receipt.validate_preserving_transition::<super::super::NotationPolishPreservingMint>(source, &output).unwrap();
                output
            })
    }

    fn h2_quarter(step: &str, voice: u8, stem: &str) -> String {
        note(step, 8, voice, stem, "").replace("<stem>", "<type>quarter</type><stem>")
    }

    #[test]
    fn equal_interval_single_heads_use_their_strict_written_order() {
        let upper = h2_quarter("F", 9, "down");
        let lower = h2_quarter("D", 2, "up");
        let correct_upper = h2_quarter("F", 9, "up");
        let correct_lower = h2_quarter("D", 2, "down");
        let rewind = "<backup><duration>8</duration></backup>";
        let body = format!("{upper}{rewind}{lower}");
        let expected = format!("{correct_upper}{rewind}{correct_lower}");
        assert_eq!(preview(&score(&body)), score(&expected));
        assert_eq!(preview(&score(&expected)), score(&expected));

        let second_body = format!("{lower}{rewind}{upper}");
        let second_expected = format!("{correct_lower}{rewind}{correct_upper}");
        let duplicate = score(&format!(
            "{body}</measure><measure number=\"another\">{second_body}"
        ));
        let expected_duplicate = score(&format!(
            "{expected}</measure><measure number=\"another\">{second_expected}"
        ));
        assert_eq!(preview(&duplicate), expected_duplicate);
    }

    #[test]
    fn equal_interval_tied_head_requires_complete_chain_and_leaves_solo_tail() {
        let tied = |tie: &str, stem: &str| {
            h2_quarter("F", 9, stem)
                .replace("<voice>", &format!("<tie type=\"{tie}\"/><voice>"))
                .replace(
                    "</note>",
                    &format!("<notations><tied type=\"{tie}\"/></notations></note>"),
                )
        };
        let single = tied("start", "down");
        let solo = tied("stop", "down");
        let other = h2_quarter("D", 2, "down");
        let input = score(&format!(
            "{single}{solo}<backup><duration>16</duration></backup>{other}"
        ));
        let expected = input.replacen(&single, &tied("start", "up"), 1);
        let document = Document::parse(&input).unwrap();
        let ranges = document.descendants()
            .filter(|node| node.has_tag_name("note"))
            .map(|node| node.range())
            .collect::<Vec<_>>();
        assert_eq!(ranges.len(), 3);
        for chain in [&ranges[..0], &ranges[..1], &ranges[1..2]] {
            assert!(super::super::project_final_stem_directions(&input, &[chain.to_vec()])
                .unwrap().is_none());
        }
        let (_, pairs) = plan_final_stem_directions(&input, &[]);
        let solo_stem_offset = input[ranges[1].clone()].find("<stem>").unwrap();
        let start = ranges[1].start + solo_stem_offset;
        let incumbent_edit = (start, start + "<stem>down</stem>".len(), "<stem>up</stem>");
        assert!(plan_bound_simultaneous_stem_directions(
            pairs, &[ranges[..2].to_vec()], &[incumbent_edit],
        ).is_empty());
        let (output, receipt) = super::super::project_final_stem_directions(
            &input,
            &[ranges[..2].to_vec()],
        )
        .unwrap()
        .expect("an authenticated overlapping head has an independent role");
        receipt.validate_preserving_transition::<super::super::NotationPolishPreservingMint>(
            &input, &output,
        ).unwrap();
        assert_eq!(output, expected);
    }

    #[test]
    fn equal_interval_heads_refuse_equal_height_and_a_third_sounding_voice() {
        let first = h2_quarter("F", 9, "down");
        let rewind = "<backup><duration>8</duration></backup>";
        let equal = h2_quarter("F", 2, "up");
        let lower = h2_quarter("D", 2, "up");
        let third = h2_quarter("E", 4, "up");
        for body in [
            format!("{first}{rewind}{equal}"),
            format!("{first}{rewind}{lower}{rewind}{third}"),
        ] {
            let input = score(&body);
            assert_eq!(preview(&input), input);
        }
    }

    #[test]
    fn duration_defaults_only_apply_to_notes_without_duration() {
        for (xml, expected_duration, expected_cursor) in [
            ("<note><grace/></note>", Some(0), Some(4)),
            ("<note><chord/><duration>2</duration></note>", Some(2), Some(4)),
            ("<note><duration>2</duration></note>", Some(2), Some(6)),
            ("<note><duration/></note>", None, None),
            ("<note><duration>2</duration><duration>3</duration></note>", None, None),
            ("<note><duration>2<x/></duration></note>", None, None),
            ("<note><duration>2<!--split-->0</duration></note>", None, None),
            ("<forward><duration>2<?p x?>0</duration></forward>", None, None),
            ("<backup><duration>4<!--split-->0</duration></backup>", None, None),
            ("<backup><duration>4<!--end--> </duration></backup>", Some(4), Some(0)),
            ("<note><duration>-1</duration></note>", None, None),
            ("<note><duration>invalid</duration></note>", None, None),
            ("<forward/>", None, None),
            ("<backup/>", None, None),
            ("<backup><duration>5</duration></backup>", Some(5), None),
        ] {
            let document = Document::parse(xml).unwrap();
            let node = document.root_element();
            assert_eq!(rhythmic_duration(node), expected_duration, "{xml}");
            assert_eq!(rhythmic_cursor(node, 4), expected_cursor, "{xml}");
        }
    }

    #[test]
    fn ambiguous_backup_never_authorizes_countervoice_stems() {
        let first = note("F", 2, 7, "down", "<beam>begin</beam>");
        let last = note("E", 2, 7, "up", "<beam>end</beam>");
        let lower = note("C", 4, 2, "up", "");
        let xml = score(&format!("{first}{last}<backup><duration>4</duration></backup>{lower}"));
        let edits = |source: &str| plan_final_stem_directions(source, &[]).0;
        assert_eq!(edits(&xml).len(), 2);
        let split = xml.replace(">4</duration></backup>", ">4<!--split-->0</duration></backup>");
        assert!(edits(&split).is_empty());
    }

    #[test]
    fn final_stem_direction_treats_the_complete_beam_with_its_countervoice() {
        let beam_a = note("F", 2, 7, "down", "<beam number=\"1\">begin</beam>");
        let beam_b = note("E", 2, 7, "up", "<beam number=\"1\">end</beam>");
        let lower = note("C", 4, 2, "up", "");
        let xml = score(&format!(
            "{beam_a}{beam_b}<backup><duration>4</duration></backup>{lower}"
        ));
        let expected = score(&format!(
            "{}{beam_b}<backup><duration>4</duration></backup>{}",
            beam_a.replace("<stem>down</stem>", "<stem>up</stem>"),
            lower.replace("<stem>up</stem>", "<stem>down</stem>")
        ));
        assert_eq!(preview(&xml), expected);
        let (edits, _) = plan_final_stem_directions(&xml, &[]);
        assert!(matches_planned_stem_edit(&xml, &expected, &edits));
        assert!(!matches_planned_stem_edit(
            &xml,
            &expected.replace("<voice>2</voice>", "<voice>4</voice>"),
            &edits,
        ));
        assert_eq!(preview(&expected), expected);
    }

    #[test]
    fn final_stem_direction_joins_isolated_heads_and_guards_unknown_roles() {
        let first = note("F", 2, 1, "up", "<beam number=\"1\">begin</beam>");
        let last = note("E", 2, 1, "up", "<beam number=\"1\">end</beam>");
        let xml = score(&format!("{first}{last}"));
        assert_eq!(
            preview(&xml),
            xml.replace("<stem>up</stem>", "<stem>down</stem>")
        );
        for unresolved in [
            score(&format!(
                "{first}<forward><duration>2</duration></forward>{last}"
            )),
            score(&format!(
                "{first}{last}<backup><duration>4</duration></backup>{}",
                note("F", 4, 2, "up", "")
            )),
            score(&format!(
                "<direction><direction-type><octave-shift type=\"down\"/></direction-type></direction>{first}{last}"
            )),
        ] {
            assert_eq!(preview(&unresolved), unresolved);
        }
    }

    #[test]
    fn staff_comments_do_not_move_notes_or_octave_marks() {
        let bass = r#"<attributes><clef number="2"><sign>F</sign><line>4</line></clef></attributes>"#;
        let head = note("C", 8, 1, "up", "")
            .replace("<octave>5", "<octave>4")
            .replace("<stem>", "<type>quarter</type><stem>");
        let input = |staff: &str| score(&format!("{bass}{}", head.replace("</note>", &format!("{staff}</note>"))));
        let check = |xml: &str, expected: &str| {
            let master = plan_master_stem_directions(xml, true);
            let final_edits = plan_final_stem_directions(xml, &[]).0;
            assert!(matches_planned_stem_edit(xml, expected, &master), "{xml}");
            assert!(matches_planned_stem_edit(xml, expected, &final_edits), "{xml}");
        };
        for staff in ["2", "<!--lower-->2", "<?lane lower?>2", " <!--a-->2<!--b--> "] {
            let xml = input(&format!("<staff>{staff}</staff>"));
            check(&xml, &xml.replace("<stem>up</stem>", "<stem>down</stem>"));
        }
        for staff in ["", "<staff>1</staff>", "<staff>2<!--split-->0</staff>",
            "<staff>2</staff><staff>1</staff>", "<staff>2<x/></staff>"]
        {
            let xml = input(staff);
            check(&xml, &xml);
        }
        let shift = r#"<direction><direction-type><octave-shift type="down" size="8"/></direction-type><staff><!--lower-->2</staff></direction>"#;
        let xml = score(&format!("{bass}{shift}{}", head.replace("<stem>up", "<stem>down")));
        check(&xml, &xml.replace("<stem>down</stem>", "<stem>up</stem>"));
        let unknown = xml.replace("<!--lower-->2", "2<!--split-->0");
        check(&unknown, &unknown);
        let next = unknown.replace("</measure>", &format!(
            "</measure><measure number=\"next\">{}</measure>", head.replace("<stem>up", "<stem>down")
        ));
        check(&next, &next);
    }

    #[test]
    fn direct_master_places_free_quarters_and_halves_on_both_staves() {
        let upper = note("E", 8, 1, "up", "<staff>1</staff>")
            .replace("<stem>", "<type>quarter</type><stem>");
        let lower = note("A", 16, 2, "down", "<staff>2</staff>")
            .replace("<stem>", "<type>half</type><stem>")
            .replace("<octave>5</octave>", "<octave>2</octave>");
        let clef = r#"<attributes><clef number="2"><sign>F</sign><line>4</line></clef></attributes>"#;
        for copies in [1, 2] {
            let rewind = format!("<backup><duration>{}</duration></backup>", 8 * copies);
            let input = score(&format!("{clef}{}{rewind}{}", upper.repeat(copies), lower.repeat(copies)));
            let expected = score(&format!(
                "{clef}{}{rewind}{}",
                upper.replace("<stem>up</stem>", "<stem>down</stem>").repeat(copies),
                lower.replace("<stem>down</stem>", "<stem>up</stem>").repeat(copies),
            ));
            assert!(plan_master_stem_directions(&input, false).is_empty());
            assert_eq!(plan_master_stem_directions(&input, true).len(), 2 * copies);
            let (output, receipt) = super::super::project_master_stem_directions(&input, true)
                .unwrap().expect("directly consumed Master has isolated heads");
            receipt.validate_preserving_transition::<super::super::NotationPolishPreservingMint>(&input, &output).unwrap();
            assert_eq!(output, expected);
            assert!(plan_master_stem_directions(&output, true).is_empty());
        }
    }

    #[test]
    fn direct_master_refuses_unqualified_heads_and_other_visible_voices() {
        let target = note("E", 8, 1, "up", "").replace("<stem>", "<type>quarter</type><stem>");
        let overlap = "<backup><duration>8</duration></backup>";
        let rest = "<note><rest/><duration>8</duration><voice>2</voice><type>quarter</type></note>";
        let unflagged_type = "<type>quarter</type>";
        let hidden_chord = target
            .replace("<note>", "<note print-object=\"no\">")
            .replace("<pitch>", "<chord/><pitch>");
        for input in [
            score(&format!("{target}{rest}")),
            score(&format!("{target}{overlap}{target}")),
            score(&format!("{target}{}", target.replace("<pitch>", "<chord/><pitch>"))),
            score(&format!("{target}{hidden_chord}")),
            score(&target.replace(unflagged_type, "<type>eighth</type>")),
            score(&target.replace("<voice>", "<tie type=\"start\"/><voice>")),
            score(&target.replace("</note>", "<notations><tied type=\"stop\"/></notations></note>")),
            score(&target.replace("<note>", "<note><cue/>")),
            score(&target.replace("<step>E</step><octave>5", "<step>B</step><octave>4")),
            score(&target).replace("<sign>G</sign>", "<sign>C</sign>"),
            score(&format!(
                "<direction><direction-type><octave-shift type=\"down\" size=\"8\"/></direction-type></direction>{target}",
            )),
        ] {
            assert!(plan_master_stem_directions(&input, true).is_empty(), "{input}");
        }
    }

    fn h3_chord(staff_pitches: &[(&str, u8)], stem: &str) -> String {
        let body = staff_pitches.iter().enumerate().map(|(index, (step, octave))| {
            let chord = if index == 0 { "" } else { "<chord/>" };
            format!("<note>{chord}<pitch><step>{step}</step><octave>{octave}</octave></pitch>\
                <duration>8</duration><voice>1</voice><type>quarter</type><stem>{stem}</stem></note>")
        }).collect::<String>();
        score(&body)
    }

    #[test]
    fn chord_stems_use_the_actual_pitch_not_example_markup() {
        let edits = |xml: &str| plan_final_stem_directions(xml, &[]).0;
        let mixed = h3_chord(&[("D", 5), ("C", 4)], "up");
        assert!(edits(&mixed).is_empty());
        for example in [
            "<!--<step>D</step><octave>6</octave>-->",
            "<?example <step>D</step><octave>6</octave>?>",
        ] {
            let decorated = mixed.replace("<chord/>", &format!("<chord/>{example}"));
            assert!(edits(&decorated).is_empty(), "{example}");
        }
        let high = h3_chord(&[("D", 5), ("E", 5)], "up");
        assert_eq!(edits(&high).len(), 2);
        let inside = high.replace("<step>E", "<!--<step>C</step><octave>3</octave>--><step>E");
        assert_eq!(edits(&inside).len(), 2);
        for bad in [
            "<step>E</step><step>C</step>",
            "<step>E<!--split-->C</step>",
            "<step>E<x/></step>",
        ] {
            assert!(edits(&high.replace("<step>E</step>", bad)).is_empty(), "{bad}");
        }
    }

    fn preview_h3(source: &str) -> String {
        super::super::project_final_stem_directions_with_h3(source, &[], |_, _, _| true).unwrap()
            .map_or_else(|| source.to_owned(), |(output, receipt)| {
                receipt.validate_preserving_transition::<super::super::NotationPolishPreservingMint>(source, &output).unwrap();
                output
            })
    }

    #[test]
    fn h3_uses_the_farthest_head_then_the_majority_at_equal_extrema() {
        for (pitches, source, expected) in [
            (&[("F", 4), ("D", 5), ("C", 5)][..], "down", "up"),
            (&[("G", 4), ("D", 5), ("C", 5)][..], "up", "down"),
            (&[("G", 4), ("D", 5), ("B", 4)][..], "up", "up"),
        ] {
            let input = h3_chord(pitches, source);
            let output = h3_chord(pitches, expected);
            assert_eq!(preview_h3(&input), output);
            let direct = super::super::project_master_stem_directions_with_h3(&input, true, |_, _, _| true).unwrap();
            assert_eq!(direct.as_ref().map_or(input.as_str(), |(xml, _)| xml.as_str()), output);
            assert!(plan_master_stem_directions(&input, false).is_empty());
            assert_eq!(preview_h3(&output), output);
        }
    }

    #[test]
    fn h3_retains_the_incumbent_for_unresolved_physical_heads_and_second_voices() {
        let single = h3_chord(&[("G", 4), ("D", 5), ("C", 5)], "up");
        let rest = "<note><rest/><duration>8</duration><voice>2</voice><type>quarter</type></note>";
        let hidden = "<note print-object=\"no\"><pitch><step>E</step><octave>4</octave></pitch>\
            <duration>8</duration><voice>2</voice></note>";
        for input in [
            h3_chord(&[("G", 4), ("D", 5), ("C", 5), ("C", 5)], "up"),
            single.replace("</measure>", &format!("{}{}", rest, "</measure>")),
            single.replace("</measure>", &format!("{}{}", hidden, "</measure>")),
        ] {
            assert_eq!(preview_h3(&input), input);
            assert!(super::super::project_master_stem_directions_with_h3(&input, true, |_, _, _| {
                panic!("ineligible groups must not request proof")
            }).unwrap().is_none());
        }
    }

    #[test]
    fn h3_decides_a_complete_beam_under_a_resolved_octave_course() {
        let opening = "<direction><direction-type><octave-shift type=\"down\" size=\"8\"/></direction-type></direction>";
        let closing = "<direction><direction-type><octave-shift type=\"stop\" size=\"8\"/></direction-type></direction>";
        let beamed = |step, marker| note(step, 4, 1, "up", &format!("<beam>{marker}</beam>"))
            .replace("<octave>5</octave>", "<octave>6</octave>")
            .replace("<stem>", "<type>eighth</type><stem>");
        let first = beamed("C", "begin");
        let second = beamed("D", "end");
        let input = score(&format!("{opening}{first}{second}{closing}"));
        let output = input.replace("<stem>up</stem>", "<stem>down</stem>");
        assert_eq!(preview_h3(&input), output);
        let master = super::super::project_master_stem_directions_with_h3(&input, true, |before, after, groups| {
            assert_eq!(before, input);
            assert_eq!(after, output);
            assert_eq!(groups, &[H3PrintGroup {
                measure: 1, staff: 1, pitched_ordinals: vec![0, 1], direction: Direction::Down, beamed: true,
            }]);
            true
        }).unwrap().unwrap();
        assert_eq!(master.0, output);
        assert!(super::super::project_master_stem_directions_with_h3(&input, false, |_, _, _| {
            panic!("a Master that does not own the print must not request proof")
        }).unwrap().is_none());
        let partly_matching = input.replace(&second, &second.replace("<stem>up</stem>", "<stem>down</stem>"));
        assert_eq!(super::super::project_final_stem_directions_with_h3(&partly_matching, &[], |_, after, groups| {
            assert_eq!(after, output);
            assert_eq!(groups[0].pitched_ordinals, [0, 1]);
            true
        }).unwrap().unwrap().0, output);
        let incomplete = input.replace("<beam>end</beam>", "<beam>continue</beam>");
        assert_eq!(preview_h3(&incomplete), incomplete);
        let bad_second_level = input.replace("<beam>end</beam>", "<beam>end</beam><beam number=\"2\">end</beam>");
        assert_eq!(preview_h3(&bad_second_level), bad_second_level);
    }

    #[test]
    fn h3_leaves_a_beamed_line_crossing_the_middle_at_its_incumbent_direction() {
        let lower = note("A", 4, 1, "up", "<beam>begin</beam>")
            .replace("<octave>5</octave>", "<octave>4</octave>")
            .replace("<stem>", "<type>eighth</type><stem>");
        let higher = note("E", 4, 1, "up", "<beam>end</beam>")
            .replace("<stem>", "<type>eighth</type><stem>");
        let input = score(&format!("{lower}{higher}"));
        let absent = |_: &str, _: &str, _: &[H3PrintGroup]| {
            panic!("a crossing beam cannot be submitted for direction-only print evidence")
        };
        assert!(super::super::project_final_stem_directions_with_h3(&input, &[], absent)
            .unwrap().is_none());
        assert!(super::super::project_master_stem_directions_with_h3(&input, true, absent)
            .unwrap().is_none());
    }

    #[test]
    fn ambiguous_beam_levels_block_only_dependent_stem_edits() {
        let phrase = |beam: &str| format!(
            "{}{}<backup><duration>8</duration></backup>{}",
            note("F", 4, 7, "down", beam).replace("<stem>", "<type>eighth</type><stem>"),
            note("E", 4, 7, "up", "<beam>end</beam>").replace("<stem>", "<type>eighth</type><stem>"),
            note("C", 8, 2, "up", "").replace("<stem>", "<type>quarter</type><stem>"),
        );
        let valid = phrase("<beam>begin</beam>");
        let edits = |body: &str| plan_final_stem_directions(&score(body), &[]).0;
        assert_eq!(edits(&valid).len(), 2);
        assert!(h2b_directions(&valid).is_ok());
        assert_eq!(edits(&phrase("<beam>begin<!--ok--> </beam>")).len(), 2);
        for markers in [
            "<beam>begin</beam><beam number=\"1\">end</beam>",
            "<beam number=\"1\">end</beam><beam>begin</beam>",
            "<beam>begin</beam><beam number=\"2\">begin</beam><beam number=\"2\">end</beam>",
            "<beam>begin</beam><beam number=\"9\">end</beam>",
            "<beam>begin<!--split-->ning</beam>",
        ] {
            let bad = phrase(markers);
            assert!(edits(&bad).is_empty(), "{markers}");
            assert_eq!(h2b_directions(&bad), Err(H2bRejection::IncompleteGroup));
            let expected = edits(&valid).into_iter()
                .map(|(a, b, text)| (a + bad.len(), b + bad.len(), text))
                .collect::<Vec<_>>();
            assert_eq!(edits(&format!("{bad}{valid}")), expected, "{markers}");
        }
    }

    #[test]
    fn unproved_h3_preserves_the_whole_incumbent_and_proved_h3_selects_the_whole_proposal() {
        let quarter = h2_quarter("D", 1, "up");
        let incumbent_quarter = quarter.replace("<stem>up</stem>", "<stem>down</stem>");
        let chord = h3_chord(&[("F", 4), ("D", 5), ("C", 5)], "down");
        let (_, chord) = chord.split_once("</attributes>").unwrap();
        let (chord, _) = chord.split_once("</measure>").unwrap();
        let grace = "<note><grace/><pitch><step>A</step><octave>4</octave></pitch>\
            <voice>2</voice><staff>2</staff></note>";
        let input = score(&quarter).replace("</part>",
            &format!("<measure number=\"independent-label\">{grace}{chord}</measure></part>"));
        let incumbent = input.replace(&quarter, &incumbent_quarter);
        let proposed = incumbent.replace(chord, &chord.replace("<stem>down</stem>", "<stem>up</stem>"));
        let expected = [H3PrintGroup {
            measure: 2, staff: 1, pitched_ordinals: vec![1], direction: Direction::Up, beamed: false,
        }];
        assert_eq!(preview(&input), incumbent);
        for proved in [false, true] {
            let proof = |before: &str, after: &str, groups: &[H3PrintGroup]| {
                assert_eq!(before, incumbent);
                assert_eq!(after, proposed);
                assert_eq!(groups, &expected);
                proved
            };
            let render = super::super::project_final_stem_directions_with_h3(&input, &[], proof).unwrap().unwrap();
            let master = super::super::project_master_stem_directions_with_h3(&input, true, proof).unwrap().unwrap();
            for (output, receipt) in [render, master] {
                assert_eq!(output, if proved { &proposed } else { &incumbent }.as_str());
                receipt.validate_preserving_transition::<super::super::NotationPolishPreservingMint>(&input, &output).unwrap();
            }
        }
    }

    #[test]
    fn flagged_countervoice_uses_opposite_stem_with_equal_attacks_under_carried_octave() {
        let first = note("F", 2, 7, "up", "<beam number=\"1\">begin</beam>");
        let last = note("E", 2, 7, "up", "<beam number=\"1\">end</beam>");
        let flag = note("C", 2, 2, "up", "<type>16th</type>");
        let body = format!("{first}{last}<backup><duration>4</duration></backup>{flag}");
        let base = score(&body);
        let carried = base.replace(&body, &format!(
            "<direction><direction-type><octave-shift type=\"down\" size=\"8\"/></direction-type></direction>{}</measure><measure number=\"next\">{body}",
            note("G", 2, 7, "up", ""),
        ));
        for input in [base, carried] {
            let expected = input.replace(&flag, &flag.replace("<stem>up</stem>", "<stem>down</stem>"));
            assert_eq!(preview(&input), expected);
            let plans = plan_master_stem_directions(&input, false);
            assert_eq!(plan_master_stem_directions(&input, true), plans);
            let [(start, end, direction)] = plans[..] else {
                panic!("only the independent flagged stem must change");
            };
            assert_eq!(format!("{}{direction}{}", &input[..start], &input[end..]), expected);
            assert!(plan_master_stem_directions(&expected, false).is_empty());
        }
    }

    #[test]
    fn flat_beam_uses_the_clear_side_of_interleaved_heads() {
        for (pitch, counter, held, toward, away) in [
            (("G", 4), ("F", 5), ("C", 4), "up", "down"),
            (("E", 5), ("F", 4), ("C", 6), "down", "up"),
        ] {
            let at = |(step, octave), duration, voice, stem, notation| {
                note(step, duration, voice, stem, notation)
                    .replace("<octave>5</octave>", &format!("<octave>{octave}</octave>"))
            };
            let beam = [
                "<beam number=\"1\">begin</beam>",
                "<beam number=\"1\">continue</beam>",
                "<beam number=\"1\">end</beam>",
            ].map(|mark| at(pitch, 3, 7, toward, mark)).concat();
            let sustained = at(held, 11, 3, away, "");
            let nearby = at(counter, 1, 5, toward, "");
            let prefix = format!(
                "<forward><duration>2</duration></forward>{beam}<backup><duration>11</duration></backup>{sustained}<backup><duration>7</duration></backup>"
            );
            let input = score(&format!("{prefix}{nearby}"));
            let fixed_beam = beam.replace(
                &format!("<stem>{toward}</stem>"),
                &format!("<stem>{away}</stem>"),
            );
            let expected = input.replace(&beam, &fixed_beam);
            assert_eq!(preview(&input), expected);
            assert_eq!(preview(&expected), expected);
            let repeated = score(&format!(
                "{prefix}{nearby}</measure><measure number=\"copy\">{prefix}{nearby}",
            ));
            assert_eq!(preview(&repeated), repeated.replace(&beam, &fixed_beam));

            let opposite_head = at(held, 1, 5, away, "");
            for blocked in [
                score(&format!("{prefix}{nearby}{opposite_head}")),
                score(&format!("{prefix}{nearby}<note><rest/><duration>1</duration><voice>5</voice></note>")),
                input.replace("<duration>7</duration></backup>", "<duration>9</duration></backup>"),
            ] {
                assert!(preview(&blocked).contains(&beam));
            }
        }
    }

    #[test]
    fn independent_beams_separate_on_the_clear_side() {
        for (mirror, reverse_serialization, fast_voice, slow_voice) in
            [(false, false, 3, 7), (true, true, 8, 2)]
        {
            let toward = if mirror { "down" } else { "up" };
            let away = if mirror { "up" } else { "down" };
            let build = |pitches: &[(&str, &str)], duration, voice, direction, double: bool| {
                pitches.iter().enumerate().map(|(index, &(pitch, reflected))| {
                    let pitch = if mirror { reflected } else { pitch };
                    let mark = match index {
                        0 => "begin",
                        i if i + 1 == pitches.len() => "end",
                        _ => "continue",
                    };
                    let secondary = if !double { "" } else if index % 2 == 0 {
                        "<beam number=\"2\">begin</beam>"
                    } else {
                        "<beam number=\"2\">end</beam>"
                    };
                    note(&pitch[..1], duration, voice, direction, &format!(
                        "<beam number=\"1\">{mark}</beam>{secondary}"
                    )).replace("<octave>5</octave>", &format!("<octave>{}</octave>", &pitch[1..]))
                }).collect::<String>()
            };
            let slow = build(&[("D5", "G4"), ("C5", "A4"), ("E5", "F4")], 2, slow_voice, toward, false);
            let changed = slow.replace(&format!("<stem>{toward}</stem>"), &format!("<stem>{away}</stem>"));
            let fast_pitches = [("E5", "F4"), ("G5", "D4"), ("D5", "G4"),
                ("D5", "G4"), ("C5", "A4"), ("E5", "F4")];
            let fast = build(&fast_pitches, 1, fast_voice, toward, true);
            let overlap = |fast: &str, slow: &str| {
                let (first, second) = if reverse_serialization { (slow, fast) } else { (fast, slow) };
                format!("{first}<backup><duration>6</duration></backup>{second}")
            };
            let input = score(&overlap(&fast, &slow));
            let expected = score(&overlap(&fast, &changed));
            assert_eq!(preview(&input), expected);
            assert_eq!(preview(&expected), expected);

            let mut blocked_pitches = fast_pitches;
            blocked_pitches[3] = ("G4", "D5");
            let blocked_fast = build(&blocked_pitches, 1, fast_voice, toward, true);
            let incomplete = fast.replace("<beam number=\"1\">end</beam>", "<beam number=\"1\">continue</beam>");
            let rest = "<backup><duration>4</duration></backup><note><rest/><duration>1</duration><voice>9</voice></note>";
            for blocked in [
                score(&overlap(&blocked_fast, &slow)),
                score(&overlap(&incomplete, &slow)),
                score(&format!("{}{rest}", overlap(&fast, &slow))),
            ] {
                assert_eq!(preview(&blocked), blocked);
            }
        }
    }

    #[test]
    fn a_tie_across_another_voices_beam_boundary_establishes_independent_timing() {
        let begin = "<beam number=\"1\">begin</beam>";
        let end = "<beam number=\"1\">end</beam>";
        let upper = format!(
            "{}{}{}{}",
            note("F", 2, 7, "up", begin),
            note("E", 2, 7, "up", end),
            note("F", 2, 7, "up", begin),
            note("E", 2, 7, "up", end),
        );
        let start = "<tie type=\"start\"/>";
        let stop = "<tie type=\"stop\"/>";
        let fragment = |step, stem, tie| {
            note(step, 2, 2, stem, "").replace("<voice>", &format!("{tie}<voice>"))
        };
        let lower = |stem, start, stop| {
            format!("{}{}", fragment("C", stem, start), fragment("C", stem, stop))
        };
        let voices = |countervoice| {
            score(&format!(
                "{upper}<backup><duration>6</duration></backup>{countervoice}"
            ))
        };
        let source = voices(lower("up", start, stop));
        let expected = voices(lower("down", start, stop));
        assert_eq!(preview(&source), expected);
        assert_eq!(preview(&expected), expected);
        for unproven in [
            voices(lower("up", "", "")),
            voices(lower("up", start, "")),
            source.replace("<tie type=\"stop\"/>", "<tie type=\"start\"/>"),
            voices(format!(
                "{}{}",
                fragment("C", "up", start),
                fragment("D", "up", stop),
            )),
        ] {
            assert_eq!(preview(&unproven), unproven);
        }
    }

    #[test]
    fn bounded_octave_shift_preserves_the_order_of_overlapping_voices() {
        let start = "<direction><direction-type><octave-shift type=\"down\" size=\"8\"/></direction-type></direction>";
        let stop = "<direction><direction-type><octave-shift type=\"stop\"/></direction-type></direction>";
        let first = note("F", 2, 7, "up", "<beam number=\"1\">begin</beam>");
        let last = note("E", 2, 7, "up", "<beam number=\"1\">end</beam>");
        let lower = note("C", 4, 2, "up", "");
        let voices = format!("{first}{last}<backup><duration>4</duration></backup>{lower}");
        let source = score(&format!("{start}{voices}{stop}"));
        let expected = source.replace(&lower, &lower.replace("<stem>up</stem>", "<stem>down</stem>"));
        assert_eq!(preview(&source), expected);
        for unresolved in [
            score(&format!("{start}{first}{stop}{last}<backup><duration>4</duration></backup>{lower}")),
            source.replace("type=\"stop\"", "type=\"stop\" number=\"2\""),
            source.replace("</direction-type>", "</direction-type><offset>1</offset>"),
            score(&format!("{start}{first}{last}{stop}")).replace("<stem>up</stem>", "<stem>down</stem>"),
        ] {
            assert_eq!(preview(&unresolved), unresolved);
        }
    }

    #[test]
    fn a_tie_into_an_independent_beam_resolves_its_leading_note() {
        let begin = "<beam number=\"1\">begin</beam>";
        let end = "<beam number=\"1\">end</beam>";
        let upper = format!(
            "{}{}{}{}",
            note("F", 2, 7, "up", begin),
            note("E", 2, 7, "up", end),
            note("F", 2, 7, "up", begin),
            note("E", 4, 7, "up", end),
        );
        let lead = note("C", 2, 2, "up", "")
            .replace("<voice>", "<tie type=\"start\"/><voice>");
        let continuation = note("C", 2, 2, "down", begin)
            .replace("<voice>", "<tie type=\"stop\"/><voice>");
        let lower_end = note("D", 3, 2, "down", end);
        let source = score(&format!(
            "{upper}<backup><duration>8</duration></backup>{lead}{continuation}{lower_end}"
        ));
        let expected = source.replace(&lead, &lead.replace("<stem>up</stem>", "<stem>down</stem>"));
        assert_eq!(preview(&source), expected);
        assert_eq!(preview(&expected), expected);
        for unresolved in [
            source.replace("<tie type=\"stop\"/>", ""),
            source.replace(&lower_end, &note("D", 4, 2, "down", end)),
        ] {
            assert_eq!(preview(&unresolved), unresolved);
        }
    }

    const BASS: &str = "<attributes><clef><sign>F</sign><line>4</line></clef></attributes>";
    const TREBLE: &str = "<attributes><clef><sign>G</sign><line>2</line></clef></attributes>";

    fn beam_at_pitch(step: &str, octave: u8, duration: u8, stem: &str) -> String {
        ["begin", "end"].map(|mark| {
            note(step, duration, 1, stem, &format!("<beam>{mark}</beam>"))
                .replace("<octave>5</octave>", &format!("<octave>{octave}</octave>"))
        }).concat()
    }

    #[test]
    fn independent_beams_use_the_clef_at_their_own_time_and_carry_it_forward() {
        // All pitches lie between the two middle lines. Changing clef must reverse
        // the isolated direction even when the written pitch stays the same.
        for (step, octave, duration) in [("E", 3, 1), ("A", 3, 3), ("G", 4, 2)] {
            let down = beam_at_pitch(step, octave, duration, "down");
            let up = beam_at_pitch(step, octave, duration, "up");
            assert_eq!(preview(&score(&down)), score(&up));
            for copies in [1, 2] {
                let early_input = down.repeat(copies);
                let early_result = up.repeat(copies);
                let next_measure = "</measure><measure number=\"continuation\">";
                let elapsed = (copies + 1) * 2 * usize::from(duration);
                // A later XML voice may restate the opening clef at musical time zero.
                for rewind in [String::new(), format!(
                    "<backup><duration>{elapsed}</duration></backup>{TREBLE}<forward><duration>{elapsed}</duration></forward>"
                )] {
                    let input = score(&format!("{early_input}{BASS}{up}{rewind}{next_measure}{up}"));
                    let expected = score(&format!("{early_result}{BASS}{down}{rewind}{next_measure}{down}"));
                    assert_eq!(preview(&input), expected);
                    assert_eq!(preview(&expected), expected);
                    assert!(super::super::project_master_stem_directions(&input, false).unwrap().is_none());
                }
            }
        }
    }

    #[test]
    fn countervoice_roles_follow_musical_time_across_serialized_voices() {
        for (beam_voice, flag_voice, duration) in [(2, 6, 1), (8, 3, 3)] {
            let beam = format!("{}{}", note("F", duration, beam_voice, "up", "<beam>begin</beam>"),
                note("E", duration, beam_voice, "up", "<beam>end</beam>"));
            let flag = note("C", duration, flag_voice, "up", "").replace("<stem>", "<type>16th</type><stem>");
            let forward = format!("<forward><duration>{duration}</duration></forward>");
            let rewind = format!("<backup><duration>{}</duration></backup>", 2 * duration);
            for body in [
                format!("{beam}{BASS}{rewind}{flag}{forward}"),
                format!("{flag}{forward}{BASS}{rewind}{beam}"),
            ] {
                let source = score(&body);
                let expected = source.replace(&flag, &flag.replace("<stem>up</stem>", "<stem>down</stem>"));
                let (master, receipt) = super::super::project_master_stem_directions(&source, false)
                    .unwrap().expect("lower independent flag needs the opposite direction");
                receipt.validate_preserving_transition::<super::super::NotationPolishPreservingMint>(&source, &master).unwrap();
                assert_eq!(master, expected);
                assert_eq!(preview(&source), expected);
                assert!(super::super::project_master_stem_directions(&master, false).unwrap().is_none());
                assert_eq!(preview(&expected), expected);
            }
        }
    }

    #[test]
    fn unclear_clef_and_crossing_beam_leave_separate_material_writable() {
        let early = beam_at_pitch("G", 4, 2, "down");
        let fixed_early = beam_at_pitch("G", 4, 2, "up");
        let after = beam_at_pitch("A", 3, 2, "up");
        let fixed_after = beam_at_pitch("A", 3, 2, "down");
        let uncertain = beam_at_pitch("E", 5, 3, "up");
        let unsupported = "<attributes><clef><sign>C</sign><line>3</line></clef></attributes>";
        for middle in [
            format!("{unsupported}{uncertain}{BASS}"),
            format!("{TREBLE}{BASS}{uncertain}{BASS}"),
            format!("{}{BASS}{}", note("F", 3, 1, "up", "<beam>begin</beam>"),
                note("E", 3, 1, "up", "<beam>end</beam>")),
        ] {
            let source = score(&format!("{early}{middle}{after}"));
            let expected = score(&format!("{fixed_early}{middle}{fixed_after}"));
            assert_eq!(preview(&source), expected);
            assert_eq!(preview(&expected), expected);
        }
    }

    #[test]
    fn divisions_redeclaration_preserves_known_clefs_for_the_following_measure() {
        let treble_wrong = beam_at_pitch("G", 4, 2, "down").replacen("<stem>down</stem>", "<stem>up</stem>", 1);
        let treble_fixed = beam_at_pitch("G", 4, 2, "up");
        let bass_wrong = beam_at_pitch("G", 4, 2, "up")
            .replace("<voice>1</voice>", "<voice>3</voice>")
            .replace("<beam>", "<staff>2</staff><beam>");
        let bass_fixed = bass_wrong.replace("<stem>up</stem>", "<stem>down</stem>");
        let second_staff = BASS.replace("<clef>", "<staves>2</staves><clef number=\"2\">");
        let voices = format!("{treble_wrong}<backup><duration>4</duration></backup>{bass_wrong}");
        let next_measure = "</measure><measure number=\"continuation\">";
        for divisions in [8, 12] {
            let changed = format!("<attributes><divisions>{divisions}</divisions></attributes>");
            for (late_clef, next_treble) in [("", &treble_fixed), (TREBLE, &treble_fixed), (BASS, &treble_wrong)] {
                let prefix = format!("{second_staff}{voices}{changed}{late_clef}{next_measure}");
                let input = score(&format!("{prefix}{voices}"));
                let expected = score(&format!(
                    "{prefix}{next_treble}<backup><duration>4</duration></backup>{bass_fixed}"
                ));
                assert_eq!(preview(&input), expected);
                assert_eq!(preview(&expected), expected);
            }
        }
    }

    #[test]
    fn isolated_stem_evidence_does_not_move_one_endpoint_of_a_tie_between_groups() {
        for (step, octave, other_octave, toward, away, duration) in [
            ("E", 5, 4, "up", "down", 1),
            ("G", 4, 5, "down", "up", 3),
        ] {
            let at = |octave: u8, beam: &str| {
                note(step, duration, 4, toward, beam)
                    .replace("<octave>5</octave>", &format!("<octave>{octave}</octave>"))
                    .replace("<stem>", "<type>eighth</type><stem>")
            };
            let tied = |head: &str, end: &str| {
                head.replace("<voice>", &format!("<tie type=\"{end}\"/><voice>"))
                    .replace("</note>", &format!("<notations><tied type=\"{end}\"/></notations></note>"))
            };
            let single = at(octave, "");
            let free = single.replace("<voice>4</voice>", "<voice>6</voice>");
            let opposite = |head: &str| head.replace(
                &format!("<stem>{toward}</stem>"), &format!("<stem>{away}</stem>"),
            );
            // The beam straddles the middle line, so neither of its two heads
            // supplies an isolated direction for the complete group.
            for single_first in [true, false] {
                let (plain, changed, connected) = if single_first {
                    let anchor = at(octave, "<beam>begin</beam>");
                    let remote = at(other_octave, "<beam>end</beam>");
                    (format!("{single}{anchor}{remote}"), format!("{}{anchor}{remote}", opposite(&single)),
                     format!("{}{}{remote}", tied(&single, "start"), tied(&anchor, "stop")))
                } else {
                    let remote = at(other_octave, "<beam>begin</beam>");
                    let anchor = at(octave, "<beam>end</beam>");
                    (format!("{remote}{anchor}{single}"), format!("{remote}{anchor}{}", opposite(&single)),
                     format!("{remote}{}{}", tied(&anchor, "start"), tied(&single, "stop")))
                };
                let projected = |phrase: &str, tail: &str| score(&format!("{phrase}{tail}"))
                    .replace("<divisions>8</divisions>", &format!("<divisions>{}</divisions>", 2 * duration));
                let fixed_free = opposite(&free);
                assert_eq!(preview(&projected(&plain, &free)), projected(&changed, &fixed_free));
                let input = projected(&connected, &free);
                let expected = projected(&connected, &fixed_free);
                assert_eq!(preview(&input), expected);
                assert_eq!(preview(&expected), expected);

                // Both independent courses can agree on a shared direction.
                let same_side = connected.replace(
                    &format!("<octave>{other_octave}</octave>"),
                    &format!("<octave>{octave}</octave>"),
                );
                let consistent = projected(&same_side, &free);
                let both = opposite(&consistent);
                assert_eq!(preview(&consistent), both);
                assert_eq!(preview(&both), both);
            }
        }

        // On opposite sides of a clef boundary both local courses can be
        // decisive, yet prescribe incompatible stems to the same tied pitch.
        let low = |stem: &str, beam: &str, ties: &str| note("A", 4, 1, stem, beam)
            .replace("<octave>5</octave>", "<octave>3</octave>")
            .replace("<voice>", &format!("{ties}<voice>"))
            .replace("<stem>", "<type>eighth</type><stem>");
        let left = low("down", "", "<tie type=\"start\"/>");
        let anchor = low("up", "<beam>begin</beam>", "<tie type=\"stop\"/>");
        let end = low("up", "<beam>end</beam>", "");
        let disagreement = score(&format!("{left}{BASS}{anchor}{end}"));
        assert_eq!(preview(&disagreement), disagreement);
    }
}
