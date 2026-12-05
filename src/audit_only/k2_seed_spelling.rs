//! Read-only harmonic spelling evidence from the selected, sealed Seed.
use crate::midi::source_time::{MetricTimeline, notation_pulse_duration};
use crate::midi_seed::SeedSpellingObservation;
use crate::model::key_spelling::{diatonic_spelling, natural_pitch_class};
use anyhow::{Context, Result, ensure};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::ops::Range;

const STEPS: [&str; 7] = ["C", "D", "E", "F", "G", "A", "B"];
type Site = (usize, u8, i32);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Spelling(&'static str, i32, i32);

impl Spelling {
    pub(crate) fn from_target((step, alter, octave): (&'static str, i32, i32)) -> Self {
        Self(step, alter, octave)
    }

    fn midi(self) -> i32 {
        (self.2 + 1) * 12 + natural_pitch_class(self.0).expect("known pitch letter") + self.1
    }

    fn letter_at(self, degree: usize) -> &'static str {
        let index = STEPS
            .iter()
            .position(|&step| step == self.0)
            .expect("known pitch letter");
        STEPS[(index + degree) % STEPS.len()]
    }

    fn spell(step: &'static str, midi: i32) -> Self {
        let delta = midi - natural_pitch_class(step).expect("known pitch letter");
        let alter = (delta + 6).rem_euclid(12) - 6;
        Self(step, alter, (delta - alter).div_euclid(12) - 1)
    }
}

impl std::fmt::Display for Spelling {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(out, "{}:{}:{}", self.0, self.1, self.2)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Comparison {
    pub(crate) source: usize,
    pub(crate) attack: usize,
    pub(crate) spelling: Spelling,
    pub(crate) recorded: bool,
}

#[derive(Clone, Debug)]
struct Head {
    source: usize,
    staff: u8,
    voice: Option<usize>,
    beam: Option<usize>,
    bar: usize,
    interval: Range<i64>,
    beat: Range<i64>,
    spelling: Spelling,
    tie_start: bool,
    tie_stop: bool,
}

impl Head {
    fn pc(&self) -> i32 {
        self.spelling.midi().rem_euclid(12)
    }
    fn site(&self) -> Site {
        (self.bar, self.staff, self.pc())
    }

    fn lane(&self) -> Option<(u8, usize)> {
        Some((self.staff, self.voice?))
    }
}

struct Attack<'a> {
    first: &'a Head,
    end: i64,
    original: Option<usize>,
    lane: Option<(u8, usize)>,
}

fn attacks<'a>(heads: &'a [Head], originals: &BTreeMap<usize, usize>) -> Vec<Attack<'a>> {
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for head in heads {
        groups.entry(head.source).or_default().push(head);
    }
    groups
        .into_iter()
        .map(|(source, mut fragments)| {
            fragments.sort_by_key(|head| (head.interval.start, head.interval.end));
            let first = fragments[0];
            let complete = fragments.iter().enumerate().all(|(i, head)| {
                head.spelling == first.spelling
                    && head.tie_stop == (i > 0)
                    && head.tie_start == (i + 1 < fragments.len())
                    && (i == 0 || fragments[i - 1].interval.end == head.interval.start)
            });
            Attack {
                first,
                end: fragments.last().expect("nonempty chain").interval.end,
                original: originals.get(&source).copied().filter(|_| complete),
                lane: first
                    .lane()
                    .filter(|lane| fragments.iter().all(|head| head.lane() == Some(*lane))),
            }
        })
        .collect()
}

