// Die Identität wird bei der Verteilung nur zum Erhalt
// physisch identischer Mehrfachanschläge gebraucht. Sie ist kein Höhenrang.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Tone {
    pub id: usize,
    pub staff: u8,
    pub on: i64,
    pub end: i64,
    pub pitch: i32,
}
#[derive(Clone, Debug)]
pub struct Node {
    pub on: i64,
    pub end: i64,
    pub tones: Vec<Tone>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OpenRank {
    OverlappingPitchRanges,
    LongerThanPeak,
}

#[derive(Clone, Debug)]
pub struct Placement {
    pub node: Node,
    pub slot: u8,
    pub ranked: bool,
    pub open_reason: Option<OpenRank>,
    pub relaxed: bool,
}
#[derive(Clone, Debug)]
pub struct Failure {
    pub why: &'static str,
    pub witness: Vec<Node>,
}

fn nodes(notes: &[Tone], together: bool) -> Vec<Node> {
    let mut grouped: BTreeMap<(i64, i64), BTreeMap<i32, Vec<Tone>>> = BTreeMap::new();
    for &t in notes {
        let until = if together { t.on } else { t.end };
        grouped
            .entry((t.on, until))
            .or_default()
            .entry(t.pitch)
            .or_default()
            .push(t);
    }
    let mut result = Vec::new();
    for ((on, _), mut pitches) in grouped {
        // Zwei Note-On-Ereignisse derselben Taste dürfen nicht verschwinden.
        // Bei identischem Intervall ist der musikalische Rang dieser Kopien offen.
        for group in pitches.values_mut() {
            // Longest copies first. After any release the remaining copies
            // of each pitch occupy a prefix of the layers. Thus a shared
            // onset uses exactly the maximum active multiplicity of a key,
            // even after relaxing distinct end times under capacity pressure.
            group.sort_by_key(|x| (std::cmp::Reverse(x.end), x.id));
        }
        let layers = pitches.values().map(Vec::len).max().unwrap_or(0);
        for k in 0..layers {
            let tones = pitches
                .values()
                .filter_map(|v| v.get(k).copied())
                .collect::<Vec<_>>();
            let end = tones.iter().map(|n| n.end).max().unwrap();
            result.push(Node { on, end, tones });
        }
    }
    result
}
fn overlap_peak(v: &[Node]) -> Vec<usize> {
    let mut live = Vec::new();
    let mut peak = Vec::new();
    for (i, n) in v.iter().enumerate() {
        live.retain(|&j: &usize| v[j].end > n.on);
        live.push(i);
        if live.len() > peak.len() {
            peak.clone_from(&live);
        }
    }
    peak
}
fn arrange(ns: &[Node], relaxed: bool, out: &mut Vec<Placement>) -> Result<(), Failure> {
    let peak = overlap_peak(ns);
    let omega = peak.len();
    if omega > 4 {
        if relaxed {
            return Err(Failure {
                why: "Kapazität",
                witness: peak.iter().map(|&i| ns[i].clone()).collect(),
            });
        }
        let tones = ns
            .iter()
            .flat_map(|x| x.tones.iter().copied())
            .collect::<Vec<_>>();
        return arrange(&nodes(&tones, true), true, out);
    }
    // Linearer Sweep nach dem Sortieren. Höchstens vier aktive Knoten.
    // Gerichtete Kanten nur bei vollständiger vertikaler Trennung.
    let mut live = Vec::<usize>::new();
    let mut ends = Vec::<i64>::new();
    let mut left = Vec::new();
    let mut above = vec![Vec::<usize>::new(); ns.len()];
    let mut ordered = true;
    for (i, n) in ns.iter().enumerate() {
        live.retain(|&j| ns[j].end > n.on);
        for &j in &live {
            if n.tones.first().unwrap().pitch > ns[j].tones.last().unwrap().pitch {
                above[j].push(i);
            } else if ns[j].tones.first().unwrap().pitch > n.tones.last().unwrap().pitch {
                above[i].push(j);
            } else {
                ordered = false;
            }
        }
        live.push(i);
        let slot = ends.iter().position(|&x| x <= n.on).unwrap_or(ends.len());
        if slot == ends.len() {
            ends.push(n.end);
        } else {
            ends[slot] = n.end;
        }
        left.push(slot);
    }
    debug_assert_eq!(ends.len(), omega);
    let mut indices: Vec<_> = (0..ns.len()).collect();
    indices.sort_by_key(|&i| std::cmp::Reverse(ns[i].tones.last().unwrap().pitch));
    let mut top = vec![0usize; ns.len()];
    for i in indices {
        top[i] = above[i].iter().map(|&j| top[j] + 1).max().unwrap_or(0);
    }
    let ranked = ordered && top.iter().max().is_some_and(|&x| x + 1 == omega);
    let labels = if ranked { &top } else { &left };
    for (i, node) in ns.iter().enumerate() {
        out.push(Placement {
            node: node.clone(),
            slot: labels[i] as u8,
            ranked,
            open_reason: if ranked {
                None
            } else if ordered {
                Some(OpenRank::LongerThanPeak)
            } else {
                Some(OpenRank::OverlappingPitchRanges)
            },
            relaxed,
        });
    }
    Ok(())
}
pub fn plan(notes: &[Tone]) -> Result<Vec<Placement>, Failure> {
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    for t in notes {
        if t.end <= t.on || !(1..=2).contains(&t.staff) || !seen.insert(t.id) {
            return Err(Failure {
                why: "Ungültige Quelle",
                witness: Vec::new(),
            });
        }
    }
    for staff in [1u8, 2] {
        let selected = notes
            .iter()
            .filter(|n| n.staff == staff)
            .copied()
            .collect::<Vec<_>>();
        let v = nodes(&selected, false);
        let mut i = 0;
        while i < v.len() {
            let mut j = i + 1;
            let mut until = v[i].end;
            while j < v.len() && v[j].on < until {
                until = until.max(v[j].end);
                j += 1;
            }
            arrange(&v[i..j], false, &mut result)?;
            i = j;
        }
    }
    debug_assert!(result.iter().all(|p| {
        p.slot < 4
            && (!p.ranked || p.node.tones.windows(2).all(|ab| ab[0].pitch < ab[1].pitch))
            && (p.relaxed || p.node.tones.iter().all(|t| t.end == p.node.end))
    }));
    Ok(result)
}
// Berechnet das Komplement ausschließlich für aktive Stimmen. Erzeugt keinen
// neuen Platz. Ein übergebundener Ton behält bei jedem Schnitt seinen Platz.
pub fn timeline(
    notes: &[Placement],
    staff: u8,
    start: i64,
    end: i64,
) -> BTreeMap<u8, Vec<(i64, i64, Vec<Tone>)>> {
    let mut lanes = BTreeMap::<u8, Vec<_>>::new();
    for p in notes
        .iter()
        .filter(|p| p.node.tones[0].staff == staff && p.node.on < end && start < p.node.end)
    {
        let s = p.node.on.max(start);
        let e = p.node.end.min(end);
        let intervals = lanes.entry(p.slot).or_default();
        let cursor = intervals
            .last()
            .map_or(start, |x: &(i64, i64, Vec<Tone>)| x.1);
        assert!(cursor <= s);
        if cursor < s {
            intervals.push((cursor, s, vec![]));
        }
        let mut current = s;
        while current < e {
            let mut active = p
                .node
                .tones
                .iter()
                .copied()
                .filter(|t| t.end > current)
                .collect::<Vec<_>>();
            if staff == 1 {
                active.reverse();
            }
            let release = active.iter().map(|t| t.end).min().unwrap().min(e);
            intervals.push((current, release, active));
            current = release;
        }
    }
    for seq in lanes.values_mut() {
        let cursor = seq.last().unwrap().1;
        if cursor < end {
            seq.push((cursor, end, vec![]));
        }
    }
    lanes
}
#[cfg(test)]
#[path = "../../tests/unit/interval_voices.rs"]
mod tests;
