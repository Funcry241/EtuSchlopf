//! Which rests the reader needs. A rest at the edge of a voice is omitted
//! only while the staff stays covered at every instant and every attack
//! keeps a derivation of its time from the left barline. The smallest
//! retained set is found by complete enumeration, never by ranking.
use super::*;

struct Row<'a> {
    e: &'a Event,
    rest: bool,
}

/// Least fixed point. The left barline is known. A sign is known when a known
/// sign of its voice ends here, or a known sign of its staff begins here.
fn known(row: &[Row<'_>], keep: &dyn Fn(usize) -> bool, start: Time) -> Vec<bool> {
    let mut known = row
        .iter()
        .enumerate()
        .map(|(i, r)| keep(i) && r.e.at == start)
        .collect::<Vec<_>>();
    loop {
        let next = (0..row.len()).find(|&i| {
            !known[i]
                && keep(i)
                && (0..row.len()).any(|j| {
                    known[j]
                        && (row[j].e.at == row[i].e.at
                            || row[j].e.voice == row[i].e.voice && row[j].e.end == row[i].e.at)
                })
        });
        match next {
            Some(i) => known[i] = true,
            None => return known,
        }
    }
}

fn covered(row: &[Row<'_>], keep: &dyn Fn(usize) -> bool, a: Time, b: Time) -> bool {
    let mut at = a;
    while before(at, b) {
        let Some(r) = row
            .iter()
            .enumerate()
            .find(|(i, r)| keep(*i) && inside(at, r.e.at, r.e.end))
        else {
            return false;
        };
        at = r.1.e.end;
    }
    true
}

pub(in super::super) fn redundant(p: &Plan) -> Result<Set<Id>> {
    let doc = document(&p.print_xml)?;
    let notes = doc
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .collect::<Vec<_>>();
    let linked = p
        .links
        .iter()
        .flat_map(|l| l.events.iter().copied())
        .collect::<Set<_>>();
    let bridges = p
        .links
        .iter()
        .filter(|l| matches!(l.kind, LinkKind::Beam(_)))
        .flat_map(|l| l.events.windows(2))
        .filter_map(|w| crate::z1::beam_rests(&p.events, event(p, w[0]), event(p, w[1])))
        .flatten()
        .collect::<Set<_>>();
    let mut omit = Set::new();
    for bar in &p.measures {
        for staff in 1..=2 {
            let row = p
                .events
                .iter()
                .filter(|e| {
                    e.bar == bar.id
                        && e.staff == staff
                        && e.visible
                        && e.grace.is_none()
                        && e.chord.is_none()
                        && (pitched(e) || e.kind == EventKind::Rest)
                })
                .map(|e| Row {
                    e,
                    rest: e.kind == EventKind::Rest,
                })
                .collect::<Vec<_>>();
            let mut free = Vec::new();
            for (i, r) in row.iter().enumerate().filter(|(_, r)| r.rest) {
                let own = || row.iter().filter(|x| !x.rest && x.e.voice == r.e.voice);
                let left = own().any(|x| !before(r.e.at, x.e.end));
                let right = own().any(|x| !before(x.e.at, r.e.end));
                let n = r.e.print_note.and_then(|i| notes.get(i)).with_context(|| format!("Drucknote fehlt: Takt {} Stimme {} Ereignis {}", r.e.bar, r.e.voice, r.e.id))?;
                let plain = n.children().filter(|x| x.is_element()).all(|x| {
                    matches!(
                        x.tag_name().name(),
                        "duration" | "voice" | "type" | "dot" | "staff" | "rest"
                    )
                });
                // Silence between two sounding runs of one voice is rhythm.
                if plain
                    && !(left && right)
                    && !linked.contains(&r.e.id)
                    && !bridges.contains(&r.e.id)
                {
                    free.push(i);
                }
            }
            if free.is_empty() || free.len() > 16 {
                continue;
            }
            let first = known(&row, &|_| true, bar.start);
            let mut best: Option<(u32, Vec<&str>, u32)> = None;
            for mask in 0..1u32 << free.len() {
                // A set bit retains this rest.
                let size = mask.count_ones();
                if best.as_ref().is_some_and(|b| b.0 < size) {
                    continue;
                }
                let keep = |i: usize| {
                    free.iter()
                        .position(|&f| f == i)
                        .is_none_or(|k| mask >> k & 1 == 1)
                };
                let voices = free
                    .iter()
                    .enumerate()
                    .filter(|(k, _)| mask >> k & 1 == 1)
                    .map(|(_, &i)| row[i].e.voice.as_str())
                    .collect::<Vec<_>>();
                if best
                    .as_ref()
                    .is_some_and(|b| (b.0, &b.1) <= (size, &voices))
                {
                    continue;
                }
                if !free
                    .iter()
                    .filter(|&&i| !keep(i))
                    .all(|&i| covered(&row, &keep, row[i].e.at, row[i].e.end))
                {
                    continue;
                }
                let now = known(&row, &keep, bar.start);
                if (0..row.len()).all(|i| !keep(i) || !first[i] || now[i]) {
                    best = Some((size, voices, mask));
                }
            }
            let (_, _, mask) = best.context("Pausenmenge")?;
            omit.extend(
                free.iter()
                    .enumerate()
                    .filter(|(k, _)| mask >> k & 1 == 0)
                    .map(|(_, &i)| row[i].e.id),
            );
        }
    }
    Ok(omit)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn e(id: Id, v: &str, a: i64, b: i64, rest: bool) -> Event {
        Event {
            id,
            heads: vec![],
            bar: 1,
            staff: 1,
            voice: v.into(),
            at: Time::new(a, 4).unwrap(),
            end: Time::new(b, 4).unwrap(),
            kind: if rest {
                EventKind::Rest
            } else {
                EventKind::Head {
                    midi: 60,
                    written: "C4".into(),
                }
            },
            print_note: None,
            visible: true,
            grace: None,
            chord: None,
        }
    }
    fn rows(v: &[Event]) -> Vec<Row<'_>> {
        v.iter()
            .map(|e| Row {
                e,
                rest: e.kind == EventKind::Rest,
            })
            .collect()
    }
    #[test]
    fn an_entry_beside_a_known_attack_needs_no_rest() {
        let v = [
            e(1, "1", 0, 2, false),
            e(2, "1", 2, 4, false),
            e(3, "3", 0, 2, true),
            e(4, "3", 2, 4, false),
        ];
        let r = rows(&v);
        let zero = Time::new(0, 4).unwrap();
        assert!(known(&r, &|i| i != 2, zero)[3]);
        assert!(covered(&r, &|i| i != 2, zero, v[2].end));
    }
    #[test]
    fn an_entry_inside_a_held_note_keeps_its_rest() {
        let v = [
            e(1, "1", 0, 4, false),
            e(3, "3", 0, 2, true),
            e(4, "3", 2, 4, false),
            e(5, "5", 0, 2, true),
            e(6, "5", 2, 4, false),
        ];
        let r = rows(&v);
        let zero = Time::new(0, 4).unwrap();
        // Two unknown entries cannot prove one another.
        let k = known(&r, &|i| i != 1 && i != 3, zero);
        assert!(!k[2] && !k[4]);
        assert!(known(&r, &|i| i != 3, zero)[4]);
    }
}
