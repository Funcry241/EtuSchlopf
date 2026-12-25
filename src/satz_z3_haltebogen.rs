//! Haltebögen dicht am Kopf. Beide Spitzen stehen gleich hoch neben oder über
//! ihrem Kopf; die Seite folgt Stimme, Hals und Lage im Akkord.
use super::*;

/// Abstand zum eigenen Anschlag und, enger als sonst, zu fremder Tinte.
/// Beides bleibt an den geplanten Abstand gebunden: Rundungsreserven der
/// Planung gehen damit in voller Höhe ein.
const OWN: f64 = 0.3;
const FOREIGN: f64 = 0.25;
const PEN: f64 = 0.12;
/// Höhe der Spitzen über der Kopfmitte.
const RISES: [f64; 9] = [0.15, 0.3, 0.45, 0.6, 0.77, 0.9, 1.05, 1.25, 1.5];
/// Seitlicher Abstand der Spitzen von der Kopfmitte.
const SIDES: [f64; 11] = [0.2, 0.5, 0.87, 1., 1.15, 1.3, 1.5, 1.75, 2., 2.3, 2.7];
/// Wölbung: üblich, dann flacher oder höher um Noten zwischen den Köpfen.
const BENDS: [f64; 4] = [1., 0.6, 1.6, 2.4];

