//! Half-open attacks are the common input of the seed planner and the verifier.
//! A mask assigns *piano keys*, not XML fragments, to the two hands. The graph
//! retains each active key on its hand, even across a bar line. Only the planner
//! applies notation constraints. No such restriction is admissible in a proof.
use super::{
    BTreeMap, BTreeSet, PIANO_FAST_JUMP_MIN_INTERVAL as JUMP, PIANO_HAND_MAX_KEYS as SIZE,
    PIANO_HAND_MAX_SPAN as SPAN,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Attack {
    pub id: usize,
    pub pitch: i32,
    pub start: i64,
    pub end: i64,
    pub staff: u8,
}

#[derive(Default, Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) struct Grip {
    pub low: i32,
    pub high: i32,
    pub count: usize,
}
impl Grip {
    fn push(&mut self, pitch: i32) {
        if self.count == 0 {
            self.low = pitch;
        }
        self.high = pitch;
        self.count += 1;
    }
    pub fn width(self) -> u32 {
        self.high.abs_diff(self.low)
    }
    pub fn jump(self, before: Self) -> u32 {
        if self.count == 0 || before.count == 0 {
            0
        } else {
            self.low
                .abs_diff(before.low)
                .max(self.high.abs_diff(before.high))
        }
    }
    pub fn excess(self, before: Self) -> [usize; 3] {
        [
            self.width().saturating_sub(SPAN) as usize,
            self.count.saturating_sub(SIZE),
            self.jump(before).saturating_sub(JUMP - 1) as usize,
        ]
    }
}
pub(crate) type Hands = [Grip; 2];
pub(crate) struct Frame {
    pub at: i64,
    pub live: Vec<Attack>,
    pitches: Vec<i32>,
    // Pairs of bit offsets of the same continuously held key.
    carried: Vec<(usize, usize)>,
    bits: Vec<usize>,
}
impl Frame {
    fn previous_bits(&self, mask: usize) -> usize {
        self.carried
            .iter()
            .enumerate()
            .fold(0, |v, (j, &(p, _))| v | (((mask >> p) & 1) << j))
    }
    fn current_bits(&self, mask: usize) -> usize {
        self.carried
            .iter()
            .enumerate()
            .fold(0, |v, (j, &(_, p))| v | (((mask >> p) & 1) << j))
    }
    pub fn hand(&self, mask: usize, j: usize) -> usize {
        (mask >> self.bits[j]) & 1
    }
    pub fn written(&self) -> Option<usize> {
        let mut mask = 0;
        for (i, key) in self.live.iter().enumerate() {
            mask |= usize::from(key.staff - 1) << self.bits[i];
        }
        self.live
            .iter()
            .enumerate()
            .all(|(i, k)| self.hand(mask, i) == usize::from(k.staff - 1))
            .then_some(mask)
    }
    pub fn hands(&self, mask: usize) -> Hands {
        let mut pair = Hands::default();
        for (i, &pitch) in self.pitches.iter().enumerate() {
            pair[(mask >> i) & 1].push(pitch);
        }
        pair
    }
    // Equal intervals share one chord, unison copies still require separate
    // slots. A given class occupies its largest multiplicity of one pitch.
    fn capacity(&self, mask: usize) -> bool {
        if self.live.len() <= 4 {
            return true;
        }
        let mut slots = [0; 2];
        for (j, a) in self.live.iter().enumerate() {
            let hand = self.hand(mask, j);
            let same = |k: usize| {
                let b = self.live[k];
                (a.start, a.end) == (b.start, b.end) && self.hand(mask, k) == hand
            };
            let copy = (0..j)
                .filter(|&k| self.live[k].pitch == a.pitch && same(k))
                .count();
            if !(0..j).any(|k| {
                same(k)
                    && self.live[k].pitch != a.pitch
                    && (0..=k)
                        .filter(|&p| self.live[p].pitch == self.live[k].pitch && same(p))
                        .count()
                        > copy
            }) {
                slots[hand] += 1;
                if slots[hand] > 4 {
                    return false;
                }
            }
        }
        true
    }
}
pub(crate) fn frames(keys: &[Attack]) -> Option<Vec<Frame>> {
    let mut changes = BTreeMap::<i64, Vec<Attack>>::new();
    let mut ids = BTreeSet::new();
    for &k in keys {
        if k.start < 0 || k.end <= k.start || !(1..=2).contains(&k.staff) || !ids.insert(k.id) {
            return None;
        }
        changes.entry(k.start).or_default().push(k);
        changes.entry(k.end).or_default();
    }
    let mut out = Vec::<Frame>::new();
    let mut live = Vec::<Attack>::new();
    for (at, new) in changes {
        live.retain(|a| a.end > at);
        live.extend(new);
        if live.len() > 2 * SIZE {
            return None;
        }
        live.sort_unstable_by_key(|k| (k.pitch, k.start, k.end, k.id));
        let mut pitches = Vec::new();
        let mut bits = Vec::new();
        let mut carried = Vec::new();
        for a in &live {
            if pitches.last() != Some(&a.pitch) {
                if a.start < at {
                    let before = out.last()?.pitches.binary_search(&a.pitch).ok()?;
                    carried.push((before, pitches.len()));
                }
                pitches.push(a.pitch);
            }
            bits.push(pitches.len() - 1);
        }
        out.push(Frame {
            at,
            live: live.clone(),
            pitches,
            bits,
            carried,
        });
    }
    (!out.is_empty()).then_some(out)
}
pub(crate) fn written(frames: &[Frame]) -> Option<Vec<Hands>> {
    let mut previous = 0;
    let mut result = Vec::new();
    for frame in frames {
        let mask = frame.written()?;
        if frame.previous_bits(previous) != frame.current_bits(mask) {
            return None;
        }
        result.push(frame.hands(mask));
        previous = mask;
    }
    Some(result)
}

