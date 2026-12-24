//! Allocate only previously unlabelled independent attacks before XML emission.
//! The existing primary course, its silences and the writer's cursor stay intact.
use super::{MidiSeedRhythmicCourses, PlannedSeedOccurrence, RhythmicCreationIdentity};
use std::collections::{BTreeMap, BTreeSet};

fn extend(
    input: &MidiSeedRhythmicCourses,
    rows: &mut [PlannedSeedOccurrence],
    labels: &mut BTreeMap<usize, usize>,
) {
    if input.source_voices || input.exact_voices.is_some() {
        return;
    }
    let mut bars = BTreeMap::<(RhythmicCreationIdentity, usize), Vec<usize>>::new();
    let mut joins = BTreeSet::new();
    for (i, p) in input.planned.iter().enumerate() {
        let Some(bar) = input.metric.ordinal_at(p.interval.start) else {
            return;
        };
        let Some(m) = input.metric.measure(bar) else {
            return;
        };
        bars.entry((p.course, bar)).or_default().push(i);
        if p.independent && p.tie_stop && p.interval.start == m.start {
            joins.insert((p.course, bar));
        }
        if p.independent && p.tie_start && p.interval.end == m.end {
            joins.insert((p.course, bar + 1));
        }
    }
    // Never adopt just the first measure of a sustained auxiliary line.
    let mut connected = Vec::<(RhythmicCreationIdentity, usize, Vec<usize>, bool)>::new();
    for ((id, bar), slots) in bars {
        let Some(course) = input.courses.iter().find(|c| c.creation == id) else {
            return;
        };
        let Some(m) = input.metric.measure(bar) else {
            return;
        };
        let blocked = course.voice.is_some()
            || input.bound_written_sections.contains(&(bar, course.staff))
            || slots
                .iter()
                .any(|i| labels.contains_key(i) || input.planned[*i].interval.end > m.end);
        if joins.contains(&(id, bar))
            && let Some((prior, last, window, deny)) = connected.last_mut()
            && *prior == id
            && *last + 1 == bar
        {
            *last = bar;
            window.extend(slots);
            *deny |= blocked;
        } else {
            connected.push((id, bar, slots, blocked));
        }
    }
    for (id, _, slots, blocked) in connected {
        if blocked {
            continue;
        }
        let Some(course) = input.courses.iter().find(|c| c.creation == id) else {
            continue;
        };
        if let Some(selected) = allocate(rows, &slots, course.staff)
            .or_else(|| continue_lanes(rows, &slots, course.staff))
        {
            labels.extend(selected);
        }
    }
}

// A held auxiliary chord can be printed first after the barline. Exchange
// complete cursor groups only when an equally long, fresh counter-attack
// can carry the primary cursor. No source, onset or release is synthesized.
fn continue_lanes(
    rows: &mut [PlannedSeedOccurrence],
    slots: &[usize],
    staff: u8,
) -> Option<BTreeMap<usize, usize>> {
    let mut groups = Vec::<Vec<PlannedSeedOccurrence>>::new();
    for &slot in slots {
        let n = rows.get(slot)?;
        if !n.chord {
            groups.push(Vec::new());
        }
        groups.last_mut()?.push(n.clone());
    }
    let mut exchanged = false;
    for i in 0..groups.len() {
        let head = &groups[i][0];
        if head.independent || !head.tie_stop || head.tie_start || head.interval.is_empty() {
            continue;
        }
        let span = head.interval.clone();
        let held = groups[i].iter().all(|n| {
            n.interval == span
                && !n.independent
                && n.tie_stop
                && !n.tie_start
                && n.pitch.is_some()
                && n.source.is_some()
                && n.source_voice.is_none()
                && groups[..i]
                    .iter()
                    .flatten()
                    .filter(|prev| {
                        prev.independent
                            && prev.tie_start
                            && prev.interval.end == span.start
                            && prev.pitch == n.pitch
                            && prev.source == n.source
                            && prev.course == n.course
                    })
                    .count()
                    == 1
        });
        if !held {
            continue;
        }
        let mut choices = groups.iter().enumerate().skip(i + 1).filter(|(_, group)| {
            group.iter().all(|n| {
                n.independent
                    && n.interval == span
                    && n.source_voice.is_none()
                    && n.source.is_some()
                    && n.pitch.is_some()
                    && n.course == head.course
                    && !n.tie_start
                    && !n.tie_stop
            })
        });
        let (j, _) = choices.next()?;
        if choices.next().is_some() {
            return None;
        }
        groups.swap(i, j);
        for n in &mut groups[i] {
            n.independent = false;
        }
        for n in &mut groups[j] {
            n.independent = true;
        }
        exchanged = true;
    }
    if !exchanged {
        return None;
    }
    let updated = groups.into_iter().flatten().collect::<Vec<_>>();
    let labels = allocate(&updated, &(0..updated.len()).collect::<Vec<_>>(), staff)?;
    for (&slot, n) in slots.iter().zip(updated) {
        rows[slot] = n;
    }
    Some(labels.into_iter().map(|(i, v)| (slots[i], v)).collect())
}

