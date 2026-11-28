//! Conservative clearance along the vertical staff axis for a standard,
//! unscaled Leland 16th rest opposite a simultaneous ordinary notehead.
//! The font's 2048-unit em spans four staff spaces. Negative y points up.
use super::interior_rest_role::{PlannedRole, WrittenRole};
use super::{
    MidiKeySignature, MidiSeedRhythmicCourses, type_and_dots_for_duration, written_seed_pitch,
};
use crate::clef_readability_observation::{PianoClef, observe_written_pitch};

const SPACE: i64 = 512;
const HALF: i64 = SPACE / 2;
const RESERVE: i64 = SPACE / 64;
const REST_TOP: i64 = -418;
const REST_BOTTOM: i64 = 1038;

fn admissible(
    anchor: i64,
    note_top: i64,
    note_bottom: i64,
    side: WrittenRole,
    reserve: i64,
) -> bool {
    let top = anchor + REST_TOP;
    let bottom = anchor + REST_BOTTOM;
    let gap = match side {
        WrittenRole::Upper => note_top - bottom,
        WrittenRole::Lower => top - note_bottom,
    };
    top >= -SPACE + reserve && bottom <= 5 * SPACE - reserve && gap >= HALF + reserve
}

/// The possible and the certified position must be the same half-line.
/// A second possible slot makes the local head insufficient to decide.
fn unique_anchor(diatonic: i64, side: WrittenRole, half_note: bool) -> Option<i64> {
    let head = (4 - diatonic) * HALF;
    let top = head - if half_note { 270 } else { 269 };
    let bottom = head + 272;
    let mut possible = (-2_i64..=10)
        .map(|step| step * HALF)
        .filter(|&anchor| admissible(anchor, top, bottom, side, -RESERVE));
    let anchor = possible.next()?;
    // An automatic near-staff rest is snapped to a whole staff space.
    // A formally unique half-space slot needs an explicit, separately proved anchor.
    (possible.next().is_none()
        && anchor % SPACE == 0
        && admissible(anchor, top, bottom, side, RESERVE))
    .then_some(anchor)
}

pub(super) fn unique_for_group(
    plan: &MidiSeedRhythmicCourses,
    group: &PlannedRole,
    key: Option<MidiKeySignature>,
) -> bool {
    let Some(clef) = (match group.staff_number() {
        1 => Some(PianoClef::TrebleG2),
        2 => Some(PianoClef::BassF4),
        _ => None,
    }) else {
        return false;
    };
    group.pause_slots().iter().all(|&[_, pause, _]| {
        let rest = &plan.planned[pause];
        let rest_duration = rest.interval.end - rest.interval.start;
        if rest_duration.checked_mul(4) != Some(plan.metric.divisions)
            || type_and_dots_for_duration(rest_duration) != ("16th", 0)
        {
            return false;
        }
        let mut notes = group
            .member_slots()
            .iter()
            .map(|&slot| &plan.planned[slot])
            .filter(|row| {
                row.pitch.is_some()
                    && row.interval.start < rest.interval.end
                    && rest.interval.start < row.interval.end
            });
        let Some(note) = notes.next() else {
            return false;
        };
        if notes.next().is_some()
            || note.interval.start != rest.interval.start
            || note.interval.end < rest.interval.end
            || note.chord
            || note.tie_stop
        {
            return false;
        }
        let (note_type, _) = type_and_dots_for_duration(note.interval.end - note.interval.start);
        if !matches!(
            note_type,
            "half" | "quarter" | "eighth" | "16th" | "32nd" | "64th"
        ) {
            return false;
        }
        let (step, _, octave) = written_seed_pitch(note.pitch.expect("sounding cover"), key);
        let Some(pitch) = observe_written_pitch(step, i64::from(octave)) else {
            return false;
        };
        unique_anchor(
            clef.distance_from_middle_line(pitch),
            group.role_of(rest),
            note_type == "half",
        )
        .is_some()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatic_clearance_requires_a_unique_whole_space_for_both_head_shapes() {
        for half_note in [false, true] {
            assert_eq!(unique_anchor(-3, WrittenRole::Upper, half_note), Some(0));
            // The sole formal lower slot falls between two automatic positions.
            assert_eq!(unique_anchor(3, WrittenRole::Lower, half_note), None);
            for adjacent in [-4, -2] {
                assert_eq!(unique_anchor(adjacent, WrittenRole::Upper, half_note), None);
            }
        }
    }
}
