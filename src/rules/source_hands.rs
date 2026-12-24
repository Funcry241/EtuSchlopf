//! Only a sealed exact plan may establish an input-imposed hand demand.
//! Selection sees the unmodified candidate diagnostics. The release
//! validator requires full agreement with the committed, verified Master.
use super::sounding::{self, Attack, Cost, Frame, Hands};
use super::{
    BTreeSet, CheckReport, Issue, PIANO_HAND_MAX_KEYS, PIANO_HAND_MAX_SPAN, Part, Score, Severity,
    ValidatorIssueKind, hand_geometry_fits, issue, note_events,
};
use crate::midi_seed::VoicePlanV;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Key {
    id: usize,
    pitch: i32,
    start: i64,
    end: i64,
}
impl Key {
    fn active(self, t: i64) -> bool {
        self.start <= t && t < self.end
    }
}
struct Evidence {
    // The full source attack, including every tied continuation.
    keys: Vec<Key>,
    states: Vec<Hands>,
    frames: Vec<Frame>,
    bars: Vec<i64>,
}
impl Evidence {
    fn bind(plan: &VoicePlanV, part: &Part) -> Option<Self> {
        let places = plan.read(plan.fingerprint()).ok()?;
        let mut keys = Vec::new();
        let mut parts = BTreeSet::new();
        let mut attacks = Vec::new();
        for (&id, p) in places {
            if p.relaxed {
                return None;
            }
            attacks.push(Attack {
                id,
                pitch: p.pitch,
                start: p.start,
                end: p.end,
                staff: p.staff,
            });
            keys.push(Key {
                id,
                pitch: p.pitch,
                start: p.start,
                end: p.end,
            });
            for r in &p.parts {
                if !parts.insert((
                    r.start,
                    r.end,
                    p.pitch,
                    p.staff,
                    p.voice,
                    r.start != p.start,
                )) {
                    return None;
                }
            }
        }
        let mut bars = Vec::new();
        let mut pos = 0_i64;
        let mut numbers = BTreeSet::new();
        for bar in &part.measures {
            if bar.divisions != plan.divisions()
                || !numbers.insert(&bar.number)
                || bar.expected.denominator <= 0
                || bar.expected.numerator % bar.expected.denominator != 0
            {
                return None;
            }
            bars.push(pos);
            for e in note_events(bar) {
                let a = pos.checked_add(e.start)?;
                let b = a.checked_add(e.duration)?;
                if !e.visible
                    || !parts.remove(&(
                        a,
                        b,
                        e.pitch.as_ref()?.midi,
                        e.staff.parse().ok()?,
                        e.voice.parse().ok()?,
                        e.tie_stop,
                    ))
                {
                    return None;
                }
            }
            pos = pos.checked_add(bar.expected.numerator / bar.expected.denominator)?;
        }
        if !parts.is_empty() || bars.is_empty() {
            return None;
        }
        let frames = sounding::frames(&attacks)?;
        let states = sounding::written(&frames)?;
        Some(Self {
            keys,
            bars,
            states,
            frames,
        })
    }
}

// Exhaust every ownership of the entering keys. A release happens first.
// There is no cut-by-pitch assumption in the proof, and a key staying
// down keeps its owner. No path is a claim about a particular pianist.
fn possible(keys: &[Key], a: i64, b: i64, limit_jump: bool) -> bool {
    let mut times = BTreeSet::from([a, b]);
    for k in keys {
        for t in [k.start, k.end] {
            if a < t && t < b {
                times.insert(t);
            }
        }
    }
    let mut states = BTreeSet::from([[vec![], vec![]]]);
    for now in times {
        let entering = keys
            .iter()
            .filter(|k| k.active(now) && (now == a || k.start == now))
            .map(|k| k.pitch)
            .collect::<Vec<_>>();
        let mut next = BTreeSet::new();
        if keys.iter().filter(|k| k.active(now)).count() > 2 * PIANO_HAND_MAX_KEYS {
            return false;
        }
        for old in states {
            let retained = old.clone().map(|mut hand| {
                hand.retain(|p| {
                    keys.iter()
                        .any(|k| k.pitch == *p && k.start < now && k.active(now))
                });
                hand
            });
            for mask in 0..(1usize << entering.len()) {
                let mut hands = retained.clone();
                for (i, &p) in entering.iter().enumerate() {
                    hands[(mask >> i) & 1].push(p);
                }
                for hand in &mut hands {
                    hand.sort_unstable();
                }
                if (0..2)
                    .all(|h| hand_geometry_fits(if limit_jump { &old[h] } else { &[] }, &hands[h]))
                {
                    next.insert(hands);
                }
            }
        }
        if next.is_empty() {
            return false;
        }
        states = next;
    }
    true
}

