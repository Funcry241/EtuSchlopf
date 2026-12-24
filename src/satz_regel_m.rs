//! Two-staff register planning on an admitted, terminal reading.
//! Only the display is mutable. The sounding source stays authoritative.
use super::*;

#[derive(Clone, Copy)]
struct Span {
    id: Id,
    s: usize,
    a: Time,
    b: Time,
    d: i32,
    bad: bool,
}
fn spans(p: &Plan) -> Result<Vec<Span>> {
    let mut out = vec![];
    let tied = stops(p);
    for l in &p.links {
        let LinkKind::Octave(n) = l.kind else {
            continue;
        };
        let left = event(p, l.events[0]);
        let a = left.at;
        let b = event(p, *l.events.last().context("Linienende")?).at;
        let mut first = None;
        let mut many = false;
        // A line leads away from its clef: 8va belongs to the treble, 8vb to
        // the bass. The rule holds at every attack, also after a later clef.
        // A line whose notes all fit without it explains nothing.
        let mut wrong = bass(p, left.staff, a).context("Schlüssel")? == (n > 0);
        let mut useful = false;
        for e in p
            .events
            .iter()
            .filter(|e| pitched(e) && e.staff == left.staff && inside(e.at, a, b))
        {
            let f = bass(p, e.staff, e.at).context("Schlüssel")?;
            let sound = step(letter(e).context("Ton")?).context("Stufe")? + 7 * (i32::from(n) / 12);
            useful |= line_count(sound, f) > 3;
            if !tied.contains(&e.id) {
                wrong |= f == (n > 0);
                many |= *first.get_or_insert(e.at) != e.at;
            }
        }
        out.push(Span {
            id: l.id,
            s: usize::from(left.staff - 1),
            a,
            b,
            d: i32::from(n) / 12,
            bad: wrong || !many || !useful,
        });
    }
    Ok(out)
}
fn stops(p: &Plan) -> Set<Id> {
    p.links
        .iter()
        .filter(|l| l.kind == LinkKind::Tie)
        .flat_map(|l| l.events.iter().skip(1).copied())
        .collect()
}
fn flips(p: &Plan, s: u8, a: Time, b: Time) -> usize {
    let mut v = p
        .events
        .iter()
        .filter(|e| e.staff == s && matches!(e.kind, EventKind::Clef(_)) && inside(e.at, a, b))
        .collect::<Vec<_>>();
    v.sort_by(|x, y| before(y.at, x.at).cmp(&before(x.at, y.at)));
    let mut prev = prior(p, s, a);
    let mut n = 0;
    for e in v {
        let next = bass(p, s, e.at);
        if next != prev {
            n += 1;
        }
        prev = next;
    }
    n
}
// Three alternating changes contain two overlapping returns. Plan adjacent
// such bars together, keeping all staff assignments and octave lines fixed.
fn dense(p: &Plan, scope: &[(Time, Time)]) -> Vec<(Time, Time)> {
    let mut out: Vec<(Time, Time)> = vec![];
    for bar in &p.measures {
        if scope
            .iter()
            .any(|&(a, b)| before(a, bar.end) && before(bar.start, b))
        {
            continue;
        }
        if [1, 2]
            .into_iter()
            .any(|s| flips(p, s, bar.start, bar.end) > 2)
        {
            if let Some(last) = out.last_mut()
                && last.1 == bar.start
            {
                last.1 = bar.end
            } else {
                out.push((bar.start, bar.end));
            }
        }
    }
    out
}
fn windows(p: &Plan, os: &[Span]) -> Vec<(Time, Time)> {
    let mut out: Vec<(Time, Time)> = vec![];
    for bar in &p.measures {
        if !os
            .iter()
            .any(|o| o.bad && before(o.a, bar.end) && before(bar.start, o.b))
        {
            continue;
        }
        if let Some(last) = out.last_mut()
            && last.1 == bar.start
            && os
                .iter()
                .any(|o| o.bad && before(o.a, bar.start) && before(bar.start, o.b))
        {
            last.1 = bar.end;
        } else {
            out.push((bar.start, bar.end));
        }
    }
    out
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct State {
    bass: [bool; 2],
    cut: [Option<Id>; 2],
}
#[derive(Clone)]
struct Path {
    cost: [usize; 5],
    moved: Set<Id>,
    cuts: Map<Id, Time>,
    signs: Vec<(Time, u8, bool)>,
}
fn prior(p: &Plan, s: u8, t: Time) -> Option<bool> {
    p.events
        .iter()
        .filter(|e| e.staff == s && matches!(e.kind, EventKind::Clef(_)) && before(e.at, t))
        .max_by(|a, b| before(b.at, a.at).cmp(&before(a.at, b.at)))
        .and_then(|e| bass(p, s, e.at))
        .or_else(|| bass(p, s, t))
}
pub(super) fn on_beat(p: &Plan, t: Time) -> Option<bool> {
    let m = p.measures.iter().find(|m| inside(t, m.start, m.end))?;
    let e = p
        .events
        .iter()
        .filter(|e| !before(t, e.at) && matches!(e.kind, EventKind::Meter(_)))
        .max_by(|a, b| before(b.at, a.at).cmp(&before(a.at, b.at)))?;
    let EventKind::Meter(ref k) = e.kind else {
        return None;
    };
    let d = scale(p)?;
    let tick = |v: Time| i128::from(v.num) * (d / i128::from(v.den));
    Some((tick(t) - tick(m.start)) % beat(k, d)? == 0)
}
fn pitch(e: &Event) -> u8 {
    if let EventKind::Head { midi, .. } = e.kind {
        midi
    } else {
        unreachable!()
    }
}
struct OptionRow {
    moved: Set<Id>,
    notes: Vec<(usize, i32)>,
    splits: usize,
}
fn options(p: &Plan, g: &[&Event], b: Time) -> Result<Vec<OptionRow>> {
    let mut row = [vec![], vec![]];
    for &e in g {
        row[usize::from(e.staff - 1)].push(e);
    }
    for r in &mut row {
        r.sort_by_key(|e| pitch(e));
    }
    let [up, lo] = row;
    let mut out = vec![];
    for i in 0..=up.len() {
        for j in 0..=lo.len() {
            if i > 0 && j > 0 && pitch(up[i - 1]) > pitch(lo[lo.len() - j]) {
                continue;
            }
            let mut moved = up[..i]
                .iter()
                .chain(&lo[lo.len() - j..])
                .map(|e| e.id)
                .collect::<Set<_>>();
            loop {
                let count = moved.len();
                for l in &p.links {
                    if l.kind == LinkKind::Tie && l.events.iter().any(|x| moved.contains(x)) {
                        moved.extend(&l.events);
                    }
                }
                if count == moved.len() {
                    break;
                }
            }
            if moved.iter().any(|id| before(b, event(p, *id).end)) {
                continue;
            }
            let mut notes = vec![];
            let mut groups = Map::<Id, (u8, u8)>::new();
            for &e in g {
                let s = usize::from(e.staff - 1) ^ usize::from(moved.contains(&e.id));
                let di =
                    step(letter(e).context("Ton")?).context("Stufe")? + 7 * shift(p, e.staff, e.at);
                notes.push((s, di));
                let pair = groups
                    .entry(e.chord.unwrap_or(e.id))
                    .or_insert((pitch(e), pitch(e)));
                pair.0 = pair.0.min(pitch(e));
                pair.1 = pair.1.max(pitch(e));
            }
            let split = g
                .iter()
                .filter_map(|e| {
                    e.chord
                        .filter(|root| moved.contains(root) != moved.contains(&e.id))
                })
                .collect::<Set<_>>();
            // A compact chord stays intact. A split needs a retained carrier.
            if split
                .iter()
                .any(|id| moved.contains(id) || groups[id].1 - groups[id].0 <= 12)
            {
                continue;
            }
            out.push(OptionRow {
                moved,
                notes,
                splits: split.len(),
            });
        }
    }
    Ok(out)
}
fn ink(row: &[(usize, i32)], clefs: [bool; 2], delta: [i32; 2]) -> [usize; 2] {
    let mut count = [[0; 2]; 2];
    for &(s, di) in row {
        let h = di - 7 * delta[s];
        let j = usize::from(h > if clefs[s] { 22 } else { 34 });
        count[s][j] = count[s][j].max(line_count(h, clefs[s]) as usize);
    }
    [
        count.iter().filter(|v| v[0].max(v[1]) > 3).count(),
        count.iter().flatten().sum(),
    ]
}
fn choose(p: &Plan, os: &[Span], a: Time, b: Time) -> Result<Path> {
    let only_signs = !os.iter().any(|o| o.bad && before(o.a, b) && before(a, o.b));
    let tied = stops(p);
    let mut attacks = p
        .events
        .iter()
        .filter(|e| pitched(e) && inside(e.at, a, b) && !tied.contains(&e.id))
        .collect::<Vec<_>>();
    ensure!(attacks.iter().all(|e| e.grace.is_none()), "Vorschlag");
    attacks.sort_by(|x, y| before(y.at, x.at).cmp(&before(x.at, y.at)));
    let start = [prior(p, 1, a).context("G")?, prior(p, 2, a).context("F")?];
    let last = [bass(p, 1, b).context("G")?, bass(p, 2, b).context("F")?];
    let mut best = Map::from([(
        State {
            bass: start,
            cut: [None; 2],
        },
        Path {
            cost: [0; 5],
            moved: Set::new(),
            cuts: Map::new(),
            signs: vec![],
        },
    )]);
    for g in attacks.chunk_by(|x, y| x.at == y.at) {
        let t = g[0].at;
        let opts = options(p, g, b)?;
        let lines = [0, 1].map(|s| {
            os.iter()
                .find(|o| o.s == s && !o.bad && inside(t, o.a, o.b))
        });
        let pulse = on_beat(p, t).context("Metrum")?;
        let fixed = p
            .events
            .iter()
            .filter(|e| pitched(e) && e.at == t && tied.contains(&e.id))
            .collect::<Vec<_>>();
        let mut next = Map::<State, Path>::new();
        for (prev, path) in &best {
            for mask in 0..if only_signs { 1 } else { 4 } {
                let mut cut = [None; 2];
                let mut delta = [0; 2];
                let mut starts = 0;
                let mut legal = true;
                for s in 0..2 {
                    if let Some(o) = lines[s] {
                        if prev.cut[s] == Some(o.id) {
                            cut[s] = Some(o.id)
                        } else if mask & (1 << s) != 0 {
                            if before(b, o.b)
                                || !before(o.a, t)
                                || p.events.iter().any(|e| {
                                    pitched(e)
                                        && usize::from(e.staff - 1) == s
                                        && before(e.at, t)
                                        && before(t, e.end)
                                })
                            {
                                legal = false;
                                break;
                            }
                            cut[s] = Some(o.id);
                            starts += 1;
                        } else {
                            delta[s] = o.d
                        }
                    } else if mask & (1 << s) != 0 {
                        legal = false;
                        break;
                    }
                }
                if !legal {
                    continue;
                }
                for cs in [[false, true], [false, false], [true, true], [true, false]] {
                    if fixed.iter().any(|e| {
                        let s = usize::from(e.staff - 1) ^ usize::from(path.moved.contains(&e.id));
                        let Some(f) = bass(p, e.staff, t) else {
                            return true;
                        };
                        let di = step(letter(e).unwrap()).unwrap()
                            + 7 * (shift(p, e.staff, t) - delta[s]);
                        line_count(di, cs[s]) > super::lines(e, f).max(3)
                    }) {
                        continue;
                    }
                    if (0..2).any(|s| delta[s] != 0 && cs[s] == (delta[s] > 0)) {
                        continue;
                    }
                    let key = State { bass: cs, cut };
                    let turns = (0..2).filter(|&s| cs[s] != prev.bass[s]).count();
                    for opt in &opts {
                        if only_signs && !opt.moved.is_empty() {
                            continue;
                        }
                        let [over, n] = ink(&opt.notes, cs, delta);
                        let mut cost = path.cost;
                        cost[0] += over;
                        // Every change costs one orientation. Off the pulse it also
                        // interrupts the beat, a second event in the same objective.
                        cost[1] += turns + usize::from(!opt.moved.is_empty());
                        if !pulse {
                            cost[1] += turns;
                        }
                        cost[2] += opt.splits + starts;
                        cost[3] += n;
                        cost[4] += opt.moved.len();
                        if next.get(&key).is_some_and(|x| x.cost <= cost) {
                            continue;
                        }
                        let mut w = path.clone();
                        w.cost = cost;
                        w.moved.extend(&opt.moved);
                        for s in 0..2 {
                            if let Some(id) = cut[s] {
                                w.cuts.entry(id).or_insert(t);
                            }
                            if cs[s] != prev.bass[s] {
                                w.signs.push((t, s as u8 + 1, cs[s]));
                            }
                        }
                        next.insert(key, w);
                    }
                }
            }
        }
        best = next;
    }
    best.into_iter()
        .map(|(state, mut path)| {
            for (s, c) in last.into_iter().enumerate() {
                if state.bass[s] != c {
                    path.cost[1] += 1;
                    path.signs.push((b, s as u8 + 1, c));
                }
            }
            path
        })
        .min_by_key(|v| v.cost)
        .context("Keine Lesart")
}
fn beam_link(k: &LinkKind) -> bool {
    matches!(k, LinkKind::Beam(_)) || matches!(k,LinkKind::Other(s) if s.starts_with("hook:"))
}
// An admitted beam supplies the rhythmic envelope. A new edge is allowed
// only between adjacent members, with no silent transit on a changed lane.
fn partition(old: &Plan, new: &mut Plan, moved: &Set<Id>) -> Result<Set<Id>> {
    let mut changed = Set::new();
    for l in &old.links {
        if l.kind == LinkKind::Beam(1) && l.events.iter().any(|id| moved.contains(id)) {
            changed.extend(l.events.iter().copied());
        }
    }
    if changed.is_empty() {
        return Ok(changed);
    }
    let mut next = old.links.iter().map(|l| l.id).max().unwrap_or_default();
    let mut links = vec![];
    for l in &new.links {
        if !beam_link(&l.kind) || !l.events.iter().any(|i| changed.contains(i)) {
            links.push(l.clone());
            continue;
        }
        // An isolated flag replaces the whole beam stack, including the hook.
        if matches!(l.kind, LinkKind::Other(_)) && l.events.len() == 1 {
            continue;
        }
        ensure!(
            matches!(l.kind, LinkKind::Beam(_)) && l.events.iter().all(|i| changed.contains(i)),
            "Unteilbarer Balkenhaken"
        );
        for part in l
            .events
            .chunk_by(|x, y| {
                let u = event(new, *x);
                let v = event(new, *y);
                u.staff == v.staff && u.voice == v.voice && u.bar == v.bar && u.end == v.at
            })
            .filter(|g| g.len() > 1)
        {
            next = next.checked_add(1).context("Balken-ID")?;
            links.push(Link {
                id: next,
                kind: l.kind.clone(),
                events: part.to_vec(),
            });
        }
    }
    new.links = links;
    for id in &changed {
        let levels = |p: &Plan| {
            p.links
                .iter()
                .filter_map(|l| {
                    if let LinkKind::Beam(k) = l.kind
                        && l.events.contains(id)
                    {
                        Some(k)
                    } else {
                        None
                    }
                })
                .collect::<Set<_>>()
        };
        let kept = levels(new);
        ensure!(
            kept.is_empty()
                || !old.links.iter().any(
                    |l| matches!(&l.kind,LinkKind::Other(k) if k.starts_with("hook:"))
                        && l.events.contains(id)
                ),
            "Haken benötigt eigenen Anschluss"
        );
        ensure!(
            kept.is_empty() || kept == levels(old),
            "Unvollständige Balkenebene"
        );
    }
    Ok(changed)
}
fn note_anchor(p: &Plan, t: Time) -> Result<&Event> {
    p.events
        .iter()
        .filter(|e| e.at == t && e.print_note.is_some() && e.chord.is_none() && e.grace.is_none())
        .min_by_key(|e| e.print_note)
        .context("Zeitanker")
}
fn read_window(old: &Plan, os: &[Span], a: Time, b: Time) -> Result<(Plan, usize, usize)> {
    let path = choose(old, os, a, b)?;
    let mut p = old.clone();
    let mut gone = Set::new();
    let mut shortened = Map::new();
    for l in &old.links {
        if let Some(o) = os.iter().find(|o| o.id == l.id) {
            if o.bad && before(o.a, b) && before(a, o.b) {
                ensure!(!before(o.a, a) && !before(b, o.b), "Fensterrand");
                gone.extend(l.events.iter().copied());
            } else if let Some(&t) = path.cuts.get(&l.id) {
                let id = *l.events.last().context("Linienende")?;
                ensure!(
                    before(event(old, l.events[l.events.len() - 2]).at, t),
                    "Fortsetzung"
                );
                shortened.insert(id, t);
            }
        }
    }
    p.links
        .retain(|l| !matches!(l.kind, LinkKind::Octave(_)) || !gone.contains(&l.events[0]));
    let doc = document(&old.print_xml)?;
    let notes = doc
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .collect::<Vec<_>>();
    let mut edits = vec![];
    let anchor = |t| -> Result<usize> {
        Ok(notes[note_anchor(old, t)?.print_note.context("Ordinal")?]
            .range()
            .start)
    };
    let mut dirs = doc.descendants().filter(|n| {
        n.has_tag_name("direction") && n.descendants().any(|c| c.has_tag_name("octave-shift"))
    });
    let mut signs = doc.descendants().filter(|n| n.has_tag_name("clef"));
    let mut pool = vec![];
    for e in &mut p.events {
        match &e.kind {
            EventKind::Other(k) if k.starts_with("octave:") => {
                let n = dirs.next().context("Oktavzeichen")?;
                if gone.contains(&e.id) {
                    edits.push((n.range(), String::new()));
                }
                if let Some(&t) = shortened.get(&e.id) {
                    let pos = old
                        .events
                        .iter()
                        .filter(|v| {
                            v.staff == e.staff
                                && v.at == t
                                && v.chord.is_none()
                                && v.grace.is_none()
                        })
                        .filter_map(|v| v.print_note)
                        .min()
                        .map(|i| notes[i].range().start)
                        .context("Linienende ohne Zeitanker")?;
                    edits.push((n.range(), String::new()));
                    edits.push((pos..pos, old.print_xml[n.range()].to_owned()));
                    e.bar = note_anchor(old, t)?.bar;
                    e.at = t;
                    e.end = t;
                }
            }
            EventKind::Clef(_) => {
                let n = signs.next().context("Schlüsselbestand")?;
                if inside(e.at, a, b) && e.at != old.measures[0].start {
                    let parent = n.parent().context("Attribute")?;
                    let all = parent.children().filter(|x| x.is_element()).count() == 1;
                    edits.push((if all { parent.range() } else { n.range() }, String::new()));
                    pool.push(e.id);
                    gone.insert(e.id);
                }
            }
            _ => {}
        }
    }
    ensure!(
        signs.next().is_none() && dirs.next().is_none(),
        "Zeichenzahl"
    );
    let mut serial = old
        .events
        .iter()
        .map(|e| e.id)
        .chain(old.links.iter().map(|l| l.id))
        .max()
        .context("Ereignis")?;
    for &(t, s, f) in &path.signs {
        if t == b
            && old
                .events
                .iter()
                .any(|e| e.at == t && e.staff == s && matches!(e.kind, EventKind::Clef(_)))
        {
            continue;
        }
        ensure!(t != old.measures[0].start, "Anfangsschlüssel");
        let mut sign = clef(old, s, t).context("Vorlage")?.clone();
        sign.id = if let Some(id) = pool.pop() {
            id
        } else {
            serial = serial.checked_add(1).context("ID")?;
            serial
        };
        let key = if f { "F4" } else { "G2" };
        sign.kind = EventKind::Clef(key.into());
        sign.at = t;
        sign.end = t;
        sign.bar = note_anchor(old, t)?.bar;
        let pos = anchor(t)?;
        edits.push((pos..pos, clef_xml(s, key)));
        if let Some(e) = p.events.iter_mut().find(|e| e.id == sign.id) {
            gone.remove(&sign.id);
            *e = sign;
        } else {
            p.events.push(sign);
        }
    }
    p.events.retain(|e| !gone.contains(&e.id));
    let mut parts = Map::<Id, Id>::new();
    for e in &mut p.events {
        if path.moved.contains(&e.id) {
            e.staff = 3 - e.staff;
            if let Some(root) = e.chord
                && !path.moved.contains(&root)
            {
                let id = *parts.entry(root).or_insert(e.id);
                e.chord = (e.id != id).then_some(id);
            }
        }
    }
    for e in p.events.iter().filter(|e| path.moved.contains(&e.id)) {
        ensure!(
            pitched(e) && inside(e.at, a, b) && !before(b, e.end),
            "Randbindung"
        );
        for v in p.events.iter().filter(|v| {
            e.staff == v.staff
                && e.id != v.id
                && before(e.at, v.end)
                && before(v.at, e.end)
                && v.chord.unwrap_or(v.id) != e.chord.unwrap_or(e.id)
        }) {
            ensure!(!pitched(v) || pitch(v) != pitch(e), "Einklang");
            ensure!(
                e.voice != v.voice || (!pitched(v) && v.kind != EventKind::Rest),
                "Stimmenkollision"
            );
        }
    }
    for l in &p.links {
        if !beam_link(&l.kind)
            && !matches!(l.kind, LinkKind::Octave(_))
            && l.events.iter().any(|id| path.moved.contains(id))
        {
            ensure!(
                l.kind == LinkKind::Tie && l.events.iter().all(|id| path.moved.contains(id)),
                "Fremdbindung"
            );
        }
    }
    let rebuilt = partition(old, &mut p, &path.moved)?;
    let mut written = Map::new();
    for e in p.events.iter().filter(|e| pitched(e) && inside(e.at, a, b)) {
        let prev = event(old, e.id);
        let adjustment = shift(old, prev.staff, prev.at) - shift(&p, e.staff, e.at);
        if adjustment != 0 {
            let w = letter(prev).context("Note")?;
            let oct = step(w).context("Stufe")? / 7 + adjustment;
            ensure!((0..=9).contains(&oct), "Oktavumfang");
            written.insert(e.id, format!("{}{oct}", &w[..w.len() - 1]));
        }
    }
    for e in &mut p.events {
        if let Some(w) = written.remove(&e.id)
            && let EventKind::Head { written, .. } = &mut e.kind
        {
            *written = w;
        }
        if !rebuilt.contains(&e.id) && !path.moved.contains(&e.id) {
            continue;
        }
        let n = notes[e.print_note.context("Note")?];
        let child = |k: &str| {
            n.children()
                .find(|x| x.has_tag_name(k))
                .context("Notenfeld")
        };
        if path.moved.contains(&e.id) {
            edits.push((
                child("staff")?.range(),
                format!("<staff>{}</staff>", e.staff),
            ));
            if parts.values().any(|r| *r == e.id) {
                let d = field(n, "duration")?.parse::<u64>()?;
                let at = n.range().start;
                edits.push((at..at, format!("<backup><duration>{d}</duration></backup>")));
                edits.push((child("chord")?.range(), String::new()));
            }
        }
        if rebuilt.contains(&e.id) {
            for beam in n.children().filter(|x| x.has_tag_name("beam")) {
                let level = beam.attribute("number").unwrap_or("1").parse::<u8>()?;
                let mut tag = String::new();
                if let Some(l) = p
                    .links
                    .iter()
                    .find(|l| l.kind == LinkKind::Beam(level) && l.events.contains(&e.id))
                {
                    let label = if l.events[0] == e.id {
                        "begin"
                    } else if l.events.last() == Some(&e.id) {
                        "end"
                    } else {
                        "continue"
                    };
                    tag = format!("<beam number=\"{level}\">{label}</beam>");
                }
                edits.push((beam.range(), tag));
            }
        }
    }
    edits.sort_by_key(|(r, _)| (r.start, r.end));
    let mut xml = String::new();
    let mut pos = 0;
    for (r, value) in edits {
        ensure!(pos <= r.start, "Doppelte XML-Änderung");
        xml.push_str(&old.print_xml[pos..r.start]);
        xml.push_str(&value);
        pos = r.end;
    }
    xml.push_str(&old.print_xml[pos..]);
    p.print_xml = xml;
    // Independently trace every new beam back to consecutive members of a
    // single old group of the same level. No edge may cross a new rest.
    for l in &p.links {
        if let LinkKind::Beam(k) = l.kind
            && l.events.iter().any(|id| rebuilt.contains(id))
        {
            ensure!(
                l.events.len() >= 2
                    && old.links.iter().any(|v| v.kind == LinkKind::Beam(k)
                        && v.events
                            .windows(l.events.len())
                            .any(|part| part == l.events)),
                "Balkenherkunft"
            );
            for pair in l.events.windows(2) {
                let x = event(&p, pair[0]);
                let y = event(&p, pair[1]);
                ensure!(
                    x.end == y.at && x.staff == y.staff && x.voice == y.voice && x.bar == y.bar,
                    "Balkenlücke"
                );
            }
        }
    }
    let mut witness = old.clone();
    witness.links.retain(|l| !beam_link(&l.kind));
    let mut ungrouped = p.clone();
    ungrouped.links.retain(|l| !beam_link(&l.kind));
    guard(&witness, &ungrouped)?;
    for s in [1, 2] {
        ensure!(bass(&p, s, b) == bass(old, s, b), "Schlüssel am Rand");
    }
    ensure!(
        spans(&p)?
            .iter()
            .all(|o| !o.bad || !before(o.a, b) || !before(a, o.b)),
        "Restlinie"
    );
    Ok((p, parts.len(), path.moved.len()))
}
pub(in super::super) fn apply(
    p: &mut Plan,
    info: &mut String,
    mut admit: impl FnMut(&Plan, usize) -> Result<()>,
) -> Result<usize> {
    let mut scope = windows(p, &spans(p)?);
    let primary = scope.len();
    scope.extend(dense(p, &scope));
    let mut split = 0;
    let mut total = 0;
    let mut ok = 0;
    for (i, &(a, b)) in scope.iter().enumerate() {
        let os = spans(p)?;
        match read_window(p, &os, a, b).and_then(|(q, n, m)| {
            if i >= primary {
                let changes = |v: &Plan| flips(v, 1, a, b) + flips(v, 2, a, b);
                ensure!(changes(&q) < changes(p), "Kein Schlüsselgewinn");
            }
            admit(&q, split + n)?;
            Ok((q, n, m))
        }) {
            Ok((next, n, m)) => {
                *p = next;
                split += n;
                total += m;
                ok += 1;
            }
            Err(e) => info.push_str(&format!(" M-Rückfall={e}")),
        }
    }
    info.push_str(&format!(" RegelM={ok}/{} Wechsel={total}", scope.len()));
    Ok(split)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t(n: i64) -> Time {
        Time::new(n, 1).unwrap()
    }
    fn e(id: Id, s: u8, n: i64, kind: EventKind) -> Event {
        Event {
            id,
            bar: 1,
            staff: s,
            voice: s.to_string(),
            at: t(n),
            end: t(n + 1),
            heads: vec![id],
            kind,
            print_note: None,
            visible: true,
            grace: None,
            chord: None,
        }
    }
    fn note(id: Id, s: u8, n: i64, midi: u8, name: &str) -> Event {
        e(
            id,
            s,
            n,
            EventKind::Head {
                midi,
                written: name.into(),
            },
        )
    }
    fn plan() -> Plan {
        Plan {
            shared_stems: Default::default(),
            source: vec![],
            bindings: vec![],
            measures: vec![Bar {
                id: 1,
                start: t(0),
                end: t(4),
            }],
            events: vec![
                e(1, 1, 0, EventKind::Clef("G2".into())),
                e(2, 2, 0, EventKind::Clef("F4".into())),
                e(3, 1, 0, EventKind::Meter("4/4".into())),
            ],
            links: vec![],
            warnings: vec![],
            master_xml: String::new(),
            print_xml: String::new(),
        }
    }
    fn add(p: &mut Plan, z: Id, n: i64) {
        p.events.extend([
            e(z, 2, n, EventKind::Other("octave:start".into())),
            e(z + 1, 2, n + 1, EventKind::Other("octave:stop".into())),
            note(z + 2, 2, n, 76, "E4"),
        ]);
        p.links.push(Link {
            id: z,
            kind: LinkKind::Octave(12),
            events: vec![z, z + 1],
        });
    }
    #[test]
    fn duplicate_anonymous_windows_are_independent() -> Result<()> {
        let mut p = plan();
        add(&mut p, 10, 1);
        let cost = choose(&p, &spans(&p)?, t(0), t(4))?.cost;
        assert_eq!(cost, [0, 1, 0, 0, 1]);
        p.measures.push(Bar {
            id: 23,
            start: t(4),
            end: t(8),
        });
        add(&mut p, 90, 5);
        for x in &mut p.events[6..] {
            x.bar = 23
        }
        p.events.reverse();
        let os = spans(&p)?;
        let all = windows(&p, &os);
        assert_eq!(all.len(), 2);
        for (a, b) in all {
            assert_eq!(choose(&p, &os, a, b)?.cost, cost);
        }
        Ok(())
    }
    #[test]
    fn simultaneous_opposite_lines_need_one_transaction() -> Result<()> {
        let mut p = plan();
        add(&mut p, 10, 1);
        p.events.extend([
            e(20, 1, 1, EventKind::Other("octave:start".into())),
            e(21, 1, 2, EventKind::Other("octave:stop".into())),
            note(22, 1, 1, 40, "E3"),
        ]);
        p.links.push(Link {
            id: 20,
            kind: LinkKind::Octave(-12),
            events: vec![20, 21],
        });
        let os = spans(&p)?;
        assert_eq!(windows(&p, &os).len(), 1);
        let path = choose(&p, &os, t(0), t(4))?;
        assert_eq!(path.moved, Set::from([12, 22]));
        Ok(())
    }
    #[test]
    fn overlapping_clef_returns_form_a_single_phrase() {
        let mut p = plan();
        for (id, n, k) in [(7, 1, "F4"), (8, 2, "G2"), (9, 3, "F4")] {
            p.events.push(e(id, 1, n, EventKind::Clef(k.into())));
        }
        p.events.reverse();
        assert_eq!(dense(&p, &[]), vec![(t(0), t(4))]);
        p.events.retain(|e| e.id != 9);
        assert!(dense(&p, &[]).is_empty());
    }
    #[test]
    fn shared_ledgers_are_not_charged_twice() {
        assert_eq!(
            ink(&[(0, 40), (0, 42), (0, 26)], [false, true], [0, 0]),
            [0, 4]
        );
        assert_eq!(ink(&[(0, 46)], [false, true], [0, 0]), [1, 4]);
    }
    #[test]
    fn compact_chord_and_tied_boundary_stay_whole() -> Result<()> {
        let mut p = plan();
        let r = note(10, 2, 1, 60, "C4");
        let mut u = note(11, 2, 1, 67, "G4");
        u.chord = Some(10);
        p.events
            .extend([r.clone(), u.clone(), note(12, 2, 4, 67, "G4")]);
        let opts = options(&p, &[&r, &u], t(4))?;
        assert_eq!(opts.len(), 2);
        assert!(opts.iter().all(|o| o.splits == 0));
        p.links.push(Link {
            id: 30,
            kind: LinkKind::Tie,
            events: vec![11, 12],
        });
        assert!(
            options(&p, &[&r, &u], t(4))?
                .iter()
                .all(|o| o.moved.is_empty())
        );
        Ok(())
    }
    #[test]
    fn partition_never_bridges_a_gap_or_changes_ties() -> Result<()> {
        let mut p = plan();
        for (i, n) in [0, 1, 3, 4].into_iter().enumerate() {
            p.events.push(note(10 + i as u64, 1, n, 60, "C4"))
        }
        p.links.push(Link {
            id: 20,
            kind: LinkKind::Beam(1),
            events: vec![10, 11, 12, 13],
        });
        p.links.push(Link {
            id: 21,
            kind: LinkKind::Tie,
            events: vec![10, 11],
        });
        let mut q = p.clone();
        for n in &mut q.events[3..] {
            n.staff = 2;
        }
        partition(&p, &mut q, &Set::from([10, 11, 12, 13]))?;
        assert_eq!(q.links.len(), 3);
        assert!(q.links.contains(&p.links[1]));
        assert!(q.links.iter().all(|l| l.events.len() == 2));
        Ok(())
    }
    #[test]
    fn missing_witness_leaves_original_window_intact() -> Result<()> {
        let mut p = plan();
        add(&mut p, 10, 1);
        let old = p.clone();
        let mut info = String::new();
        assert_eq!(apply(&mut p, &mut info, |_, _| Ok(()))?, 0);
        assert!(info.contains("Rückfall"));
        assert_eq!(p.events, old.events);
        assert_eq!(p.links, old.links);
        Ok(())
    }

    #[test]
    fn rejected_engraving_rolls_back_notes_links_and_xml() -> Result<()> {
        let mut p = plan();
        add(&mut p, 10, 1);
        p.events[5].print_note = Some(0);
        p.print_xml=r#"<measure><attributes><clef number="1"/><clef number="2"/></attributes><direction><octave-shift type="down"/></direction><note><staff>2</staff></note><direction><octave-shift type="stop"/></direction></measure>"#.into();
        let baseline = p.clone();
        let mut info = String::new();
        let mut invoked = false;
        apply(&mut p, &mut info, |plan, n| {
            invoked = true;
            assert_eq!(n, 0);
            assert!(plan.links.is_empty());
            assert_eq!(event(plan, 12).staff, 1);
            assert_eq!(letter(event(plan, 12)), Some("E5"));
            bail!("Kollision")
        })?;
        assert!(invoked && info.contains("Kollision"));
        assert_eq!(p.events, baseline.events);
        assert_eq!(p.links, baseline.links);
        assert_eq!(p.print_xml, baseline.print_xml);
        Ok(())
    }
    #[test]
    fn continuation_has_no_independent_attack() -> Result<()> {
        let mut p = plan();
        add(&mut p, 10, 1);
        p.events[3].staff = 1;
        p.events[4].staff = 1;
        p.events[4].at = t(3);
        p.events[5].staff = 1;
        p.events.push(note(13, 1, 2, 100, "E6"));
        assert!(!spans(&p)?[0].bad);
        p.links.push(Link {
            id: 15,
            kind: LinkKind::Tie,
            events: vec![12, 13],
        });
        assert!(spans(&p)?[0].bad);
        Ok(())
    }
    #[test]
    fn a_line_must_help_and_fit_every_later_clef() -> Result<()> {
        let mut p = plan();
        add(&mut p, 10, 1);
        for e in &mut p.events[3..] {
            e.staff = 1;
        }
        p.events[4].at = t(3);
        // Both notes read well without the line.
        p.events.push(note(13, 1, 2, 76, "E4"));
        assert!(spans(&p)?[0].bad);
        p.events[6] = note(13, 1, 2, 100, "E6");
        assert!(!spans(&p)?[0].bad);
        // The clef turns under the line: 8va does not belong to the bass.
        p.events.push(e(14, 1, 2, EventKind::Clef("F4".into())));
        assert!(spans(&p)?[0].bad);
        Ok(())
    }
    #[test]
    fn isolated_short_note_loses_beam_and_hook_together() -> Result<()> {
        let mut p = plan();
        p.events
            .extend([note(11, 2, 0, 45, "A2"), note(12, 2, 1, 79, "G5")]);
        p.links.push(Link {
            id: 20,
            kind: LinkKind::Beam(1),
            events: vec![11, 12],
        });
        p.links.push(Link {
            id: 21,
            kind: LinkKind::Other("hook:2:forward".into()),
            events: vec![11],
        });
        let mut q = p.clone();
        q.events[4].staff = 1;
        let rebuilt = partition(&p, &mut q, &Set::from([12]))?;
        assert_eq!(rebuilt, Set::from([11, 12]));
        assert!(q.links.is_empty());
        Ok(())
    }
}
