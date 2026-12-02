//! Bounded search in the observed rhythmic cell of a uniquely bound rest.
//!
//! An admissible position here is a target for a native trial. The trial
//! must still print the intended contour and preserve all other evidence.

use super::{
    Locator, PREVIEW_RESERVE,
    native_observe::{BoundRest, Observation, RestEnvelope, RestPlacement},
};
use std::collections::BTreeSet;

// Small horizontal corrections have a finer grid; the coarser grid spans
// the complete proved rhythmic cell, including its two endpoints.
const X_FINE_STEPS: i32 = 32;
const X_STEPS_PER_SPACE: f64 = 64.0;
const X_CELL_STEPS: u32 = 128;
const X_CELL_STEPS_PER_SPACE: f64 = 16.0;
const Y_STEPS: i32 = 48;
const Y_STEPS_PER_SPACE: f64 = 16.0;

pub(crate) fn candidates(rest: &BoundRest) -> Vec<RestPlacement> {
    let space = rest.space;
    if !space.is_finite()
        || space <= 0.0
        || !valid_interval(rest.min_dx, rest.max_dx)
        || !valid_interval(rest.min_dy, rest.max_dy)
    {
        return Vec::new();
    }

    let (min_dy, max_dy) = interior(rest.min_dy, rest.max_dy);
    let middle = f64::midpoint(min_dy, max_dy);
    let mut heights = Vec::new();
    for step in (0..=Y_STEPS).flat_map(signed_steps) {
        let dy = middle + f64::from(step) / Y_STEPS_PER_SPACE * space;
        if (min_dy..=max_dy).contains(&dy) {
            heights.push(dy);
        }
    }
    // Include both guarded limits even when the grid misses them.
    for dy in [min_dy, max_dy] {
        if !heights.contains(&dy) {
            heights.push(dy);
        }
    }
    heights.sort_by(|a, b| {
        (a - middle)
            .abs()
            .total_cmp(&(b - middle).abs())
            .then_with(|| a.abs().total_cmp(&b.abs()))
            .then_with(|| a.total_cmp(b))
    });

    let columns = columns(rest);
    let mut moves = Vec::with_capacity(columns.len() * heights.len());
    for dx in columns {
        moves.extend(heights.iter().map(|&dy| RestPlacement {
            id: rest.id,
            dx,
            dy,
        }));
    }
    moves
}

fn columns(rest: &BoundRest) -> Vec<f64> {
    let (min_dx, max_dx) = interior(rest.min_dx, rest.max_dx);
    let valid = min_dx..=max_dx;
    let mut positions = Vec::new();
    for step in (0..=X_FINE_STEPS).flat_map(signed_steps) {
        let space = rest.space;
        let dx = f64::from(step) / X_STEPS_PER_SPACE * space;
        if valid.contains(&dx) {
            positions.push(dx);
        }
    }
    let width = max_dx - min_dx;
    let steps = (width / rest.space * X_CELL_STEPS_PER_SPACE)
        .ceil()
        .clamp(1.0, f64::from(X_CELL_STEPS)) as u32;
    for step in 0..steps {
        let dx = min_dx + width * (f64::from(step) / f64::from(steps));
        if valid.contains(&dx) {
            positions.push(dx);
        }
    }
    positions.push(max_dx);
    positions.sort_by(|a, b| a.abs().total_cmp(&b.abs()).then_with(|| a.total_cmp(b)));
    positions.dedup();
    positions
}

fn valid_interval(min: f64, max: f64) -> bool {
    min.is_finite() && max.is_finite() && min <= max
}

fn interior(min: f64, max: f64) -> (f64, f64) {
    // The re-export rounds contour coordinates. Keep candidates away from
    // the proof boundary by its output resolution when there is room.
    let middle = f64::midpoint(min, max);
    (
        (min + PREVIEW_RESERVE).min(middle),
        (max - PREVIEW_RESERVE).max(middle),
    )
}

fn signed_steps(step: i32) -> impl Iterator<Item = i32> {
    [Some(step), (step != 0).then_some(-step)]
        .into_iter()
        .flatten()
}

