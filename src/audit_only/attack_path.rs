//! Read-only comparison on the exact MIDI axis. A matching position is never
//! promoted to a source identity. No score, renderer or warning is changed.
use super::material_conservation::{AttackRow, Documents, MaterialPopulation, SourceRow};
use super::notation_invariants::PitchedFragment;
use crate::source_event::CANONICAL_DIVISIONS;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::ops::Range;

#[path = "attack_hand_window.rs"]
mod hands;
#[path = "attack_sequence.rs"]
mod sequence;

type Binding = (usize, Range<usize>);
type Slot = (i64, u8);
type Histogram = BTreeMap<Slot, usize>;

pub(crate) struct Evidence<'a> {
    // Parallel to source rows and attack rows respectively, not sorted by pitch.
    pub(crate) expected: &'a [Option<Range<i64>>],
    pub(crate) positions: &'a [Option<i64>],
    pub(crate) master: Option<&'a [Binding]>,
    pub(crate) render: Option<&'a [Binding]>,
}

#[derive(Clone, Copy)]
struct Strike {
    at: i64,
    end: i64,
    pitch: u8,
}

impl Strike {
    fn slot(self) -> Slot {
        (self.at, self.pitch)
    }
}

fn reference(pop: &MaterialPopulation<'_>, evidence: &Evidence<'_>) -> Option<Vec<Strike>> {
    if pop.source_divisions <= 0
        || pop.sources.is_empty()
        || pop.sources.len() != evidence.expected.len()
        || pop.attacks.len() != evidence.positions.len()
        || pop.attacks.iter().any(|a| a.grace)
    {
        return None;
    }
    let mut notes = vec![None; pop.sources.len()];
    let exact = |raw: i64, tick: i64| {
        i128::from(raw) * i128::from(CANONICAL_DIVISIONS)
            == i128::from(tick) * i128::from(pop.source_divisions)
    };
    for (row, when) in pop.sources.iter().zip(evidence.expected) {
        let span = when.as_ref()?;
        let pitch = u8::try_from(row.pitch).ok()?;
        if pitch > 127
            || span.start < 0
            || span.end <= span.start
            || !exact(row.raw_onset, span.start)
            || !exact(row.raw_duration, span.end - span.start)
        {
            return None;
        }
        let dest = notes.get_mut(row.ordinal)?;
        if dest.is_some() {
            return None;
        }
        *dest = Some(Strike {
            at: span.start,
            end: span.end,
            pitch,
        });
    }
    notes.into_iter().collect()
}

fn ticks((n, d): (i128, i128)) -> Option<i64> {
    let tick = n.checked_mul(i128::from(CANONICAL_DIVISIONS))?;
    if d <= 0 || tick < 0 || tick % d != 0 {
        return None;
    }
    i64::try_from(tick / d).ok()
}

fn location(note: &PitchedFragment) -> Option<Slot> {
    let (p, q) = note.pitch;
    if q != 1 || !(0..=127).contains(&p) {
        return None;
    }
    Some((ticks(note.absolute)?, u8::try_from(p).ok()?))
}

fn deficit(expected: &Histogram, seen: &Histogram) -> usize {
    expected
        .iter()
        .map(|(key, n)| n.saturating_sub(seen.get(key).copied().unwrap_or(0)))
        .sum()
}

struct View<'a> {
    total: Histogram,
    visible: Histogram,
    active: usize,
    by_id: Option<BTreeMap<usize, sequence::Sequence<'a>>>,
}

impl<'a> View<'a> {
    fn read(
        notes: Option<&'a [PitchedFragment]>,
        spans: Option<&[Binding]>,
        active: &BTreeSet<usize>,
    ) -> Option<Self> {
        let notes = notes?;
        let mut total = Histogram::new();
        let mut visible = Histogram::new();
        for note in notes.iter().filter(|n| !n.continuation) {
            let slot = location(note)?;
            *total.entry(slot).or_default() += 1;
            if note.head_visible {
                *visible.entry(slot).or_default() += 1;
            }
        }
        Some(Self {
            total,
            visible,
            active: active.len(),
            by_id: spans.and_then(|rows| sequence::bind(notes, rows, active)),
        })
    }

