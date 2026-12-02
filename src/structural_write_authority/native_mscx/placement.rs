//! Bounded search in the observed rhythmic cell of a uniquely bound rest.
//!
//! An admissible position here is a target for a native trial. The trial
//! must still print the intended contour and preserve all other evidence.

use super::{
    PREVIEW_RESERVE,
    native_observe::{BoundRest, Observation, RestPlacement},
};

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
    let mut choices = observation
        .rests
        .iter()
        .filter(|rest| rest.needs_placement)
        .map(candidates)
        .collect::<Vec<_>>();
    if choices.is_empty() {
        return Some(vec![Vec::new()]);
    }
    if choices.iter().any(Vec::is_empty) {
        return None;
    }
    choices.sort_by_key(|options| options[0].id);

    // Let each bound occurrence take precedence if an earlier choice blocks
    // a later cell. The first complete placement then anchors independent
    // alternatives for native re-export.
    let first = (0..choices.len()).find_map(|pivot| resolve(observation, &choices, pivot))?;
    let mut results = Vec::new();
    for (i, chosen) in first.iter().enumerate() {
        let options = &choices[i];
        let mut locked = first.clone();
        locked.remove(i);
        if let Some(alternate) = options
            .iter()
            .filter(|p| *p != chosen)
            .find(|p| observation.candidate_clear(p.id, p.dx, p.dy, &locked))
        {
            locked.insert(i, *alternate);
            if observation.joint_clear(&locked) {
                results.push(locked);
            }
        }
    }
    results.insert(0, first);
    Some(results)
}

fn resolve(
    observation: &Observation,
    choices: &[Vec<RestPlacement>],
    pivot: usize,
) -> Option<Vec<RestPlacement>> {
    let (earlier, from_pivot) = choices.split_at(pivot);
    let mut placed = Vec::with_capacity(choices.len());
    for options in from_pivot.iter().chain(earlier) {
        let candidate = options
            .iter()
            .find(|p| observation.candidate_clear(p.id, p.dx, p.dy, &placed))?;
        placed.push(*candidate);
    }
    placed.sort_by_key(|p| p.id);
    observation.joint_clear(&placed).then_some(placed)
}