#[derive(Clone, Copy)]
enum Demand {
    Span(i32, i32),
    #[cfg(test)]
    Jump(i32, i32),
    Count(usize),
}
fn witness(all: &[Key], a: i64, b: i64, demand: Demand) -> Option<Vec<Key>> {
    let mut keys = all
        .iter()
        .copied()
        .filter(|k| k.start <= b && k.end > a)
        .collect::<Vec<_>>();
    keys.sort_by_key(|k| (k.pitch, k.start, k.id));
    if a > b
        || keys
            .windows(2)
            .any(|p| p[0].pitch == p[1].pitch && p[1].start < p[0].end)
    {
        return None; // indistinguishable parallel physical keys
    }
    match demand {
        Demand::Span(lo, hi) => {
            if a != b || lo >= hi || hi.abs_diff(lo) <= PIANO_HAND_MAX_SPAN {
                return None;
            }
            let x = *keys.iter().find(|k| k.pitch == lo)?;
            let y = *keys.iter().find(|k| k.pitch == hi)?;
            // Two keys alone always fit. Three pairwise separated keys
            // are a cardinality minimum. Both claimed extremes are required.
            let z = *keys.iter().find(|k| {
                k.pitch.abs_diff(lo) > PIANO_HAND_MAX_SPAN
                    && k.pitch.abs_diff(hi) > PIANO_HAND_MAX_SPAN
            })?;
            let core = vec![x, y, z];
            (!possible(&core, a, b, false)).then_some(core)
        }
        Demand::Count(n) => {
            // Span alone never proves a finger-count demand.
            if a != b || n <= PIANO_HAND_MAX_KEYS || keys.len() < 2 * n - 1 {
                return None;
            }
            Some(keys.into_iter().take(2 * n - 1).collect())
        }
        #[cfg(test)]
        Demand::Jump(lo, hi) => {
            // A static conflict or a conflict independent of jump limits
            // is not an explanation for a fast jump. Only small windows
            // support the bounded exhaustive minimum search. Otherwise warn.
            if a >= b
                || keys.len() > 2 * PIANO_HAND_MAX_KEYS + 2
                || !possible(&keys, a, b, false)
                || possible(&keys, a, b, true)
            {
                return None;
            }
            let x = keys.iter().position(|k| k.pitch == lo && k.start == a)?;
            let y = keys.iter().position(|k| k.pitch == hi && k.start == b)?;
            let both = (1usize << x) | (1usize << y);
            for size in 3..=keys.len() {
                let mut found = false;
                for mask in 0..(1usize << keys.len()) {
                    if mask.count_ones() as usize != size {
                        continue;
                    }
                    let subset = keys
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| mask >> i & 1 == 1)
                        .map(|(_, k)| *k)
                        .collect::<Vec<_>>();
                    if !possible(&subset, a, b, true) && possible(&subset, a, b, false) {
                        if mask & both == both {
                            return Some(subset);
                        }
                        found = true;
                    }
                }
                if found {
                    return None;
                }
            }
            None
        }
    }
}

fn same(a: &Issue, b: &Issue) -> bool {
    a.severity == Severity::Warning
        && b.severity == a.severity
        && a.issue_type == b.issue_type
        && a.rule_id == b.rule_id
        && a.part_id == b.part_id
        && a.measure == b.measure
        && a.staff == b.staff
        && a.voice == b.voice
        && a.actual_divisions == b.actual_divisions
        && a.han03_jump_identity == b.han03_jump_identity
        && a.details == b.details
}

struct Finding {
    at: usize,
    hand: usize,
    kind: usize,
    bar: usize,
    row: Issue,
}