// Complete only new lanes. The rests have no MIDI source, and the original
// note order and chord adjacency survive insertion of the new slots.
pub(super) fn complete(
    input: &mut MidiSeedRhythmicCourses,
    labels: &mut BTreeMap<usize, usize>,
    roles: &mut [super::interior_rest_role::PlannedRole],
) -> Option<usize> {
    let mut proposed = labels.clone();
    let mut rows = input.planned.clone();
    extend(input, &mut rows, &mut proposed);
    let count = proposed.len().checked_sub(labels.len())?;
    if count == 0 {
        return None;
    }
    let mut lanes = BTreeMap::new();
    for (&slot, &voice) in &proposed {
        if labels.contains_key(&slot) {
            continue;
        }
        let row = &rows[slot];
        let bar = input.metric.ordinal_at(row.interval.start)?;
        lanes
            .entry((bar, row.course, voice))
            .or_insert_with(Vec::new)
            .push(slot);
    }
    let mut insertions = BTreeMap::<usize, Vec<(PlannedSeedOccurrence, usize)>>::new();
    for ((bar, _, voice), slots) in lanes {
        let measure = input.metric.measure(bar)?;
        let mut cursor = measure.start;
        let mut last = None;
        for slot in slots {
            let row = &rows[slot];
            if !row.chord {
                for rest in fill(row, cursor, row.interval.start)? {
                    insertions.entry(slot).or_default().push((rest, voice));
                }
                cursor = row.interval.end;
            }
            last = Some(slot);
        }
        let end = last?;
        for rest in fill(&rows[end], cursor, measure.end)? {
            insertions.entry(end + 1).or_default().push((rest, voice));
        }
    }
    let mut positions = Vec::new();
    let mut next = Vec::new();
    let mut mapped = BTreeMap::new();
    for i in 0..=rows.len() {
        for (row, voice) in insertions.remove(&i).unwrap_or_default() {
            mapped.insert(next.len(), voice);
            next.push(row);
        }
        if let Some(row) = rows.get(i) {
            positions.push(next.len());
            if let Some(&v) = proposed.get(&i) {
                mapped.insert(next.len(), v);
            }
            next.push(row.clone());
        }
    }
    for role in roles {
        role.relocate(&positions);
    }
    input.planned = next;
    *labels = mapped;
    Some(count)
}

fn fill(
    anchor: &PlannedSeedOccurrence,
    mut at: i64,
    end: i64,
) -> Option<Vec<PlannedSeedOccurrence>> {
    let mut rests = Vec::new();
    while at < end {
        let gap = end.checked_sub(at)?;
        let &length = crate::midi::source_time::WRITTEN_NOTE_VALUES
            .iter()
            .find(|&&d| d <= gap && gap - d != 3)?;
        rests.push(PlannedSeedOccurrence {
            course: anchor.course,
            interval: at..at + length,
            source: None,
            pitch: None,
            chord: false,
            independent: true,
            opposite_stem: false,
            source_voice: None,
            tie_start: false,
            tie_stop: false,
        });
        at += length;
    }
    (at == end).then_some(rests)
}

fn first_blocker(xml: &str) -> anyhow::Result<Option<String>> {
    let score = crate::musicxml::parse_musicxml(xml)?;
    let report = crate::rules::run_checks(&score, &crate::rules::CheckOptions { strict: true });
    Ok(report
        .issues
        .into_iter()
        .find(|row| {
            row.severity == crate::model::Severity::Blocker
                && !row.issue_type.starts_with("VISIBLE_")
                && row.issue_type != "RHYTHM_LEDGER_HIDDEN_TIMELINE_EVENT"
        })
        .map(|row| row.issue_type))
}

pub(super) fn admission(xml: &str) -> anyhow::Result<()> {
    if let Some(reason) = first_blocker(xml)? {
        anyhow::bail!("preledger {reason}")
    }
    Ok(())
}