// Lexicographic. One breach per hand, boundary and violated condition, no
// tuned weights. Then avoid surplus fingers and excess distance. Crossings
// and changed staves are engraving preferences and never form evidence.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Cost {
    pub breaches: usize,
    pub fingers: usize,
    pub distance: usize,
}
impl Cost {
    // Only simultaneous keys enter feasibility and the choice of staff.
    // Motion is observed separately. No finger legato is inferred.
    pub fn add(mut self, now: Hands) -> Self {
        for grip in now {
            let [wide, count, _] = grip.excess(Grip::default());
            self.breaches += usize::from(wide > 0) + usize::from(count > 0);
            self.fingers += count;
            self.distance += wide;
        }
        self
    }
}
#[derive(Default, Clone, Copy)]
struct State {
    cost: Cost,
    crossed: usize,
    moved: usize,
    mask: usize,
    parent: usize,
}
impl State {
    fn rank(&self) -> (Cost, usize, usize) {
        (self.cost, self.crossed, self.moved)
    }
}
pub(crate) fn solve(frames: &[Frame], for_print: bool) -> Option<(Cost, Vec<usize>)> {
    let mut path = vec![vec![State::default()]];
    for (index, f) in frames.iter().enumerate() {
        let previous = path.last()?;
        let mut by_custody = vec![Vec::new(); 1 << f.carried.len()];
        for (i, s) in previous.iter().enumerate() {
            by_custody[if index == 0 {
                0
            } else {
                f.previous_bits(s.mask)
            }]
            .push(i);
        }
        let mut next = Vec::new();
        for mask in 0..1 << f.pitches.len() {
            if for_print && !f.capacity(mask) {
                continue;
            }
            let hands = f.hands(mask);
            let link = if index == 0 { 0 } else { f.current_bits(mask) };
            let Some((cost, crossed, mut moved, parent)) = by_custody[link]
                .iter()
                .map(|&i| {
                    let p = previous[i];
                    (p.cost.add(hands), p.crossed, p.moved, i)
                })
                .min()
            else {
                continue;
            };
            let cross =
                for_print && hands.iter().all(|h| h.count > 0) && hands[0].low < hands[1].high;
            if for_print {
                moved += f
                    .live
                    .iter()
                    .enumerate()
                    .filter(|(i, k)| {
                        k.start == f.at && usize::from(k.staff - 1) != f.hand(mask, *i)
                    })
                    .count();
            }
            next.push(State {
                cost,
                crossed: crossed + usize::from(cross),
                moved,
                mask,
                parent,
            });
        }
        if next.is_empty() {
            return None;
        }
        path.push(next);
    }
    let (mut index, best) = path
        .last()?
        .iter()
        .enumerate()
        .min_by_key(|(_, p)| p.rank())?;
    let mut masks = Vec::new();
    for layer in path[1..].iter().rev() {
        let choice = layer[index];
        masks.push(choice.mask);
        index = choice.parent;
    }
    masks.reverse();
    Some((best.cost, masks))
}