fn observed(part: &Part, e: &Evidence) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut prior = Hands::default();
    for (i, (frame, &pair)) in e.frames.iter().zip(&e.states).enumerate() {
        let bar = e.bars.partition_point(|&b| b <= frame.at).saturating_sub(1);
        let measure = &part.measures[bar];
        for hand in 0..2 {
            let staff = (hand + 1) as u8;
            let grip = pair[hand];
            let before = prior[hand];
            let current = grip.excess(before);
            for (kind, over) in current.into_iter().enumerate() {
                if over == 0 {
                    continue;
                }
                // A change in the other hand does not create a second
                // occurrence of a sustained grip. A reattack does.
                if (kind == 2 || before == grip)
                    && !frame
                        .live
                        .iter()
                        .any(|a| a.staff == staff && a.start == frame.at)
                {
                    continue;
                }
                let (rule, what, n) = match kind {
                    0 => (
                        ValidatorIssueKind::PianoHandSpanLarge,
                        "Spannweite",
                        i64::from(grip.width()),
                    ),
                    1 => (
                        ValidatorIssueKind::PianoTooManySimultaneousNotesOneStaff,
                        "Belegte Tasten",
                        grip.count as i64,
                    ),
                    _ => (
                        ValidatorIssueKind::HandTransition,
                        "Wechsel der Handgrenze",
                        i64::from(grip.jump(before)),
                    ),
                };
                let pitches = frame
                    .live
                    .iter()
                    .filter(|a| a.staff == staff)
                    .map(|a| a.pitch)
                    .collect::<BTreeSet<_>>();
                let details = format!(
                    "System {staff}, Zeitpunkt {}, {what} {n}, klingende Tasten {pitches:?}, vorher {} bis {}.",
                    frame.at, before.low, before.high
                );
                let row = issue(
                    false,
                    rule,
                    part,
                    measure,
                    Some(staff.to_string()),
                    None,
                    None,
                    Some(n),
                    None,
                    details,
                    format!(
                        "Takt {}. Handverteilung am Einsatz und bei gehaltenen Tasten prüfen.",
                        measure.number
                    ),
                );
                out.push(Finding {
                    at: i,
                    hand,
                    kind,
                    bar,
                    row,
                });
            }
        }
        prior = pair;
    }
    out
}
// Minimize in a free window, without forcing any staff, order or voice count.
// A neighbouring infeasible chord alone is never sufficient. We demand an
// exact lower bound matching *all* measured breaches and their excesses.
// Only spans and counts require proof. Use the shortest such window.
// Silence or a single held key separates two independent optimizations:
// the two hands can be interchanged on either side to agree on that key.
// No extension beyond either separator can repair a suboptimal interior.
// There is no tunable search radius.
fn minimum(frames: &[Frame], hands: &[Hands], at: usize) -> Option<(usize, usize, Cost)> {
    let left = at;
    let start = (0..=left)
        .rev()
        .find(|&j| frames[j].live.len() <= 1)
        .unwrap_or(0);
    let finish = (at..frames.len())
        .find(|&j| frames[j].live.len() <= 1)
        .unwrap_or(frames.len() - 1);
    for len in 1..=(finish + 1 - start) {
        for first in start.max((at + 1).saturating_sub(len))..=left.min(finish + 1 - len) {
            let last = first + len - 1;
            let mut paid = Cost::default();
            for &pair in &hands[first..=last] {
                paid = paid.add(pair);
            }
            if paid.breaches == 0 {
                continue;
            }
            if sounding::solve(&frames[first..=last], false)?.0 == paid {
                return Some((first, last, paid));
            }
        }
    }
    None
}