fn allocate(
    rows: &[PlannedSeedOccurrence],
    slots: &[usize],
    staff: u8,
) -> Option<BTreeMap<usize, usize>> {
    if !(1..=2).contains(&staff) {
        return None;
    }
    let mut primary = Vec::new();
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut seen = BTreeSet::new();
    let mut previous = None;
    for &slot in slots {
        let p = rows.get(slot)?;
        if p.interval.start == p.interval.end
            && !p.independent
            && !p.chord
            && !p.tie_stop
            && !p.tie_start
            && p.pitch.is_some()
            && p.source.is_some()
            && p.source_voice.is_none()
        {
            previous = None;
            continue;
        }
        if p.source_voice.is_some() || p.interval.is_empty() {
            return None;
        }
        if p.chord {
            let anchor: &PlannedSeedOccurrence = rows.get(previous?)?;
            if anchor.interval != p.interval
                || anchor.independent != p.independent
                || anchor.pitch.is_none()
            {
                return None;
            }
        } else {
            previous = Some(slot)
        }
        if !p.independent {
            if !p.chord && p.pitch.is_some() {
                primary.push(p.interval.clone())
            }
            continue;
        }
        if p.pitch.is_none() || (!p.tie_stop && !seen.insert(p.source?)) {
            return None;
        }
        if !p.chord {
            groups.push(Vec::new())
        }
        groups.last_mut()?.push(slot);
    }
    if !groups.iter().any(|g| {
        let r = &rows[g[0]].interval;
        primary.iter().any(|p| p.start < r.end && r.start < p.end)
    }) {
        return None;
    }
    // Lowest free secondary lane in onset order. An entire chord moves as one.
    groups.sort_by_key(|g| {
        (
            rows[g[0]].interval.start,
            !g.iter().any(|&i| rows[i].tie_stop),
        )
    });
    let mut ends = [i64::MIN; 3];
    let mut result = BTreeMap::new();
    let mut open = BTreeMap::<usize, (i32, i64, usize)>::new();
    for g in groups {
        let r = &rows[g[0]].interval;
        let mut tied = None;
        for &i in &g {
            let p = &rows[i];
            if p.tie_stop {
                let (pitch, end, lane) = open.remove(&p.source?)?;
                if pitch != p.pitch?
                    || end != r.start
                    || tied.replace(lane).is_some_and(|prior| prior != lane)
                {
                    return None;
                }
            }
        }
        let lane = match tied {
            Some(k) if ends[k] == r.start => k,
            Some(_) => return None,
            None => ends.iter().position(|&end| end <= r.start)?,
        };
        ends[lane] = r.end;
        for i in g {
            let p = &rows[i];
            if p.tie_start && open.insert(p.source?, (p.pitch?, r.end, lane)).is_some() {
                return None;
            }
            result.insert(i, usize::from(staff) + 2 * (lane + 1));
        }
    }
    if !open.is_empty() {
        return None;
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_only_overlapping_unbound_attacks() {
        for shift in [0, 37] {
            let course = RhythmicCreationIdentity::create().unwrap();
            let head = |id, start, end, chord| PlannedSeedOccurrence {
                course,
                interval: start + shift..end + shift,
                source: Some(id),
                pitch: Some(60 + id as i32),
                chord,
                independent: id != 0,
                opposite_stem: false,
                source_voice: None,
                tie_start: false,
                tie_stop: false,
            };
            let mut rows = [
                head(0, 0, 8, false),
                head(1, 0, 4, false),
                head(2, 0, 4, true),
                head(3, 2, 6, false),
                head(4, 4, 8, false),
            ];
            for staff in [1, 2] {
                let map = allocate(&rows, &[0, 1, 2, 3, 4], staff).unwrap();
                assert!(!map.contains_key(&0));
                assert_eq!(map[&1], map[&2]);
                assert_eq!(map[&1], map[&4]);
                assert_ne!(map[&1], map[&3]);
                assert_eq!(map[&1], usize::from(staff) + 2);
            }
            let mut tied = vec![
                rows[0].clone(),
                rows[1].clone(),
                rows[2].clone(),
                head(5, 4, 8, false),
                head(1, 4, 8, false),
                head(2, 4, 8, true),
            ];
            for i in [1, 2] {
                tied[i].tie_start = true;
                tied[i + 3].tie_stop = true;
            }
            let slots = [0, 1, 2, 3, 4, 5];
            let assigned = allocate(&tied, &slots, 1).unwrap();
            assert_eq!(assigned[&1], assigned[&4]);
            assert_eq!(assigned[&2], assigned[&5]);
            assert_ne!(assigned[&3], assigned[&4]);
            let mut swapped = vec![
                head(0, 0, 4, false),
                tied[1].clone(),
                tied[2].clone(),
                tied[4].clone(),
                tied[5].clone(),
                tied[3].clone(),
            ];
            swapped[3].independent = false;
            swapped[4].independent = false;
            let mut ambiguous = swapped.clone();
            ambiguous.push(head(8, 4, 8, false));
            assert!(continue_lanes(&mut ambiguous, &[0, 1, 2, 3, 4, 5, 6], 1).is_none());
            assert_eq!(ambiguous[3].source, Some(1));
            let lanes = continue_lanes(&mut swapped, &slots, 1).unwrap();
            assert_eq!(lanes[&1], lanes[&4]);
            assert_eq!(swapped[3].source, Some(5));
            assert!(swapped[5].chord);
            tied[4].pitch = Some(74);
            assert!(allocate(&tied, &slots, 1).is_none());
            tied[4].pitch = tied[1].pitch;
            tied[4].interval.start += 1;
            tied[5].interval.start += 1;
            assert!(allocate(&tied, &slots, 1).is_none());
            rows[1].tie_start = true;
            assert!(allocate(&rows, &[0, 1, 2], 1).is_none());
            rows[1].tie_start = false;
            rows[2].source_voice = Some(7);
            assert!(allocate(&rows, &[0, 1, 2], 1).is_none());
            rows[2].source_voice = None;
            rows[2].interval.end += 1;
            assert!(allocate(&rows, &[0, 1, 2], 1).is_none());
            rows[1].interval = shift + 8..shift + 12;
            assert!(allocate(&rows, &[0, 1], 1).is_none());
        }
    }
    fn round_trip(staff: u8, second: bool) -> anyhow::Result<()> {
        use super::super::{MidiSeedNote, build_musicxml};
        let pitch = if staff == 1 { 72 } else { 48 };
        let mut notes = Vec::new();
        for bar in 0..2 {
            notes.push(MidiSeedNote {
                source_ordinal: notes.len(),
                pos: bar * 384,
                len: 384,
                midi: pitch,
                staff,
            });
        }
        let mut plan = MidiSeedRhythmicCourses::create_primary_presentations(&notes, 2, 384)?;
        let course = plan
            .courses
            .iter()
            .find(|c| c.staff == staff)
            .unwrap()
            .creation;
        let mut rows = Vec::new();
        for row in &plan.planned {
            rows.push(row.clone());
            if row.course != course || row.source.is_none() {
                continue;
            }
            let start = row.interval.start;
            let mut add = |id, at, end, stop, begin| {
                rows.push(PlannedSeedOccurrence {
                    course,
                    interval: at..end,
                    source: Some(id),
                    pitch: Some(pitch + id as i32),
                    chord: false,
                    independent: true,
                    opposite_stem: true,
                    source_voice: None,
                    tie_start: begin,
                    tie_stop: stop,
                });
            };
            if start == 0 {
                add(2, 288, 384, false, true);
            } else {
                add(2, 384, 480, true, false);
                if second {
                    add(3, 432, 528, false, false);
                }
            }
        }
        notes.push(MidiSeedNote {
            source_ordinal: 2,
            pos: 288,
            len: 192,
            midi: pitch + 2,
            staff,
        });
        if second {
            notes.push(MidiSeedNote {
                source_ordinal: 3,
                pos: 432,
                len: 96,
                midi: pitch + 3,
                staff,
            });
        }
        plan.sources = notes.clone();
        plan.planned = rows;
        let mut labels = BTreeMap::new();
        assert_eq!(
            complete(&mut plan, &mut labels, &mut []),
            Some(if second { 3 } else { 2 })
        );
        let tied = plan
            .planned
            .iter()
            .enumerate()
            .filter(|(_, r)| r.source == Some(2))
            .map(|(i, _)| labels[&i])
            .collect::<Vec<_>>();
        assert_eq!(tied.len(), 2);
        assert_eq!(tied[0], tied[1]);
        plan.presentation_voices = labels;
        let (xml, counts, ids) = build_musicxml("polyphony", &notes, 2, &mut plan, None)?;
        admission(&xml)?;
        plan.validate_seed_binding(&xml)?;
        assert_eq!(ids.len(), notes.len());
        assert_eq!(
            ids.iter()
                .map(|r| r.source_ordinal)
                .collect::<BTreeSet<_>>(),
            (0..notes.len()).collect()
        );
        assert_eq!(counts.iter().sum::<usize>(), plan.planned.len());
        for r in ids {
            let slot = counts[..r.measure_ordinal - 1].iter().sum::<usize>() + r.raw_note_index;
            assert_eq!(plan.planned[slot].source, Some(r.source_ordinal));
            assert!(!plan.planned[slot].tie_stop);
        }
        let partial = xml.replacen(
            &format!("<voice>{}</voice>", staff + 2),
            "<voice>99</voice>",
            1,
        );
        assert!(admission(&partial).is_err());
        Ok(())
    }

    #[test]
    fn held_secondary_preserves_serialized_sources() -> anyhow::Result<()> {
        for staff in [1, 2] {
            round_trip(staff, false)?;
        }
        Ok(())
    }
    #[test]
    fn crossing_secondary_preserves_serialized_sources() -> anyhow::Result<()> {
        for staff in [1, 2] {
            round_trip(staff, true)?;
        }
        Ok(())
    }
}
