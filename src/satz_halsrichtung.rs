//! One stem direction for each complete beam group or single chord.
//! The rank of simultaneous heads decides, never a voice label. Conflicts
//! are counted and minimised exactly. There are no weights and no retries.
use super::*;
use std::cmp::Reverse;

/// (interlocked beams, displaced attacks, nested beams, inward held notes,
/// changed directions, downs), compared in this order
type Cost = [usize; 6];
type States = Map<Vec<(usize, bool)>, (Cost, Option<usize>)>;
type Table = [[usize; 2]; 2];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in super::super) struct Report {
    pub units: usize,
    pub before: [usize; 4],
    pub after: [usize; 4],
    pub changed: usize,
}

struct Unit {
    roots: Vec<Id>,
    up: Option<bool>,
}
struct Pair {
    a: usize,
    b: usize,
    /// Indexed by [a up][b up], in the order of the first four criteria.
    cost: [Table; 4],
}
const NONE: Table = [[0; 2]; 2];
const SAME: Table = [[1, 0], [0, 1]];

/// Neither chord may leave its row when the upper one points up, the lower
/// one points down, and at least one free row separates their heads.
/// Interlocking chords are displaced in every case and cast no vote.
fn table(upper: (i32, i32), lower: (i32, i32)) -> Option<Table> {
    (upper.0 >= lower.1 && upper != lower || upper.0 == lower.1 && upper.0 == upper.1)
        .then_some([[1, 1], [0, 1]])
}

/// The criterion two units touch by their beams. Two mutually interior beams
/// cannot share a side. A contained beam can, and so can a single stem
/// strictly between the ends of a beam, but either reads as part of the
/// foreign figure, so the free side is preferred.
fn beamed(a: &[Time], b: &[Time]) -> Option<usize> {
    let (a0, a1, b0, b1) = (*a.first()?, *a.last()?, *b.first()?, *b.last()?);
    if a.len() < 2 && b.len() < 2 || !before(a0, b1) || !before(b0, a1) {
        return None;
    }
    let inside = |v: &[Time], x, y| v.iter().any(|t| before(x, *t) && before(*t, y));
    Some(if inside(a, b0, b1) && inside(b, a0, a1) {
        0
    } else {
        2
    })
}

fn add(a: Cost, b: Cost) -> Cost {
    std::array::from_fn(|i| a[i] + b[i])
}

/// Exact elimination in order of first use. The state contains only those
/// units which still have a partner ahead.
fn minimum(old: &[Option<bool>], pairs: &[Pair]) -> Vec<bool> {
    let n = old.len();
    let mut last = (0..n).collect::<Vec<_>>();
    let mut due = vec![Vec::new(); n];
    for p in pairs {
        let (lo, hi) = (p.a.min(p.b), p.a.max(p.b));
        last[lo] = last[lo].max(hi);
        due[hi].push(p);
    }
    let mut trail: Vec<(Option<usize>, bool)> = Vec::new();
    let mut states: States = Map::from([(vec![], ([0; 6], None))]);
    for i in 0..n {
        let mut next: States = Map::new();
        for (open, (cost, from)) in &states {
            for up in [true, false] {
                let get = |k: usize| {
                    if k == i {
                        up
                    } else {
                        open.iter().find(|x| x.0 == k).is_some_and(|x| x.1)
                    }
                };
                let mut c = [0; 6];
                c[4] = usize::from(old[i].is_some_and(|v| v != up));
                c[5] = usize::from(!up);
                for p in &due[i] {
                    let (u, v) = (usize::from(get(p.a)), usize::from(get(p.b)));
                    for (sum, t) in c.iter_mut().zip(&p.cost) {
                        *sum += t[u][v];
                    }
                }
                let total = add(*cost, c);
                let mut key = open.clone();
                key.push((i, up));
                key.retain(|x| last[x.0] > i);
                if next.get(&key).is_none_or(|old| total < old.0) {
                    trail.push((*from, up));
                    next.insert(key, (total, Some(trail.len() - 1)));
                }
            }
        }
        states = next;
    }
    let mut result = vec![true; n];
    let mut at = states.values().min_by_key(|v| v.0).and_then(|v| v.1);
    for i in (0..n).rev() {
        if let Some(k) = at {
            result[i] = trail[k].1;
            at = trail[k].0;
        }
    }
    result
}

fn sum(pairs: &[Pair], up: impl Fn(usize) -> Option<bool>) -> [usize; 4] {
    let mut total = [0; 4];
    for p in pairs {
        if let (Some(a), Some(b)) = (up(p.a), up(p.b)) {
            for (sum, t) in total.iter_mut().zip(&p.cost) {
                *sum += t[usize::from(a)][usize::from(b)];
            }
        }
    }
    total
}

