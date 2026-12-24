//! Counterfactual two-hand paths. The original source, including rejected attacks,
//! defines every boundary. No staff, score writer or candidate gets a vote here.
use super::Strike;
use crate::rules::{PIANO_HAND_MAX_KEYS as CAP, PIANO_HAND_MAX_SPAN as WIDTH};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

// Same exclusive movement bound as rules::hand_geometry_fits. This is a
// physical-window observation, never a classification of a HAN03 warning.
const EDGE: u32 = 19;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Path {
    Open,
    Strikes(i64),
    Occupied(i64),
    Change(i64),
    History(i64),
}

#[derive(Clone, Copy, Default)]
struct Keys(u128);

impl Keys {
    fn insert(&mut self, pitch: u8) {
        self.0 |= 1_u128 << pitch;
    }
    fn fits(self) -> bool {
        self.0 == 0
            || (self.0.count_ones() as usize <= CAP
                && 127 - self.0.leading_zeros() - self.0.trailing_zeros() <= WIDTH)
    }
    fn follows(self, before: Self) -> bool {
        self.0 == 0
            || before.0 == 0
            || self.0.leading_zeros().abs_diff(before.0.leading_zeros()) < EDGE
                && self.0.trailing_zeros().abs_diff(before.0.trailing_zeros()) < EDGE
    }
    fn pitches(mut self) -> Vec<u32> {
        let mut keys = Vec::new();
        while self.0 != 0 {
            keys.push(self.0.trailing_zeros());
            self.0 &= self.0 - 1;
        }
        keys
    }
    fn hands(self) -> Vec<Hands> {
        if self.0.count_ones() as usize > 2 * CAP {
            return Vec::new();
        }
        let mut result = Vec::new();
        let mut left = self.0;
        loop {
            let right = Keys(self.0 ^ left);
            if Keys(left).fits() && right.fits() {
                result.push(Hands(Keys(left), right));
            }
            if left == 0 {
                break;
            }
            left = (left - 1) & self.0;
        }
        result
    }
}

#[derive(Clone, Copy, Default)]
struct Hands(Keys, Keys);
impl Hands {
    fn follows(self, old: Self, held: Keys) -> bool {
        (self.0.0 ^ old.0.0) & held.0 == 0 && self.0.follows(old.0) && self.1.follows(old.1)
    }
}

#[derive(Default)]
struct Boundary {
    on: Vec<usize>,
    off: Vec<usize>,
}

#[derive(Default)]
struct Scan {
    occupied: BTreeSet<usize>,
}

impl Scan {
    fn step(&mut self, input: &[Strike], batch: &Boundary) -> (Keys, Keys) {
        // Release before attack. A fresh press of the same key can change
        // hands only if no other occurrence is still holding that key.
        for id in &batch.off {
            self.occupied.remove(id);
        }
        let mut held = Keys::default();
        for id in &self.occupied {
            held.insert(input[*id].pitch);
        }
        let mut new = Keys::default();
        for &id in &batch.on {
            self.occupied.insert(id);
            new.insert(input[id].pitch);
        }
        (held, new)
    }
}

fn sweep(
    input: &[Strike],
    ids: &[usize],
    start: i64,
    end: i64,
    omit: Option<usize>,
) -> BTreeMap<i64, Boundary> {
    let mut frames = BTreeMap::<i64, Boundary>::new();
    for &id in ids {
        let note = input[id];
        if Some(id) == omit || note.at > end || note.end <= start {
            continue;
        }
        frames.entry(note.at.max(start)).or_default().on.push(id);
        if note.end <= end {
            frames.entry(note.end).or_default().off.push(id);
        }
    }
    frames
}

#[derive(Default, Debug, PartialEq, Eq)]
pub(super) struct Counts {
    pub(super) ticks: usize,
    pub(super) strikes: usize,
    pub(super) occupied: usize,
}

// Shared interval index. Long-held notes preceding a window are included
// even if more recent notes have ended. The raw ordinal is never renumbered.
pub(super) struct Windows<'a> {
    input: &'a [Strike],
    ids: Vec<usize>,
    latest: Vec<i64>,
}
impl<'a> Windows<'a> {
    pub(super) fn new(input: &'a [Strike]) -> Self {
        let mut ids = (0..input.len()).collect::<Vec<_>>();
        ids.sort_unstable_by_key(|&id| (input[id].at, id));
        let mut last = 0;
        let latest = ids
            .iter()
            .map(|&id| {
                last = last.max(input[id].end);
                last
            })
            .collect();
        Self { input, ids, latest }
    }

    pub(super) fn compare(&self, id: usize) -> Comparison {
        let input = self.input;
        let focus = input[id];
        let before = self.ids.partition_point(|&i| input[i].at < focus.at);
        let after = self.ids.partition_point(|&i| input[i].at < focus.end);
        let start = before
            .checked_sub(1)
            .map_or(focus.at, |i| input[self.ids[i]].at);
        let end = self.ids.get(after).map_or(focus.end, |&i| input[i].at);
        self.within(id, start, end)
    }

    fn within(&self, id: usize, start: i64, end: i64) -> Comparison {
        let input = self.input;
        let focus = input[id];
        let left = self.latest.partition_point(|&latest| latest <= start);
        let right = self.ids.partition_point(|&i| input[i].at <= end);
        let ids = &self.ids[left..right];
        let (original, witness) = trace(input, ids, start, end, focus.at, None);
        Comparison {
            start,
            end,
            original,
            without: trace(input, ids, start, end, focus.at, Some(id)).0,
            witness: witness.map(|hands| (hands.0.pitches(), hands.1.pitches())),
        }
    }