pub(super) struct Span {
    pub sys: usize,
    /// Kopfmitte oder Zeilenrand.
    pub x: [f64; 2],
    pub y: [f64; 2],
    pub incoming: bool,
    pub outgoing: bool,
}
/// Flachere Kurve, sobald der Bogen kurz ist.
fn bulge(length: f64) -> f64 {
    (length * 0.4).clamp(0.35, 1.)
}
impl World<'_> {
    pub(super) fn head_mid(&self, id: Id) -> f64 {
        let b = self.bodies[&id];
        b.left.midpoint(b.right)
    }
    fn root(&self, id: Id) -> Id {
        self.events.get(&id).map_or(id, |e| e.chord.unwrap_or(id))
    }
    /// Mindestabstand, wenn eines der beiden Zeichen ein Haltebogen ist.
    pub(super) fn tie_gap(&self, a: &Mark, b: &Mark) -> Option<f64> {
        let tie = |m: &Mark| m.path.link.is_some_and(|l| self.ties.contains(&l));
        let (arc, other) = if tie(a) { (a, b) } else if tie(b) { (b, a) } else { return None };
        if a.sys != b.sys {
            return None;
        }
        Some(self.reach(if self.own(&arc.path.owners, other) { OWN } else { FOREIGN }))
    }
    fn reach(&self, less: f64) -> f64 {
        (self.style.gap_sp - less).max(0.)
    }
    fn own(&self, tied: &[Id], other: &Mark) -> bool {
        other.role != Role::Arc
            && tied.iter().any(|a| {
                other.path.owners.iter().any(|b| self.root(*a) == self.root(*b))
            })
    }
    /// Klingt oder schweigt im selben System sichtbar eine zweite Stimme?
    fn second_voice(&self, tied: &Event) -> bool {
        let before = |a: Time, b: Time| {
            i128::from(a.num) * i128::from(b.den) < i128::from(b.num) * i128::from(a.den)
        };
        self.events.values().any(|e| {
            e.visible
                && e.staff == tied.staff
                && e.voice != tied.voice
                && e.grace.is_none()
                && (!e.heads.is_empty() || e.kind == EventKind::Rest)
                && before(e.at, tied.end)
                && before(tied.at, e.end)
        })
    }
    /// Wahr: der Bogen gehört unter den Kopf. Zweistimmig folgt er dem Hals.
    /// Einstimmig liegt er ihm gegenüber; im Akkord teilen sich die Bögen nach
    /// oben und unten auf.
    pub(super) fn tie_below(&self, from: &Event, to: &Event) -> bool {
        if self.under_other_voice(from) || self.under_other_voice(to) {
            return true;
        }
        let up = |e: &Event| {
            self.stems.get(&self.root(e.id)).map(|(foot, tip)| tip.y < foot.y)
        };
        let stems = [up(from), up(to)];
        if self.second_voice(from) || self.second_voice(to) {
            return stems[0].or(stems[1]) == Some(false);
        }
        let mid = self.anchors[&from.id].point.y;
        let (mut above, mut under) = (0, 0);
        for e in self.events.values() {
            if e.id != from.id && !e.heads.is_empty() && self.root(e.id) == self.root(from.id)
                && let Some(a) = self.anchors.get(&e.id)
            {
                if a.point.y < mid { above += 1 } else { under += 1 }
            }
        }
        if above != under {
            return above > under;
        }
        match stems {
            // Wechselt die Halsrichtung, liegt der Bogen oben.
            [Some(a), Some(b)] if a != b => false,
            [a, b] => a.or(b) == Some(true),
        }
    }
    /// Kürzester Abstand der Spitzen zum Kopf zuerst. Kein Fund: der Aufrufer
    /// sucht mit dem vollen Abstand weiter.
    pub(super) fn close_tie(&self, g: &Link, s: &Span, below: bool) -> Outcome<Option<Mark>> {
        let half = |id: Id| {
            let b = self.bodies[&id];
            (b.right - b.left) / 2.
        };
        let [first, last] = g.events[..] else { return fail("Bogenendpunkte") };
        let widths = [half(first), half(last)];
        let off = |dx: f64, dy: f64, w: f64| (dx - w).max(0.).hypot((dy - 0.5).max(0.));
        let open = [s.incoming, s.outgoing];
        let ends = |k: usize| if open[k] { &[0.][..] } else { &SIDES[..] };
        let mut tries = vec![];
        for (i, dy) in RISES.into_iter().enumerate() {
            for &a in ends(0) {
                for &b in ends(1) {
                    let (x, z) = (s.x[0] + a, s.x[1] - b);
                    let cost = [a, b]
                        .into_iter()
                        .enumerate()
                        .map(|(k, d)| if open[k] { 0. } else { off(d, dy, widths[k]) })
                        .sum::<f64>()
                        + 0.2 * if s.incoming || s.outgoing { 0. } else { (a - b).abs() };
                    if z - x >= 0.9 {
                        tries.push((cost, i, x, z));
                    }
                }
            }
        }
        tries.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let near = self
            .marks
            .iter()
            .filter(|m| {
                m.sys == s.sys
                    && m.b.right >= s.x[0] - 1.
                    && m.b.left <= s.x[1] + 1.
                    && m.b.bottom >= s.y[0].min(s.y[1]) - 6.
                    && m.b.top <= s.y[0].max(s.y[1]) + 6.
            })
            .collect::<Vec<_>>();
        let near = near.into_iter().map(|m| (m, self.own(&g.events, m))).collect::<Vec<_>>();
        // Zuerst mit vollem Abstand zu Fremdem, dann mit dem engeren. Erst wenn
        // beide Seiten versperrt sind, ändert sich die Wölbung.
        let passes = [(true, below, BENDS[0]), (false, below, BENDS[0]), (false, !below, BENDS[0])]
            .into_iter()
            .chain(BENDS[1..].iter().flat_map(|b| [(false, below, *b), (false, !below, *b)]));
        for (full, under, bend) in passes {
            let min = |own: bool| self.reach(if own { OWN } else if full { 0. } else { FOREIGN });
            let way = if under { 1. } else { -1. };
            for &(_, i, x, z) in &tries {
                let (y, v) = (s.y[0] + way * RISES[i], s.y[1] + way * RISES[i]);
                let clear = |d: f64, min: f64| d > 0. && d >= min;
                // Die Spitzen scheiden die meisten Versuche schon aus.
                if [point(x, y), point(z, v)].iter().any(|q| {
                    let tip = rect(&[*q], PEN / 2.);
                    near.iter().any(|&(m, own)| {
                        let min = min(own);
                        !clear(gap(tip, m.b), min)
                            && m.parts.iter().any(|w| !clear(gap(tip, *w), min))
                    })
                }) {
                    continue;
                }
                let rise = bulge(z - x) * bend;
                let h = if under { y.max(v) + rise } else { y.min(v) - rise };
                let d = (z - x) / 3.;
                let commands = vec![
                    Command::Move(point(x, y)),
                    Command::Cubic(point(x + d, h), point(z - d, h), point(z, v)),
                ];
                let arc = Mark::new(super::links::stroke(g, commands, PEN), s.sys, Role::Arc)?;
                if near.iter().all(|&(m, own)| {
                    let min = min(own);
                    clear(gap(arc.b, m.b), min)
                        || arc.parts.iter().all(|u| m.parts.iter().all(|v| clear(gap(*u, *v), min)))
                }) {
                    return Ok(Some(arc));
                }
            }
        }
        Ok(None)
    }
}
