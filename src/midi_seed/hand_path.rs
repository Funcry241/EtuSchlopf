//! Decide one staff per attack before V. Rendering never moves a held key.
use super::{
    BTreeMap, MidiSeedNote, SourceSelectionDecisionContext, SourceSelectionDecisionEvidence,
    SourceSelectionDecisionPass, staff_move_decision,
};
use crate::rules::{
    PIANO_HAND_MAX_KEYS, PIANO_HAND_MAX_SPAN,
    sounding::{Attack, frames, refine, solve},
};

pub(super) fn assign(notes: &mut [MidiSeedNote], trace: &mut Vec<SourceSelectionDecisionEvidence>) {
    let mut by_id = BTreeMap::new();
    let mut onset = BTreeMap::new();
    let mut keys = Vec::new();
    for (i, n) in notes.iter().enumerate() {
        // Simultaneous unisons explicitly split between staves lack an
        // unambiguous key owner. Never guess which attack can move.
        if onset
            .insert((n.pos, n.midi), n.staff)
            .is_some_and(|s| s != n.staff)
        {
            return;
        }
        let Some(end) = n.pos.checked_add(n.len) else {
            return;
        };
        keys.push(Attack {
            id: n.source_ordinal,
            pitch: n.midi,
            start: n.pos,
            end,
            staff: n.staff,
        });
        by_id.insert(n.source_ordinal, i);
    }
    let Some(events) = frames(&keys) else { return };
    let Some((_, mut masks)) = solve(&events, true) else {
        return;
    };
    refine(&events, &mut masks);
    let mut decisions = Vec::new();
    for (frame, mask) in events.iter().zip(masks) {
        let Some(low) = frame.live.first() else {
            continue;
        };
        let high = frame.live.last().expect("active");
        for (j, a) in frame.live.iter().enumerate() {
            if a.start != frame.at {
                continue;
            }
            let i = by_id[&a.id];
            let note = &notes[i];
            let h = frame.hand(mask, j);
            let hand = h as u8 + 1;
            if note.staff == hand {
                continue;
            }
            let grip = frame.hands(mask)[h];
            decisions.push((
                i,
                hand,
                staff_move_decision(
                    note,
                    hand,
                    SourceSelectionDecisionContext {
                        pass: SourceSelectionDecisionPass::ContinuousHandPlan,
                        pass_iteration: 0,
                        witness_a_source_ordinal: Some(low.id),
                        witness_b_source_ordinal: Some(high.id),
                        observed_primary: i64::from(grip.width()),
                        observed_secondary: grip.count as i64,
                        threshold_primary: i64::from(PIANO_HAND_MAX_SPAN),
                        threshold_secondary: PIANO_HAND_MAX_KEYS as i64,
                        focus_score: 0,
                        tie_break_code: 0,
                    },
                ),
            ));
        }
    }
    for (i, hand, decision) in decisions {
        trace.push(decision);
        notes[i].staff = hand;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(pattern: &[(i64, i64, i32, u8)], offset: i64, transpose: i32, reverse: bool) -> Vec<u8> {
        let mut notes = pattern
            .iter()
            .enumerate()
            .map(|(i, &(s, l, k, h))| MidiSeedNote {
                source_ordinal: i,
                pos: offset + s,
                len: l,
                midi: k + transpose,
                staff: h,
            })
            .collect::<Vec<_>>();
        if reverse {
            notes.reverse();
        }
        let mut trace = Vec::new();
        assign(&mut notes, &mut trace);
        notes.sort_by_key(|n| n.source_ordinal);
        let mut changes = 0;
        for (i, n) in notes.iter().enumerate() {
            let (s, l, k, h) = pattern[i];
            assert_eq!(
                (n.source_ordinal, n.pos, n.len, n.midi),
                (i, s + offset, l, k + transpose)
            );
            if n.staff != h {
                changes += 1;
                assert_eq!(
                    trace
                        .iter()
                        .filter(|d| d.source_ordinal == i
                            && d.before_staff == Some(h)
                            && d.after_staff == Some(n.staff))
                        .count(),
                    1
                );
            }
        }
        assert_eq!(trace.len(), changes);
        notes.iter().map(|n| n.staff).collect()
    }
    #[test]
    fn held_key_is_committed_at_its_onset_even_across_a_bar() {
        for (shift, key, reverse) in [(0, 0, false), (360, 7, true), (384, -5, true)] {
            // Moving the sustained bass once costs less than splitting
            // either continuation or transferring two successive chords.
            let hands = run(
                &[
                    (0, 144, 40, 1),
                    (24, 48, 68, 1),
                    (24, 48, 72, 1),
                    (72, 48, 67, 1),
                ],
                shift,
                key,
                reverse,
            );
            assert_eq!(hands, [2, 1, 1, 1]);
        }
    }
    #[test]
    fn simultaneous_separated_pitches_are_split_without_losing_a_key() {
        for (shift, key, reverse) in [(0, 0, false), (48, 5, true)] {
            assert_eq!(
                run(
                    &[(0, 48, 40, 2), (0, 48, 62, 2), (0, 48, 65, 1)],
                    shift,
                    key,
                    reverse
                ),
                [2, 1, 1]
            );
            assert_eq!(
                run(&[(0, 24, 52, 1), (24, 24, 52, 2)], shift, key, reverse),
                [1, 2]
            );
        }
    }
    #[test]
    fn duplicate_or_impossible_grips_remain_visible_to_the_validator() {
        assert_eq!(
            run(
                &[(0, 48, 36, 2), (0, 48, 60, 2), (0, 48, 84, 1)],
                0,
                0,
                false
            ),
            [2, 2, 1]
        );
        assert_eq!(
            run(
                &[(0, 48, 36, 2), (0, 48, 60, 2), (0, 48, 60, 1)],
                0,
                0,
                true
            ),
            [2, 2, 1]
        );
        let crowded = (0..11).map(|i| (0, 48, 40 + i, 2)).collect::<Vec<_>>();
        assert_eq!(run(&crowded, 0, 0, false), vec![2; 11]);
    }
    #[test]
    fn both_a_gap_and_an_exact_release_preserve_staff_without_assuming_finger_legato() {
        assert_eq!(
            run(&[(0, 24, 40, 2), (192, 24, 70, 2)], 0, 0, false),
            [2, 2]
        );
        for (shift, key, reverse) in [(0, 0, false), (360, 7, true), (384, -5, true)] {
            for next in [58, 59, 60, 70] {
                assert_eq!(
                    run(&[(0, 24, 40, 2), (24, 24, next, 2)], shift, key, reverse),
                    [2, 2]
                );
                assert_eq!(
                    run(&[(0, 25, 40, 2), (24, 24, next, 2)], shift, key, reverse),
                    [2, 1]
                );
            }
        }
    }
}