    fn describe(view: Option<&Self>, name: &str, expected: &Histogram, out: &mut String) {
        if let Some(this) = view {
            let _ = writeln!(
                out,
                "AttackView {name} binding={} absent={} visible_deficit={} visible_surplus={} hidden_heads={}",
                match &this.by_id {
                    Some(heads)
                        if heads.len() == this.active
                            && heads.values().all(|g| g.first.is_some()) =>
                        "bound",
                    Some(_) => "missing_heads",
                    None => "unknown",
                },
                deficit(expected, &this.total),
                deficit(expected, &this.visible),
                deficit(&this.visible, expected),
                deficit(&this.total, &this.visible)
            );
        } else {
            let _ = writeln!(out, "AttackView {name} unavailable");
        }
    }

    fn inspect(&self, id: usize, slot: Slot, count: usize) -> (&'static str, bool) {
        if let Some(map) = self.by_id.as_ref() {
            return match map.get(&id).and_then(|g| g.first.as_ref()) {
                None => ("no_head", true),
                Some((actual, true)) if *actual == slot => ("visible", false),
                Some((actual, false)) if *actual == slot => ("hidden", true),
                Some((_, true)) => ("other_visible", true),
                Some((_, false)) => ("other_hidden", true),
            };
        }
        let visible = self.visible.get(&slot).copied().unwrap_or_default();
        let all = self.total.get(&slot).copied().unwrap_or_default();
        if visible >= count {
            ("slot_only", false)
        } else if count > 1 {
            ("ambiguous_deficit", true)
        } else if all > 0 {
            ("hidden_slot", true)
        } else {
            ("absent_slot", true)
        }
    }
}

fn removal_owner<'a>(input: &'a MaterialPopulation<'_>, id: usize) -> &'a str {
    let mut records = input
        .origins
        .iter()
        .filter(|r| r.existence_changes > 0 && r.sources.contains(&id));
    match (records.next(), records.next()) {
        (Some(r), None)
            if r.sources == [id] && r.existence_changes == 1 && r.other_changes == 0 =>
        {
            r.owner
        }
        _ => "unknown",
    }
}

// Count existence on the complete source population before any timing gate.
// A disabled row can still carry plausible times. An entry rest has no row.
fn absence<'a>(
    input: &'a MaterialPopulation<'_>,
    row: &'a SourceRow,
    attack: Option<&AttackRow<'_>>,
) -> Option<(&'static str, &'a str)> {
    match attack {
        None if !row.retained => Some((
            "selection",
            row.removal_reason.as_deref().unwrap_or("unknown"),
        )),
        None if row.restified_at_entry == Some(true) => Some(("entry_rest", "-")),
        None => Some(("unexplained_absence", "unknown")),
        Some(a) if !a.exists => Some(("disabled", removal_owner(input, row.ordinal))),
        Some(_) => None,
    }
}

fn inventory<'a>(
    out: &mut String,
    input: &'a MaterialPopulation<'_>,
) -> BTreeMap<usize, (&'static str, &'a str)> {
    let attacks = input
        .attacks
        .iter()
        .map(|a| (a.source, a))
        .collect::<BTreeMap<_, _>>();
    let mut inactive = BTreeMap::new();
    let mut counts = BTreeMap::new();
    for row in input.sources {
        let id = row.ordinal;
        if let Some((stage, cause)) = absence(input, row, attacks.get(&id).copied()) {
            inactive.insert(id, (stage, cause));
            *counts.entry(stage).or_insert(0_usize) += 1;
            let _ = writeln!(
                out,
                "AttackInactive source={id} stage={stage} cause={cause} raw_at={} raw_duration={} key={}",
                row.raw_onset, row.raw_duration, row.pitch
            );
        }
    }
    let count = |stage| counts.get(stage).copied().unwrap_or_default();
    let _ = writeln!(
        out,
        "AttackInventory sources={} active={} inactive={} selection={} entry_rest={} disabled={} unexplained={} raw_divisions={} release_authority=none",
        input.sources.len(),
        input.active,
        inactive.len(),
        count("selection"),
        count("entry_rest"),
        count("disabled"),
        count("unexplained_absence"),
        input.source_divisions
    );
    inactive
}