pub(in super::super) fn apply(p: &mut Plan) -> Result<Report> {
    let doc = document(&p.print_xml)?;
    let notes = doc
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .collect::<Vec<_>>();
    let stem = |e: &Event| -> Result<Option<roxmltree::Node<'_, '_>>> {
        Ok(e.print_note.and_then(|i| notes.get(i)).with_context(|| format!("Drucknote fehlt: Takt {} Stimme {} Ereignis {}", e.bar, e.voice, e.id))?
            .children()
            .find(|n| n.has_tag_name("stem")))
    };
    let mut chords = Map::<Id, Vec<&Event>>::new();
    for e in p
        .events
        .iter()
        .filter(|e| e.visible && e.grace.is_none() && matches!(e.kind, EventKind::Head { .. }))
    {
        chords.entry(e.chord.unwrap_or(e.id)).or_default().push(e);
    }
    let mut units = Vec::<Unit>::new();
    let mut seen = Set::new();
    let groups = p
        .links
        .iter()
        .filter(|l| l.kind == LinkKind::Beam(1))
        .map(|l| l.events.clone());
    for roots in groups.chain(chords.keys().map(|id| vec![*id])) {
        if roots
            .iter()
            .any(|id| !chords.contains_key(id) || seen.contains(id))
        {
            continue;
        }
        seen.extend(roots.iter().copied());
        let mut dirs = Set::new();
        for e in roots.iter().flat_map(|id| &chords[id]) {
            if let Some(n) = stem(e)? {
                dirs.insert(n.text().map(str::trim) == Some("up"));
            }
        }
        // No stem means a whole note. It cannot take part in the choice.
        if !dirs.is_empty() {
            units.push(Unit {
                roots,
                up: (dirs.len() == 1).then(|| dirs.contains(&true)),
            });
        }
    }
    let first = |u: &Unit| {
        let e = event(p, u.roots[0]);
        (
            e.bar,
            i128::from(e.at.num) * 1_000_000 / i128::from(e.at.den),
            e.staff,
            e.id,
        )
    };
    units.sort_by_key(first);
    let mut rows = Vec::new();
    for (i, u) in units.iter().enumerate() {
        for id in &u.roots {
            let c = &chords[id];
            let mut lo = (i32::MAX, i32::MAX);
            let mut hi = (i32::MIN, i32::MIN);
            for e in c {
                let EventKind::Head { midi, written } = &e.kind else {
                    bail!("Kopf")
                };
                let s = step(written).context("Stufe")?;
                lo = (lo.0.min(s), lo.1.min((*midi).into()));
                hi = (hi.0.max(s), hi.1.max((*midi).into()));
            }
            rows.push((i, event(p, *id), lo, hi));
        }
    }
    let mut pairs = Vec::new();
    for (k, a) in rows.iter().enumerate() {
        for b in &rows[..k] {
            if a.0 == b.0
                || a.1.bar != b.1.bar
                || a.1.staff != b.1.staff
                || !before(a.1.at, b.1.end)
                || !before(b.1.at, a.1.end)
            {
                continue;
            }
            let together = a.1.at == b.1.at;
            let span = |r: &(usize, &Event, (i32, i32), (i32, i32))| {
                if together {
                    (r.2.0, r.3.0)
                } else {
                    (r.2.1, r.3.1)
                }
            };
            let (x, y) = (span(a), span(b));
            // On a true unison the voice already pointing up remains above.
            let (u, v) = if (x, Reverse(a.0)) >= (y, Reverse(b.0)) {
                (a, b)
            } else {
                (b, a)
            };
            let (hi, lo) = (span(u), span(v));
            let t = if hi == lo {
                (hi.0 == hi.1).then_some(SAME)
            } else {
                table(hi, lo)
            };
            if let Some(t) = t {
                let attack = if together { t } else { NONE };
                pairs.push(Pair {
                    a: u.0,
                    b: v.0,
                    cost: [NONE, attack, NONE, t],
                });
            }
        }
    }
    for (i, a) in units.iter().enumerate() {
        for (j, b) in units[..i].iter().enumerate() {
            let (x, y) = (event(p, a.roots[0]), event(p, b.roots[0]));
            if (x.bar, x.staff) != (y.bar, y.staff) {
                continue;
            }
            let onsets = |u: &Unit| {
                u.roots
                    .iter()
                    .map(|id| event(p, *id).at)
                    .collect::<Vec<_>>()
            };
            let Some(k) = beamed(&onsets(a), &onsets(b)) else {
                continue;
            };
            let mut cost = [NONE; 4];
            cost[k] = SAME;
            pairs.push(Pair { a: i, b: j, cost });
        }
    }
    let old = units.iter().map(|u| u.up).collect::<Vec<_>>();
    let mut best = minimum(&old, &pairs);
    // A unit without any partner keeps its earlier direction.
    let linked = pairs.iter().flat_map(|p| [p.a, p.b]).collect::<Set<_>>();
    let mut edits = Vec::new();
    let mut changed = 0;
    for (i, u) in units.iter().enumerate() {
        if !linked.contains(&i) {
            if let Some(v) = u.up {
                best[i] = v;
            }
            if u.up.is_none() {
                continue;
            }
        }
        if u.up == Some(best[i]) {
            continue;
        }
        changed += 1;
        for e in u.roots.iter().flat_map(|id| &chords[id]) {
            if let Some(n) = stem(e)? {
                edits.push((
                    n.range(),
                    format!("<stem>{}</stem>", if best[i] { "up" } else { "down" }),
                ));
            }
        }
    }
    let report = Report {
        units: units.len(),
        before: sum(&pairs, |i| old[i]),
        after: sum(&pairs, |i| Some(best[i])),
        changed,
    };
    edits.sort_by_key(|(r, _)| r.start);
    let mut xml = String::with_capacity(p.print_xml.len());
    let mut pos = 0;
    for (r, value) in edits {
        ensure!(pos <= r.start, "Halsüberlappung");
        xml.push_str(&p.print_xml[pos..r.start]);
        xml.push_str(&value);
        pos = r.end;
    }
    xml.push_str(&p.print_xml[pos..]);
    p.print_xml = xml;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cost(old: &[Option<bool>], pairs: &[Pair], up: &[bool]) -> Cost {
        let c = sum(pairs, |i| Some(up[i]));
        let turned = old
            .iter()
            .zip(up)
            .filter(|(a, b)| a.is_some_and(|v| v != **b))
            .count();
        [
            c[0],
            c[1],
            c[2],
            c[3],
            turned,
            up.iter().filter(|v| !**v).count(),
        ]
    }
    #[test]
    fn elimination_equals_complete_enumeration() {
        let mut seed = 7u32;
        let mut roll = |n: u32| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) % n
        };
        for _ in 0..300 {
            let n = 2 + roll(7) as usize;
            let old = (0..n)
                .map(|_| [None, Some(true), Some(false)][roll(3) as usize])
                .collect::<Vec<_>>();
            let mut pairs = Vec::new();
            for a in 0..n {
                for b in 0..a {
                    if roll(2) == 0 {
                        let mut cost = [NONE; 4];
                        cost[roll(4) as usize] = [SAME, [[1, 1], [0, 1]]][roll(2) as usize];
                        pairs.push(Pair { a, b, cost });
                    }
                }
            }
            let best = (0..1u32 << n)
                .map(|m| {
                    cost(
                        &old,
                        &pairs,
                        &(0..n).map(|i| m >> i & 1 == 1).collect::<Vec<_>>(),
                    )
                })
                .min()
                .unwrap();
            assert_eq!(cost(&old, &pairs, &minimum(&old, &pairs)), best);
        }
    }
    #[test]
    fn single_stem_strictly_below_a_foreign_beam_counts() {
        let t = |v: &[i64]| {
            v.iter()
                .map(|n| Time::new(*n, 4).unwrap())
                .collect::<Vec<_>>()
        };
        let beam = t(&[0, 1, 3]);
        for (n, expected) in [(0, None), (1, Some(2)), (2, Some(2)), (3, None), (4, None)] {
            assert_eq!(beamed(&beam, &t(&[n])), expected);
            assert_eq!(beamed(&t(&[n]), &beam), expected);
        }
        assert_eq!(beamed(&t(&[1]), &t(&[1])), None);
        assert_eq!(beamed(&beam, &t(&[1, 2])), Some(2));
        assert_eq!(beamed(&beam, &t(&[2, 4])), Some(0));
        assert_eq!(beamed(&t(&[0, 2, 3]), &t(&[1, 4])), Some(0));
    }
    #[test]
    fn only_separated_or_equal_single_heads_vote() {
        assert_eq!(table((5, 7), (1, 4)), Some([[1, 1], [0, 1]]));
        assert_eq!(table((3, 7), (5, 5)), None);
        assert_eq!(
            minimum(
                &[Some(false), Some(true)],
                &[Pair {
                    a: 0,
                    b: 1,
                    cost: [NONE, [[1, 1], [0, 1]], NONE, NONE],
                }]
            ),
            [true, false]
        );
    }
}