// A polished candidate comes from the generic MusicXML validator. Exchange
// only its complete, exactly reproduced fragment observations. Keep unrelated
// diagnostics including all range, clef, voice and consistency checks.
fn bind_fragment_report(part: &Part, report: &CheckReport) -> Option<BTreeSet<usize>> {
    let mut fragments = Vec::new();
    for bar in &part.measures {
        let notes = super::visible_note_events(bar).collect::<Vec<_>>();
        super::check_piano_chords(part, bar, &notes, false, &mut fragments);
        super::check_piano_jumps(part, bar, &notes, &mut fragments);
    }
    let indices = report
        .issues
        .iter()
        .enumerate()
        .filter(|(_, r)| {
            matches!(
                r.rule_id.as_str(),
                "HAN02" | "HAN03" | "HAN06" | "HAN09" | "HAN10"
            )
        })
        .map(|(i, _)| i)
        .collect::<BTreeSet<_>>();
    if indices.len() != fragments.len() {
        return None;
    }
    for &i in &indices {
        let j = fragments.iter().position(|f| same(&report.issues[i], f))?;
        fragments.swap_remove(j);
    }
    Some(indices)
}

fn describe(keys: impl Iterator<Item = Key>) -> String {
    keys.map(|k| format!("{}={}[{},{})", k.id, k.pitch, k.start, k.end))
        .collect::<Vec<_>>()
        .join(" ")
}
fn direct(e: &Evidence, f: &Finding) -> Option<Vec<Key>> {
    let at = e.frames[f.at].at;
    let now = e.states[f.at][f.hand];
    match f.kind {
        0 => witness(&e.keys, at, at, Demand::Span(now.low, now.high)),
        1 => witness(&e.keys, at, at, Demand::Count(now.count)),
        _ => None,
    }
}

