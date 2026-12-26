use super::{
    DIVISIONS, MetricTimeline, MidiSeedNote, NotationEventKind, NotationTimePlan,
    PlannedSeedOccurrence, SeedPrimaryCourse, linie_ueber_figur::Linien,
    tonal_spelling::SeedPitchPlan, type_and_dots_for_duration,
};
use crate::midi::source_time::WRITTEN_NOTE_VALUES;
use anyhow::{Context, Result, anyhow, ensure};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

type Section = (usize, u8);
pub(super) type JointPlan = BTreeMap<Section, Vec<PlannedSeedOccurrence>>;

// Use a whole staff section as the unit of cursor allocation. A held key
// connects adjacent sections of its staff, including incoming ties.
fn joint_sections(
    sources: &[MidiSeedNote],
    metric: &MetricTimeline,
    time: Option<&NotationTimePlan>,
) -> Result<BTreeSet<Section>> {
    let mut seen = BTreeSet::new();
    let mut sections = BTreeSet::new();
    for note in sources.iter().filter(|n| n.len > 0) {
        if !seen.insert((note.staff, note.pos, note.midi)) {
            let bar = metric
                .ordinal_at(note.pos)
                .context("Unison outside meter")?;
            sections.insert((bar, note.staff));
        }
    }
    // Two staggered chords may both need a lane across a later attack.
    // Group by exact release, not adjacency or pitch order. A chord released
    // on the next onset, a single sustained key and the other staff do not
    // consume another chord lane. The entire section is verified below.
    let mut keys = BTreeMap::<(u8, i64, i64), BTreeSet<i32>>::new();
    let mut attacks = BTreeSet::new();
    for note in sources.iter().filter(|n| n.len > 0) {
        let end = note
            .pos
            .checked_add(note.len)
            .context("Chord release overflow")?;
        // An inferred performance grid does not certify key releases.
        // Mandatory unisons above still require complete evidence below.
        if time.and_then(|t| t.exact_midi_written_interval(note.source_ordinal))
            != Some(note.pos..end)
        {
            continue;
        }
        keys.entry((note.staff, note.pos, end))
            .or_default()
            .insert(note.midi);
        attacks.insert((note.staff, note.pos));
    }
    let mut held_until = BTreeMap::<u8, i64>::new();
    for &(staff, start) in &attacks {
        let bar = metric.ordinal_at(start).context("Attack outside meter")?;
        let boundary = metric.measure(bar).context("Missing attack bar")?.end;
        let releases = keys.range((staff, start, i64::MIN)..=(staff, start, i64::MAX));
        // A shared primary head cannot represent both a short chord tone
        // and a different key tied into the next bar. Establish independent
        // durations before either fragment is bound to the chord's voice.
        if releases
            .clone()
            .next()
            .is_some_and(|(&(_, _, end), _)| end < boundary)
            && releases
                .clone()
                .next_back()
                .is_some_and(|(&(_, _, end), _)| end > boundary)
        {
            sections.insert((bar, staff));
        }
        let Some(end) = releases
            .rev()
            .find_map(|(&(_, _, release), tones)| (tones.len() > 1).then_some(release))
        else {
            continue;
        };
        if held_until.get(&staff).is_some_and(|&past| past > start)
            && attacks
                .range((staff, start + 1)..(staff, end))
                .next()
                .is_some()
        {
            sections.insert((bar, staff));
        }
        let last = held_until.entry(staff).or_insert(end);
        *last = (*last).max(end);
    }
    // A reattack while the same key is still sounding cannot be
    // encoded as another chord tone of the held pitch.
    let mut busy = BTreeMap::new();
    let mut timed = sources.iter().filter(|n| n.len > 0).collect::<Vec<_>>();
    timed.sort_by_key(|n| (n.staff, n.pos, n.midi));
    for n in timed {
        let end = n.pos.checked_add(n.len).context("Key release overflow")?;
        if time.and_then(|t| t.exact_midi_written_interval(n.source_ordinal)) != Some(n.pos..end) {
            continue;
        }
        if busy
            .insert((n.staff, n.midi), end)
            .is_some_and(|old| old > n.pos)
        {
            let bar = metric.ordinal_at(n.pos).context("Reattack outside meter")?;
            sections.insert((bar, n.staff));
        }
    }
    if sections.is_empty() {
        return Ok(sections);
    }
    let mut bridges = BTreeSet::new();
    for note in sources.iter().filter(|n| n.len > 0) {
        let end = note
            .pos
            .checked_add(note.len)
            .context("Seed release overflow")?;
        let first = metric.ordinal_at(note.pos).context("Missing onset bar")?;
        let last = metric.ordinal_at(end - 1).context("Missing release bar")?;
        bridges.extend((first..last).map(|bar| (bar, note.staff)));
    }
    let mut pending = sections.iter().copied().collect::<Vec<_>>();
    while let Some((bar, staff)) = pending.pop() {
        if bar > 0 && bridges.contains(&(bar - 1, staff)) && sections.insert((bar - 1, staff)) {
            pending.push((bar - 1, staff));
        }
        if bridges.contains(&(bar, staff)) && sections.insert((bar + 1, staff)) {
            pending.push((bar + 1, staff));
        }
    }
    Ok(sections)
}

