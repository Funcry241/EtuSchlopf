//! Rule O shortens an octave line to the part which needs it. Only whole
//! groups at an edge of the line are released, where every note reads at
//! least as well without the line. Sounding pitch and master stay the same.
use super::*;

/// Largest and total number of ledger lines of one attack.
type Load = (i32, i32);

struct Group {
    at: Time,
    plain: Load,
    lined: Load,
    /// No sounding note and no tie passes this attack on this staff.
    free: bool,
    pulse: bool,
}

/// The kept part of a line, as indices of its first attack and of the first
/// attack behind it. Both edges are free, on the beat, and what they release
/// is read without the line with no more, in total fewer, ledger lines.
fn keep(row: &[Group]) -> (usize, usize) {
    let easy = |part: &[Group]| {
        let sum = |f: fn(&Group) -> i32| part.iter().map(f).sum::<i32>();
        part.iter().all(|g| g.plain.0 <= 3 && g.plain.0 <= g.lined.0)
            && sum(|g| g.plain.1) < sum(|g| g.lined.1)
    };
    let edge = |i: usize| row.get(i).is_some_and(|g| g.free && g.pulse);
    let a = (1..row.len())
        .rev()
        .find(|&i| edge(i) && easy(&row[..i]))
        .unwrap_or(0);
    let b = (a + 1..row.len())
        .find(|&i| edge(i) && easy(&row[i..]))
        .unwrap_or(row.len());
    if b - a < 2 { (0, row.len()) } else { (a, b) }
}

fn groups(p: &Plan, staff: u8, a: Time, b: Time, d: i32) -> Result<Vec<Group>> {
    let mut row = p
        .events
        .iter()
        .filter(|e| pitched(e) && e.staff == staff && inside(e.at, a, b))
        .collect::<Vec<_>>();
    row.sort_by(|x, y| before(y.at, x.at).cmp(&before(x.at, y.at)));
    let ties = p
        .links
        .iter()
        .filter(|l| l.kind == LinkKind::Tie)
        .collect::<Vec<_>>();
    row.chunk_by(|x, y| x.at == y.at)
        .map(|g| {
            let at = g[0].at;
            let f = bass(p, staff, at).context("Schlüssel")?;
            let load = |shift: i32| -> Result<Load> {
                let mut v = (0, 0);
                for e in g {
                    let n = step(letter(e).context("Ton")?).context("Stufe")? + 7 * shift;
                    let n = line_count(n, f);
                    v = (v.0.max(n), v.1 + n);
                }
                Ok(v)
            };
            let held = p.events.iter().any(|e| {
                pitched(e) && e.staff == staff && before(e.at, at) && before(at, e.end)
            }) || g.iter().any(|e| {
                e.grace.is_some() || ties.iter().any(|l| l.events[1..].contains(&e.id))
            });
            Ok(Group {
                at,
                plain: load(d)?,
                lined: load(0)?,
                free: !held,
                pulse: regel_m::on_beat(p, at).context("Metrum")?,
            })
        })
        .collect()
}

