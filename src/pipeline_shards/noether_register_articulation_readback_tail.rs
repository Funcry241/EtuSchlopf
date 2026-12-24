fn same_beat_interval_dynamic(start: i32, end: i32, beat_unit: i32) -> bool {
    if beat_unit <= 0 || end <= start {
        return false;
    }
    start.div_euclid(beat_unit) == end.saturating_sub(1).div_euclid(beat_unit)
}

struct ClearStaccatoCandidate {
    scope: usize,
    onset: i32,
    midi: i32,
    note_duration: i32,
    total_duration: i32,
}

fn primary_staccato_candidates(xml: &str) -> (usize, Option<ClearStaccatoCandidate>) {
    let (events, _) = collect_render_xml_note_events(xml);
    let metric = render_scope_metric_expected_and_beat_map(xml);
    let mut lanes = BTreeMap::<usize, Vec<RenderXmlNoteEvent>>::new();
    for event in events {
        if event.staff == "1" && event.voice == "1" && !event.is_hidden && !event.is_chord
            && (event.midi.is_some() || event.is_rest)
        {
            lanes.entry(event.scope).or_default().push(event);
        }
    }

    let mut candidates = Vec::new();
    for (scope, mut lane) in lanes {
        let beat = metric.get(&scope).map_or(96, |(_, beat)| *beat).max(1);
        lane.sort_by_key(|event| (event.onset, event.duration, event.is_rest));
        for pair in lane.windows(2) {
            let note = &pair[0];
            let rest = &pair[1];
            let Some(midi) = note.midi else { continue; };
            let total = note.duration.saturating_add(rest.duration);
            if rest.is_rest && rest.midi.is_none() && rest.onset == note.onset.saturating_add(note.duration)
                && note.duration > 0 && rest.duration > 0 && rest.duration <= note.duration
                && note.duration <= beat / 4 && rest.duration <= beat / 4 && total <= beat / 2
                && same_beat_interval_dynamic(note.onset, note.onset.saturating_add(total), beat)
                && duration_to_rest_type_and_dots(total).is_some()
            {
                candidates.push(ClearStaccatoCandidate {
                    scope, onset: note.onset, midi, note_duration: note.duration, total_duration: total,
                });
            }
        }
    }
    // All clear pairs share the highest score. Equal attacks historically preferred the longest pair.
    let count = candidates.len().min(12);
    let first = candidates.into_iter().min_by_key(|row| {
        (row.scope, row.onset, std::cmp::Reverse(row.total_duration))
    });
    (count, first)
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct AccentAttackOwnershipKey {
    scope: usize,
    staff: String,
    voice: String,
    onset: i64,
    midi: i32,
    duration: i64,
}

impl AccentAttackOwnershipKey {
    #[cfg(test)]
fn matches_row(&self, row: &AssertiveVisibleArticulationRow) -> bool {
        self.scope == row.scope
            && self.staff == row.staff
            && self.voice == row.voice
            && self.onset == row.onset
            && self.midi == row.midi
            && self.duration == row.duration
    }

    fn matches_note(&self, note: &AtomicNote) -> bool {
        note.measure.trim().parse::<usize>().ok() == Some(self.scope)
            && note.staff == self.staff
            && note.voice == self.voice
            && note.start == self.onset
            && note.pitch.as_ref().map(|pitch| pitch.midi) == Some(self.midi)
            && note.duration == self.duration
    }
}





#[cfg(test)]
fn attack_eligible_accent_rows(
    rows: Vec<AssertiveVisibleArticulationRow>,
    blocked: &[AccentAttackOwnershipKey],
) -> Vec<AssertiveVisibleArticulationRow> {
    rows.into_iter()
        .filter(|row| !blocked.iter().any(|key| key.matches_row(row)))
        .collect()
}

#[cfg(test)]
mod tied_tail_attack_ownership_local_blocker_tests {
    use super::{
        attack_eligible_accent_rows, AccentAttackOwnershipKey, AssertiveVisibleArticulationRow,
    };

    fn row(scope: usize, onset: i64, midi: i32) -> AssertiveVisibleArticulationRow {
        AssertiveVisibleArticulationRow {
            scope,
            staff: "1".to_string(),
            voice: "1".to_string(),
            onset,
            midi,
            duration: 24,
            mark: "accent".to_string(),
        }
    }

    fn key(scope: usize, onset: i64, midi: i32) -> AccentAttackOwnershipKey {
        AccentAttackOwnershipKey {
            scope,
            staff: "1".to_string(),
            voice: "1".to_string(),
            onset,
            midi,
            duration: 24,
        }
    }

    #[test]
    fn independent_duplicate_blocker_does_not_change_existing_local_decision() {
        let rows = vec![row(1, 48, 60), row(2, 48, 62), row(3, 48, 64)];
        let first_only = attack_eligible_accent_rows(rows.clone(), &[key(1, 48, 60)]);
        let duplicated = attack_eligible_accent_rows(
            rows,
            &[key(1, 48, 60), key(2, 48, 62)],
        );

        assert!(first_only.iter().all(|row| row.scope != 1));
        assert!(duplicated.iter().all(|row| row.scope != 1));
        assert!(first_only.iter().any(|row| row.scope == 3));
        assert!(duplicated.iter().any(|row| row.scope == 3));
        assert!(duplicated.iter().all(|row| row.scope != 2));
    }
}







// v0.10.722: former WAV-Truth/external-feedback textual include is now main-inline; no behavior change.


/// Reports the one clear staccato candidate; it never writes.
fn observe_single_clear_staccato(xml: &str) -> SingleClearStaccatoRenderWriteAudit {
    let (clear_candidate_count, target) = primary_staccato_candidates(xml);
    let mut audit = SingleClearStaccatoRenderWriteAudit {
        clear_candidate_count,
        ..SingleClearStaccatoRenderWriteAudit::default()
    };
    if let Some(target) = target {
        audit.target_scope = target.scope;
        audit.target_staff = "1".to_string();
        audit.target_voice = "1".to_string();
        audit.target_onset = target.onset;
        audit.target_midi = target.midi;
        audit.target_note_duration = target.note_duration;
        audit.target_total_duration = target.note_duration;
    }
    audit
}

fn single_clear_staccato_target_persisted_in_final_xml(
    xml: &str,
    audit: &SingleClearStaccatoRenderWriteAudit,
) -> bool {
    if audit.target_scope == 0
        || audit.target_staff.trim().is_empty()
        || audit.target_voice.trim().is_empty()
    {
        return false;
    }
    let expected_duration = audit
        .target_total_duration
        .max(audit.target_note_duration);
    let mut scan = 0_usize;
    while let Some((measure_start, measure_end, scope_number)) =
        find_next_measure_bounds(xml, scan)
    {
        if scope_number != audit.target_scope {
            scan = measure_end;
            continue;
        }
        let measure = &xml[measure_start..measure_end];
        let fragments = collect_render_timeline_fragments_in_segment(
            measure,
            measure_start,
            scope_number,
        );
        for (anchor_index, frag) in fragments.iter().enumerate() {
            if frag.is_hidden
                || frag.is_chord
                || !frag.is_visible_pitched
                || frag.staff.as_str() != audit.target_staff.as_str()
                || frag.voice.as_str() != audit.target_voice.as_str()
                || frag.onset != audit.target_onset
                || frag.duration != expected_duration
                || midi_from_note_fragment(&frag.fragment) != Some(audit.target_midi)
                || !frag.fragment.contains("<staccato")
            {
                continue;
            }

            let mut member_midis = Vec::<i32>::new();
            for member in fragments.iter().skip(anchor_index.saturating_add(1)) {
                if !member.is_note || !member.is_chord {
                    break;
                }
                if member.duration != expected_duration
                    || member.staff.as_str() != audit.target_staff.as_str()
                    || member.voice.as_str() != audit.target_voice.as_str()
                {
                    return false;
                }
                let Some(member_midi) = midi_from_note_fragment(&member.fragment) else {
                    return false;
                };
                member_midis.push(member_midi);
            }
            member_midis.sort_unstable();
            return member_midis == audit.target_chord_member_midis;
        }
        return false;
    }
    false
}