/// Keep an exact overlap in a single written voice by continuing the held
/// keys when another key enters or leaves. No change of source identity.
/// Explicitly voiced and ambiguous material stays with
/// its existing owner. Never infer an interval from the later XML.
fn held_key_sections(
    sources: &[MidiSeedNote],
    metric: &MetricTimeline,
    courses: &[SeedPrimaryCourse],
    time: &NotationTimePlan,
    occupied: &BTreeSet<Section>,
    omitted: &BTreeMap<i32, BTreeSet<i64>>,
) -> Result<JointPlan> {
    let mut unavailable = occupied.clone();
    let mut groups = BTreeMap::<Section, Vec<MidiSeedNote>>::new();
    let mut bridges = BTreeSet::new();
    for &note in sources {
        let first = metric
            .ordinal_at(note.pos)
            .context("Missing onset measure")?;
        if note.len <= 0 {
            unavailable.insert((first, note.staff));
            continue;
        }
        let end = note.pos.checked_add(note.len).context("Invalid release")?;
        let last = metric
            .ordinal_at(end - 1)
            .context("Missing release measure")?;
        bridges.extend((first..last).map(|bar| (bar, note.staff)));
        if time.exact_midi_written_interval(note.source_ordinal) != Some(note.pos..end)
            || omitted
                .get(&note.midi)
                .is_some_and(|xs| xs.range(note.pos..end).next().is_some())
        {
            unavailable.extend((first..=last).map(|bar| (bar, note.staff)));
            continue;
        }
        for index in first..=last {
            groups.entry((index, note.staff)).or_default().push(note);
        }
    }
    let mut wanted = BTreeSet::new();
    let mut onsets = BTreeSet::new();
    for n in sources.iter().filter(|n| n.len > 0) {
        onsets.insert((n.staff, n.pos));
    }
    for (&key, notes) in groups.iter_mut() {
        if unavailable.contains(&key) {
            continue;
        }
        let bar = metric.measure(key.0).context("Missing held key measure")?;
        let beat = metric.divisions * 4 / i64::from(bar.beat_type);
        // Consider a subdivision on the other side of a bar line too.
        // A non-native value needs an exact partition even without overlap.
        let overlap = notes.iter().any(|n| {
            let end = n.pos + n.len;
            n.pos >= bar.start
                && ((!WRITTEN_NOTE_VALUES.contains(&n.len) && end <= bar.end)
                    || onsets
                        .range((n.staff, n.pos + 1)..(n.staff, end.min(n.pos.saturating_add(beat))))
                        .next()
                        .is_some())
        });
        let mut ends = BTreeMap::new();
        notes.sort_by_key(|n| (n.pos, n.midi, n.source_ordinal));
        if notes.iter().any(|n| {
            ends.insert(n.midi, n.pos + n.len)
                .is_some_and(|end| end > n.pos)
        }) {
            unavailable.insert(key);
        } else if overlap {
            wanted.insert(key);
        }
    }
    // A written tie binds both measures. Prove the entire connected
    // component before admitting any of its fragments.
    for selected in [&mut unavailable, &mut wanted] {
        let mut stack = selected.iter().copied().collect::<Vec<_>>();
        while let Some((index, staff)) = stack.pop() {
            if index > 0
                && bridges.contains(&(index - 1, staff))
                && selected.insert((index - 1, staff))
            {
                stack.push((index - 1, staff));
            }
            if bridges.contains(&(index, staff)) && selected.insert((index + 1, staff)) {
                stack.push((index + 1, staff));
            }
        }
    }
    let mut rows = JointPlan::new();
    let mut selected = Vec::new();
    for &key in wanted.difference(&unavailable) {
        let (index, staff) = key;
        let bar = metric.measure(index).context("Missing held measure")?;
        let course = courses
            .iter()
            .find(|c| c.staff == staff)
            .context("Missing held key course")?;
        let notes = groups.get(&key).context("Missing held key cohort")?;
        let mut cuts = BTreeSet::from([bar.start, bar.end]);
        for &n in notes {
            if n.pos >= bar.start {
                selected.push(n);
            }
            cuts.extend([n.pos.max(bar.start), (n.pos + n.len).min(bar.end)]);
        }
        let mut plan = Vec::new();
        let cuts = cuts.into_iter().collect::<Vec<_>>();
        for pair in cuts.windows(2) {
            let (mut at, until) = (pair[0], pair[1]);
            let mut active = notes
                .iter()
                .filter(|n| n.pos <= at && n.pos + n.len > at)
                .collect::<Vec<_>>();
            if active.is_empty() {
                append_silence(&mut plan, course, metric, at..until, None)?;
                continue;
            }
            active.sort_by_key(|n| (n.pos != at, if staff == 1 { -n.midi } else { n.midi }));
            for part in super::metric_value::metric_note_parts(&bar, at..until)? {
                for (number, note) in active.iter().enumerate() {
                    plan.push(PlannedSeedOccurrence {
                        course: course.creation,
                        interval: part.clone(),
                        source: Some(note.source_ordinal),
                        pitch: Some(note.midi),
                        chord: number > 0,
                        independent: false,
                        opposite_stem: false,
                        source_voice: None,
                        tie_stop: at != note.pos,
                        tie_start: part.end != note.pos + note.len,
                    });
                }
                at = part.end;
            }
        }
        rows.insert(key, plan);
    }
    let all = rows.values().flatten().cloned().collect::<Vec<_>>();
    validate_partition(&selected, &all)?;
    Ok(rows)
}