pub(in super::super) fn shorten(p: &mut Plan) -> Result<usize> {
    let old = p.clone();
    // Event of the line, and its new time.
    let mut moves = Map::<Id, Time>::new();
    let mut released = Map::<Id, String>::new();
    let mut count = 0;
    for l in &old.links {
        let LinkKind::Octave(n) = l.kind else {
            continue;
        };
        // A labelled continuation belongs to an already fixed partition.
        let &[first, last] = l.events.as_slice() else {
            continue;
        };
        let (start, stop) = (event(&old, first), event(&old, last));
        let d = i32::from(n) / 12;
        let row = groups(&old, start.staff, start.at, stop.at, d)?;
        let (a, b) = keep(&row);
        if (a, b) == (0, row.len()) {
            continue;
        }
        let left = row[a].at;
        let right = row.get(b).map_or(stop.at, |g| g.at);
        count += 1;
        if a > 0 {
            moves.insert(first, left);
        }
        if b < row.len() {
            moves.insert(last, right);
        }
        for e in old.events.iter().filter(|e| {
            pitched(e)
                && e.staff == start.staff
                && inside(e.at, start.at, stop.at)
                && !inside(e.at, left, right)
        }) {
            let w = letter(e).context("Ton")?;
            let oct = step(w).context("Stufe")? / 7 + d;
            ensure!((0..=9).contains(&oct), "Regel O: Oktavumfang");
            released.insert(e.id, format!("{}{oct}", &w[..w.len() - 1]));
        }
    }
    if count == 0 {
        return Ok(0);
    }
    let doc = document(&old.print_xml)?;
    let notes = doc
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .collect::<Vec<_>>();
    let mut dirs = doc.descendants().filter(|n| {
        n.has_tag_name("direction") && n.descendants().any(|c| c.has_tag_name("octave-shift"))
    });
    let mut edits = Vec::new();
    for e in &mut p.events {
        if matches!(&e.kind, EventKind::Other(k) if k.starts_with("octave:")) {
            let n = dirs.next().context("Regel O: Oktavzeichen")?;
            let Some(&t) = moves.get(&e.id) else { continue };
            let host = old
                .events
                .iter()
                .filter(|v| {
                    v.staff == e.staff && v.at == t && v.chord.is_none() && v.grace.is_none()
                })
                .filter(|v| v.print_note.is_some())
                .min_by_key(|v| v.print_note)
                .context("Regel O: Zeitanker")?;
            let at = notes[host.print_note.context("Regel O: Ordnung")?].range().start;
            edits.push((n.range(), String::new()));
            edits.push((at..at, old.print_xml[n.range()].to_owned()));
            e.bar = host.bar;
            e.at = t;
            e.end = t;
        } else if let Some(w) = released.remove(&e.id)
            && let EventKind::Head { written, .. } = &mut e.kind
        {
            *written = w;
        }
    }
    ensure!(dirs.next().is_none(), "Regel O: Zeichenzahl");
    edits.sort_by_key(|(r, _)| (r.start, r.end));
    let mut xml = String::with_capacity(old.print_xml.len());
    let mut pos = 0;
    for (r, value) in edits {
        ensure!(pos <= r.start, "Regel O: doppelte Änderung");
        xml.push_str(&old.print_xml[pos..r.start]);
        xml.push_str(&value);
        pos = r.end;
    }
    xml.push_str(&old.print_xml[pos..]);
    p.print_xml = xml;
    guard(&old, p)?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// plain and lined ledger lines per attack, four attacks to a beat
    fn row(v: &[(i32, i32)]) -> Vec<Group> {
        v.iter()
            .enumerate()
            .map(|(i, &(plain, lined))| Group {
                at: Time::new(i as i64, 4).unwrap(),
                plain: (plain, plain),
                lined: (lined, lined),
                free: true,
                pulse: i % 4 == 0,
            })
            .collect()
    }
    const OFF: (i32, i32) = (0, 2);
    const ON: (i32, i32) = (5, 1);
    #[test]
    fn both_edges_are_released_on_the_beat() {
        let mut v = vec![OFF; 5];
        v.extend([ON; 5]);
        v.extend([OFF; 6]);
        // Attack 4 belongs to the first needed beat, 10 and 11 to the last.
        assert_eq!(keep(&row(&v)), (4, 12));
        assert_eq!(keep(&row(&[ON; 8])), (0, 8));
    }
    #[test]
    fn a_held_note_or_no_gain_keeps_the_line() {
        let mut v = vec![ON; 4];
        v.extend([OFF; 4]);
        let mut held = row(&v);
        assert_eq!(keep(&held), (0, 4));
        held[4].free = false;
        assert_eq!(keep(&held), (0, 8));
        for g in &mut v[4..] {
            *g = (1, 1);
        }
        assert_eq!(keep(&row(&v)), (0, 8));
        v[5] = (4, 6);
        v[6] = (0, 6);
        assert_eq!(keep(&row(&v)), (0, 8));
    }
}
