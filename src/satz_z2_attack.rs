//! Each chord keeps its internal geometry. A forbidden interval for x[j]-x[i]
//! has two alternatives. Longest paths give the least feasible offsets for
//! each branch, including negative edges. Prune positive cycles and widths
//! already attained. No grid of candidate head positions is assumed.
use super::*;
type Edge = (usize, usize, f64);
type Choice = (Edge, Edge);
fn solve(limits: &[(f64, f64)], choices: &[Choice], required: Vec<Edge>) -> Option<Vec<f64>> {
    let n = limits.len();
    let mut best = vec![0.; n];
    let mut width = f64::INFINITY;
    let mut stack = vec![required];
    while let Some(edges) = stack.pop() {
        let mut x: Vec<_> = limits.iter().map(|l| -l.0).collect();
        let mut changed = false;
        for _ in 0..n {
            changed = false;
            for &(i, j, d) in &edges {
                if x[j] < x[i] + d {
                    x[j] = x[i] + d;
                    changed = true
                }
            }
            if !changed {
                break;
            }
        }
        if changed {
            continue;
        }
        let span = x
            .iter()
            .zip(limits)
            .map(|(v, l)| v + l.1)
            .fold(0., f64::max);
        if span >= width {
            continue;
        }
        if let Some(&(a, b)) = choices
            .iter()
            .find(|&&(a, b)| x[a.1] < x[a.0] + a.2 && x[b.1] < x[b.0] + b.2)
        {
            let mut other = edges.clone();
            other.push(b);
            stack.push(other);
            let mut first = edges;
            first.push(a);
            stack.push(first);
        } else {
            width = span;
            best = x;
        }
    }
    let origin = best[0];
    for v in &mut best {
        *v -= origin
    }
    width.is_finite().then_some(best)
}
/// Fewest violated wishes first, then the least width. Both are exact.
fn prefer(
    limits: &[(f64, f64)],
    choices: &[Choice],
    required: &[Edge],
    wishes: &[Edge],
) -> Vec<f64> {
    let span = |x: &[f64]| {
        let l = x
            .iter()
            .zip(limits)
            .map(|(v, l)| v + l.0)
            .fold(f64::INFINITY, f64::min);
        x.iter()
            .zip(limits)
            .map(|(v, l)| v + l.1)
            .fold(f64::NEG_INFINITY, f64::max)
            - l
    };
    // Visit subsets in the same order as increasing bit masks at each
    // cardinality, without a word-size limit or a power-set allocation.
    for count in (0..=wishes.len()).rev() {
        let mut selected: Vec<_> = (0..count).collect();
        let mut best: Option<Vec<f64>> = None;
        loop {
            let mut edges = required.to_vec();
            edges.extend(selected.iter().map(|&i| wishes[i]));
            if let Some(x) = solve(limits, choices, edges)
                && best.as_ref().is_none_or(|b| span(&x) < span(b))
            {
                best = Some(x);
            }
            let Some(i) = (0..count).find(|&i| {
                selected[i] + 1 < selected.get(i + 1).copied().unwrap_or(wishes.len())
            }) else { break };
            selected[i] += 1;
            for (j, slot) in selected[..i].iter_mut().enumerate() {
                *slot = j;
            }
        }
        if let Some(x) = best {
            return x;
        }
    }
    vec![0.; limits.len()]
}
pub(super) fn parts(m: &Draft) -> Vec<(Bounds, bool)> {
    m.ink
        .iter()
        .enumerate()
        .map(|(j, path)| {
            let mut t = empty(m.event);
            t.ink.push(path.clone());
            extent(&mut t);
            let mut b = t.bounds;
            b.left += m.offset.x;
            b.right += m.offset.x;
            b.top += m.offset.y;
            b.bottom += m.offset.y;
            (b, j == 0)
        })
        .collect()
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    Head,
    Ledger,
    Stem,
    Staccato,
    Flag,
    Other,
}
pub(super) fn kind(m: &Draft, j: usize) -> Part {
    match m.ink[j].commands.as_slice() {
        _ if j == 0 => Part::Head,
        _ if m.uses.iter().any(|u| u.path == j && matches!(u.code, 0xe4a2 | 0xe4a3)) => Part::Staccato,
        [Command::Move(u), Command::Line(v)] if u.y == v.y && m.ink[j].stroke_sp == Some(0.16) => {
            Part::Ledger
        }
        [Command::Move(u), Command::Line(v)] if u.x == v.x => Part::Stem,
        _ if m.uses.iter().any(|u| u.path == j && (0xe240..=0xe24f).contains(&u.code)) => Part::Flag,
        _ => Part::Other,
    }
}
/// A ledger line belongs to the staff, not to a voice. It meets heads,
/// stems, staccato dots in the space beside it and other ledger lines
/// exactly as it does inside a single chord.
fn joins(a: Part, b: Part) -> bool {
    let meets = |x| !matches!(x, Part::Flag | Part::Other);
    (a == Part::Ledger && meets(b)) || (b == Part::Ledger && meets(a))
}
/// Air between the head or flag of one voice and the stem of another in the
/// same attack. A stem needs no more room beside a foreign head than this.
pub(crate) const AIR: f64 = 0.2;
fn near(a: Part, b: Part) -> bool {
    let one = |x, y| x == Part::Stem && matches!(y, Part::Head | Part::Flag);
    one(a, b) || one(b, a) || matches!((a, b), (Part::Head, Part::Flag) | (Part::Flag, Part::Head))
}
fn floating(m: &Draft, j: usize) -> Option<bool> {
    m.uses
        .iter()
        .find(|u| u.path == j)
        .and_then(|u| match u.code {
            0xe260..=0xe264 => Some(true),
            0xe1e7 => Some(false),
            _ => None,
        })
}
fn dotted(m: &Draft) -> bool {
    (0..m.ink.len()).any(|j| floating(m, j) == Some(false))
}
fn shift(m: &mut Draft, j: usize, dx: f64) {
    for u in &mut m.uses {
        if u.path == j {
            u.origin.x += dx;
        }
    }
    for c in &mut m.ink[j].commands {
        match c {
            Command::Move(a) | Command::Line(a) => a.x += dx,
            Command::Cubic(a, b, c) => {
                a.x += dx;
                b.x += dx;
                c.x += dx;
            }
            Command::Close => {}
        }
    }
    extent(m);
}
// Pack independent rows after the stem and beam constraints have been solved.
fn ornaments(groups: &[Vec<Id>], ms: &mut Signs, gap: f64) {
    let mut fixed = vec![];
    let mut moving = vec![];
    for &id in groups.iter().flatten() {
        for (j, (b, _)) in parts(&ms[&id]).into_iter().enumerate() {
            if let Some(left) = floating(&ms[&id], j) {
                moving.push((id, j, b, left));
            } else {
                fixed.push((id, b, ms[&id].ink[j].link.is_some() || matches!(ms[&id].ink[j].commands.as_slice(), [Command::Move(u),Command::Line(v)] if u.y==v.y)));
            }
        }
    }
    for (id, j, mut b, left) in moving {
        let head = parts(&ms[&id])[0].0;
        let mut dx = if left {
            head.left - gap - b.right
        } else {
            head.right + 0.25 - b.left
        };
        for &(other, r, strict) in &fixed {
            let pad = if other == id && !left && !strict {
                0.19
            } else {
                gap + 0.001
            };
            if b.top < r.bottom + pad && r.top < b.bottom + pad {
                dx = if left {
                    dx.min(r.left - pad - b.right)
                } else {
                    dx.max(r.right + pad - b.left)
                };
            }
        }
        shift(ms.get_mut(&id).unwrap(), j, dx);
        b.left += dx;
        b.right += dx;
        fixed.push((id, b, false));
    }
}
// Separate voices may use the very same ledger row. Prove the unshifted
// placement first. Do not remove any stroke when a rigid part still clashes.
fn shared_rows(roots: &[Id], es: &Events<'_>, ms: &mut Signs, gap: f64) -> bool {
    if roots.len() < 2
        || roots
            .iter()
            .any(|id| ms[id].offset.x != 0. || ms[id].rank != ms[&roots[0]].rank)
    {
        return false;
    }
    let mut seen = BTreeSet::new();
    let mut rows = BTreeMap::<i32, (Id, usize, f64)>::new();
    let mut erase = BTreeMap::<Id, Vec<usize>>::new();
    let mut fixed = Vec::<(Id, Bounds, bool, bool, bool)>::new();
    for &id in roots {
        if !seen.insert(&es[&id].voice) {
            return false;
        }
        let m = &ms[&id];
        for (j, (b, head)) in parts(m).into_iter().enumerate() {
            if floating(m, j).is_some() {
                continue;
            }
            let (ledger, stem) = match m.ink[j].commands.as_slice() {
                [Command::Move(u), Command::Line(v)] => {
                    (u.y == v.y && m.ink[j].stroke_sp == Some(0.16), u.x == v.x)
                }
                _ => (false, false),
            };
            for &(other, r, h, l, s) in &fixed {
                if other == id || (head && h && crate::z2::heads_clear(b, r)) {
                    continue;
                }
                if ledger && (h || s) && b.left <= r.left && r.right <= b.right
                    || l && (head || stem) && r.left <= b.left && b.right <= r.right
                {
                    continue;
                }
                if ledger && l {
                    continue;
                }
                if b.left < r.right + gap
                    && r.left < b.right + gap
                    && b.top < r.bottom + gap
                    && r.top < b.bottom + gap
                {
                    return false;
                }
            }
            if ledger {
                let key = b.top.midpoint(b.bottom).round() as i32;
                let width = b.right - b.left;
                if let Some(&(o, k, w)) = rows.get(&key) {
                    if w >= width {
                        erase.entry(id).or_default().push(j);
                    } else {
                        erase.entry(o).or_default().push(k);
                        rows.insert(key, (id, j, width));
                    }
                } else {
                    rows.insert(key, (id, j, width));
                }
            }
            fixed.push((id, b, head, ledger, stem));
        }
    }
    if rows.is_empty() {
        return false;
    }
    for (id, mut paths) in erase {
        paths.sort_unstable();
        let m = ms.get_mut(&id).unwrap();
        for j in paths.into_iter().rev() {
            m.ink.remove(j);
            for u in &mut m.uses {
                if u.path > j {
                    u.path -= 1;
                }
            }
        }
        extent(m);
    }
    true
}
/// Amounts by which an upward flagged stem may grow so that its flag clears
/// a foreign head above. The stem never exceeds five spaces.
fn raises(roots: &[Id], ids: &[Id], es: &Events<'_>, ms: &Signs) -> Vec<(Id, f64)> {
    let mut out = vec![];
    for &id in roots {
        let m = &ms[&id];
        let own = parts(m);
        let Some(flag) = (0..m.ink.len()).find(|j| kind(m, *j) == Part::Flag) else {
            continue;
        };
        let Some(stem) = (0..m.ink.len()).find(|j| kind(m, *j) == Part::Stem) else {
            continue;
        };
        if own[flag].0.top > own[0].0.top {
            continue;
        }
        let room = 5. - (own[stem].0.bottom - own[stem].0.top);
        for other in ids {
            let e = es[other];
            if e.voice != es[&id].voice && e.grace.is_none() && matches!(e.kind, EventKind::Head { .. }) {
                let d = own[flag].0.bottom + AIR - parts(&ms[other])[0].0.top;
                if d > 0. && d <= room {
                    out.push((id, d));
                }
            }
        }
    }
    out
}
fn raise(m: &mut Draft, d: f64) {
    let (flag, stem) = (0..m.ink.len()).fold((None, None), |r, j| match kind(m, j) {
        Part::Flag => (Some(j), r.1),
        Part::Stem => (r.0, Some(j)),
        _ => r,
    });
    if let (Some(flag), Some(stem)) = (flag, stem) {
        if let [_, Command::Line(tip)] = m.ink[stem].commands.as_mut_slice() {
            tip.y -= d;
        }
        for c in &mut m.ink[flag].commands {
            match c {
                Command::Move(a) | Command::Line(a) => a.y -= d,
                Command::Cubic(a, b, c) => {
                    a.y -= d;
                    b.y -= d;
                    c.y -= d;
                }
                Command::Close => {}
            }
        }
        for u in &mut m.uses {
            if u.path == flag {
                u.origin.y -= d;
            }
        }
        extent(m);
    }
}
/// The normal stems first. A longer flagged stem must bring heads closer.
fn heads(roots: &[Id], ids: &[Id], es: &Events<'_>, ms: &mut Signs, gap: f64) -> Vec<Bounds> {
    let more = raises(roots, ids, es, ms);
    if more.is_empty() {
        // The usual case. Copying all signs here would cost one full copy
        // of the piece for every attack.
        return columns(roots, ids, es, ms, gap);
    }
    let start = ms.clone();
    let mut used = columns(roots, ids, es, ms, gap);
    let span = |ms: &Signs| {
        let x = roots.iter().map(|r| ms[r].offset.x);
        x.clone().fold(f64::NEG_INFINITY, f64::max) - x.fold(f64::INFINITY, f64::min)
    };
    for (id, d) in more {
        let mut next = start.clone();
        raise(next.get_mut(&id).unwrap(), d);
        let b = columns(roots, ids, es, &mut next, gap);
        if span(&next) < span(ms) - 1e-6 {
            *ms = next;
            used = b;
        }
    }
    used
}
fn columns(roots: &[Id], ids: &[Id], es: &Events<'_>, ms: &mut Signs, gap: f64) -> Vec<Bounds> {
    let groups: Vec<Vec<_>> = roots
        .iter()
        .map(|root| {
            ids.iter()
                .copied()
                .filter(|id| es[id].chord.unwrap_or(*id) == *root)
                .collect()
        })
        .collect();
    if groups.iter().all(|g| g.len() == 1) && shared_rows(roots, es, ms, gap) {
        ornaments(&groups, ms, gap);
        return roots
            .iter()
            .flat_map(|id| parts(&ms[id]))
            .map(|p| p.0)
            .collect();
    }
    let boxes: Vec<Vec<_>> = groups
        .iter()
        .map(|g| {
            g.iter()
                .flat_map(|id| {
                    parts(&ms[id])
                        .into_iter()
                        .enumerate()
                        .filter(|(j, _)| floating(&ms[id], *j).is_none())
                        .map(|(j, b)| (b.0, kind(&ms[id], j)))
                })
                .collect()
        })
        .collect();
    let mut choices = vec![];
    let mut required = vec![];
    for (i, u) in boxes.iter().enumerate() {
        for (j, v) in boxes[..i].iter().enumerate() {
            // The endpoint of an enclosing beam must stay outside the inner
            // beam. The hook between them has no local glyph of its own.
            if ms[&roots[j]].rank < ms[&roots[i]].rank {
                let left = u.iter().map(|p| p.0.left).fold(f64::INFINITY, f64::min);
                let right = v
                    .iter()
                    .map(|p| p.0.right)
                    .fold(f64::NEG_INFINITY, f64::max);
                required.push((j, i, right + gap - left));
                continue;
            }
            let across = es[&roots[i]].voice != es[&roots[j]].voice;
            for &(a, head) in u {
                for &(b, other) in v {
                    if across && joins(head, other) {
                        continue;
                    }
                    let slim = across && near(head, other);
                    let (head, other) = (head == Part::Head, other == Part::Head);
                    let compact = across && head && other;
                    let pad = if compact { 0. } else if slim { AIR } else { gap };
                    if a.top < b.bottom + pad && b.top < a.bottom + pad {
                        let space = if compact { 1e-9 } else { pad };
                        choices.push((
                            (j, i, b.right + space - a.left),
                            (i, j, a.right + space - b.left),
                        ));
                    }
                }
            }
        }
    }
    // Preserve the common attack whenever the unchanged column already fits.
    if !required.is_empty() || choices.iter().any(|(a, b)| a.2 > 0. && b.2 > 0.) {
        let limits: Vec<_> = boxes
            .iter()
            .map(|g| {
                g.iter()
                    .filter(|(_, k)| *k == Part::Head)
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, r), (b, _)| {
                        (l.min(b.left), r.max(b.right))
                    })
            })
            .collect();
        let mut wishes = vec![];
        for (i, id) in roots.iter().enumerate() {
            for &(end, start) in &ms[id].outside {
                if let Some(j) = roots.iter().position(|r| *r == end) {
                    let (l, r) = if start { (i, j) } else { (j, i) };
                    // The dots of the left chord would end up behind the
                    // foreign head and read as its own. Keep the least width.
                    if !groups[l].iter().any(|id| dotted(&ms[id])) {
                        wishes.push((l, r, -0.3));
                    }
                }
            }
        }
        // A dotted chord does not stand to the left of a foreign head at the
        // height of its dot. The dot would end up behind that head.
        for (i, g) in groups.iter().enumerate() {
            let dots: Vec<_> = g
                .iter()
                .flat_map(|id| {
                    let m = &ms[id];
                    parts(m)
                        .into_iter()
                        .enumerate()
                        .filter(|(k, _)| floating(m, *k) == Some(false))
                        .map(|(_, b)| b.0)
                })
                .collect();
            for (j, v) in boxes.iter().enumerate() {
                let meets = |b: &(Bounds, Part)| {
                    b.1 == Part::Head
                        && dots.iter().any(|d| d.top < b.0.bottom + 0.5 && b.0.top < d.bottom + 0.5)
                };
                if i != j && v.iter().any(meets) {
                    wishes.push((j, i, -0.3));
                }
            }
        }
        for (g, x) in groups
            .iter()
            .zip(prefer(&limits, &choices, &required, &wishes))
        {
            for id in g {
                ms.get_mut(id).unwrap().offset.x += x;
            }
        }
    }
    ornaments(&groups, ms, gap);
    groups
        .iter()
        .flatten()
        .flat_map(|id| parts(&ms[id]))
        .map(|p| p.0)
        .collect()
}
fn identical(a: &Draft, b: &Draft) -> bool {
    a.ink.len() == b.ink.len()
        && a.ink.iter().zip(&b.ink).all(|(p, q)| {
            p.commands == q.commands
                && p.fill == q.fill
                && p.rgb == q.rgb
                && p.stroke_sp == q.stroke_sp
                && p.link.is_none()
                && q.link.is_none()
        })
}
/// Up is negative. Signs without a stem have no direction.
fn direction(m: &Draft) -> Option<f64> {
    m.ink.iter().enumerate().find_map(|(j, p)| match p.commands.as_slice() {
        [Command::Move(u), Command::Line(v)] if kind(m, j) == Part::Stem && u.y != v.y => {
            Some((v.y - u.y).signum())
        }
        _ => None,
    })
}
/// The side of a rest is the side of its voice, and the stems name it. The
/// next attack of that voice in the bar and staff is read first, then the
/// last one before the rest. The side is proven only while every foreign
/// voice which sounds at the rest has its stems on the other side and the
/// voices do not cross there.
fn side(id: Id, es: &Events<'_>, ms: &Signs) -> Option<f64> {
    let r = es[&id];
    let stems = || {
        es.values()
            .filter(|e| {
                e.bar == r.bar
                    && e.staff == r.staff
                    && e.visible
                    && e.grace.is_none()
                    && e.chord.is_none()
                    && matches!(e.kind, EventKind::Head { .. })
            })
            .map(|e| (*e, ms.get(&e.id).and_then(direction)))
    };
    let own = || stems().filter(|(e, _)| e.voice == r.voice);
    let (near, up) = own()
        .filter(|(e, _)| !cmp(e.at, r.end).is_lt())
        .min_by(|a, b| cmp(a.0.at, b.0.at))
        .or_else(|| {
            own()
                .filter(|(e, _)| !cmp(e.end, r.at).is_gt())
                .max_by(|a, b| cmp(a.0.at, b.0.at))
        })?;
    let up = up?;
    // Heights of an attack with all its chord members, towards that side.
    let reach = |e: &Event, far: bool| {
        es.values()
            .filter(|x| {
                (x.staff, x.at, &x.voice) == (e.staff, e.at, &e.voice)
                    && x.grace.is_none()
                    && matches!(x.kind, EventKind::Head { .. })
            })
            .filter_map(|x| ms.get(&x.id).map(|m| m.offset.y * up))
            .reduce(if far { f64::max } else { f64::min })
    };
    let near = reach(near, false)?;
    let mut others = stems()
        .filter(|(e, _)| e.voice != r.voice && !cmp(e.at, r.at).is_gt() && cmp(e.end, r.at).is_gt())
        .peekable();
    others.peek()?;
    others
        .all(|(e, d)| d == Some(-up) && reach(e, true).is_some_and(|y| y < near))
        .then_some(up)
}
pub(super) fn place(ids: &[Id], es: &Events<'_>, ms: &mut Signs, gap: f64, bands: &[super::space::Band], last: bool) {
    let mut roots = vec![];
    let mut rests = vec![];
    for &id in ids {
        let e = es[&id];
        if e.grace.is_some() || e.chord.is_some() || ms[&id].ink.is_empty() {
            continue;
        }
        match e.kind {
            EventKind::Head { .. } => roots.push(id),
            EventKind::Rest => rests.push(id),
            _ => {}
        }
    }
    let mut used = heads(&roots, ids, es, ms, gap);
    // A linked stem ends on the centre line of a half-space beam.
    // Its stroke alone underestimates the ink near the tip, especially
    // when the final stem extension displaces a rest by one more row.
    if !rests.is_empty() {
        for id in roots {
            let m = &ms[&id];
            for path in &m.ink {
                if path.link.is_some()
                    && let [Command::Move(base), Command::Line(tip)] = path.commands.as_slice()
                    && base.x == tip.x
                    && base.y != tip.y
                {
                    let x = m.offset.x + tip.x;
                    let y = m.offset.y + tip.y;
                    used.push(Bounds {
                        left: x,
                        right: x,
                        top: y - 0.25,
                        bottom: y + 0.25,
                    });
                }
            }
        }
    }
    let mut own = vec![];
    for b in bands {
        let mut cover = Bounds {
            left: f64::NEG_INFINITY,
            right: f64::INFINITY,
            // A beam raised for this very rest touches it exactly.
            top: b.top + 1e-9,
            bottom: b.bottom - 1e-9,
        };
        if let Some((id, opens)) = b.end
            && let m = &ms[&id]
            && let Some(x) = m.ink.iter().find_map(|p| match p.commands.as_slice() {
                [Command::Move(_), Command::Line(t)] if p.link.is_some() => Some(m.offset.x + t.x),
                _ => None,
            })
        {
            if opens { cover.left = x } else { cover.right = x }
        }
        if last {
            used.push(cover);
        }
        // A rest inside a group of its own voice stays under its beam.
        if b.end.is_none() {
            if b.up { cover.top = f64::NEG_INFINITY } else { cover.bottom = f64::INFINITY }
            own.push((&es[&b.first].voice, last.then_some(cover)));
        }
    }
    rests.sort_by(|i, j| es[i].voice.cmp(&es[j].voice));
    let shared = rests.len() > 1
        && crate::z2::silent_group(es.values().copied(), &rests, es[&rests[0]])
        && rests.iter().all(|i| identical(&ms[i], &ms[&rests[0]]));
    let mut order = rests.iter().copied().enumerate().collect::<Vec<_>>();
    if !shared {
        // The beam gives way to these only. Their reading must not depend
        // on rests which are still free to move.
        order.sort_by_key(|(_, id)| !own.iter().any(|o| *o.0 == es[id].voice));
    }
    for (k, id) in order {
        if shared && k > 0 {
            let offset = ms[&rests[0]].offset;
            ms.get_mut(&id).unwrap().offset = offset;
            continue;
        }
        let known = if shared { None } else { side(id, es, ms) };
        let m = ms.get_mut(&id).unwrap();
        let b = m.bounds;
        // A display pitch may refer to a superseded clef. Retain the side
        // of the voice, but start the collision search inside the staff.
        let y = if shared { 0. } else { m.offset.y.clamp(-1., 1.) };
        // While another voice sounds, the middle of the staff belongs to
        // neither. The rest starts two spaces towards its own side, also
        // when the foreign head was struck in an earlier column.
        let y = known.map_or(y, |up| up * (y * up).max(2.));
        let sign = known.unwrap_or(if k % 2 == 0 { -1. } else { 1. });
        let support = m.uses.first().and_then(|u| match u.code {
            0xe4e3 => Some(-1.),
            0xe4e4 => Some(0.),
            _ => None,
        });
        let mut pos = y;
        for step in 0.. {
            pos = y + if known.is_some() {
                // Never cross the other voice in search of a free row.
                sign * f64::from(step)
            } else {
                sign * f64::from((step + 1) / 2) * if step % 2 == 1 { 1. } else { -1. }
            };
            let mut b = b;
            if let Some(h) = support
                && (pos + h).abs() > 2.
            {
                b.left -= 0.35;
                b.right += 0.35;
                b.top = b.top.min(h - 0.07);
                b.bottom = b.bottom.max(h + 0.07);
            }
            if !used.iter().chain(own.iter().filter(|o| *o.0 == es[&id].voice).filter_map(|o| o.1.as_ref())).any(|p| {
                p.left < b.right + gap
                    && p.right + gap > b.left
                    && p.top < b.bottom + pos + gap
                    && p.bottom + gap > b.top + pos
            }) {
                break;
            }
        }
        m.offset.y = pos;
        if let Some(h) = support
            && (pos + h).abs() > 2.
        {
            line(
                m,
                Point {
                    x: b.left - 0.28,
                    y: h,
                },
                Point {
                    x: b.right + 0.28,
                    y: h,
                },
                0.14,
                None,
            );
            extent(m);
        }
        let b = m.bounds;
        used.push(Bounds {
            top: b.top + pos,
            bottom: b.bottom + pos,
            ..b
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aligned_voices_share_ledgers_but_never_merge_seconds() -> Outcome<()> {
        let p = crate::z1::plan(&crate::beispiel::input())?;
        let mut a = p
            .events
            .iter()
            .find(|e| !e.heads.is_empty())
            .unwrap()
            .clone();
        a.id = 1;
        a.voice = String::from("a");
        let mut b = a.clone();
        b.id = 2;
        b.voice = String::from("b");
        let es = Events::from([(1, &a), (2, &b)]);
        let mut ms = Signs::new();
        for (id, level) in [(1, 4), (2, 3)] {
            let mut m = empty(id);
            m.offset.y = -f64::from(level);
            put(&mut m, 0xe0a4, 0., 0., 1.)?;
            for row in 3..=level {
                let y = f64::from(level - row);
                line(
                    &mut m,
                    Point { x: -0.4, y },
                    Point { x: 1.6, y },
                    0.16,
                    None,
                );
            }
            extent(&mut m);
            ms.insert(id, m);
        }
        let mut near = ms.clone();
        near.get_mut(&1).unwrap().offset.y = -3.5;
        assert!(!shared_rows(&[1, 2], &es, &mut near, 0.5));
        assert!(shared_rows(&[1, 2], &es, &mut ms, 0.5));
        assert_eq!(ms[&1].ink.len() + ms[&2].ink.len(), 4);
        Ok(())
    }
    #[test]
    fn finished_beams_place_the_rests_on_their_side() -> Outcome<()> {
        let p = crate::z1::plan(&crate::beispiel::input())?;
        let mut head = p.events.iter().find(|e| !e.heads.is_empty()).unwrap().clone();
        (head.id, head.voice) = (1, "a".into());
        let mut rest = head.clone();
        (rest.id, rest.kind) = (2, EventKind::Rest);
        let mut m = empty(2);
        put(&mut m, 0xe4e6, 0., 0., 1.)?;
        extent(&mut m);
        for up in [true, false] {
            for k in -12..=12 {
                let y = f64::from(k) / 4.;
                let band = super::super::space::Band {
                    staff: rest.staff, first: 1, up, end: None, top: y - 0.5, bottom: y + 0.5,
                };
                for voice in ["a", "b"] {
                    rest.voice = voice.into();
                    let es = Events::from([(1, &head), (2, &rest)]);
                    let mut ms = Signs::from([(2, m.clone())]);
                    place(&[2], &es, &mut ms, 0.5, &[band], true);
                    let r = &ms[&2];
                    let (above, below) = (
                        r.offset.y + r.bounds.bottom + 0.5 <= band.top + 1e-6,
                        r.offset.y + r.bounds.top - 0.5 >= band.bottom - 1e-6,
                    );
                    assert!(above || below);
                    assert!(voice == "b" || if up { below } else { above });
                    // The first reading ignores beams which are not final.
                    let mut ms = Signs::from([(2, m.clone())]);
                    place(&[2], &es, &mut ms, 0.5, &[band], false);
                    assert_eq!(ms[&2].offset.y, 0.);
                }
            }
        }
        Ok(())
    }
    #[test]
    fn a_rest_stands_on_the_side_of_its_voice() -> Outcome<()> {
        let p = crate::z1::plan(&crate::beispiel::input())?;
        let mut held = p.events.iter().find(|e| !e.heads.is_empty()).unwrap().clone();
        let t = |n| Time { num: n, den: 1 };
        (held.id, held.at, held.end) = (1, t(0), t(2));
        (held.voice, held.chord, held.grace) = ("a".into(), None, None);
        let mut rest = held.clone();
        (rest.id, rest.kind, rest.end) = (2, EventKind::Rest, t(1));
        rest.voice = "b".into();
        let next = Event { id: 3, at: t(1), voice: "b".into(), ..held.clone() };
        let es = Events::from([(1, &held), (2, &rest), (3, &next)]);
        let sign = |id, y: f64, up: f64| -> Outcome<Draft> {
            let mut m = empty(id);
            put(&mut m, 0xe0a4, 0., 0., 1.)?;
            line(&mut m, Point { x: 1., y: 0. }, Point { x: 1., y: 3.5 * up }, 0.12, None);
            m.offset.y = y;
            extent(&mut m);
            Ok(m)
        };
        for up in [-1., 1.] {
            // The entry stands on its own side of the held note.
            let mut ms = Signs::from([(1, sign(1, 0., -up)?), (3, sign(3, 2. * up, up)?)]);
            let mut m = empty(2);
            put(&mut m, 0xe4e6, 0., 0., 1.)?;
            extent(&mut m);
            ms.insert(2, m);
            assert_eq!(side(2, &es, &ms), Some(up));
            place(&[1, 2], &es, &mut ms, 0.5, &[], true);
            assert!(ms[&2].offset.y * up > 0.);
            // The held head stands in an earlier column.
            place(&[2], &es, &mut ms, 0.5, &[], true);
            assert_eq!(ms[&2].offset.y, 2. * up);
            // Crossing voices or equal stems prove nothing.
            ms.insert(3, sign(3, -2. * up, up)?);
            assert_eq!(side(2, &es, &ms), None);
            ms.insert(3, sign(3, 2. * up, -up)?);
            assert_eq!(side(2, &es, &ms), None);
        }
        Ok(())
    }
    #[test]
    fn dot_keeps_clear_of_its_own_ledger() -> Outcome<()> {
        let mut m = empty(1);
        put(&mut m, 0xe0a4, 0., 0., 1.)?;
        line(
            &mut m,
            Point { x: -0.4, y: 0. },
            Point { x: 1.6, y: 0. },
            0.16,
            None,
        );
        put(&mut m, 0xe1e7, 2.4, -0.5, 1.)?;
        let mut signs = Signs::from([(1, m)]);
        ornaments(&[vec![1]], &mut signs, 0.5);
        let boxes = parts(&signs[&1]);
        assert!(boxes[2].0.left - boxes[1].0.right >= 0.5);
        Ok(())
    }
    #[test]
    fn accidental_column_leaves_both_heads_in_place() -> Outcome<()> {
        let mut a = empty(1);
        let mut b = empty(2);
        put(&mut a, 0xe0a4, 0., 0., 1.)?;
        put(&mut b, 0xe0a4, 0., 0., 1.)?;
        put(&mut a, 0xe262, -1.7, 0., 1.)?;
        put(&mut b, 0xe261, -1.7, 0., 1.)?;
        b.offset.y = 1.5;
        let mut ms = Signs::from([(1, a), (2, b)]);
        ornaments(&[vec![1], vec![2]], &mut ms, 0.5);
        let (u, v) = (parts(&ms[&1]), parts(&ms[&2]));
        assert_eq!(u[0].0.left, v[0].0.left);
        assert!(v[1].0.right + 0.5 <= u[1].0.left);
        Ok(())
    }
    #[test]
    fn four_distinct_slots() {
        let mut c = vec![];
        for i in 0..4 {
            for j in 0..i {
                c.push(((j, i, 1.), (i, j, 1.)))
            }
        }
        assert_eq!(solve(&[(0., 1.); 4], &c, vec![]).unwrap(), [0., 1., 2., 3.]);
    }
    #[test]
    fn compatible_wishes_are_not_limited_to_a_machine_word() {
        let limits = [(0., 1.); 66];
        let wishes: Vec<_> = (0..65).map(|i| (i, i + 1, 1.)).collect();
        let result = prefer(&limits, &[], &[], &wishes);
        assert_eq!(result[65], 65.);
    }
    #[test]
    fn a_wish_decides_the_side_and_yields_only_when_impossible() {
        // The free optimum puts column 1 to the right of column 0.
        let limits = [(0., 1.), (0., 1.)];
        let choices = [((0, 1, 1.), (1, 0, 2.))];
        let none = prefer(&limits, &choices, &[], &[]);
        assert_eq!(none, [0., 1.]);
        assert_eq!(prefer(&limits, &choices, &[], &[(1, 0, -0.3)]), [0., -2.]);
        // A fixed order overrules the wish, without a retry or a weight.
        let kept = prefer(&limits, &choices, &[(0, 1, 1.)], &[(1, 0, -0.3)]);
        assert_eq!(kept, none);
        // Columns that never touch keep the common attack.
        assert_eq!(prefer(&limits, &[], &[], &[(1, 0, -0.3)]), [0., 0.]);
    }
    #[test]
    fn only_an_augmentation_dot_counts_as_dotted() -> Outcome<()> {
        let mut m = empty(1);
        put(&mut m, 0xe0a4, 0., 0., 1.)?;
        put(&mut m, 0xe262, -1.7, 0., 1.)?;
        assert!(!dotted(&m));
        put(&mut m, 0xe1e7, 2.4, -0.5, 1.)?;
        assert!(dotted(&m));
        Ok(())
    }
    #[test]
    fn a_longer_stem_lifts_only_the_flag_and_the_tip() -> Outcome<()> {
        let mut m = empty(1);
        put(&mut m, 0xe0a4, 0., 0., 1.)?;
        line(
            &mut m,
            Point { x: 1.12, y: -0.17 },
            Point { x: 1.12, y: -3.5 },
            0.12,
            None,
        );
        put(&mut m, 0xe240, 1.06, -3.5, 1.)?;
        assert!(kind(&m, 0) == Part::Head && kind(&m, 1) == Part::Stem);
        assert!(kind(&m, 2) == Part::Flag);
        let before = parts(&m);
        raise(&mut m, 1.25);
        let after = parts(&m);
        assert_eq!(before[0].0.top, after[0].0.top);
        assert!((before[1].0.bottom - after[1].0.bottom).abs() < 1e-9);
        assert!((before[1].0.top - after[1].0.top - 1.25).abs() < 1e-9);
        assert!((before[2].0.bottom - after[2].0.bottom - 1.25).abs() < 1e-9);
        Ok(())
    }
    #[test]
    fn only_heads_flags_and_foreign_stems_stand_closer() {
        assert!(near(Part::Stem, Part::Head) && near(Part::Flag, Part::Stem));
        assert!(near(Part::Head, Part::Flag));
        assert!(!near(Part::Stem, Part::Stem) && !near(Part::Head, Part::Head));
        assert!(!near(Part::Stem, Part::Other) && !near(Part::Ledger, Part::Flag));
        assert!(!joins(Part::Ledger, Part::Flag) && joins(Part::Ledger, Part::Stem));
    }
    #[test]
    fn left_alternative_avoids_overhang() {
        let x = solve(&[(-2., 1.), (0., 2.)], &[((0, 1, 1.), (1, 0, 2.))], vec![]).unwrap();
        assert_eq!(x, [0., -2.]);
    }
}