pub(super) fn plan_joint_sections(
    sources: &[MidiSeedNote],
    metric: &MetricTimeline,
    courses: &[SeedPrimaryCourse],
    time: Option<&NotationTimePlan>,
) -> Result<JointPlan> {
    let sections = joint_sections(sources, metric, time)?;
    let mut rows = JointPlan::new();
    if sections.is_empty() {
        return Ok(rows);
    }
    let time = time.context("Missing source timing for simultaneous pitches")?;
    let omitted = omitted_attacks(sources, time)?;
    let mut selected = Vec::new();
    for note in sources {
        let bar = metric
            .ordinal_at(note.pos)
            .context("Seed onset outside meter")?;
        if !sections.contains(&(bar, note.staff)) {
            continue;
        }
        if note.len > 0 {
            let end = note
                .pos
                .checked_add(note.len)
                .context("Seed interval overflow")?;
            ensure!(
                !omitted
                    .get(&note.midi)
                    .is_some_and(|times| times.range(note.pos..end).next().is_some()),
                "Filtered reattack inside joint interval {}",
                note.source_ordinal
            );
            ensure!(
                time.exact_midi_written_interval(note.source_ordinal) == Some(note.pos..end),
                "Missing exact written interval for joint source {}",
                note.source_ordinal
            );
        }
        selected.push(*note);
    }
    for row in plan_in(
        &selected,
        metric,
        courses,
        time,
        Some(&sections),
        &Linien::default(),
    )? {
        let bar = metric
            .ordinal_at(row.interval.start)
            .context("Joint row outside meter")?;
        let course = courses
            .iter()
            .find(|c| c.creation == row.course)
            .context("Foreign joint course")?;
        ensure!(
            sections.contains(&(bar, course.staff)),
            "Joint row outside selected section"
        );
        rows.entry((bar, course.staff)).or_default().push(row);
    }
    ensure!(rows.len() == sections.len(), "Incomplete joint allocation");
    Ok(rows)
}

fn omitted_attacks(
    sources: &[MidiSeedNote],
    time: &NotationTimePlan,
) -> Result<BTreeMap<i32, BTreeSet<i64>>> {
    // A prior selection may have removed a physical reattack. It must not
    // authorize a tie through that attack in a newly bound section.
    let kept: BTreeSet<_> = sources.iter().map(|n| n.source_ordinal).collect();
    let mut omitted = BTreeMap::<i32, BTreeSet<i64>>::new();
    for event in &time.events {
        if !kept.contains(&event.source_ordinal) {
            let raw = time.source_event(event.source_ordinal)?;
            let at = time.written_sustain_interval(event.source_ordinal)?.start;
            omitted.entry(raw.midi).or_default().insert(at);
        }
    }
    Ok(omitted)
}

/// Complete exact MIDI gets a single interval plan before the first rest.
/// The section planner handles mixed evidence and non-regular events only.
type BoundSections = (JointPlan, Option<std::sync::Arc<super::VoicePlanV>>);
pub(super) fn plan_bound_sections(
    sources: &[MidiSeedNote],
    metric: &MetricTimeline,
    courses: &[SeedPrimaryCourse],
    time: &NotationTimePlan,
) -> Result<BoundSections> {
    if let Some(rows) = exact_pre_rest_plan(sources, metric, courses, time)? {
        return Ok(rows);
    }
    let mut rows = plan_joint_sections(sources, metric, courses, Some(time))?;
    let occupied = rows.keys().copied().collect();
    let omitted = omitted_attacks(sources, time)?;
    let additional = held_key_sections(sources, metric, courses, time, &occupied, &omitted)?;
    for (key, chain) in additional {
        ensure!(
            rows.insert(key, chain).is_none(),
            "Overlapping held key owners"
        );
    }
    Ok((rows, None))
}

pub(super) fn verify_joint_sections(
    rows: &JointPlan,
    planned: &[PlannedSeedOccurrence],
    metric: &MetricTimeline,
    courses: &[SeedPrimaryCourse],
) -> Result<()> {
    if rows.is_empty() {
        return Ok(());
    }
    let mut offsets = BTreeMap::<Section, usize>::new();
    for row in planned {
        let bar = metric
            .ordinal_at(row.interval.start)
            .context("Seed fragment outside meter")?;
        let course = courses
            .iter()
            .find(|c| c.creation == row.course)
            .context("Foreign seed course")?;
        let key = (bar, course.staff);
        if let Some(expected) = rows.get(&key) {
            let offset = offsets.entry(key).or_default();
            ensure!(
                expected.get(*offset) == Some(row),
                "Joint source plan changed before writing"
            );
            *offset += 1;
        }
    }
    ensure!(
        rows.iter()
            .all(|(key, seq)| offsets.get(key) == Some(&seq.len())),
        "Incomplete joint source plan"
    );
    Ok(())
}

pub(super) fn plan(
    sources: &[MidiSeedNote],
    metric: &MetricTimeline,
    courses: &[SeedPrimaryCourse],
    time: &NotationTimePlan,
) -> Result<Vec<PlannedSeedOccurrence>> {
    plan_in(sources, metric, courses, time, None, &Linien::default())
}