pub(crate) fn plans(observation: &Observation) -> Option<Vec<Vec<RestPlacement>>> {
    let mut rests = observation
        .rests
        .iter()
        .filter(|rest| rest.needs_placement)
        .collect::<Vec<_>>();
    rests.sort_by_key(|rest| rest.id);
    let mut legacy = Vec::new();
    let mut additional = Vec::new();
    for rest in rests {
        let group = if rest.optional {
            &mut additional
        } else {
            &mut legacy
        };
        group.push(Choice {
            id: rest.id,
            options: candidates(rest),
            envelope: observation.rest_envelope(rest)?,
        });
    }

    // Keep the V candidate order within each independent component. New
    // pauses stay fixed while establishing this incumbent.
    let old_choices: Vec<_> = legacy.iter().collect();
    let incumbent = extend_by_component(observation, &legacy, &[])?;
    let first = extend_by_component(observation, &additional, &incumbent)?;

    // Keep the original proof and its bounded alternatives in order. The
    // reopen can use them if it cannot reproduce an additional glyph.
    if !incumbent.is_empty() && first != incumbent {
        let mut results = vec![first];
        results.extend(alternatives(observation, incumbent, &old_choices)?);
        return Some(results);
    }
    let choices: Vec<_> = legacy.iter().chain(&additional).collect();
    alternatives(observation, first, &choices)
}

fn alternatives(
    observation: &Observation,
    primary: Vec<RestPlacement>,
    choices: &[&Choice],
) -> Option<Vec<Vec<RestPlacement>>> {
    let moving = observation.moving_atoms(primary.iter().map(|plan| plan.id))?;
    let mut results = vec![primary.clone()];
    for (i, chosen) in primary.iter().enumerate() {
        let options = &choices
            .iter()
            .find(|choice| choice.id == chosen.id)?
            .options;
        let mut locked = primary.clone();
        locked.remove(i);
        if let Some(alternate) = options
            .iter()
            .filter(|p| *p != chosen)
            .find(|&&plan| observation.candidate_clear(plan, &moving, &locked))
        {
            locked.insert(i, *alternate);
            if observation.joint_clear(&locked) {
                results.push(locked);
            }
        }
    }
    Some(results)
}

struct Choice {
    id: usize,
    options: Vec<RestPlacement>,
    envelope: RestEnvelope,
}

/// A component boundary proves that neither a candidate nor its unchanged
/// outline can obstruct its neighbors in another component.
fn extend_by_component(
    observation: &Observation,
    choices: &[Choice],
    incumbent: &[RestPlacement],
) -> Option<Vec<RestPlacement>> {
    let mut unassigned: BTreeSet<_> = choices
        .iter()
        .enumerate()
        .filter_map(|(i, choice)| (!choice.options.is_empty()).then_some(i))
        .collect();
    let mut moves = incumbent.to_vec();
    while let Some(first) = unassigned.pop_first() {
        let mut component = vec![first];
        let mut current = 0;
        while let Some(&seed) = component.get(current) {
            let adjacent: Vec<_> = unassigned
                .iter()
                .copied()
                .filter(|&j| choices[seed].envelope.interacts(choices[j].envelope))
                .collect();
            for index in adjacent {
                unassigned.remove(&index);
                component.push(index);
            }
            current += 1;
        }
        component.sort_unstable();
        let members: Vec<_> = component.into_iter().map(|i| &choices[i]).collect();
        if let Some(planned) = resolve_choices(observation, &members, incumbent) {
            moves.extend(planned);
        }
    }
    moves.sort_by_key(|plan| plan.id);
    observation.joint_clear(&moves).then_some(moves)
}

fn resolve_choices(
    observation: &Observation,
    choices: &[&Choice],
    incumbent: &[RestPlacement],
) -> Option<Vec<RestPlacement>> {
    if choices.is_empty() {
        return Some(Vec::new());
    }
    if choices.iter().any(|choice| choice.options.is_empty()) {
        return None;
    }
    let moving = observation.moving_atoms(
        choices
            .iter()
            .map(|choice| choice.id)
            .chain(incumbent.iter().map(|plan| plan.id)),
    )?;
    (0..choices.len()).find_map(|pivot| resolve(observation, choices, pivot, incumbent, &moving))
}

fn resolve(
    observation: &Observation,
    choices: &[&Choice],
    pivot: usize,
    incumbent: &[RestPlacement],
    moving: &BTreeSet<Locator>,
) -> Option<Vec<RestPlacement>> {
    let (earlier, from_pivot) = choices.split_at(pivot);
    let mut placed = incumbent.to_vec();
    for choice in from_pivot.iter().chain(earlier) {
        let candidate = choice
            .options
            .iter()
            .find(|&&plan| observation.candidate_clear(plan, moving, &placed))?;
        placed.push(*candidate);
    }
    if !observation.joint_clear(&placed) {
        return None;
    }
    let mut result = placed.split_off(incumbent.len());
    result.sort_by_key(|p| p.id);
    Some(result)
}
