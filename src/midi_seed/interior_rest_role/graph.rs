//! Role proof for complete written sounding intervals on one staff.

use std::collections::BTreeMap;
use std::ops::Range;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Outcome {
    Oriented { upper: bool },
    Crossing,
    Interleaved,
    Unisono,
    Isolated,
    ThirdLayer,
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct Component {
    // The two colors partition the component even when its orientation is open.
    // For ThirdLayer the members carry no color proof and all bits are false.
    pub(super) members: Vec<(usize, bool)>,
    pub(super) outcome: Outcome,
}

struct Chord {
    start: i64,
    end: i64,
    sources: Vec<usize>,
    lowest: i32,
    highest: i32,
}

/// Each input carries one complete, positive-length interval. The caller has
/// already reunited ties and selected the staff. IDs identify the result only.
pub(super) fn classify(
    events: impl IntoIterator<Item = (usize, Range<i64>, i32)>,
) -> Vec<Component> {
    let mut chords = BTreeMap::new();
    for (id, interval, pitch) in events {
        debug_assert!(!interval.is_empty());
        let chord = chords
            .entry((interval.start, interval.end))
            .or_insert_with(|| Chord {
                start: interval.start,
                end: interval.end,
                sources: Vec::new(),
                lowest: pitch,
                highest: pitch,
            });
        chord.sources.push(id);
        chord.lowest = chord.lowest.min(pitch);
        chord.highest = chord.highest.max(pitch);
    }

    let mut result = Vec::new();
    let mut component = Vec::new();
    let mut end = i64::MIN;
    for mut chord in chords.into_values() {
        if chord.start >= end && !component.is_empty() {
            result.push(prove_component(&component));
            component.clear();
        }
        end = end.max(chord.end);
        chord.sources.sort_unstable();
        component.push(chord);
    }
    if !component.is_empty() {
        result.push(prove_component(&component));
    }
    result
}

fn prove_component(chords: &[Chord]) -> Component {
    let mut active: Vec<(&Chord, bool)> = Vec::with_capacity(2);
    let mut members = Vec::new();
    let mut upper = None;
    let mut crossing = false;
    let mut interleaved = false;

    for chord in chords {
        // A release and an attack at the same tick belong to disjoint intervals.
        active.retain(|(previous, _)| previous.end > chord.start);
        let color = match active.as_slice() {
            [] => false,
            [(previous, previous_color)] => {
                // All intervals still active contain this attack. With at most
                // two active nodes, each new node has exactly one earlier
                // neighbor in the component and its color is forced.
                let color = !previous_color;
                let current_above = previous.highest <= chord.lowest;
                let previous_above = chord.highest <= previous.lowest;
                match (current_above, previous_above) {
                    (true, true) => {} // Every cross-pair is unisono.
                    (false, false) => interleaved = true,
                    _ => {
                        let required = if current_above {
                            color
                        } else {
                            *previous_color
                        };
                        crossing |= upper.is_some_and(|established| established != required);
                        upper = Some(required);
                    }
                }
                color
            }
            _ => {
                return Component {
                    members: chords
                        .iter()
                        .flat_map(|node| node.sources.iter().map(|&id| (id, false)))
                        .collect(),
                    outcome: Outcome::ThirdLayer,
                };
            }
        };
        active.push((chord, color));
        members.extend(chord.sources.iter().map(|&id| (id, color)));
    }

    let outcome = if chords.len() == 1 {
        Outcome::Isolated
    } else if interleaved {
        Outcome::Interleaved
    } else if crossing {
        Outcome::Crossing
    } else {
        upper.map_or(Outcome::Unisono, |upper| Outcome::Oriented { upper })
    };
    Component { members, outcome }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Event = (usize, i64, i64, i32);

    fn classify_rows(rows: &[Event]) -> Vec<Component> {
        classify(
            rows.iter()
                .map(|&(id, start, end, pitch)| (id, start..end, pitch)),
        )
    }

    fn oriented_roles(component: &Component) -> BTreeMap<usize, bool> {
        let Outcome::Oriented { upper } = component.outcome else {
            panic!("Expected orientation, got {:?}", component.outcome);
        };
        component
            .members
            .iter()
            .map(|&(id, color)| (id, color == upper))
            .collect()
    }

    #[test]
    fn a_held_tone_and_a_moving_line_have_forced_roles_in_every_variant() {
        // The pedal crosses a barline at 384. It is a single input interval.
        let rows = [
            (0, 288, 480, 41),
            (1, 288, 336, 47),
            (2, 360, 408, 49),
            (3, 432, 480, 46),
        ];
        let expected = BTreeMap::from([(0, false), (1, true), (2, true), (3, true)]);
        for transpose in -12..=12 {
            for (shift, scale) in [(0, 1), (96, 1), (384, 1), (0, 2)] {
                for mirror in [false, true] {
                    let mut input = rows.map(|(id, start, end, pitch)| {
                        let pitch = if mirror { 100 - pitch } else { pitch };
                        (
                            id,
                            start * scale + shift,
                            end * scale + shift,
                            pitch + transpose,
                        )
                    });
                    input.rotate_left((transpose + 12) as usize % rows.len());
                    input.reverse();
                    let groups = classify_rows(&input);
                    assert_eq!(groups.len(), 1);
                    assert_eq!(
                        oriented_roles(&groups[0]),
                        expected
                            .iter()
                            .map(|(&id, &role)| (id, role != mirror))
                            .collect()
                    );
                }
            }
        }
    }

    #[test]
    fn counterhead_position_does_not_select_a_role_across_twenty_nine_staff_steps() {
        let semitones_in_octave = [0, 2, 4, 5, 7, 9, 11];
        let upper_line = [(1, 0, 12, 77), (2, 24, 36, 79)];
        let expected = BTreeMap::from([(0, false), (1, true), (2, true)]);
        for staff_step in -14_i32..=14 {
            let pitch = 48
                + staff_step.div_euclid(7) * 12
                + semitones_in_octave[staff_step.rem_euclid(7) as usize];
            let rows = [(0, 0, 36, pitch), upper_line[0], upper_line[1]];
            let group = &classify_rows(&rows)[0];
            assert_eq!(oriented_roles(group), expected, "staff step {staff_step}");
        }
    }

    #[test]
    fn exact_equal_intervals_form_one_chord_and_boundary_contacts_do_not_connect() {
        let rows = [
            (2, 24, 36, 43),
            (1, 0, 24, 47),
            (0, 0, 24, 41),
            (3, 36, 60, 46),
        ];
        let groups = classify_rows(&rows);
        assert_eq!(groups.len(), 3);
        assert_eq!(groups[0].members, vec![(0, false), (1, false)]);
        assert_eq!(groups[1].members, vec![(2, false)]);
        assert_eq!(groups[2].members, vec![(3, false)]);
        assert!(
            groups
                .iter()
                .all(|group| group.outcome == Outcome::Isolated)
        );
        assert_eq!(classify_rows(&[]), Vec::new());
    }

    #[test]
    fn a_crossing_keeps_the_proven_partition_and_stays_local() {
        let rows = [
            (0, 0, 24, 41),
            (1, 0, 12, 47),
            (2, 12, 24, 40),
            (3, 24, 48, 41),
            (4, 24, 36, 47),
        ];
        let groups = classify_rows(&rows);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].outcome, Outcome::Crossing);
        let colors: BTreeMap<_, _> = groups[0].members.iter().copied().collect();
        assert_eq!(colors[&1], colors[&2]);
        assert_ne!(colors[&0], colors[&1]);
        assert_eq!(
            oriented_roles(&groups[1]),
            BTreeMap::from([(3, false), (4, true)])
        );
    }

    #[test]
    fn triply_overlapping_notes_open_the_whole_connected_component() {
        let rows = [
            (0, 0, 10, 42),
            (1, 5, 30, 45),
            (2, 12, 20, 54),
            (3, 15, 40, 51),
            (4, 35, 50, 59),
        ];
        let groups = classify_rows(&rows);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].outcome, Outcome::ThirdLayer);
        assert_eq!(groups[0].members.len(), rows.len());
    }

    #[test]
    fn unisono_is_neutral_and_other_comparisons_can_still_orient_the_group() {
        let rows = [(0, 0, 30, 40), (1, 0, 10, 40), (2, 12, 30, 50)];
        let pure = classify_rows(&rows[..2]);
        assert_eq!(pure[0].outcome, Outcome::Unisono);
        assert_ne!(pure[0].members[0].1, pure[0].members[1].1);
        assert_eq!(
            oriented_roles(&classify_rows(&rows)[0]),
            BTreeMap::from([(0, false), (1, true), (2, true)])
        );
    }

    #[test]
    fn chord_extrema_prove_touching_order_and_detect_interleaving() {
        let rows = [
            (0, 0, 30, 40),
            (1, 0, 30, 45),
            (2, 0, 10, 45),
            (3, 0, 10, 50),
        ];
        assert_eq!(
            oriented_roles(&classify_rows(&rows)[0]),
            BTreeMap::from([(0, false), (1, false), (2, true), (3, true)])
        );
        let mut interleaved = rows;
        interleaved[2].3 = 44;
        assert_eq!(classify_rows(&interleaved)[0].outcome, Outcome::Interleaved);
    }
}