/// Wie `plan`, aber Töne einer belegten Linie bilden keinen Akkord mit der Figur.
pub(super) fn plan_mit_linie(
    sources: &[MidiSeedNote],
    metric: &MetricTimeline,
    courses: &[SeedPrimaryCourse],
    time: &NotationTimePlan,
    linien: &Linien,
) -> Result<Vec<PlannedSeedOccurrence>> {
    plan_in(sources, metric, courses, time, None, linien)
}

fn plan_in(
    sources: &[MidiSeedNote],
    metric: &MetricTimeline,
    courses: &[SeedPrimaryCourse],
    time: &NotationTimePlan,
    sections: Option<&BTreeSet<Section>>,
    linien: &Linien,
) -> Result<Vec<PlannedSeedOccurrence>> {
    let mut graces = BTreeMap::<_, Vec<_>>::new();
    let mut attacks = BTreeMap::<_, Vec<(&MidiSeedNote, i64)>>::new();
    for note in sources {
        let event = time.event(note.source_ordinal)?;
        ensure!(
            (event.pos, event.len) == (note.pos, note.len),
            "Bound note {}: seed time differs from the notation plan",
            note.source_ordinal
        );
        match event.kind {
            NotationEventKind::Regular => {
                let release = note
                    .pos
                    .checked_add(note.len)
                    .context("Bound release overflow")?;
                for part in linien.anteile(note.source_ordinal, note.staff, note.pos..release) {
                    attacks
                        .entry((note.staff, part.start))
                        .or_default()
                        .push((note, part.end));
                }
            }
            NotationEventKind::Grace { host } => graces.entry(host).or_default().push(note),
            NotationEventKind::PlaybackOnly => {
                return Err(anyhow!(
                    "Playback-only source {} entered the written plan",
                    note.source_ordinal
                ));
            }
        }
    }

    let mut by_measure = BTreeMap::<_, Vec<_>>::new();
    let mut lane_ends = [Vec::<i64>::new(), Vec::new()];
    for ((staff, start), mut notes) in attacks {
        // Keep the outer note as the primary head where intervals permit it.
        // Prefer a grace host within a chord so its approach stays on that lane.
        notes.sort_by_key(|(note, _)| {
            (
                !graces.contains_key(&note.source_ordinal),
                if staff == 1 { -note.midi } else { note.midi },
                note.source_ordinal,
            )
        });
        let course = courses
            .iter()
            .find(|course| course.staff == staff)
            .context("Missing primary course for a bound interval")?;
        let lanes = &mut lane_ends[usize::from(staff - 1)];
        let mut chords = Vec::<(Vec<&MidiSeedNote>, BTreeSet<i32>, i64)>::new();
        for (note, end) in notes {
            let chord_target = chords.iter_mut().find(|(members, pitches, release)| {
                *release == end
                    && linien.toene.contains(&members[0].source_ordinal)
                        == linien.toene.contains(&note.source_ordinal)
                    && !pitches.contains(&note.midi)
                    && !graces.contains_key(&note.source_ordinal)
            });
            if let Some((members, pitches, _)) = chord_target {
                members.push(note);
                pitches.insert(note.midi);
            } else {
                chords.push((vec![note], BTreeSet::from([note.midi]), end));
            }
        }

        // A busy primary lane must not leave the two heads of a unison
        // with equal stems. Keep each chord intact, including tied fragments.
        let mut unisons = BTreeSet::new();
        let mut seen = BTreeSet::new();
        for (members, _, _) in &chords {
            for member in members {
                if !seen.insert(member.midi) {
                    unisons.insert(member.midi);
                }
            }
        }
        let mut assigned = BTreeSet::new();
        for (members, pitches, end) in chords {
            let outer_head = pitches
                .intersection(&unisons)
                .any(|pitch| !assigned.contains(pitch));
            assigned.extend(pitches.intersection(&unisons).copied());

            // In einem belegten Schlag gehört die erste Spur der Linie.
            let from = usize::from(members.iter().any(|n| linien.figur.contains(&n.source_ordinal)));
            if from > lanes.len() {
                lanes.push(i64::MIN);
            }
            let lane = (from..lanes.len())
                .find(|&lane| lanes[lane] <= start)
                .unwrap_or(lanes.len());
            if lane == lanes.len() {
                lanes.push(end);
            } else {
                lanes[lane] = end;
            }
            let voice = (lane != 0).then_some(2 * lane + usize::from(staff));
            let head = members[0];
            if let Some(approach) = graces.remove(&head.source_ordinal) {
                let bar = metric
                    .ordinal_at(start)
                    .context("Grace outside bound meter")?;
                for grace in approach {
                    ensure!(
                        grace.staff == staff && grace.pos == start,
                        "Grace {} lost its bound host",
                        grace.source_ordinal
                    );
                    by_measure
                        .entry((bar, staff, lane))
                        .or_default()
                        .push(PlannedSeedOccurrence {
                            course: course.creation,
                            interval: start..start,
                            source: Some(grace.source_ordinal),
                            pitch: Some(grace.midi),
                            chord: false,
                            independent: lane != 0,
                            opposite_stem: lane != 0 && !outer_head,
                            source_voice: voice,
                            tie_stop: false,
                            tie_start: false,
                        });
                }
            }
            for (bar, fragment) in
                super::metric_value::fragments(metric, start..end).with_context(|| {
                    format!(
                        "Bound source {} requires {start}..{end}",
                        head.source_ordinal
                    )
                })?
            {
                for (member, note) in members.iter().enumerate() {
                    by_measure
                        .entry((bar, staff, lane))
                        .or_default()
                        .push(PlannedSeedOccurrence {
                            course: course.creation,
                            interval: fragment.clone(),
                            source: Some(note.source_ordinal),
                            pitch: Some(note.midi),
                            chord: member != 0,
                            independent: lane != 0,
                            opposite_stem: lane != 0 && !outer_head,
                            source_voice: voice,
                            tie_stop: fragment.start != note.pos,
                            tie_start: fragment.end != note.pos + note.len,
                        });
                }
            }
        }
    }
    ensure!(
        graces.is_empty(),
        "Bound grace host did not enter the written plan"
    );

    let mut planned = Vec::new();
    for bar_index in 0..metric.len() {
        let bar = metric
            .measure(bar_index)
            .context("Missing bound notation measure")?;
        for course in courses {
            if sections.is_some_and(|set| !set.contains(&(bar_index, course.staff))) {
                continue;
            }
            let lanes = lane_ends[usize::from(course.staff - 1)].len().max(1);
            for lane in 0..lanes {
                let notes = by_measure.remove(&(bar_index, course.staff, lane));
                if lane != 0 && notes.is_none() {
                    continue;
                }
                let mut cursor = bar.start;
                let voice = (lane != 0).then_some(2 * lane + usize::from(course.staff));
                for note in notes.into_iter().flatten() {
                    if !note.chord {
                        append_silence(
                            &mut planned,
                            course,
                            metric,
                            cursor..note.interval.start,
                            voice,
                        )?;
                        cursor = note.interval.end;
                    }
                    planned.push(note);
                }
                append_silence(&mut planned, course, metric, cursor..bar.end, voice)?;
            }
        }
    }
    ensure!(
        by_measure.is_empty(),
        "Bound fragments escaped the seed measures"
    );
    validate_partition(sources, &planned)?;
    Ok(planned)
}

