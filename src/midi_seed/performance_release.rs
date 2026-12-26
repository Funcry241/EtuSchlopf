//! Estimated durations are evidence for the primary cursor. Only that cursor
//! and an independently supported hold may decide the written release. Bind
//! the result on the source before spelling chords and emitting any XML.
use super::{
    BTreeMap, BTreeSet, MetricTimeline, MidiSeedNote, NotationTimePlan, PlannedSeedOccurrence,
    SeedPrimaryCourse, WrittenHoldProposal, bound_duration, linie_im_schlag, linie_ueber_figur,
};
use anyhow::{Context, Result, ensure};

fn release(start: i64, cursor: i64, hold: Option<&WrittenHoldProposal>) -> Result<i64> {
    ensure!(start < cursor, "Invalid primary release");
    if let Some(h) = hold {
        ensure!(
            start < h.early_end && h.early_end < h.continuation,
            "Invalid independent hold"
        );
        if h.confirmed && h.early_end == cursor {
            return Ok(h.continuation);
        }
    }
    Ok(cursor)
}

pub(super) fn reconcile_inferred_seed_intervals(
    sources: &mut [MidiSeedNote],
    metric: &MetricTimeline,
    courses: &[SeedPrimaryCourse],
    time: &NotationTimePlan,
    holds: &BTreeMap<usize, WrittenHoldProposal>,
    planned: &mut Vec<PlannedSeedOccurrence>,
) -> Result<BTreeSet<(usize, u8)>> {
    ensure!(
        time.is_inferred_performance() && !time.has_open_durations(),
        "Foreign release authority"
    );
    let mut ends = BTreeMap::new();
    for row in planned.iter().filter(|n| !n.tie_start) {
        if let Some(id) = row.source {
            ensure!(
                ends.insert(id, row.interval.end).is_none(),
                "Multiple release proposals for source {id}"
            );
        }
    }
    let mut primary = sources.to_vec();
    for note in &mut primary {
        let id = note.source_ordinal;
        let current = time.event(id)?;
        ensure!(
            (current.pos, current.len) == (note.pos, note.len),
            "Foreign timing for source {id}"
        );
        let proposed = ends.remove(&id).context("Missing primary release")?;
        ensure!(
            proposed >= note.pos && (note.len == 0) == (proposed == note.pos),
            "Invalid proposed interval"
        );
        note.len = proposed - note.pos;
    }
    ensure!(ends.is_empty(), "Unbound release");
    bound_duration::validate_partition(&primary, planned)?;
    let mut sections = BTreeSet::new();
    let mut changed = false;
    let mut spans = Vec::new();
    let onsets: BTreeSet<_> = primary
        .iter()
        .filter(|n| n.len > 0)
        .map(|n| (n.staff, n.pos))
        .collect();
    let mut resolved = time.clone();
    for note in primary.iter_mut().filter(|n| n.len > 0) {
        let id = note.source_ordinal;
        let estimate = time.event(id)?.len;
        let proposal = note.pos + note.len;
        let hold = holds.get(&id);
        let end = release(note.pos, proposal, hold)?;
        let first = metric
            .ordinal_at(note.pos)
            .context("Missing onset section")?;
        ensure!(
            proposal == note.pos + estimate
                || onsets.contains(&(note.staff, proposal))
                || metric
                    .ordinal_at(proposal - 1)
                    .and_then(|i| metric.measure(i))
                    .is_some_and(|m| m.end == proposal)
                || hold.is_some_and(|h| h.early_end == proposal),
            "No independent boundary for source {id} at {proposal}"
        );
        let last = metric
            .ordinal_at(end - 1)
            .context("Missing release section")?;
        changed |= end != proposal;
        if let Some(h) = hold.filter(|h| h.early_end == proposal) {
            let possible = metric
                .ordinal_at(h.continuation - 1)
                .context("Missing possible release section")?;
            sections.extend((first..=possible).map(|bar| (bar, note.staff)));
        }
        spans.push((note.staff, first..=last));
        note.len = end - note.pos;
        resolved.events[id].len = note.len;
        if estimate != note.len || end != proposal {
            eprintln!(
                "SeedRelease: id={id} start={} key={} estimate={} primary={proposal} written={end} independent={}",
                note.pos,
                note.midi,
                note.pos + estimate,
                end != proposal
            );
        }
    }
    if !changed {
        sections.clear();
    }
    // Regel L liest die unverkürzten Dauern des Zeitplans. Der Hauptcursor hat
    // gehaltene Töne an dieser Stelle schon am nächsten Einsatz abgeschnitten.
    let mut klaenge = Vec::with_capacity(sources.len());
    // Eine Taste klingt nicht über ihren nächsten Anschlag hinaus, auch wenn dieser
    // als Vorschlag ohne eigene Dauer notiert ist.
    let mut tasten = BTreeMap::<i32, BTreeSet<i64>>::new();
    for n in sources.iter() {
        tasten.entry(n.midi).or_default().insert(n.pos);
    }
    for n in sources.iter().filter(|n| n.len > 0) {
        let end = n.pos + time.event(n.source_ordinal)?.len;
        let wieder = tasten[&n.midi].range(n.pos + 1..).next();
        klaenge.push(linie_ueber_figur::Klang {
            id: n.source_ordinal,
            system: n.staff,
            on: n.pos,
            end: wieder.map_or(end, |&t| end.min(t)),
            pitch: n.midi,
            fest: holds.get(&n.source_ordinal).is_some_and(|h| h.confirmed),
        });
    }
    let mut linien = linie_ueber_figur::erkenne(&klaenge);
    for note in &mut primary {
        let id = note.source_ordinal;
        if let Some(&ende) = linien.enden.get(&id)
            && note.pos + note.len > ende
        {
            note.len = ende - note.pos;
            resolved.events[id].len = note.len;
        }
    }
    for n in &mut klaenge {
        n.end = linien.enden.get(&n.id).copied().unwrap_or(n.end);
    }
    let kurz = primary
        .iter()
        .map(|n| (n.source_ordinal, n.pos + n.len))
        .collect();
    linie_im_schlag::ergaenze(&mut linien, &klaenge, &kurz, |t| {
        let bar = metric.measure(metric.ordinal_at(t)?)?;
        let puls = crate::midi::source_time::notation_pulse_duration(
            metric.divisions,
            i64::from(bar.beats),
            i64::from(bar.beat_type),
        );
        let start = t - (t - bar.start) % puls;
        Some(start..(start + puls).min(bar.end))
    });
    for note in &mut primary {
        let id = note.source_ordinal;
        if let Some(&ende) = linien.dauern.get(&id) {
            let first = metric.ordinal_at(note.pos).context("Linienbeginn")?;
            let last = metric.ordinal_at(ende - 1).context("Linienende")?;
            spans.push((note.staff, first..=last));
            note.len = ende - note.pos;
            resolved.events[id].len = note.len;
        }
    }
    for &(staff, at) in linien.einsaetze.union(&linien.schlaege) {
        sections.insert((
            metric.ordinal_at(at).context("Linie außerhalb des Takts")?,
            staff,
        ));
    }
    if !sections.is_empty() {
        // A tie owns every section it crosses. Take its transitive closure
        // before any allocation. The emitter does not retry or exchange lanes.
        loop {
            let count = sections.len();
            for (staff, span) in &spans {
                if span.clone().any(|bar| sections.contains(&(bar, *staff))) {
                    sections.extend(span.clone().map(|bar| (bar, *staff)));
                }
            }
            if sections.len() == count {
                break;
            }
        }
        let section = |row: &PlannedSeedOccurrence| {
            let staff = courses
                .iter()
                .find(|c| c.creation == row.course)
                .expect("planned course")
                .staff;
            (
                metric
                    .ordinal_at(row.interval.start)
                    .expect("planned section"),
                staff,
            )
        };
        let allocated =
            bound_duration::plan_mit_linie(&primary, metric, courses, &resolved, &linien)?;
        planned.retain(|row| !sections.contains(&section(row)));
        planned.extend(
            allocated
                .into_iter()
                .filter(|row| sections.contains(&section(row))),
        );
        planned.sort_by_key(section);
    }
    bound_duration::validate_partition(&primary, planned)?;
    sources.clone_from_slice(&primary);
    Ok(sections)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_supported_early_cut_extends_a_release() {
        for shift in [0, 48, 192] {
            for supported in [false, true] {
                let h = WrittenHoldProposal {
                    early_end: shift + 24,
                    continuation: shift + 96,
                    confirmed: supported,
                };
                for delta in [12, 24, 48, 96, 144] {
                    let expected = if supported && delta == 24 { 96 } else { delta };
                    assert_eq!(
                        release(shift, shift + delta, Some(&h)).unwrap(),
                        shift + expected
                    );
                    assert_eq!(release(shift, shift + delta, None).unwrap(), shift + delta);
                }
            }
        }
    }
    #[test]
    fn unknown_or_backward_intervals_do_not_authorize_an_end() {
        assert!(release(48, 48, None).is_err());
        assert!(
            release(
                48,
                72,
                Some(&WrittenHoldProposal {
                    early_end: 72,
                    continuation: 71,
                    confirmed: true
                })
            )
            .is_err()
        );
    }
}