pub(crate) fn assess(score: &Score, plan: &VoicePlanV, report: &mut CheckReport) {
    let [part] = score.parts.as_slice() else {
        return;
    };
    if report
        .issues
        .iter()
        .any(|i| i.severity == Severity::Blocker)
    {
        return;
    }
    let Some(e) = Evidence::bind(plan, part) else {
        return;
    };
    let Some(indices) = bind_fragment_report(part, report) else {
        return;
    };
    let found = observed(part, &e);
    let mut measured = Vec::new();
    let mut proved = 0;
    let mut motions = 0;
    for f in &found {
        let t = e.frames[f.at].at;
        let original = &f.row;
        if f.kind == 2 {
            let from = e.frames[f.at - 1].at;
            let ids = describe(
                e.keys
                    .iter()
                    .copied()
                    .filter(|k| k.active(from) || k.active(t)),
            );
            eprintln!(
                "HandFrameMotion: seal={:016x} measure={} staff={} from={from} at={t} sources={ids}",
                plan.fingerprint(),
                original.measure,
                f.hand + 1
            );
            let mut row = original.clone();
            row.details
                .push_str(&format!(" Bewegungsbeobachtung über {} Ticks. Das Notenende belegt kein Fingerlegato. Die Spielbarkeit bleibt offen. Quellen {ids}.", t - from));
            measured.push(row);
            motions += 1;
            continue;
        }
        let Some((first, last, cost)) = minimum(&e.frames, &e.states, f.at) else {
            eprintln!(
                "HandFrameOpen: seal={:016x} original={} measure={} staff={} at={t}",
                plan.fingerprint(),
                original.rule_id,
                original.measure,
                f.hand + 1
            );
            measured.push(original.clone());
            continue;
        };
        let a = e.frames[first].at;
        let b = e.frames[last].at;
        let ids = describe(e.keys.iter().copied().filter(|k| k.start <= b && k.end > a));
        let direct =
            direct(&e, f).map_or_else(|| "-".to_string(), |keys| describe(keys.into_iter()));
        let msg = format!(
            "Im Fenster {a} bis {b} sind mindestens {} Grenzverletzungen erforderlich. Die Verteilung erreicht dieses Minimum im Griffmodell. Modellgrenze, kein Nachweis der Unspielbarkeit. Die Spielbarkeit bleibt offen. {} Quellen {ids}.",
            cost.breaches, original.details
        );
        let hint = issue(
            false,
            ValidatorIssueKind::SourceHandDemand,
            part,
            &part.measures[f.bar],
            original.staff.clone(),
            None,
            None,
            None,
            None,
            msg,
            format!(
                "Takt {}. Schwierigkeit im Zweihandmodell. Alle Anschläge und Dauern erhalten.",
                original.measure
            ),
        );
        eprintln!(
            "HandFrameProof: seal={:016x} original={} measure={} staff={} at={t} from={a} to={b} cuts={} minimum={} fingers={} excess={} direct={direct} sources={ids}",
            plan.fingerprint(),
            original.rule_id,
            original.measure,
            f.hand + 1,
            last - first + 1,
            cost.breaches,
            cost.fingers,
            cost.distance
        );
        proved += 1;
        measured.push(hint);
    }
    for &i in &indices {
        eprintln!(
            "HandFrameFragment: seal={:016x} original={} measure={} staff={} details={}",
            plan.fingerprint(),
            report.issues[i].rule_id,
            report.issues[i].measure,
            report.issues[i].staff.as_deref().unwrap_or("-"),
            report.issues[i].details
        );
    }
    let mut n = 0;
    report.issues.retain(|_| {
        let keep = !indices.contains(&n);
        n += 1;
        keep
    });
    report.issues.extend(measured);
    eprintln!(
        "HandFrameAudit: seal={:016x} fragments={} attacks={} cuts={} measured={} proved={proved} open={} motions={motions}",
        plan.fingerprint(),
        indices.len(),
        e.keys.len(),
        e.frames.len(),
        found.len() - motions,
        found.len() - proved - motions
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key(id: usize, pitch: i32, start: i64, end: i64) -> Key {
        Key {
            id,
            pitch,
            start,
            end,
        }
    }
    #[test]
    fn a_tenth_needs_a_simultaneous_third_key_to_force_the_conflict() {
        for (start, t) in [(0, 0), (360, -5), (768, 7)] {
            let lo = 55 + t;
            let hi = lo + 16;
            let grip = Demand::Span(lo, hi);
            let mut keys = vec![
                key(12, lo, start, start + 96),
                key(13, hi, start, start + 96),
            ];
            assert!(witness(&keys, start, start, grip).is_none());
            keys.push(key(42, lo - 22, start - 12, start + 24));
            let core = witness(&keys, start, start, grip).unwrap();
            assert_eq!(core.len(), 3);
            assert!(!possible(&core, start, start, false));
            for i in 0..3 {
                let mut smaller = core.clone();
                smaller.remove(i);
                assert!(possible(&smaller, start, start, false));
            }
            keys.reverse();
            assert_eq!(witness(&keys, start, start, grip).unwrap(), core);
            assert!(witness(&keys, start + 24, start + 24, grip).is_none());
        }
    }
    #[test]
    fn unrelated_or_ambiguous_conflict_does_not_license_a_hint() {
        let mut keys = vec![
            key(0, 31, 0, 96),
            key(1, 50, 0, 96),
            key(2, 70, 0, 96),
            key(3, 43, 0, 96),
            key(4, 58, 0, 96),
        ];
        assert!(witness(&keys, 0, 0, Demand::Span(43, 58)).is_none());
        assert!(witness(&keys, 0, 0, Demand::Count(6)).is_none());
        keys.push(key(5, 70, 0, 24));
        assert!(witness(&keys, 0, 0, Demand::Span(50, 70)).is_none());
        assert!(witness(&keys, 0, 24, Demand::Jump(30, 70)).is_none());
    }
    #[test]
    fn jump_proof_requires_an_occupied_other_hand_and_both_endpoints() {
        for (a, t) in [(0, 0), (192, 5)] {
            let b = a + 48;
            let mut keys = vec![key(4, 54 + t, a, b), key(3, 78 + t, b, b + 24)];
            let transition = Demand::Jump(54 + t, 78 + t);
            assert!(witness(&keys, a, b, transition).is_none());
            keys.push(key(6, 30 + t, a, b + 24));
            assert_eq!(witness(&keys, a, b, transition).unwrap().len(), 3);
            keys[0].end = b - 1;
            assert!(witness(&keys, a, b, transition).is_none());
            keys[0].end = b;
            keys.push(key(7, 93 + t, a, b));
            assert!(witness(&keys, a, b, transition).is_none());
        }
    }
    #[test]
    fn six_notes_on_one_staff_are_not_six_required_fingers() {
        let notes = (0..11)
            .map(|id| key(id, 50 + id as i32, 0, 48))
            .collect::<Vec<_>>();
        assert!(witness(&notes[..6], 0, 0, Demand::Count(6)).is_none());
        assert!(witness(&notes[..10], 0, 0, Demand::Count(6)).is_none());
        assert_eq!(witness(&notes, 0, 0, Demand::Count(6)).unwrap().len(), 11);
    }
}

#[cfg(test)]
mod sounding_tests {
    use super::*;
    use crate::model::{ExpectedDuration, Measure};
    fn build(
        rows: &[(i64, i64, i32, u8)],
        shift: i64,
        transpose: i32,
        mirror: bool,
    ) -> Vec<Attack> {
        rows.iter()
            .enumerate()
            .map(|(id, &(a, b, pitch, staff))| Attack {
                id,
                start: a + shift,
                end: b + shift,
                pitch: if mirror {
                    120 - pitch + transpose
                } else {
                    pitch + transpose
                },
                staff: if mirror { 3 - staff } else { staff },
            })
            .collect()
    }
    fn variants(rows: &[(i64, i64, i32, u8)], f: impl Fn(&[Attack])) {
        for offset in [0, 384] {
            for key in [-5, 0, 7] {
                for flip in [false, true] {
                    let mut keys = build(rows, offset, key, flip);
                    f(&keys);
                    keys.reverse();
                    f(&keys);
                }
            }
        }
    }
    fn check_rows(keys: &[Attack]) -> Vec<(usize, usize, bool)> {
        let frames = sounding::frames(keys).unwrap();
        let states = sounding::written(&frames).unwrap();
        let bars = vec![0, 384, 768, 1152];
        let measures = bars
            .iter()
            .enumerate()
            .map(|(i, _)| Measure {
                number: (i + 1).to_string(),
                divisions: 96,
                beats: 4,
                beat_type: 4,
                expected: ExpectedDuration::new(96, 4, 4),
                cursor_min: 0,
                cursor_max: 384,
                events: vec![],
                covered_cross_staff_chord_members: vec![],
            })
            .collect();
        let part = Part {
            id: "P".into(),
            name: "Piano".into(),
            measures,
        };
        let e = Evidence {
            keys: vec![],
            bars,
            states,
            frames,
        };
        observed(&part, &e)
            .into_iter()
            .map(|f| {
                (
                    f.at,
                    f.kind,
                    if f.kind == 2 {
                        assert_eq!(f.row.severity, Severity::Hint);
                        assert_eq!(f.row.rule_id, "HAN10");
                        false
                    } else {
                        minimum(&e.frames, &e.states, f.at).is_some()
                    },
                )
            })
            .collect()
    }
    #[test]
    fn held_with_new_attack_needs_a_real_grip_check_at_its_onset() {
        variants(&[(0, 96, 40, 2), (24, 48, 55, 2)], |a| {
            assert_eq!(check_rows(a), [(1, 0, false)])
        });
        variants(&[(0, 48, 40, 2), (24, 48, 55, 2), (24, 48, 78, 1)], |a| {
            assert_eq!(check_rows(a), [(1, 0, true)])
        });
        variants(&[(0, 24, 40, 2), (24, 48, 55, 2), (24, 48, 78, 1)], |a| {
            assert!(check_rows(a).is_empty())
        });
    }
    #[test]
    fn a_bad_staff_in_a_playable_chord_stays_a_warning() {
        variants(&[(0, 24, 61, 1), (0, 24, 65, 1), (0, 24, 77, 1)], |a| {
            assert_eq!(check_rows(a), [(0, 0, false)])
        });
        variants(&[(0, 24, 61, 2), (0, 24, 65, 1), (0, 24, 77, 1)], |a| {
            assert!(check_rows(a).is_empty())
        });
    }
    #[test]
    fn equally_many_breaches_with_a_smaller_excess_prevent_a_certificate() {
        variants(&[(0, 24, 36, 1), (0, 24, 51, 2), (0, 24, 80, 2)], |a| {
            assert_eq!(check_rows(a), [(0, 0, false)])
        });
        variants(&[(0, 24, 36, 1), (0, 24, 51, 1), (0, 24, 80, 2)], |a| {
            assert_eq!(check_rows(a), [(0, 0, true)])
        });
    }
    #[test]
    fn unrelated_conflict_does_not_excuse_either_of_two_bad_hands() {
        variants(
            &[
                (0, 24, 40, 1),
                (0, 24, 61, 1),
                (0, 24, 50, 2),
                (0, 24, 80, 2),
            ],
            |a| {
                let rows = check_rows(a);
                assert_eq!(rows.len(), 2);
                assert!(rows.iter().all(|r| !r.2));
            },
        );
    }
    #[test]
    fn holding_across_barlines_and_changes_in_the_other_hand_gives_one_finding() {
        variants(
            &[
                (0, 768, 41, 2),
                (0, 768, 57, 2),
                (0, 384, 80, 1),
                (384, 768, 82, 1),
            ],
            |a| assert_eq!(check_rows(a), [(0, 0, true)]),
        );
    }
    #[test]
    fn occupied_other_hand_still_does_not_prove_finger_legato() {
        for next in [82, 83, 84] {
            variants(&[(0, 48, 40, 2), (0, 24, 64, 1), (24, 48, next, 1)], |a| {
                let rows = check_rows(a);
                if next < 83 {
                    assert!(rows.is_empty());
                } else {
                    assert_eq!(rows, [(1, 2, false)]);
                }
                let events = sounding::frames(a).unwrap();
                for print in [true, false] {
                    assert_eq!(sounding::solve(&events, print).unwrap().0.breaches, 0);
                }
            });
        }
        variants(&[(0, 24, 64, 1), (24, 48, 84, 1)], |a| {
            assert_eq!(check_rows(a), [(1, 2, false)])
        });
        variants(&[(0, 24, 64, 1), (25, 48, 84, 1)], |a| {
            assert!(check_rows(a).is_empty())
        });
    }
    #[test]
    fn one_tick_of_real_overlap_keeps_the_span_test() {
        variants(&[(0, 48, 33, 2), (0, 25, 60, 1), (24, 48, 79, 1)], |a| {
            assert_eq!(check_rows(a), [(1, 0, true), (1, 2, false)]);
        });
        variants(&[(0, 25, 60, 1), (24, 48, 79, 1)], |a| {
            assert_eq!(check_rows(a), [(1, 0, false), (1, 2, false)]);
        });
    }
    #[test]
    fn line_leap_with_held_inner_note_is_not_a_hand_jump() {
        variants(&[(0, 48, 53, 1), (24, 72, 41, 1), (48, 72, 34, 1)], |a| {
            assert!(check_rows(a).is_empty())
        });
    }
    #[test]
    fn overloaded_input_and_ambiguous_unisons_never_prove_ownership() {
        let keys = build(&[(0, 48, 60, 1), (24, 96, 60, 2)], 0, 0, false);
        assert!(sounding::written(&sounding::frames(&keys).unwrap()).is_none());
        let keys = (0..11)
            .map(|id| Attack {
                id,
                pitch: 40 + id as i32,
                start: 0,
                end: 48,
                staff: 1,
            })
            .collect::<Vec<_>>();
        assert!(sounding::frames(&keys).is_none());
    }
    #[test]
    fn no_global_switch_for_two_independent_passages() {
        variants(
            &[
                (0, 48, 40, 2),
                (0, 48, 56, 2),
                (0, 48, 80, 1),
                (96, 144, 61, 1),
                (96, 144, 77, 1),
            ],
            |a| {
                assert_eq!(check_rows(a), [(0, 0, true), (2, 0, false)]);
            },
        );
    }
    #[test]
    fn fixed_conflict_on_the_left_does_not_force_the_next_key_into_a_bad_grip() {
        variants(
            &[
                (0, 24, 44, 2),
                (0, 48, 61, 1),
                (0, 48, 77, 1),
                (24, 48, 79, 1),
            ],
            |a| {
                let cuts = sounding::frames(a).unwrap();
                let (score, route) = sounding::solve(&cuts, true).unwrap();
                assert_eq!(score.breaches, 1);
                let held = cuts[1].hands(route[1]);
                assert!(held.iter().all(|h| h.width() <= 12));
                assert_eq!(held.iter().map(|h| h.count).sum::<usize>(), 3);
            },
        );
    }
}