pub(super) fn next_fragment(
    metric: &MetricTimeline,
    cursor: i64,
    end: i64,
) -> Result<(usize, Range<i64>)> {
    let ordinal = metric
        .ordinal_at(cursor)
        .context("Fragment starts outside bound meter")?;
    let bar = metric
        .measure(ordinal)
        .context("Missing bound fragment measure")?;
    let remaining = end.min(bar.end) - cursor;
    let beat = DIVISIONS * 4 / i64::from(bar.beat_type);
    let capacity = if WRITTEN_NOTE_VALUES.contains(&remaining) {
        remaining
    } else {
        remaining.min(beat - (cursor - bar.start) % beat)
    };
    let length = WRITTEN_NOTE_VALUES
        .into_iter()
        .find(|length| *length <= capacity)
        .ok_or_else(|| anyhow!("No exact seed value at {cursor} before {end}"))?;
    Ok((ordinal, cursor..cursor + length))
}

fn append_silence(
    planned: &mut Vec<PlannedSeedOccurrence>,
    course: &SeedPrimaryCourse,
    metric: &MetricTimeline,
    gap: Range<i64>,
    voice: Option<usize>,
) -> Result<()> {
    ensure!(
        gap.start <= gap.end,
        "Overlapping bound seed fragments in a cursor lane"
    );
    let mut cursor = gap.start;
    while cursor < gap.end {
        let (_, interval) = next_fragment(metric, cursor, gap.end)?;
        cursor = interval.end;
        planned.push(PlannedSeedOccurrence {
            course: course.creation,
            interval,
            source: None,
            pitch: None,
            chord: false,
            independent: voice.is_some(),
            opposite_stem: false,
            source_voice: voice,
            tie_stop: false,
            tie_start: false,
        });
    }
    Ok(())
}

pub(super) fn validate_partition(
    sources: &[MidiSeedNote],
    planned: &[PlannedSeedOccurrence],
) -> Result<()> {
    let mut fragments = BTreeMap::<_, Vec<_>>::new();
    for fragment in planned {
        if let Some(source) = fragment.source {
            fragments.entry(source).or_default().push(fragment);
        }
    }
    for source in sources {
        let parts = fragments.remove(&source.source_ordinal).unwrap_or_default();
        let end = source.pos + source.len;
        let mut cursor = source.pos;
        let valid = !parts.is_empty()
            && (source.len != 0 || parts.len() == 1)
            && parts.iter().all(|part| {
                let contiguous = part.interval.start == cursor
                    && part.interval.end <= end
                    && (part.interval.start < part.interval.end || source.len == 0)
                    && part.pitch == Some(source.midi)
                    && part.source_voice == parts[0].source_voice
                    && part.tie_stop == (cursor != source.pos)
                    && part.tie_start == (part.interval.end != end);
                cursor = part.interval.end;
                contiguous
            })
            && cursor == end;
        ensure!(
            valid,
            "Bound source {} requires {}..{}; seed fragments {:?}",
            source.source_ordinal,
            source.pos,
            end,
            parts.iter().map(|part| &part.interval).collect::<Vec<_>>()
        );
    }
    ensure!(
        fragments.is_empty(),
        "Foreign source in bound seed fragments"
    );
    Ok(())
}