fn read_heads(
    xml: &str,
    observations: &[SeedSpellingObservation],
    metric: &MetricTimeline,
) -> Result<(Option<i32>, Vec<Head>)> {
    let document = roxmltree::Document::parse(xml)?;
    let mut keys = document
        .descendants()
        .filter(|node| node.has_tag_name("key"));
    let key = keys.next().context("missing Seed signature")?;
    ensure!(
        keys.next().is_none(),
        "multiple Seed signatures have no established scope"
    );
    let fifths = key
        .children()
        .find(|node| node.has_tag_name("fifths"))
        .and_then(|node| node.text())
        .context("missing Seed fifths")?
        .parse::<i32>()?;
    ensure!((-7..=7).contains(&fifths), "invalid Seed signature");
    // The opening owner emits a mode for MIDI signatures and a nonzero plain
    // signature for inferred ones. Plain zero is an unresolved opening.
    let signature =
        (fifths != 0 || key.children().any(|node| node.has_tag_name("mode"))).then_some(fifths);
    let notes = document
        .descendants()
        .filter(|node| node.has_tag_name("note"))
        .map(|node| (node.range().start, node))
        .collect::<BTreeMap<_, _>>();
    let rows = observations
        .iter()
        .map(|observation| {
            let span = xml
                .get(observation.bytes.clone())
                .context("invalid Seed fragment")?;
            let start = observation.bytes.start + span.len() - span.trim_start().len();
            let note = notes.get(&start).context("fragment is not a Seed note")?;
            ensure!(
                observation
                    .raw_xml_staff
                    .as_deref()
                    .and_then(|value| value.parse::<u8>().ok())
                    == Some(observation.staff),
                "Seed staff differs from its course"
            );
            let voice = note
                .children()
                .find(|child| child.has_tag_name("voice"))
                .and_then(|child| child.text())
                .and_then(|value| value.parse().ok());
            let has_tie = |kind| {
                note.children()
                    .any(|child| child.has_tag_name("tie") && child.attribute("type") == Some(kind))
            };
            let (step, alter, octave) = &observation.written;
            let step = STEPS
                .iter()
                .copied()
                .find(|&letter| letter == step)
                .context("unknown Seed pitch letter")?;
            let bar = metric
                .ordinal_at(observation.interval.start)
                .context("unbound Seed measure")?;
            let measure = metric.measure(bar).context("unbound Seed measure")?;
            let pulse = notation_pulse_duration(
                metric.divisions,
                measure.beats.into(),
                measure.beat_type.into(),
            );
            let beat = measure.start + (observation.interval.start - measure.start) / pulse * pulse;
            let primary_beam = note
                .children()
                .find(|child| {
                    child.has_tag_name("beam")
                        && child.attribute("number").is_none_or(|number| number == "1")
                })
                .and_then(|child| child.text())
                .map(str::trim);
            Ok((
                Head {
                    source: observation.source_ordinal,
                    staff: observation.staff,
                    voice,
                    bar,
                    beam: None,
                    interval: observation.interval.clone(),
                    beat: beat..(beat + pulse).min(measure.end),
                    spelling: Spelling(step, *alter, *octave),
                    tie_start: has_tie("start"),
                    tie_stop: has_tie("stop"),
                },
                primary_beam,
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok((signature, bind_primary_beams(rows)))
}

fn bind_primary_beams(rows: Vec<(Head, Option<&str>)>) -> Vec<Head> {
    let mut groups = BTreeMap::<_, Vec<usize>>::new();
    let mut heads: Vec<Head> = Vec::with_capacity(rows.len());
    for (head, mark) in rows {
        let key = (head.bar, head.staff, head.voice);
        let index = heads.len();
        heads.push(head);
        if key.2.is_none() {
            continue;
        }
        match mark {
            Some("begin") => {
                groups.insert(key, vec![index]);
            }
            Some("continue") => {
                if let Some(group) = groups.get_mut(&key) {
                    group.push(index);
                }
            }
            Some("end") => {
                if let Some(group) = groups.remove(&key) {
                    let id = group[0];
                    for member in group.into_iter().chain([index]) {
                        heads[member].beam = Some(id);
                    }
                }
            }
            _ => {}
        }
    }
    heads
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Class {
    Major,
    Seventh,
    Broken,
    Open,
}

impl Class {
    fn label(self) -> &'static str {
        match self {
            Self::Major => "K2a",
            Self::Seventh => "K2s",
            Self::Broken => "K2b",
            Self::Open => "offen",
        }
    }
}

struct Reading {
    class: Class,
    third: Option<Spelling>,
    same_voice: Option<bool>,
    joined: Option<bool>,
    same_beam: Option<bool>,
}

impl Reading {
    fn new(class: Class) -> Self {
        Self {
            class,
            third: None,
            same_voice: None,
            joined: None,
            same_beam: None,
        }
    }
}

fn pitch_mask(notes: &[&Attack<'_>]) -> u16 {
    notes
        .iter()
        .fold(0, |mask, note| mask | (1 << note.first.pc()))
}

fn active_at<'a, 'h>(attacks: &'a [Attack<'h>], tick: i64) -> Vec<&'a Attack<'h>> {
    attacks
        .iter()
        .filter(|note| note.first.interval.start <= tick && tick < note.end)
        .collect()
}

fn bound_chord(notes: &[&Attack<'_>], root: Spelling, fifth: Spelling) -> bool {
    notes.iter().all(|note| {
        let head = note.first;
        let pair = (head.spelling.0, head.spelling.1);
        note.original.is_some()
            && (head.pc() != root.midi().rem_euclid(12) || pair == (root.0, root.1))
            && (head.pc() != fifth.midi().rem_euclid(12) || pair == (fifth.0, fifth.1))
    })
}

fn classify(target: &Attack<'_>, attacks: &[Attack<'_>], fifths: Option<i32>) -> Reading {
    let open = Reading::new(Class::Open);
    let Some(fifths) = fifths else {
        return open;
    };
    let head = target.first;
    let start = head.interval.start;
    let Some((root_step, root_alter)) = diatonic_spelling(fifths, head.pc() - 4) else {
        return open;
    };
    if target.original.is_none() || start == target.end {
        return open;
    }

    let midi = head.spelling.midi();
    let root = Spelling::spell(root_step, midi - 4);
    debug_assert_eq!(root.1, root_alter);
    let fifth = Spelling::spell(root.letter_at(4), midi + 3);
    let third = Spelling::spell(root.letter_at(2), midi);
    let major =
        (1 << root.midi().rem_euclid(12)) | (1 << head.pc()) | (1 << fifth.midi().rem_euclid(12));
    let dominant = major | (1 << (midi + 6).rem_euclid(12));
    let active = active_at(attacks, start);
    match pitch_mask(&active) {
        mask if mask == major && third.1.abs() <= 1 && bound_chord(&active, root, fifth) => {
            return Reading {
                third: Some(third),
                ..Reading::new(Class::Major)
            };
        }
        mask if mask == dominant && bound_chord(&active, root, fifth) => {
            return Reading::new(Class::Seventh);
        }
        _ => {}
    }
    let beat = attacks
        .iter()
        .filter(|note| {
            let first = note.first;
            first.staff == head.staff
                && head.beat.contains(&first.interval.start)
                && first.interval.start < note.end
        })
        .collect::<Vec<_>>();
    if pitch_mask(&beat) != major
        || !bound_chord(&beat, root, fifth)
        || beat
            .iter()
            .all(|note| note.first.interval.start == beat[0].first.interval.start)
    {
        return open;
    }
    let same_voice = beat
        .iter()
        .map(|note| note.first.voice)
        .collect::<Option<BTreeSet<_>>>()
        .map(|voices| voices.len() == 1);
    let same_beam = beat
        .iter()
        .map(|note| note.first.beam)
        .collect::<Option<BTreeSet<_>>>()
        .map(|beams| beams.len() == 1);
    let mut by_onset = BTreeMap::<i64, i64>::new();
    for note in beat {
        by_onset
            .entry(note.first.interval.start)
            .and_modify(|end| *end = (*end).max(note.end))
            .or_insert(note.end);
    }
    let mut connected_end = None;
    let mut joined = true;
    for (onset, end) in by_onset {
        joined &= connected_end.is_none_or(|before| onset <= before);
        connected_end = Some(connected_end.map_or(end, |before| end.max(before)));
    }
    Reading {
        class: Class::Broken,
        third: None,
        same_voice,
        joined: Some(joined),
        same_beam,
    }
}

struct Projection {
    mixed: BTreeSet<Site>,
    octave: BTreeSet<usize>,
    blocked: BTreeSet<usize>,
}

fn project_groups(heads: &[Head], proposals: &BTreeMap<usize, Spelling>) -> Projection {
    let mut sites = BTreeMap::<Site, BTreeSet<(&str, i32)>>::new();
    let mut members = BTreeMap::<Site, BTreeSet<usize>>::new();
    let mut touched = BTreeMap::<usize, BTreeSet<Site>>::new();
    let mut octave = BTreeSet::new();
    for head in heads {
        let site = head.site();
        let spelling = proposals
            .get(&head.source)
            .copied()
            .unwrap_or(head.spelling);
        sites
            .entry(site)
            .or_default()
            .insert((spelling.0, spelling.1));
        if proposals.contains_key(&head.source) {
            members.entry(site).or_default().insert(head.source);
            touched.entry(head.source).or_default().insert(site);
            if spelling.2 != head.spelling.2 {
                octave.insert(head.source);
            }
        }
    }
    let mixed = members
        .keys()
        .copied()
        .filter(|site| sites[site].len() > 1)
        .collect::<BTreeSet<_>>();
    let mut pending = octave
        .iter()
        .copied()
        .chain(mixed.iter().flat_map(|site| members[site].iter().copied()))
        .collect::<Vec<_>>();
    let mut blocked = BTreeSet::new();
    let mut visited_sites = BTreeSet::new();
    while let Some(source) = pending.pop() {
        if blocked.insert(source) {
            for site in &touched[&source] {
                if visited_sites.insert(*site) {
                    pending.extend(members[site].iter().copied());
                }
            }
        }
    }
    Projection {
        mixed,
        octave,
        blocked,
    }
}

fn restricted_comparison(
    target: &Attack<'_>,
    attacks: &[Attack<'_>],
    fifths: Option<i32>,
    recorded: &BTreeSet<Spelling>,
) -> bool {
    let Some(fifths) = fifths else {
        return false;
    };
    let current = target.first.spelling;
    if target.original.is_none() || current.1.abs() != 1 {
        return false;
    }
    let midpoint = fifths + 2;
    let below = (midpoint - 7 * current.midi()).rem_euclid(12);
    if below == 6 {
        return false;
    }
    let fifth_index = if below < 6 {
        midpoint - below
    } else {
        midpoint - below + 12
    };
    let letter = ["C", "G", "D", "A", "E", "B", "F"][fifth_index.rem_euclid(7) as usize];
    let proposed = Spelling::spell(letter, current.midi());
    if proposed.1 != -current.1 {
        return false;
    }
    let head = target.first;
    let following = attacks.iter().map(|note| note.first).filter(|next| {
        next.staff == head.staff
            && next.voice == head.voice
            && next.interval.start > head.interval.start
    });
    let next_time = following.clone().map(|next| next.interval.start).min();
    let descending = following
        .filter(|next| Some(next.interval.start) == next_time)
        .any(|next| next.spelling.midi() == current.midi() - 1);
    proposed.1 < 0 || !descending || recorded == &BTreeSet::from([proposed])
}

fn yes_no(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "ja",
        Some(false) => "nein",
        None => "offen",
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum K3Class {
    K2aBlocked,
    K2b,
    DiminishedSeventh,
    Passing,
    Open,
}

impl K3Class {
    const EVIDENCE: [Self; 4] = [
        Self::K2aBlocked,
        Self::K2b,
        Self::DiminishedSeventh,
        Self::Passing,
    ];
    const ALL: [Self; 5] = [
        Self::K2aBlocked,
        Self::K2b,
        Self::DiminishedSeventh,
        Self::Passing,
        Self::Open,
    ];

    fn first_evidenced(evidence: [bool; 4]) -> Self {
        Self::EVIDENCE
            .into_iter()
            .zip(evidence)
            .find_map(|(class, present)| present.then_some(class))
            .unwrap_or(Self::Open)
    }

    fn label(self) -> &'static str {
        match self {
            Self::K2aBlocked => "K2a gesperrt",
            Self::K2b => "K2b",
            Self::DiminishedSeventh => "o7 belegt",
            Self::Passing => "Durchgang",
            Self::Open => "offen",
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
struct Resolution {
    leading_source: usize,
    tonic_source: usize,
    leading_spelling: Spelling,
    tonic_spelling: Spelling,
    quality: &'static str,
}

#[derive(Default)]
struct K3Reading {
    diminished_roots: Vec<i32>,
    beat_union: bool,
    next_tick: Option<i64>,
    resolution: Option<Resolution>,
    passing: Option<i32>,
}

impl K3Reading {
    fn evidence(&self, k2a_blocked: bool, k2b: bool) -> [bool; 4] {
        [
            k2a_blocked,
            k2b,
            self.resolution.is_some(),
            self.passing.is_some(),
        ]
    }
}

fn count_k3_pairs(counts: &mut [[usize; 4]; 4], evidence: [bool; 4]) {
    for (i, present) in evidence.into_iter().enumerate() {
        if present {
            for (j, other) in evidence.into_iter().enumerate().skip(i + 1) {
                counts[i][j] += usize::from(other);
            }
        }
    }
}

fn opposite_alteration(head: &Head, fifths: i32) -> bool {
    fifths != 0 && head.spelling.1.signum() == -fifths.signum()
}

fn chord_mask(root: i32, intervals: &[i32]) -> u16 {
    intervals.iter().fold(0, |mask, interval| {
        mask | (1 << (root + interval).rem_euclid(12))
    })
}

fn diminished_root_classes(notes: &[&Attack<'_>]) -> Vec<i32> {
    if notes.iter().any(|note| note.original.is_none()) {
        return Vec::new();
    }
    let mask = pitch_mask(notes);
    (0..12)
        .filter(|&root| mask == chord_mask(root, &[0, 3, 6, 9]))
        .collect()
}

fn unique<T>(items: impl IntoIterator<Item = T>) -> Option<T> {
    let mut items = items.into_iter();
    let only = items.next()?;
    items.next().is_none().then_some(only)
}

fn unique_lane_at_attack(attack: &Attack<'_>, heads: &[Head]) -> Option<(u8, usize)> {
    attack.original?;
    let (staff, voice) = attack.lane?;
    let start = attack.first.interval.start;
    let active = unique(heads.iter().filter(|head| {
        head.staff == staff
            && head.voice.is_none_or(|other| other == voice)
            && head.interval.contains(&start)
    }))?;
    (active.source == attack.first.source).then_some((staff, voice))
}

fn find_resolution(
    active: &[&Attack<'_>],
    following: &[&Attack<'_>],
    next_tick: i64,
    roots: &[i32],
    heads: &[Head],
) -> Option<Resolution> {
    if following.iter().any(|note| note.original.is_none()) {
        return None;
    }
    let mask = pitch_mask(following);
    let (tonic_pc, quality) = unique((0..12).flat_map(|root| {
        [("Dur", 4), ("Moll", 3)]
            .into_iter()
            .filter_map(move |(quality, third)| {
                (mask == chord_mask(root, &[0, third, 7])).then_some((root, quality))
            })
    }))?;
    let leading_pc = (tonic_pc - 1).rem_euclid(12);
    if !roots.contains(&leading_pc) {
        return None;
    }
    let leading = unique(
        active
            .iter()
            .copied()
            .filter(|note| note.first.pc() == leading_pc),
    )?;
    let lane = unique_lane_at_attack(leading, heads)?;
    let tonic = unique(following.iter().copied().filter(|note| {
        note.first.interval.start == next_tick
            && note.first.spelling.midi() == leading.first.spelling.midi() + 1
            && unique_lane_at_attack(note, heads) == Some(lane)
    }))?;
    let tonic_spelling = tonic.first.spelling;
    Some(Resolution {
        leading_source: leading.first.source,
        tonic_source: tonic.first.source,
        leading_spelling: Spelling::spell(
            tonic_spelling.letter_at(6),
            leading.first.spelling.midi(),
        ),
        tonic_spelling,
        quality,
    })
}

fn passing_direction(target: &Attack<'_>, attacks: &[Attack<'_>], heads: &[Head]) -> Option<i32> {
    let lane @ (staff, voice) = unique_lane_at_attack(target, heads)?;
    let tick = target.first.interval.start;
    let in_lane = attacks.iter().filter(|note| {
        note.first.staff == staff && note.first.voice.is_none_or(|other| other == voice)
    });
    let previous = in_lane
        .clone()
        .filter(|note| note.first.interval.start < tick)
        .max_by_key(|note| note.first.interval.start)?;
    let next = in_lane
        .filter(|note| note.first.interval.start > tick)
        .min_by_key(|note| note.first.interval.start)?;
    if unique_lane_at_attack(previous, heads) != Some(lane)
        || unique_lane_at_attack(next, heads) != Some(lane)
    {
        return None;
    }
    let into = target.first.spelling.midi() - previous.first.spelling.midi();
    let out = next.first.spelling.midi() - target.first.spelling.midi();
    (into.abs() == 1 && into == out).then_some(into)
}

fn observe_k3(target: &Attack<'_>, attacks: &[Attack<'_>], heads: &[Head]) -> K3Reading {
    let tick = target.first.interval.start;
    if target.original.is_none() || tick >= target.end {
        return K3Reading::default();
    }
    let active = active_at(attacks, tick);
    let diminished_roots = diminished_root_classes(&active);
    let beat = &target.first.beat;
    let beat_attacks = attacks
        .iter()
        .filter(|note| {
            note.first.interval.start < note.end
                && note.first.interval.start < beat.end
                && beat.start < note.end
        })
        .collect::<Vec<_>>();
    let beat_union = !diminished_root_classes(&beat_attacks).is_empty();
    let next_tick = attacks
        .iter()
        .map(|note| note.first.interval.start)
        .filter(|&start| start > tick)
        .min();
    let resolution = next_tick
        .filter(|_| !diminished_roots.is_empty())
        .and_then(|next_tick| {
            find_resolution(
                &active,
                &active_at(attacks, next_tick),
                next_tick,
                &diminished_roots,
                heads,
            )
        });
    K3Reading {
        diminished_roots,
        beat_union,
        next_tick,
        resolution,
        passing: passing_direction(target, attacks, heads),
    }
}

fn append_k3_row(
    out: &mut String,
    target: &Attack<'_>,
    observation: &K3Reading,
    class: K3Class,
    k2a_blocked: bool,
    k2b: bool,
    comparison: &str,
) {
    let head = target.first;
    let roots = observation
        .diminished_roots
        .iter()
        .map(|&pc| format!("{pc}>{}", (pc + 1).rem_euclid(12)))
        .collect::<Vec<_>>()
        .join(",");
    let resolution = observation.resolution.as_ref().map_or_else(
        || "?".into(),
        |r| {
            format!(
                "{}:{}>{}:{}:{}",
                r.leading_source, r.leading_spelling, r.tonic_source, r.tonic_spelling, r.quality
            )
        },
    );
    let passing = match observation.passing {
        Some(1) => "auf",
        Some(-1) => "ab",
        _ => "?",
    };
    let _ = writeln!(
        out,
        "K3Attack\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{resolution}\t{passing}\t{k2a_blocked}\t{k2b}\t{comparison}",
        head.source,
        target
            .original
            .map_or_else(|| "?".into(), |id| id.to_string()),
        head.bar + 1,
        head.staff,
        head.interval.start,
        head.spelling,
        class.label(),
        !observation.diminished_roots.is_empty(),
        if roots.is_empty() { "?" } else { &roots },
        observation.beat_union,
        observation
            .next_tick
            .map_or_else(|| "?".into(), |tick| tick.to_string()),
    );
}

pub(crate) fn reports(
    xml: &str,
    observations: &[SeedSpellingObservation],
    metric: &MetricTimeline,
    originals: &BTreeMap<usize, usize>,
    comparisons: &[Comparison],
    comparison_bound: bool,
) -> Result<(String, String)> {
    let (fifths, heads) = read_heads(xml, observations, metric)?;
    let attacks = attacks(&heads, originals);
    let foreign = |head: &Head| diatonic_spelling(fifths.unwrap_or_default(), head.pc()).is_none();
    let findings = attacks
        .iter()
        .filter(|target| foreign(target.first))
        .map(|target| (target, classify(target, &attacks, fifths)))
        .collect::<Vec<_>>();
    let proposals = findings
        .iter()
        .filter_map(|(target, reading)| {
            reading
                .third
                .filter(|&pitch| pitch != target.first.spelling)
                .map(|pitch| (target.first.source, pitch))
        })
        .collect::<BTreeMap<_, _>>();
    let before = project_groups(&heads, &proposals);
    let permitted = proposals
        .iter()
        .filter(|(source, _)| !before.blocked.contains(source))
        .map(|(&source, &pitch)| (source, pitch))
        .collect::<BTreeMap<_, _>>();
    let after = project_groups(&heads, &permitted);

    let mut targets = BTreeMap::<_, Vec<_>>::new();
    for target in comparisons {
        targets
            .entry((target.source, target.attack))
            .or_default()
            .push(target);
    }
    let mut counts = BTreeMap::<&str, [usize; 2]>::new();
    let mut conflicts = [0; 2];
    let mut out = String::new();
    let mut k3 = String::new();
    let mut k3_counts = [0; K3Class::ALL.len()];
    let mut k3_overlap_heads = 0;
    let mut k3_pairs = [[0; K3Class::EVIDENCE.len()]; K3Class::EVIDENCE.len()];
    let seed_sha = crate::sha256::hex(xml.as_bytes());
    let signature = fifths.map_or_else(|| "offen".into(), |f| f.to_string());
    let _ = writeln!(
        out,
        "K2Version\t1\tSeedSHA256={seed_sha}\tVorzeichnung={signature}"
    );
    let _ = writeln!(
        k3,
        "K3Version\t1\tSeedSHA256={seed_sha}\tVorzeichnung={signature}"
    );
    k3.push_str("K3Columns\tquelle\tanschlag\ttaktordinal\tsystem\tstart\taktuell\tklasse\to7_gleichzeitig\to7_leitton_ziel_PCs\to7_schlagunion\tfolge_start\taufloesung\tdurchgang\tk2a_gesperrt\tk2b\tziele66\n");
    out.push_str("K2Columns\tquelle\tanschlag\ttaktordinal\tsystem\tstart\tklasse\taktuell\tterz\tRprime\tziele66\tkonflikt_vor\tkonflikt_nach\tsperre\toktavwechsel_vor\tgleiche_stimme\tanschluss\tbalkengruppe\n");
    for (target, reading) in &findings {
        let head = target.first;
        let source = head.source;
        let found = target
            .original
            .and_then(|attack| targets.get(&(source, attack)))
            .map_or(&[][..], Vec::as_slice);
        let recorded = found
            .iter()
            .filter(|target| target.recorded)
            .map(|target| target.spelling)
            .collect::<BTreeSet<_>>();
        let restricted = restricted_comparison(target, &attacks, fifths, &recorded);
        let count = counts.entry(reading.class.label()).or_default();
        count[0] += 1;
        count[1] += usize::from(restricted);
        let disagrees = |pitches: &BTreeMap<usize, Spelling>| {
            pitches
                .get(&source)
                .is_some_and(|pitch| found.iter().any(|target| target.spelling != *pitch))
        };
        let old_conflict = disagrees(&proposals);
        let new_conflict = disagrees(&permitted);
        conflicts[0] += usize::from(old_conflict);
        conflicts[1] += usize::from(new_conflict);
        let labels = found
            .iter()
            .map(|target| {
                format!(
                    "{}:{}",
                    target.spelling,
                    if target.recorded { "written" } else { "bound" }
                )
            })
            .collect::<BTreeSet<_>>();
        let labels = if labels.is_empty() {
            if comparison_bound && target.original.is_some() {
                "keine"
            } else {
                "offen"
            }
            .to_owned()
        } else {
            labels.into_iter().collect::<Vec<_>>().join(",")
        };
        let _ = writeln!(
            out,
            "K2Attack\t{source}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{restricted}\t{labels}\t{old_conflict}\t{new_conflict}\t{}\t{}\t{}\t{}\t{}",
            target
                .original
                .map_or_else(|| "?".into(), |id| id.to_string()),
            head.bar + 1,
            head.staff,
            head.interval.start,
            reading.class.label(),
            head.spelling,
            reading
                .third
                .map_or_else(|| "?".into(), |pitch| pitch.to_string()),
            before.blocked.contains(&source),
            before.octave.contains(&source),
            yes_no(reading.same_voice),
            yes_no(reading.joined),
            yes_no(reading.same_beam)
        );
        if fifths.is_some_and(|signature| opposite_alteration(head, signature)) {
            let observation = observe_k3(target, &attacks, &heads);
            let k2a_blocked = reading.class == Class::Major && before.blocked.contains(&source);
            let k2b = reading.class == Class::Broken;
            let evidence = observation.evidence(k2a_blocked, k2b);
            let class = K3Class::first_evidenced(evidence);
            k3_counts[class as usize] += 1;
            if evidence.into_iter().filter(|&present| present).count() > 1 {
                k3_overlap_heads += 1;
                count_k3_pairs(&mut k3_pairs, evidence);
            }
            append_k3_row(
                &mut k3,
                target,
                &observation,
                class,
                k2a_blocked,
                k2b,
                &labels,
            );
        }
    }
    for class in [Class::Major, Class::Seventh, Class::Broken, Class::Open] {
        let class = class.label();
        let [all, restricted] = counts.get(class).copied().unwrap_or_default();
        let _ = writeln!(out, "K2Count\t{class}\tkorpus={all}\tRprime={restricted}");
    }
    let mixed_bars = |projection: &Projection| {
        projection
            .mixed
            .iter()
            .map(|site| site.0)
            .collect::<BTreeSet<_>>()
            .len()
    };
    let _ = writeln!(
        out,
        "K2Guard\twechsel_vor={}\twechsel_nach={}\tkonflikte66_vor={}\tkonflikte66_nach={}\tmischorte_vor={}\tmischorte_nach={}\tmischtakte_vor={}\tmischtakte_nach={}\toktavwechsel_vor={}\toktavwechsel_nach={}",
        proposals.len(),
        permitted.len(),
        conflicts[0],
        conflicts[1],
        before.mixed.len(),
        after.mixed.len(),
        mixed_bars(&before),
        mixed_bars(&after),
        before.octave.len(),
        after.octave.len()
    );
    for (class, count) in K3Class::ALL.into_iter().zip(k3_counts) {
        let _ = writeln!(k3, "K3Count\t{}\t{count}", class.label());
    }
    let _ = write!(k3, "K3Overlap\tkoepfe={k3_overlap_heads}");
    for (i, first) in K3Class::EVIDENCE.into_iter().enumerate() {
        for (j, second) in K3Class::EVIDENCE.into_iter().enumerate().skip(i + 1) {
            let _ = write!(
                k3,
                "\t{}+{}={}",
                first.label(),
                second.label(),
                k3_pairs[i][j]
            );
        }
    }
    k3.push('\n');
    Ok((out, k3))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pitch(midi: i32) -> Spelling {
        STEPS
            .iter()
            .map(|&step| Spelling::spell(step, midi))
            .min_by_key(|spelling| spelling.1.abs())
            .expect("pitch letters")
    }

    fn head(source: usize, spelling: Spelling) -> Head {
        Head {
            source,
            staff: 1,
            voice: Some(1),
            beam: None,
            bar: 0,
            interval: 0..96,
            beat: 0..96,
            spelling,
            tie_start: false,
            tie_stop: false,
        }
    }

    fn rooted(root: Spelling) -> Vec<Head> {
        let midi = root.midi();
        let third = Spelling::spell(root.letter_at(2), midi + 4);
        let alternative = STEPS
            .iter()
            .map(|&step| Spelling::spell(step, midi + 4))
            .find(|pitch| pitch.1 == -third.1 && pitch.0 != third.0)
            .unwrap_or(third);
        vec![
            head(0, root),
            head(1, alternative),
            head(2, Spelling::spell(root.letter_at(4), midi + 7)),
        ]
    }

    fn examples(fifths: i32) -> impl Iterator<Item = Spelling> {
        (60..72).filter_map(move |midi| {
            let (step, _) = diatonic_spelling(fifths, midi)?;
            let root = Spelling::spell(step, midi);
            let third = Spelling::spell(root.letter_at(2), midi + 4);
            (third.1.abs() <= 1 && diatonic_spelling(fifths, midi + 4).is_none()).then_some(root)
        })
    }

    fn read_third(heads: &[Head], fifths: i32) -> Reading {
        let ids = heads
            .iter()
            .map(|head| (head.source, head.source))
            .collect();
        let attacks = attacks(heads, &ids);
        classify(&attacks[1], &attacks, Some(fifths))
    }

    #[test]
    fn complete_bound_major_triad_binds_the_third_at_the_attack() {
        for fifths in -5..=5 {
            let root = examples(fifths).next().expect("synthetic out-of-key third");
            let mut heads = rooted(root);
            heads[0].staff = 2;
            let reading = read_third(&heads, fifths);
            assert_eq!(reading.class, Class::Major);
            assert_eq!(
                reading.third,
                Some(Spelling::spell(root.letter_at(2), root.midi() + 4))
            );
        }
    }

    #[test]
    fn nonoverlapping_attacks_in_two_voices_are_only_a_broken_observation() {
        let root = examples(-4).next().unwrap();
        let mut heads = rooted(root);
        heads[0].interval = 0..24;
        heads[1].interval = 24..48;
        heads[2].interval = 48..72;
        heads[2].voice = Some(2);
        let reading = read_third(&heads, -4);
        assert_eq!(reading.class, Class::Broken);
        assert_eq!(reading.same_voice, Some(false));
        assert_eq!(reading.joined, Some(true));
        assert!(reading.third.is_none());
        heads[2].staff = 2;
        assert_eq!(read_third(&heads, -4).class, Class::Open);
    }

    #[test]
    fn dominant_seventh_has_an_independent_observation() {
        let root = examples(5).next().unwrap();
        let mut heads = rooted(root);
        heads.push(head(3, pitch(root.midi() + 10)));
        let reading = read_third(&heads, 5);
        assert_eq!(reading.class, Class::Seventh);
        assert!(reading.third.is_none());
    }

    #[test]
    fn broken_chord_reports_only_a_closed_primary_beam() {
        let root = examples(-3).next().unwrap();
        let mut heads = rooted(root);
        heads[0].interval = 0..24;
        heads[1].interval = 24..48;
        heads[2].interval = 48..72;
        let group = bind_primary_beams(
            heads
                .clone()
                .into_iter()
                .zip([Some("begin"), Some("continue"), Some("end")])
                .collect(),
        );
        assert_eq!(read_third(&group, -3).same_beam, Some(true));
        let open = bind_primary_beams(
            heads
                .into_iter()
                .zip([Some("begin"), Some("continue"), None])
                .collect(),
        );
        assert_eq!(read_third(&open, -3).same_beam, None);
    }

    #[test]
    fn root_outside_the_written_key_stays_open() {
        let fifths = -5;
        let midi = (60..72)
            .find(|&pitch| diatonic_spelling(fifths, pitch).is_none())
            .unwrap();
        let heads = rooted(pitch(midi));
        assert_eq!(read_third(&heads, fifths).class, Class::Open);
    }

    #[test]
    fn mixed_group_blocks_all_connected_tie_fragments() {
        let root = examples(3).next().unwrap();
        let proposed = Spelling::spell(root.letter_at(2), root.midi() + 4);
        let initial = STEPS
            .iter()
            .filter(|&&step| step != proposed.0)
            .map(|&step| Spelling::spell(step, proposed.midi()))
            .min_by_key(|pitch| pitch.1.abs())
            .unwrap();
        assert_ne!(initial, proposed);
        let head1 = head(1, initial);
        let mut continuation = head(1, initial);
        continuation.bar = 1;
        let mut peer = head(2, initial);
        peer.bar = 1;
        let mut separate = head(3, initial);
        separate.staff = 2;
        let unchanged = head(4, initial);
        let projection = project_groups(
            &[head1, continuation, peer, separate, unchanged],
            &BTreeMap::from([(1, proposed), (2, proposed), (3, proposed)]),
        );
        assert_eq!(projection.blocked, BTreeSet::from([1, 2]));
        assert_eq!(projection.mixed.len(), 1);
    }

    #[test]
    fn signature_transposition_preserves_the_major_third_evidence() {
        let fifths = 2;
        let original = examples(fifths).next().unwrap();
        let midi = original.midi() + 7;
        let (step, _) = diatonic_spelling(fifths + 1, midi).unwrap();
        let transposed = Spelling::spell(step, midi);
        let before = read_third(&rooted(original), fifths);
        let after = read_third(&rooted(transposed), fifths + 1);
        assert_eq!((before.class, after.class), (Class::Major, Class::Major));
        assert_eq!(
            after.third.unwrap().midi() - before.third.unwrap().midi(),
            7
        );
    }

    fn sounding(source: usize, spelling: Spelling, interval: Range<i64>, voice: usize) -> Head {
        let mut note = head(source, spelling);
        note.interval = interval;
        note.voice = Some(voice);
        note
    }

    fn diminished_example() -> Vec<Head> {
        vec![
            sounding(0, Spelling("C", 0, 4), 24..48, 1),
            sounding(1, Spelling("E", -1, 4), 24..48, 2),
            sounding(2, Spelling("G", -1, 4), 24..48, 3),
            sounding(3, Spelling("A", 0, 4), 24..48, 4),
            sounding(4, Spelling("G", 1, 3), 48..72, 1),
            sounding(5, Spelling("E", 0, 4), 48..72, 2),
            sounding(6, Spelling("B", 0, 3), 48..72, 3),
        ]
    }

    fn read_k3(heads: &[Head], source: usize) -> K3Reading {
        let ids = heads
            .iter()
            .map(|head| (head.source, head.source))
            .collect();
        let attacks = attacks(heads, &ids);
        let target = attacks
            .iter()
            .find(|note| note.first.source == source)
            .unwrap();
        observe_k3(target, &attacks, heads)
    }

    #[test]
    fn k3_full_diminished_seventh_resolves_only_in_the_bound_leading_voice() {
        let mut notes = diminished_example();
        let evidence = read_k3(&notes, 1);
        assert_eq!(evidence.diminished_roots, [0, 3, 6, 9]);
        assert_eq!(evidence.next_tick, Some(48));
        assert_eq!(
            evidence.resolution,
            Some(Resolution {
                leading_source: 1,
                tonic_source: 5,
                leading_spelling: Spelling("D", 1, 4),
                tonic_spelling: Spelling("E", 0, 4),
                quality: "Dur",
            })
        );
        notes[4].spelling = Spelling("G", 0, 3);
        assert_eq!(read_k3(&notes, 1).resolution.unwrap().quality, "Moll");

        notes[4].spelling = Spelling("G", 1, 3);
        notes[5].voice = Some(3);
        notes[6].voice = Some(2);
        notes.push(sounding(7, Spelling("G", 1, 4), 48..72, 4));
        assert!(read_k3(&notes, 1).resolution.is_none());
        notes[5].voice = Some(2);
        notes[6].voice = Some(3);
        notes[5].staff = 2;
        assert!(read_k3(&notes, 1).resolution.is_none());
        notes[5].staff = 1;
        notes[5].voice = None;
        assert!(read_k3(&notes, 1).resolution.is_none());
        notes[5].voice = Some(2);
        notes[5].spelling = Spelling("E", 0, 3);
        assert!(read_k3(&notes, 1).resolution.is_none());
    }

    #[test]
    fn k3_simultaneity_is_separate_from_a_beat_union() {
        let mut notes = diminished_example();
        for (i, note) in notes[..4].iter_mut().enumerate() {
            let tick = i as i64 * 8;
            note.interval = tick..tick + 8;
        }
        for note in &mut notes[4..] {
            note.interval = 96..108;
        }
        let evidence = read_k3(&notes, 1);
        assert!(evidence.beat_union);
        assert!(evidence.diminished_roots.is_empty());
        assert!(evidence.resolution.is_none());

        let mut notes = diminished_example();
        notes.push(sounding(7, pitch(62), 24..48, 5));
        assert!(read_k3(&notes, 1).diminished_roots.is_empty());
        let mut notes = diminished_example();
        notes.truncate(4);
        let evidence = read_k3(&notes, 1);
        assert_eq!(evidence.diminished_roots.len(), 4);
        assert!(evidence.beat_union);
        assert!(evidence.next_tick.is_none());
        assert!(evidence.resolution.is_none());
    }

    #[test]
    fn k3_open_evidence_does_not_skip_or_combine_ambiguous_successors() {
        let mut notes = diminished_example();
        notes.push(sounding(7, pitch(62), 48..72, 5));
        assert!(read_k3(&notes, 1).resolution.is_none());
        notes[7].interval = 41..48;
        assert_eq!(read_k3(&notes, 1).next_tick, Some(41));
        assert!(read_k3(&notes, 1).resolution.is_none());
        notes.pop();
        notes[4].voice = Some(2);
        assert!(read_k3(&notes, 1).resolution.is_none());

        let notes = diminished_example();
        let ids = notes
            .iter()
            .filter(|note| note.source != 2)
            .map(|note| (note.source, note.source))
            .collect();
        let attacks = attacks(&notes, &ids);
        assert!(
            observe_k3(&attacks[1], &attacks, &notes)
                .diminished_roots
                .is_empty()
        );
    }

    #[test]
    fn k3_linear_passing_requires_two_steps_in_one_unique_lane() {
        for direction in [-1, 1] {
            let mut notes = vec![
                sounding(0, pitch(63 - direction), 0..24, 2),
                sounding(1, Spelling("E", -1, 4), 24..48, 2),
                sounding(2, pitch(63 + direction), 48..72, 2),
            ];
            assert_eq!(read_k3(&notes, 1).passing, Some(direction));
            notes[2].voice = Some(3);
            assert_eq!(read_k3(&notes, 1).passing, None);
            notes[2].voice = Some(2);
            let mut unknown = sounding(3, pitch(71), 42..48, 3);
            unknown.voice = None;
            notes.push(unknown);
            assert_eq!(read_k3(&notes, 1).passing, None);
            notes.pop();
            notes[0].spelling = notes[2].spelling;
            assert_eq!(read_k3(&notes, 1).passing, None);
        }

        let mut notes = diminished_example();
        notes[1].tie_start = true;
        notes[1].interval.end = 36;
        let mut continuation = sounding(1, notes[1].spelling, 36..48, 2);
        continuation.tie_stop = true;
        notes.push(continuation);
        assert!(read_k3(&notes, 1).resolution.is_some());
        notes.last_mut().unwrap().voice = Some(3);
        assert!(read_k3(&notes, 1).resolution.is_none());
    }

    fn synthetic_reports(heads: &[Head], comparisons: &[Comparison]) -> (String, String) {
        use crate::midi::source_time::{MeterChange, SourceTimeDomain};

        let metric = MetricTimeline::from_midi(
            SourceTimeDomain {
                source_ppq: 96,
                divisions: 96,
            },
            &[MeterChange {
                tick: 0,
                beats: 4,
                beat_type: 4,
            }],
            384,
        )
        .unwrap();
        let mut xml = "<seed><key><fifths>2</fifths></key>".to_owned();
        let observations = heads
            .iter()
            .map(|head| {
                let start = xml.len();
                let _ = write!(
                    xml,
                    "<note><voice>{}</voice><staff>{}</staff></note>",
                    head.voice.unwrap(),
                    head.staff
                );
                SeedSpellingObservation {
                    source_ordinal: head.source,
                    interval: head.interval.clone(),
                    bytes: start..xml.len(),
                    staff: head.staff,
                    raw_xml_staff: Some(head.staff.to_string()),
                    written: (head.spelling.0.to_owned(), head.spelling.1, head.spelling.2),
                }
            })
            .collect::<Vec<_>>();
        xml.push_str("</seed>");
        let ids = heads
            .iter()
            .map(|head| (head.source, head.source))
            .collect();
        reports(&xml, &observations, &metric, &ids, comparisons, true).unwrap()
    }

    #[test]
    fn k3_report_counts_each_class_and_preserves_coexisting_evidence() {
        let mut notes = diminished_example();
        notes.push(sounding(7, Spelling("D", 0, 4), 0..24, 2));
        let (_, k3) = synthetic_reports(&notes, &[]);
        let row = k3
            .lines()
            .find(|line| line.starts_with("K3Attack\t1\t"))
            .unwrap();
        let fields = row.split('\t').collect::<Vec<_>>();
        assert_eq!(fields.len(), k3.lines().nth(1).unwrap().split('\t').count());
        assert_eq!(fields[7], "o7 belegt");
        assert_eq!(fields[12], "1:D:1:4>5:E:0:4:Dur");
        assert_eq!(fields[13], "auf");
        let overlap = k3
            .lines()
            .filter(|line| line.starts_with("K3Overlap\t"))
            .collect::<Vec<_>>();
        let [overlap] = overlap.as_slice() else {
            panic!("one overlap line per piece");
        };
        assert!(overlap.starts_with("K3Overlap\tkoepfe=1\t"));
        assert!(overlap.ends_with("\to7 belegt+Durchgang=1"));
        assert!(k3.contains("K3Count\to7 belegt\t1\n"));
        assert!(k3.contains("K3Count\tDurchgang\t0\n"));

        let notes = [
            sounding(0, Spelling("B", 0, 3), 0..12, 1),
            sounding(1, Spelling("E", -1, 4), 0..12, 2),
            sounding(2, Spelling("F", 1, 4), 0..12, 3),
            sounding(3, Spelling("E", -1, 5), 288..302, 2),
            sounding(4, Spelling("B", 0, 3), 96..104, 1),
            sounding(5, Spelling("E", -1, 4), 104..112, 1),
            sounding(6, Spelling("F", 1, 4), 112..120, 1),
            sounding(7, Spelling("D", 0, 4), 192..200, 1),
            sounding(8, Spelling("E", -1, 4), 200..208, 1),
            sounding(9, Spelling("E", 0, 4), 208..216, 1),
        ];
        let (k2, k3) = synthetic_reports(
            &notes,
            &[Comparison {
                source: 1,
                attack: 1,
                spelling: Spelling("D", 1, 4),
                recorded: true,
            }],
        );
        assert!(
            k2.lines()
                .any(|row| row.starts_with("K2Attack\t1\t") && row.contains("\tD:1:4:written\t"))
        );
        assert!(
            k3.lines().any(|row| row.starts_with("K3Attack\t1\t")
                && row.ends_with("\ttrue\tfalse\tD:1:4:written"))
        );
        for class in ["K2a gesperrt", "K2b", "Durchgang", "offen"] {
            assert!(k3.contains(&format!("K3Count\t{class}\t1\n")), "{k3}");
        }
        assert_eq!(K3Class::first_evidenced([true; 4]), K3Class::K2aBlocked);
        assert_eq!(
            K3Class::first_evidenced([false, true, true, true]),
            K3Class::K2b
        );
    }

    #[test]
    fn k3_evidence_transposes_and_survives_independent_duplication() {
        let original = diminished_example();
        let transposed = original
            .iter()
            .cloned()
            .map(|mut note| {
                note.spelling =
                    Spelling::spell(note.spelling.letter_at(4), note.spelling.midi() + 7);
                note
            })
            .collect::<Vec<_>>();
        let original_evidence = read_k3(&original, 1);
        let transposed_evidence = read_k3(&transposed, 1);
        assert!(opposite_alteration(&original[1], 2));
        assert!(opposite_alteration(&transposed[1], 3));
        assert_eq!(transposed_evidence.diminished_roots, [1, 4, 7, 10]);
        assert_eq!(
            transposed_evidence
                .resolution
                .unwrap()
                .leading_spelling
                .midi(),
            original_evidence
                .resolution
                .as_ref()
                .unwrap()
                .leading_spelling
                .midi()
                + 7
        );

        let mut repeated = original.clone();
        repeated.extend(original.iter().cloned().map(|mut note| {
            note.source += 10;
            note.interval = note.interval.start + 384..note.interval.end + 384;
            note.beat = 384..480;
            note.bar += 1;
            note
        }));
        assert_eq!(
            read_k3(&repeated, 1).resolution,
            original_evidence.resolution
        );
        assert_eq!(
            read_k3(&repeated, 11).resolution.unwrap().leading_source,
            11
        );
    }
}