// An advisory transition is not evidence that the pianist must hold a
// finger across an attack. Compare only adjacent occupied grips.
fn motion(before: Hands, f: &Frame, mask: usize) -> [u32; 2] {
    let now = f.hands(mask);
    std::array::from_fn(|h| {
        if f.live
            .iter()
            .enumerate()
            .any(|(i, a)| a.start == f.at && f.hand(mask, i) == h)
        {
            now[h].jump(before[h]).saturating_sub(JUMP - 1)
        } else {
            0
        }
    })
}

fn register(pitch: i32, hand: usize) -> u32 {
    if hand == 0 {
        48_i32.saturating_sub(pitch).max(0) as u32
    } else {
        pitch.saturating_sub(72).max(0) as u32
    }
}

// Test a new attack against both neighbours, without changing the owner
// of any sustained key, even into the following frame. Only a strictly
// smaller number of transition findings can change the route.
pub(crate) fn refine(frames: &[Frame], route: &mut [usize]) {
    if route.len() != frames.len() {
        return;
    }
    for (i, f) in frames.iter().enumerate() {
        let base = route[i];
        if f.pitches.len() < 2 || !f.live.iter().any(|a| a.start == f.at) {
            continue;
        }
        let prior = if i == 0 {
            Hands::default()
        } else {
            frames[i - 1].hands(route[i - 1])
        };
        let next = frames.get(i + 1);
        let edges = |mask| {
            let enter = motion(prior, f, mask);
            let leave = next.map_or([0; 2], |n| motion(f.hands(mask), n, route[i + 1]));
            [enter[0], enter[1], leave[0], leave[1]]
        };
        let before = edges(base);
        let outside = |mask| {
            f.live
                .iter()
                .enumerate()
                .filter(|(j, a)| a.start == f.at && register(a.pitch, f.hand(mask, *j)) > 0)
                .count()
        };
        let count = |v: [u32; 4]| v.into_iter().filter(|d| *d > 0).count();
        let initial = (count(before), outside(base));
        if initial.0 == 0 {
            continue;
        }
        let old = f.hands(base);
        // Keep the entire source-demand witness, including which hand paid it.
        if Cost::default().add(old) != Cost::default() {
            continue;
        }
        let crosses = |h: Hands| h.iter().all(|g| g.count > 0) && h[0].low < h[1].high;
        let mut best = None;
        for mask in 0..1 << f.pitches.len() {
            if mask == base
                || f.current_bits(mask) != f.current_bits(base)
                || next.is_some_and(|n| n.previous_bits(mask) != n.previous_bits(base))
                || !f.capacity(mask)
            {
                continue;
            }
            let hands = f.hands(mask);
            if Cost::default().add(hands) != Cost::default()
                || crosses(hands) && !crosses(old)
                || f.live.iter().enumerate().any(|(j, a)| {
                    register(a.pitch, f.hand(mask, j)) > register(a.pitch, f.hand(base, j))
                })
            {
                continue;
            }
            if hands
                .iter()
                .zip(old)
                .any(|(g, b)| (g.count == 0) != (b.count == 0))
                || hands.iter().map(|g| g.width()).max() > old.iter().map(|g| g.width()).max()
            {
                continue;
            }
            let after = edges(mask);
            if after.iter().zip(before).any(|(&a, b)| a > b) {
                continue;
            }
            let damage = (count(after), outside(mask));
            if damage.0 >= initial.0 {
                continue;
            }
            let changes = (mask ^ base).count_ones();
            let stretch = hands.iter().map(|g| g.width()).max().unwrap_or_default();
            let rank = (damage, changes, stretch, mask);
            if best.is_none_or(|b| rank < b) {
                best = Some(rank);
            }
        }
        if let Some((_, _, _, mask)) = best {
            route[i] = mask;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neighbouring_attack_can_improve_without_widening_or_releasing_a_key() {
        for offset in [0, 123] {
            let mut attacks = Vec::new();
            for (at, chord) in [
                (0, &[(54, 2), (59, 2), (62, 2), (66, 2), (71, 1)][..]),
                (24, &[(42, 2)][..]),
            ] {
                for &(pitch, staff) in chord {
                    attacks.push(Attack {
                        id: attacks.len(),
                        pitch,
                        start: offset + at,
                        end: offset + at + 24,
                        staff,
                    });
                }
            }
            let frames = frames(&attacks).unwrap();
            let (cost, mut route) = solve(&frames, true).unwrap();
            let baseline = route.clone();
            assert!(motion(frames[0].hands(route[0]), &frames[1], route[1])[1] > 0);
            refine(&frames, &mut route);
            assert_ne!(route, baseline);
            assert_eq!(
                motion(frames[0].hands(route[0]), &frames[1], route[1]),
                [0; 2]
            );
            assert_eq!(route[1], baseline[1]);
            assert_eq!(cost, Cost::default().add(frames[0].hands(route[0])));
        }
    }

    #[test]
    fn no_reassignment_of_held_keys_or_source_demand() {
        for chord in [[36, 60, 84], [52, 55, 61]] {
            let notes = chord
                .into_iter()
                .enumerate()
                .map(|(id, pitch)| Attack {
                    id,
                    pitch,
                    start: 0,
                    end: if id == 0 { 24 } else { 48 },
                    staff: if id == 2 { 1 } else { 2 },
                })
                .collect::<Vec<_>>();
            let frames = frames(&notes).unwrap();
            let (_, mut masks) = solve(&frames, true).unwrap();
            let baseline = masks.clone();
            refine(&frames, &mut masks);
            assert_eq!(baseline, masks);
            assert_eq!(
                frames[1].previous_bits(masks[0]),
                frames[1].current_bits(masks[1])
            );
        }
    }

    #[test]
    fn one_pitch_has_one_owner_but_identical_heads_consume_separate_voices() {
        let notes = (0..5)
            .map(|id| Attack {
                id,
                pitch: 60,
                start: 0,
                end: 24,
                staff: 1,
            })
            .collect::<Vec<_>>();
        let f = frames(&notes).unwrap();
        assert_eq!(f[0].hands(0)[0].count, 1);
        assert!(solve(&f, true).is_none());
        assert_eq!(solve(&f, false).unwrap().0.breaches, 0);
        let mut chord = notes;
        chord[4].pitch = 63;
        assert!(solve(&frames(&chord).unwrap(), true).is_some());
    }
    #[test]
    fn held_key_can_only_change_owner_at_a_new_strike() {
        let mut notes = [
            Attack {
                id: 0,
                pitch: 60,
                start: 0,
                end: 24,
                staff: 1,
            },
            Attack {
                id: 1,
                pitch: 60,
                start: 24,
                end: 48,
                staff: 2,
            },
        ];
        assert!(written(&frames(&notes).unwrap()).is_some());
        notes[0].end = 25;
        assert!(written(&frames(&notes).unwrap()).is_none());
    }
    #[test]
    fn thresholds_agree_with_the_existing_geometry() {
        for n in 0..=7 {
            for step in [0, 1, 2, 3, 7, 9, 12, 13, 18, 19, 20] {
                for shift in [-19, -18, 0, 18, 19] {
                    let keys = (0..n)
                        .map(|i| 60 + i * step)
                        .collect::<BTreeSet<_>>()
                        .into_iter()
                        .collect::<Vec<_>>();
                    let mut now = Grip::default();
                    for &p in &keys {
                        now.push(p);
                    }
                    let old = Grip {
                        low: 60 + shift,
                        high: 60 + shift,
                        count: 1,
                    };
                    assert_eq!(
                        now.excess(old) == [0; 3],
                        super::super::hand_geometry_fits(&[old.low], &keys)
                    );
                }
            }
        }
    }
}