pub(super) fn verify_written_intervals(
    xml: &str,
    metric: &MetricTimeline,
    planned: &[PlannedSeedOccurrence],
    bound_sections: &BTreeSet<(usize, u8)>,
    spelling: SeedPitchPlan<'_>,
) -> Result<()> {
    let document = roxmltree::Document::parse(xml)?;
    let mut fragments = planned.iter();
    for (ordinal, measure) in document
        .descendants()
        .filter(|node| node.has_tag_name("measure"))
        .enumerate()
    {
        let bar = metric
            .measure(ordinal)
            .context("Unexpected emitted bound measure")?;
        let mut cursor = bar.start;
        let mut head = cursor;
        for node in measure.children().filter(|child| child.is_element()) {
            let name = node.tag_name().name();
            if !matches!(name, "forward" | "backup" | "note") {
                continue;
            }
            let child_text = |tag| {
                node.children()
                    .find(|child| child.has_tag_name(tag))
                    .and_then(|child| child.text())
            };
            let duration = child_text("duration")
                .map(str::parse::<i64>)
                .transpose()?
                .unwrap_or(0);
            if name != "note" {
                cursor += if name == "forward" {
                    duration
                } else {
                    -duration
                };
                ensure!(
                    (bar.start..=bar.end).contains(&cursor),
                    "Bound seed cursor escaped its measure"
                );
                continue;
            }
            let fragment = fragments
                .next()
                .context("Extra emitted bound seed fragment")?;
            let chord = node.children().any(|child| child.has_tag_name("chord"));
            if !chord {
                head = cursor;
                cursor += duration;
            }
            let staff = child_text("staff")
                .and_then(|value| value.parse::<u8>().ok())
                .context("Missing emitted seed staff")?;
            if !bound_sections.contains(&(ordinal, staff)) {
                continue;
            }
            let tied = |kind| {
                node.children()
                    .any(|child| child.has_tag_name("tie") && child.attribute("type") == Some(kind))
            };
            let pitch_matches = if let Some(midi) = fragment.pitch {
                let (step, alter, octave) = spelling.pitch(fragment.source, midi);
                let pitch = node.children().find(|child| child.has_tag_name("pitch"));
                let field = |tag| {
                    pitch
                        .and_then(|pitch| pitch.children().find(|child| child.has_tag_name(tag)))
                        .and_then(|child| child.text())
                };
                field("step") == Some(step)
                    && field("alter").unwrap_or("0").parse() == Ok(alter)
                    && field("octave").and_then(|value| value.parse().ok()) == Some(octave)
            } else {
                node.children().any(|child| child.has_tag_name("rest"))
            };
            let (note_type, dots) = type_and_dots_for_duration(duration);
            ensure!(
                (head..head + duration) == fragment.interval
                    && chord == fragment.chord
                    && tied("start") == fragment.tie_start
                    && tied("stop") == fragment.tie_stop
                    && pitch_matches
                    && (duration == 0
                        || (WRITTEN_NOTE_VALUES.contains(&duration)
                            && child_text("type") == Some(note_type)
                            && node
                                .children()
                                .filter(|child| child.has_tag_name("dot"))
                                .count()
                                == dots)),
                "Bound source {:?}: expected fragment {:?}, emitted {}..{}",
                fragment.source,
                fragment.interval,
                head,
                head + duration
            );
        }
    }
    ensure!(
        fragments.next().is_none(),
        "Missing emitted bound seed fragments"
    );
    Ok(())
}

#[path = "interval_voices.rs"]
mod interval_voices;
pub(crate) use interval_voices::OpenRank;

fn complete_exact_intervals(sources: &[MidiSeedNote], time: &NotationTimePlan) -> bool {
    !sources.is_empty()
        && sources.iter().all(|n| {
            n.len > 0
                && n.pos.checked_add(n.len).is_some_and(|end| {
                    time.exact_midi_written_interval(n.source_ordinal) == Some(n.pos..end)
                })
        })
}

// A separate stem for one short simultaneous tone does not by itself
// create a second rhythmic line. Decide before emitting any rest identities.
// Cursor motion already represents unoccupied edges in the exact plan.
fn isolated_edge_voice(
    rows: &JointPlan,
    (bar, staff): Section,
    span: Range<i64>,
) -> Option<usize> {
    let events = rows.get(&(bar, staff))?;
    let mut extra = events.iter().filter(|e| e.independent && e.source.is_some());
    let one = extra.next()?;
    let voice = one.source_voice?;
    if extra.next().is_some() || one.chord || one.tie_start || one.tie_stop
        || one.interval.start >= one.interval.end
        || events.iter().any(|e| e.independent && e.source_voice != Some(voice))
        || [bar.checked_sub(1), bar.checked_add(1)].into_iter().flatten().any(|i| {
            rows.get(&(i, staff)).is_some_and(|near| near.iter().any(|e|
                e.source.is_some() && e.source_voice == Some(voice)))
        })
    {
        return None;
    }
    let mut cursor = span.start;
    let mut onsets = BTreeSet::new();
    let mut covered = false;
    for event in events.iter().filter(|e| !e.independent && !e.chord) {
        if event.interval.start != cursor || event.interval.end <= cursor { return None }
        cursor = event.interval.end;
        if event.source.is_some() {
            if !event.tie_stop { onsets.insert(event.interval.start); }
            covered |= event.interval.start <= one.interval.start && one.interval.end <= cursor;
        }
    }
    // Only skip the margins of a temporary voice when the counterline
    // sounds continuously. A held key can cover time but cannot by itself
    // establish the entry. A real strike on the other staff can do that.
    let entry = one.interval.start;
    let aligned = entry == span.start || onsets.contains(&entry)
        || rows.iter().any(|(&(idx, other), lane)| {
            idx == bar && other != staff && lane.iter().any(|n| {
                n.source.is_some() && !n.tie_stop && n.interval.start == entry
                    && n.interval.end > entry
            })
        });
    let sounding = events.iter().filter(|n| !n.independent && !n.chord)
        .all(|n| n.source.is_some());
    (aligned && sounding && onsets.len() >= 2 && covered && cursor == span.end).then_some(voice)
}

