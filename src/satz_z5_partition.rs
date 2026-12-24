//! Finite line/page search. The caller supplies only admissible contiguous rows.
//! Paths under the same prefix can share every future row. Keep the Pareto
//! frontier of occupied height and optical cost on the current page.

#[derive(Clone, Copy, Debug)]
pub struct Row<T = f64> {
    pub end: usize,
    pub height: T,
    pub cost: f64,
    pub page_before: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cut {
    pub end: usize,
    pub page: usize,
}
struct Trace {
    cut: Cut,
    prev: Option<usize>,
}
struct State<T> {
    page: usize,
    used: T,
    cost: f64,
    trace: Option<usize>,
}
impl<T: PartialOrd> State<T> {
    fn dominates(&self, b: &Self) -> bool {
        self.page <= b.page && self.used <= b.used && self.cost <= b.cost
    }
}
/// Page count first, then optical cost. Equal candidates keep the first
/// traversal in increasing end order. Greedy page breaks are optimal
/// for each fixed row sequence. No blank pages.
pub fn choose(rows: &[Vec<Row>], height: f64, gap: f64) -> Result<Vec<Cut>, String> {
    choose_numbered(rows, height, gap, &[])
}
/// Numbered sheets can have different capacities. Keep both page choices
/// and compare dominance only on the same page in this case.
pub(super) trait Amount:
    Copy + Default + PartialOrd + std::ops::Add<Output = Self> + std::ops::Sub<Output = Self>
{
    fn valid(self) -> bool;
}
impl Amount for f64 {
    fn valid(self) -> bool {
        self.is_finite() && self >= 0.
    }
}
impl Amount for u64 {
    fn valid(self) -> bool {
        self <= u64::MAX / 3
    }
}
pub fn choose_numbered<T: Amount>(
    rows: &[Vec<Row<T>>],
    height: T,
    gap: T,
    heads: &[T],
) -> Result<Vec<Cut>, String> {
    let n = rows.len();
    let numbered = !heads.is_empty();
    if numbered
        && (heads.len() != n || heads[0] != T::default() || heads.iter().any(|d| !d.valid()))
    {
        return Err("invalid header sequence".into());
    }
    if n == 0 || !height.valid() || height <= T::default() || !gap.valid() {
        return Err("invalid sheet or empty score".into());
    }
    let mut frontier: Vec<Vec<State<T>>> = (0..=n).map(|_| Vec::new()).collect();
    frontier[0].push(State {
        page: 0,
        used: T::default(),
        cost: 0.,
        trace: None,
    });
    // An indexed trace avoids recursive destruction on long scores.
    let mut traces = Vec::new();
    let mut last = 0;
    for (i, options) in rows.iter().enumerate() {
        let prev = std::mem::take(&mut frontier[i]);
        for r in options {
            if r.end <= i
                || r.end > n
                || !r.height.valid()
                || r.height <= T::default()
                || !r.cost.is_finite()
                || r.cost < 0.
            {
                return Err(format!("invalid row {i}..{}", r.end));
            }
            if r.height > height {
                continue;
            }
            for p in &prev {
                let next = if i == 0 {
                    r.height
                } else {
                    p.used + gap + r.height
                };
                let forced = i > 0 && r.page_before;
                let fits = |page: usize, amount: T| {
                    let head = heads.get(page).copied().unwrap_or_default();
                    head <= height && amount <= height - head
                };
                let overflow = !fits(p.page, next);
                let first = usize::from(forced || overflow);
                let last_delta = if numbered && i > 0 { 1 } else { first };
                for delta in first..=last_delta {
                    if delta == 1 && i == 0 {
                        continue;
                    }
                    let new_page = delta == 1;
                    if new_page && !fits(p.page + 1, r.height) {
                        continue;
                    }

                    let mut s = State {
                        page: p.page + usize::from(new_page),
                        used: if i == 0 || new_page { r.height } else { next },
                        cost: p.cost + r.cost,
                        trace: None,
                    };
                    if !s.cost.is_finite() {
                        return Err(format!("cost overflow at {i}"));
                    }
                    let f = &mut frontier[r.end];
                    if f.iter()
                        .any(|a| (!numbered || a.page == s.page) && a.dominates(&s))
                    {
                        continue;
                    }
                    f.retain(|a| (numbered && s.page != a.page) || !s.dominates(a));
                    s.trace = Some(traces.len());
                    traces.push(Trace {
                        cut: Cut {
                            end: r.end,
                            page: s.page,
                        },
                        prev: p.trace,
                    });
                    f.push(s);
                    last = last.max(r.end);
                }
            }
        }
    }
    let best = frontier[n]
        .iter()
        .min_by(|a, b| a.page.cmp(&b.page).then(a.cost.total_cmp(&b.cost)))
        .ok_or_else(|| format!("no complete partition, longest reachable prefix {last}/{n}"))?;
    let mut result = Vec::new();
    let mut trace = best.trace;
    while let Some(i) = trace {
        let t = &traces[i];
        result.push(t.cut);
        trace = t.prev
    }
    result.reverse();
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    // Independent enumeration: each internal boundary is either absent,
    // a line break or a page break. No dominance pruning or greedy packing.
    fn oracle(rows: &[Vec<Row>]) -> Option<(usize, u32)> {
        let n = rows.len();
        let mut best = None;
        for mut code in 0..3_usize.pow(n as u32 - 1) {
            let (mut a, mut y, mut page, mut cost) = (0, 0., 0, 0u32);
            for end in 1..=n {
                let b = if end == n { 1 } else { code % 3 };
                code /= 3;
                if b == 0 {
                    continue;
                }
                let Some(r) = rows[a].iter().find(|r| r.end == end) else {
                    break;
                };
                if y > 0. && r.page_before {
                    break;
                }
                y += if y == 0. { r.height } else { r.height + 1. };
                if y > 14. {
                    break;
                }
                cost += r.cost as u32;
                a = end;
                if b == 2 {
                    y = 0.;
                    page += 1
                }
            }
            if a == n {
                let score = (page, cost);
                best = Some(best.map_or(score, |v| score.min(v)))
            }
        }
        best
    }
    #[test]
    fn long_chain_without_recursive_stack() {
        let rows: Vec<_> = (1..=20000)
            .map(|end| {
                vec![Row {
                    end,
                    height: 1.,
                    cost: 0.,
                    page_before: false,
                }]
            })
            .collect();
        let v = choose(&rows, 20., 0.).unwrap();
        assert_eq!(v.len(), 20000);
        assert_eq!(v.last().unwrap().page, 999);
    }
    #[test]
    fn exhaustive_page_and_line_choices() {
        let mut seed = 7399u32;
        let mut rnd = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed >> 8
        };
        let (mut ok, mut impossible) = (0, 0);
        for _ in 0..500 {
            let mut rows = vec![vec![]; 7];
            for (i, v) in rows.iter_mut().enumerate() {
                for end in i + 1..=7 {
                    if rnd() % 4 != 0 {
                        v.push(Row {
                            end,
                            height: f64::from(1 + rnd() % 18),
                            cost: f64::from(rnd() % 8),
                            page_before: rnd() % 5 == 0,
                        })
                    }
                }
            }
            let got = choose(&rows, 14., 1.).ok().map(|cuts| {
                let (mut start, mut cost, mut y, mut page) = (0, 0, 0., 0);
                for c in cuts {
                    let r = rows[start].iter().find(|r| r.end == c.end).unwrap();
                    if c.page != page {
                        assert_eq!(c.page, page + 1);
                        y = 0.;
                        page += 1
                    }
                    if y > 0. {
                        assert!(!r.page_before);
                        y += 1.
                    }
                    y += r.height;
                    assert!(y <= 14.);
                    cost += r.cost as u32;
                    start = c.end;
                }
                assert_eq!(start, 7);
                (page, cost)
            });
            assert_eq!(got, oracle(&rows));
            if got.is_some() {
                ok += 1
            } else {
                impossible += 1
            }
        }
        println!("500 cases x 729 assignments: {ok} solvable, {impossible} impossible");
    }
}