    // A neighbouring boundary is the next distinct attack time. The
    // unmodified source fixes it for both runs, including simultaneous keys.
    fn context(&self, x: &Comparison) -> (i64, i64) {
        let before = self.ids.partition_point(|&i| self.input[i].at < x.start);
        let after = self.ids.partition_point(|&i| self.input[i].at <= x.end);
        let left = before
            .checked_sub(1)
            .map_or(x.start, |i| self.input[self.ids[i]].at);
        let right = self.ids.get(after).map_or(x.end, |&i| self.input[i].at);
        (left, right)
    }

    pub(super) fn count(&self) -> Counts {
        let input = self.input;
        let mut totals = Counts::default();
        let mut scan = Scan::default();
        for batch in sweep(input, &self.ids, 0, i64::MAX, None).into_values() {
            let (held, new) = scan.step(input, &batch);
            if new.0 == 0 {
                continue;
            }
            totals.ticks += 1;
            totals.strikes += usize::from(new.hands().is_empty());
            totals.occupied += usize::from(Keys(held.0 | new.0).hands().is_empty());
        }
        totals
    }
}

// Keep one witness at the focus tick for each reachable state. The future
// depends only on held keys and the two current key sets, never on this witness.
fn trace(
    input: &[Strike],
    ids: &[usize],
    start: i64,
    end: i64,
    at: i64,
    omit: Option<usize>,
) -> (Path, Option<Hands>) {
    let mut frames = sweep(input, ids, start, end, omit);
    // Keep the inspection boundaries even if the omitted attack stood alone.
    frames.entry(start).or_default();
    frames.entry(end).or_default();
    let mut scan = Scan::default();
    let mut previous = vec![Hands::default()];
    let mut reachable = vec![(Hands::default(), None)];
    for (tick, batch) in frames {
        let (held, new) = scan.step(input, &batch);
        let all = Keys(held.0 | new.0).hands();
        if all.is_empty() {
            // At the left boundary old notes are present with no hand history.
            // Only presses that actually begin here can prove a new chord.
            let mut fresh = Keys::default();
            for id in batch.on {
                if input[id].at == tick {
                    fresh.insert(input[id].pitch);
                }
            }
            return (
                if fresh.hands().is_empty() {
                    Path::Strikes(tick)
                } else {
                    Path::Occupied(tick)
                },
                None,
            );
        }
        let next: Vec<_> = all
            .iter()
            .copied()
            .filter_map(|choice| {
                let (_, saved) = reachable
                    .iter()
                    .find(|(old, _)| choice.follows(*old, held))?;
                Some((choice, if tick == at { Some(choice) } else { *saved }))
            })
            .collect();
        if next.is_empty() {
            return (
                if all
                    .iter()
                    .any(|&choice| previous.iter().any(|&old| choice.follows(old, held)))
                {
                    Path::History(tick)
                } else {
                    Path::Change(tick)
                },
                None,
            );
        }
        previous = all;
        reachable = next;
    }
    (Path::Open, reachable.first().and_then(|(_, w)| *w))
}

#[derive(Debug)]
pub(super) struct Comparison {
    pub(super) start: i64,
    pub(super) end: i64,
    pub(super) original: Path,
    pub(super) without: Path,
    pub(super) witness: Option<(Vec<u32>, Vec<u32>)>,
}

impl Path {
    fn before(self, at: i64) -> bool {
        match self {
            Self::Open => false,
            Self::Strikes(t) | Self::Occupied(t) | Self::Change(t) | Self::History(t) => t < at,
        }
    }
}

#[derive(Default)]
pub(super) struct Outcomes {
    both_open: usize,
    both_blocked: usize,
    only_with_open: usize,
    only_without_open: usize,
    stopped_before: usize,
}

impl Outcomes {
    pub(super) fn record(&mut self, x: &Comparison, at: i64) {
        match (x.original == Path::Open, x.without == Path::Open) {
            (true, true) => self.both_open += 1,
            (false, false) => self.both_blocked += 1,
            (true, false) => self.only_with_open += 1,
            (false, true) => self.only_without_open += 1,
        }
        self.stopped_before += usize::from(x.original.before(at));
    }

    pub(super) fn describe(&self, out: &mut String, population: &str) {
        let _ = writeln!(
            out,
            "AttackWindows scope={population} both_open={} both_blocked={} only_with_open={} only_without_open={} stopped_before_attack={} local_geometry_only=true release_authority=none",
            self.both_open,
            self.both_blocked,
            self.only_with_open,
            self.only_without_open,
            self.stopped_before
        );
    }
}

impl Comparison {
    fn describe(&self, out: &mut String, id: usize, kind: &str, at: i64) {
        let _ = writeln!(
            out,
            "AttackProbe source={id} window={kind} at={at} from={} through={} with={:?} without={:?} stopped_before_attack={}",
            self.start,
            self.end,
            self.original,
            self.without,
            self.original.before(at)
        );
    }
}

impl Windows<'_> {
    pub(super) fn probes(&self, out: &mut String, id: usize, x: &Comparison) {
        let at = self.input[id].at;
        let (left, right) = self.context(x);
        x.describe(out, id, "original", at);
        for (kind, start, end) in [
            ("restart", at, x.end),
            ("left", left, x.end),
            ("right", x.start, right),
            ("both", left, right),
        ] {
            if (start, end) == (x.start, x.end) {
                x.describe(out, id, kind, at);
            } else {
                self.within(id, start, end).describe(out, id, kind, at);
            }
        }
    }
}