fn exact_pre_rest_plan(
    sources: &[MidiSeedNote],
    metric: &MetricTimeline,
    courses: &[SeedPrimaryCourse],
    time: &NotationTimePlan,
) -> Result<Option<BoundSections>> {
    if !complete_exact_intervals(sources, time) {
        return Ok(None);
    }
    let mut tones = Vec::new();
    for n in sources {
        let end = n.pos.checked_add(n.len).context("Release overflow")?;
        let event = time.event(n.source_ordinal)?;
        ensure!((event.pos, event.len) == (n.pos, n.len), "Foreign interval");
        tones.push(interval_voices::Tone {
            id: n.source_ordinal,
            staff: n.staff,
            on: n.pos,
            end,
            pitch: n.midi,
        });
    }
    let omitted = omitted_attacks(sources, time)?;
    for tone in &tones {
        if let Some(&next) = omitted
            .get(&tone.pitch)
            .and_then(|attacks| attacks.range(tone.on..tone.end).next())
        {
            return Err(anyhow!(
                "Filtered reattack at {} inside exact source {} (key {}, {}..{})",
                next,
                tone.id,
                tone.pitch,
                tone.on,
                tone.end
            ));
        }
    }
    let assignments =
        interval_voices::plan(&tones).map_err(|e| anyhow!("{} {:?}", e.why, e.witness))?;
    // Stimmnummern bleiben über alle Taktgrenzen konstant. Die erste
    // belegte Stimme deckt den Zeitzeiger ab, auch wenn Platz 0 leer ist.
    let mut doubles = BTreeMap::<(u8, i64, i32), BTreeSet<u8>>::new();
    for a in &assignments {
        for t in &a.node.tones {
            doubles
                .entry((t.staff, t.on, t.pitch))
                .or_default()
                .insert(a.slot);
        }
    }
    // Teilungsstellen sind nach dem Stimmenplan reine Notenwerte.
    // Der Einsatz oder das Loslassen in einer anderen Bahn darf keine
    // neue Stimme und keinen erneuten Anschlag für den Halteton erzeugen.
    let mut rows = JointPlan::new();
    for bar_index in 0..metric.len() {
        let bar = metric.measure(bar_index).context("Missing bar")?;
        let pulse = crate::midi::source_time::notation_pulse_duration(
            metric.divisions,
            i64::from(bar.beats),
            i64::from(bar.beat_type),
        );
        ensure!(pulse > 0, "Invalid pulse");
        let boundary = |at: i64| at.saturating_add(pulse - (at - bar.start).rem_euclid(pulse));
        for course in courses {
            let timelines =
                interval_voices::timeline(&assignments, course.staff, bar.start, bar.end);
            if timelines.is_empty() {
                continue;
            }
            let mut fragments = Vec::new();
            let first = *timelines.keys().next().context("No active lane")?;
            for (lane, timeline) in timelines {
                let voice =
                    (lane != 0).then_some(2 * usize::from(lane) + usize::from(course.staff));
                for (mut at, end, active) in timeline {
                    if active.is_empty() {
                        let from = fragments.len();
                        // Beginnt die Pause innerhalb einer Zählzeit, gehört
                        // nur der Rest dieser Zählzeit zum ersten Pausenwert.
                        let split = if (at - bar.start).rem_euclid(pulse) != 0 {
                            end.min(boundary(at))
                        } else {
                            end
                        };
                        append_silence(&mut fragments, course, metric, at..split, voice)?;
                        append_silence(&mut fragments, course, metric, split..end, voice)?;
                        for gap in &mut fragments[from..] {
                            gap.independent = lane != first;
                        }
                        continue;
                    }
                    for part in super::metric_value::metric_note_parts(&bar, at..end)? {
                        for (idx, t) in active.iter().enumerate() {
                            ensure!(
                                t.staff == course.staff && t.on <= at && part.end <= t.end,
                                "Invalid chain"
                            );
                            fragments.push(PlannedSeedOccurrence {
                                course: course.creation,
                                interval: part.clone(),
                                source: Some(t.id),
                                pitch: Some(t.pitch),
                                chord: idx != 0,
                                independent: lane != first,
                                opposite_stem: lane != 0
                                    && !active.iter().any(|a| {
                                        doubles.get(&(a.staff, a.on, a.pitch)).is_some_and(|s| {
                                            s.len() > 1 && s.first() == Some(&lane)
                                        })
                                    }),
                                source_voice: voice,
                                tie_stop: at != t.on,
                                tie_start: part.end != t.end,
                            });
                        }
                        at = part.end;
                    }
                }
            }
            ensure!(
                rows.insert((bar_index, course.staff), fragments).is_none(),
                "Multiple owners"
            );
        }
    }
    // Keep all metric time in the Master. Bind only the display choice
    // to the source of the isolated attack, prior to rest-role admission.
    let mut edges = BTreeSet::new();
    for (&section, events) in &rows {
        let bar = metric.measure(section.0).context("Missing bar for voice edges")?;
        if let Some(voice) = isolated_edge_voice(&rows, section, bar.start..bar.end) {
            edges.extend(events.iter().filter(|e| e.independent && e.source_voice == Some(voice))
                .filter_map(|e| e.source));
        }
    }
    validate_partition(
        sources,
        &rows.values().flatten().cloned().collect::<Vec<_>>(),
    )?;
    let mut places = BTreeMap::new();
    for placement in &assignments {
        for t in &placement.node.tones {
            let place = super::ExactVoicePlace {
                isolated_edges: edges.contains(&t.id),
                staff: t.staff,
                pitch: t.pitch,
                start: t.on,
                end: t.end,
                slot: placement.slot,
                voice: usize::from(t.staff) + 2 * usize::from(placement.slot),
                ranked: placement.ranked,
                open_reason: placement.open_reason,
                relaxed: placement.relaxed,
                parts: Vec::new(),
            };
            ensure!(
                places.insert(t.id, place).is_none(),
                "Duplicate voice receipt"
            );
        }
    }
    for part in rows.values().flatten() {
        let Some(id) = part.source else { continue };
        let tone = places.get_mut(&id).context("Unbound seed occurrence")?;
        ensure!(
            part.source_voice.unwrap_or(usize::from(tone.staff)) == tone.voice,
            "Printed slot differs from early voice"
        );
        tone.parts.push(part.interval.clone());
    }
    let receipt = super::VoicePlanV::seal(places, metric.divisions)?;
    Ok(Some((rows, Some(std::sync::Arc::new(receipt)))))
}