pub(crate) fn append(
    out: &mut String,
    input: &MaterialPopulation<'_>,
    docs: &Documents,
    evidence: &Evidence<'_>,
) {
    if !docs.valid_population {
        out.push_str("AttackPath unavailable reason=population_or_authority\n");
        return;
    }
    let inactive = inventory(out, input);
    let Some(notes) = reference(input, evidence) else {
        out.push_str("AttackPath unavailable reason=exact_regular_midi_or_identity\n");
        return;
    };
    let mut expected = Histogram::new();
    for note in &notes {
        *expected.entry(note.slot()).or_default() += 1;
    }
    let rows = input
        .attacks
        .iter()
        .zip(evidence.positions)
        .map(|(a, t)| (a.source, (a, *t)))
        .collect::<BTreeMap<_, _>>();
    let active = input
        .attacks
        .iter()
        .filter(|a| a.exists)
        .map(|a| a.source)
        .collect::<BTreeSet<_>>();
    let master = View::read(docs.master.as_deref(), evidence.master, &active);
    let render = View::read(docs.render.as_deref(), evidence.render, &active);
    let windows = hands::Windows::new(&notes);
    let counts = windows.count();
    let _ = writeln!(
        out,
        "AttackPath exact_midi={} ticks={} new_blocked={} occupied_blocked={} local_geometry_only=true release_authority=none",
        notes.len(),
        counts.ticks,
        counts.strikes,
        counts.occupied
    );
    View::describe(master.as_ref(), "master", &expected, out);
    View::describe(render.as_ref(), "render", &expected, out);
    for (name, view) in [("master", master.as_ref()), ("render", render.as_ref())] {
        sequence::append(
            out,
            name,
            view.and_then(|v| v.by_id.as_ref()),
            &notes,
            active.len(),
        );
    }
    let mut all_paths = hands::Outcomes::default();
    let mut case_paths = hands::Outcomes::default();
    let mut cases = 0_usize;
    let mut open = 0_usize;
    let mut blocked_without = 0;
    let mut shifted = 0;
    for row in input.sources {
        let id = row.ordinal;
        let note = notes[id];
        let inspect = |view: Option<&View>| {
            view.map_or(("unavailable", false), |v| {
                v.inspect(id, note.slot(), expected[&note.slot()])
            })
        };
        let (m, mismatch) = inspect(master.as_ref());
        let (r, different) = inspect(render.as_ref());
        let mut observed = None;
        let (stage, cause) = if let Some(&state) = inactive.get(&id) {
            state
        } else {
            let (a, pos) = rows[&id];
            observed = pos.map(|t| {
                (
                    t,
                    a.end.checked_sub(a.onset).and_then(|d| t.checked_add(d)),
                    a.pitch,
                )
            });
            let state = match observed {
                None => "unknown_position",
                Some((at, _, _)) if at != note.at => {
                    shifted += 1;
                    "shifted"
                }
                Some((_, _, p)) if p != row.pitch => "pitch",
                Some((_, e, _)) if e != Some(note.end) => "end",
                _ => "exact",
            };
            (state, "-")
        };
        let check = windows.compare(id);
        all_paths.record(&check, note.at);
        let case = stage != "exact" || mismatch || different;
        if case || (check.original == hands::Path::Open) != (check.without == hands::Path::Open) {
            windows.probes(out, id, &check);
        }
        if !case {
            continue;
        }
        cases += 1;
        case_paths.record(&check, note.at);
        if check.original == hands::Path::Open {
            open += 1;
        } else if check.without != hands::Path::Open {
            blocked_without += 1;
        }
        let _ = writeln!(
            out,
            "AttackCase source={id} at={} end={} key={} stage={stage} cause={cause} master={m} render={r} from={} through={} with={:?} without={:?} material={observed:?}",
            note.at, note.end, note.pitch, check.start, check.end, check.original, check.without
        );
        if let Some((a, b)) = check.witness {
            let _ = writeln!(
                out,
                "AttackSplit source={id} at={} A={a:?} B={b:?} local_example_only=true",
                note.at
            );
        }
    }
    all_paths.describe(out, "all");
    case_paths.describe(out, "cases");
    let losses = inactive.len();
    let _ = writeln!(
        out,
        "AttackTotals cases={cases} inactive={losses} shifted={shifted} open={open} blocked_without={blocked_without} blocked_only_with={}",
        cases - open - blocked_without
    );
}

#[cfg(test)]
#[path = "attack_path_tests.rs"]
mod tests;