#[cfg(test)]
mod single_tone_edges {
    use super::*;

    fn example() -> JointPlan {
        let id = crate::midi_seed::RhythmicCreationIdentity::create().unwrap();
        let event = |interval, source: Option<usize>, independent| PlannedSeedOccurrence {
            course: id, interval, source, pitch: source.map(|n| 67 - n as i32),
            chord: false, independent, opposite_stem: independent,
            source_voice: independent.then_some(7), tie_stop: false, tie_start: false,
        };
        let rows = vec![
            event(0..1, Some(1), false), event(1..5, Some(4), false), event(5..8, Some(2), false),
            event(0..1, None, true), event(1..2, Some(3), true), event(2..8, None, true),
        ];
        BTreeMap::from([((3, 1), rows)])
    }

    #[test]
    fn a_rest_in_the_counterline_is_not_coverage() {
        let mut rows = example();
        let lane = rows.get_mut(&(3, 1)).unwrap();
        lane[0].interval = 0..3;
        lane[1].interval = 3..5;
        lane[1].source = None;
        assert_eq!(isolated_edge_voice(&rows, (3, 1), 0..8), None);
        let mut rows = example();
        rows.get_mut(&(3, 1)).unwrap()[2].source = None;
        assert_eq!(isolated_edge_voice(&rows, (3, 1), 0..8), None);
    }

    #[test]
    fn held_key_needs_an_independent_attack_on_either_staff() {
        let mut rows = example();
        let own = rows.get_mut(&(3, 1)).unwrap();
        own[1].tie_stop = true;
        let mut note = own[1].clone();
        assert_eq!(isolated_edge_voice(&rows, (3, 1), 0..8), None);
        rows.insert((3, 2), vec![note.clone()]);
        assert_eq!(isolated_edge_voice(&rows, (3, 1), 0..8), None);
        note.tie_stop = false;
        rows.insert((3, 2), vec![note]);
        assert_eq!(isolated_edge_voice(&rows, (3, 1), 0..8), Some(7));
    }

    #[test]
    fn separate_occurrences_do_not_compete_for_the_edge_decision() {
        let mut rows = example();
        let copy = rows[&(3, 1)].clone();
        rows.insert((6, 1), copy);
        for bar in [3, 6] {
            assert_eq!(isolated_edge_voice(&rows, (bar, 1), 0..8), Some(7));
        }
    }

    #[test]
    fn either_neighbor_or_a_second_attack_establishes_a_line() {
        for other in [2, 4] {
            let mut rows = example();
            rows.insert((other, 1), rows[&(3, 1)].clone());
            assert_eq!(isolated_edge_voice(&rows, (3, 1), 0..8), None);
        }
        let mut rows = example();
        let mut attack = rows[&(3, 1)][4].clone();
        attack.interval = 6..7;
        rows.get_mut(&(3, 1)).unwrap().push(attack);
        assert_eq!(isolated_edge_voice(&rows, (3, 1), 0..8), None);
    }

    #[test]
    fn chord_tie_uncovered_tone_and_missing_main_time_preserve_edges() {
        for case in 0..6 {
            let mut rows = example();
            let events = rows.get_mut(&(3, 1)).unwrap();
            match case {
                0 => events[4].tie_stop = true,
                1 => events[4].tie_start = true,
                2 => events[4].chord = true,
                3 => events[4].interval = 4..6,
                4 => events[1].interval = 4..5,
                _ => events[2].interval = 5..7,
            }
            assert_eq!(isolated_edge_voice(&rows, (3, 1), 0..8), None);
        }
    }
}
