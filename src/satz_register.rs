//! Terminal two-staff reading. Only the engraved staff can change. Every
//! fragment keeps its source, attack, duration and sounding spelling.
use super::*;
#[path="satz_halsrichtung.rs"]
pub(super) mod halsrichtung;
#[path="satz_hals_teilen.rs"]
pub(super) mod hals_teilen;
#[path="satz_pausen.rs"]
pub(super) mod pausen;
#[path="satz_regel_d.rs"]
pub(super) mod regel_d;
#[path="satz_regel_e.rs"]
pub(super) mod regel_e;
#[path="satz_regel_m.rs"]
pub(super) mod regel_m;
#[path="satz_regel_o.rs"]
pub(super) mod regel_o;
#[path="satz_regel_r.rs"]
pub(super) mod regel_r;
#[path="satz_regel_v.rs"]
pub(super) mod regel_v;
#[path="satz_regel_x.rs"]
pub(super) mod regel_x;

fn before(a: Time, b: Time) -> bool {
    i128::from(a.num) * i128::from(b.den) < i128::from(b.num) * i128::from(a.den)
}
fn inside(t: Time, a: Time, b: Time) -> bool {
    !before(t, a) && before(t, b)
}
fn pitched(e: &Event) -> bool {
    matches!(e.kind, EventKind::Head { .. })
}
fn line_count(step: i32, bass: bool) -> i32 {
    ((step - if bass { 22 } else { 34 }).abs() / 2 - 2).max(0)
}
fn step(w: &str) -> Option<i32> {
    let mut c = w.chars();
    Some("CDEFGAB".find(c.next()?)? as i32 + 7 * c.next_back()?.to_digit(10)? as i32)
}
fn clef(p: &Plan, s: u8, t: Time) -> Option<&Event> {
    p.events
        .iter()
        .filter(|e| e.staff == s && !before(t, e.at) && matches!(e.kind, EventKind::Clef(_)))
        .max_by(|a, b| before(b.at, a.at).cmp(&before(a.at, b.at)))
}
fn bass(p: &Plan, s: u8, t: Time) -> Option<bool> {
    match &clef(p, s, t)?.kind {
        EventKind::Clef(k) if k == "F4" => Some(true),
        EventKind::Clef(k) if k == "G2" => Some(false),
        _ => None,
    }
}
fn event(p: &Plan, id: Id) -> &Event {
    p.events
        .iter()
        .find(|e| e.id == id)
        .expect("admitted event")
}
fn shift(p: &Plan, s: u8, t: Time) -> i32 {
    for l in &p.links {
        if let LinkKind::Octave(n) = l.kind {
            let a = event(p, l.events[0]);
            if a.staff == s && inside(t, a.at, event(p, *l.events.last().unwrap()).at) {
                return i32::from(n) / 12;
            }
        }
    }
    0
}
fn letter(e: &Event) -> Option<&str> {
    if let EventKind::Head { written, .. } = &e.kind {
        Some(written)
    } else {
        None
    }
}
fn lines(e: &Event, f: bool) -> i32 {
    line_count(step(letter(e).unwrap()).unwrap(), f)
}
fn locked(p: &Plan, ids: &Set<Id>) -> bool {
    p.links.iter().any(|l| {
        !matches!(l.kind, LinkKind::Octave(_))
            && l.events.iter().any(|i| ids.contains(i))
            && (l.events.iter().any(|i| !ids.contains(i))
                || !matches!(
                    l.kind,
                    LinkKind::Beam(_) | LinkKind::Tie | LinkKind::Other(_)
                ))
    })
}

#[derive(Default)]
struct Reading {
    // IDs, never pitch ranges or bar numbers, carry the transaction.
    moved: Set<Id>,
    detached: Set<Id>,
    removed: Set<Id>,
    delayed: Map<Id, Id>,
    changed: Map<Id, String>,
    swaps: Map<Id, String>,
}
fn extreme(p: &Plan, x: &mut Reading) -> Result<()> {
    // If a treble change below is immediately followed by deep bass,
    // test deferring it to the first free attack beyond the held bass.
    for sign in p
        .events
        .iter()
        .filter(|e| e.staff == 2 && e.kind == EventKind::Clef("G2".into()))
    {
        let prior = p
            .events
            .iter()
            .filter(|e| {
                e.staff == 2 && before(e.at, sign.at) && matches!(e.kind, EventKind::Clef(_))
            })
            .max_by(|a, b| before(b.at, a.at).cmp(&before(a.at, b.at)));
        if !prior.is_some_and(|e| matches!(&e.kind,EventKind::Clef(k) if k=="F4")) {
            continue;
        }
        let end = p
            .events
            .iter()
            .filter(|e| {
                e.staff == 2 && before(sign.at, e.at) && matches!(e.kind, EventKind::Clef(_))
            })
            .map(|e| e.at)
            .reduce(|a, b| if before(a, b) { a } else { b })
            .unwrap_or(p.measures.last().context("bars")?.end);
        let deep = |e: &Event| pitched(e) && lines(e, false) > 5 && lines(e, true) <= 3;
        let Some(stop) = p
            .events
            .iter()
            .filter(|e| e.staff == 2 && inside(e.at, sign.at, end) && deep(e))
            .map(|e| e.end)
            .reduce(|a, b| if before(a, b) { b } else { a })
        else {
            continue;
        };
        let Some(next) = p
            .events
            .iter()
            .filter(|e| {
                e.staff == 2
                    && inside(e.at, stop, end)
                    && pitched(e)
                    && e.chord.is_none()
                    && e.grace.is_none()
            })
            .min_by(|a, b| {
                before(b.at, a.at)
                    .cmp(&before(a.at, b.at))
                    .then(a.print_note.cmp(&b.print_note))
            })
        else {
            continue;
        };
        let window = |e: &Event| inside(e.at, sign.at, next.at);
        if p.events.iter().any(|e| {
            pitched(e)
                && ((e.staff == 2 && before(e.at, sign.at) && before(sign.at, e.end))
                    || (window(e)
                        && (e.grace.is_some()
                            || !e.visible
                            || before(next.at, e.end)
                            || shift(p, e.staff, e.at) != 0
                            || bass(p, 1, e.at) != Some(false))))
        }) {
            continue;
        }
        let mut moved = Set::new();
        let mut split = Set::new();
        let mut ok = true;
        for e in p.events.iter().filter(|e| window(e) && pitched(e)) {
            if e.staff == 1 && deep(e) {
                if e.chord.is_none()
                    || p.events
                        .iter()
                        .any(|j| j.chord == e.chord && j.id != e.id && j.print_note > e.print_note)
                {
                    ok = false;
                    break;
                }
                moved.insert(e.id);
                split.insert(e.id);
            } else if e.staff == 2 && lines(e, true) > 3 {
                let root = e.chord.unwrap_or(e.id);
                for j in p
                    .events
                    .iter()
                    .filter(|j| j.id == root || j.chord == Some(root))
                {
                    if lines(j, false) > 3 {
                        ok = false
                    }
                    moved.insert(j.id);
                }
            }
        }
        if !ok
            || locked(p, &moved)
            || p.links
                .iter()
                .any(|l| l.events.iter().any(|id| split.contains(id)))
        {
            continue;
        }
        x.delayed.insert(sign.id, next.id);
        x.moved.extend(moved);
        x.detached.extend(split);
    }
    Ok(())
}

fn octaves(p: &Plan, x: &mut Reading) -> Result<()> {
    let tails = p
        .links
        .iter()
        .filter(|l| l.kind == LinkKind::Tie)
        .flat_map(|l| l.events.iter().skip(1).copied())
        .collect::<Set<_>>();
    for l in &p.links {
        let LinkKind::Octave(delta) = l.kind else {
            continue;
        };
        let start = event(p, l.events[0]);
        let end = event(p, *l.events.last().context("octave")?).at;
        let s = start.staff;
        let other = 3 - s;
        let row = p
            .events
            .iter()
            .filter(|e| pitched(e) && e.staff == s && inside(e.at, start.at, end))
            .collect::<Vec<_>>();
        let mut onsets = row.iter().filter(|e| !tails.contains(&e.id)).map(|e| e.at);
        let first = onsets.next();
        let single = !onsets.any(|t| Some(t) != first);
        let Some(f) = bass(p, s, start.at) else {
            continue;
        };
        if !single && f != (delta > 0) {
            continue;
        }
        let ids = row.iter().map(|e| e.id).collect::<Set<_>>();
        if x.moved.iter().any(|id| {
            let e = event(p, *id);
            e.staff == other && inside(e.at, start.at, end)
        }) || row.is_empty()
            || row.iter().any(|e| {
                !e.visible || e.grace.is_some() || before(end, e.end) || x.moved.contains(&e.id)
            })
            || p.events.iter().any(|e| {
                e.staff == s && pitched(e) && before(e.at, start.at) && before(start.at, e.end)
            })
        {
            continue;
        }
        let shift_by = i32::from(delta) / 12;
        let mut spelled = Map::new();
        for e in &row {
            let w = letter(e).context("pitch")?;
            let n = step(w).context("octave spelling")? / 7 + shift_by;
            ensure!((0..=9).contains(&n), "octave range");
            spelled.insert(e.id, format!("{}{n}", &w[..w.len() - 1]));
        }
        // Keep a connected beam or tie intact. Try relocating the entire
        // group first, then a pair of boundary clefs for longer phrases.
        if let Some((group, dest)) = transfer(p, x, &ids, s, &spelled) {
            x.moved.extend(group);
            spelled = dest;
        } else if !single
            && l.events.len() == 2
            && !p.events.iter().any(|e| {
                e.staff == s
                    && matches!(e.kind, EventKind::Clef(_))
                    && !before(e.at, start.at)
                    && !before(end, e.at)
            })
            && row
                .iter()
                .all(|e| line_count(step(&spelled[&e.id]).unwrap(), !f) <= 3)
        {
            x.swaps.insert(start.id, if f { "G2" } else { "F4" }.into());
            x.swaps
                .insert(l.events[1], if f { "F4" } else { "G2" }.into());
        } else {
            continue;
        }
        x.changed.extend(spelled);
        x.removed.extend(&l.events);
    }
    Ok(())
}
pub(super) fn padding(p: &Plan) -> Result<Set<Id>> {
    let d = scale(p).context("Pausenraster")?;
    let tick = |t: Time| i128::from(t.num) * (d / i128::from(t.den));
    let mut unit = None;
    let mut omit = Set::new();
    let doc = document(&p.print_xml)?;
    let notes = doc
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .collect::<Vec<_>>();
    for bar in &p.measures {
        let all = p
            .events
            .iter()
            .filter(|e| e.bar == bar.id)
            .collect::<Vec<_>>();
        for e in &all {
            if let EventKind::Meter(m) = &e.kind {
                unit = beat(m, d)
            }
        }
        let Some(len) = unit else { continue };
        for s in 1..=2 {
            let row = all
                .iter()
                .copied()
                .filter(|e| e.staff == s && e.print_note.is_some())
                .collect::<Vec<_>>();
            let Some(main) = row.iter().filter_map(|e| e.voice.parse::<u16>().ok()).min() else {
                continue;
            };
            let primary = main.to_string();
            for e in &row {
                if e.kind != EventKind::Rest
                    || !e.visible
                    || e.voice == primary
                    || e.grace.is_some()
                    || e.chord.is_some()
                    || tick(e.end) - tick(e.at) != len
                    || (tick(e.at) - tick(bar.start)) % len != 0
                    || (e.at == bar.start && e.end == bar.end)
                    || p.links.iter().any(|l| l.events.contains(&e.id))
                {
                    continue;
                }
                let n = notes[e.print_note.context("ordinal")?];
                if !n.children().filter(|x| x.is_element()).all(|x| {
                    matches!(
                        x.tag_name().name(),
                        "duration" | "voice" | "type" | "dot" | "staff"
                    ) || x.has_tag_name("rest")
                        && x.attributes().len() == 0
                        && x.children().filter(|q| q.is_element()).all(|q| {
                            matches!(q.tag_name().name(), "display-step" | "display-octave")
                        })
                }) {
                    continue;
                }
                // A complete idle beat before a secondary lane enters or after
                // it has ended. Never silence the gap between two sounding runs.
                let mut left = false;
                let mut right = false;
                for j in row.iter().filter(|j| j.voice == e.voice && pitched(j)) {
                    left |= !before(e.at, j.end);
                    right |= !before(j.at, e.end);
                }
                if left == right
                    || row.iter().any(|j| {
                        j.voice == e.voice
                            && j.id != e.id
                            && before(j.at, e.end)
                            && before(e.at, j.end)
                    })
                {
                    continue;
                }
                let mut cursor = e.at;
                while before(cursor, e.end) {
                    let Some(j) = row.iter().find(|j| {
                        j.visible
                            && j.voice == primary
                            && j.grace.is_none()
                            && j.chord.is_none()
                            && inside(cursor, j.at, j.end)
                    }) else {
                        break;
                    };
                    cursor = j.end;
                }
                if !before(cursor, e.end) {
                    omit.insert(e.id);
                }
            }
        }
    }
    Ok(omit)
}
fn clef_xml(st: u8, k: &str) -> String {
    format!(
        "<attributes><clef number=\"{st}\"><sign>{}</sign><line>{}</line></clef></attributes>",
        &k[..1],
        &k[1..]
    )
}
pub(super) fn apply(p: &mut Plan, info: &mut String) -> Result<usize> {
    let old = p.clone();
    let mut x = Reading::default();
    extreme(p, &mut x)?;
    octaves(p, &mut x)?;
    let doc = document(&p.print_xml)?;
    let mut edits = Vec::new();
    let notes = doc
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .collect::<Vec<_>>();
    let mut marks = p
        .events
        .iter()
        .filter(|e| matches!(&e.kind,EventKind::Other(k)if k.starts_with("octave:")));
    for n in doc.descendants().filter(|n| {
        n.has_tag_name("direction") && n.descendants().any(|q| q.has_tag_name("octave-shift"))
    }) {
        let m = marks.next().context("missing octave")?;
        if x.removed.contains(&m.id) {
            edits.push((
                n.range(),
                x.swaps
                    .get(&m.id)
                    .map(|k| clef_xml(m.staff, k))
                    .unwrap_or_default(),
            ));
        }
    }
    ensure!(marks.next().is_none(), "octave inventory");
    let mut signs = p
        .events
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Clef(_)));
    for n in doc.descendants().filter(|n| n.has_tag_name("clef")) {
        let m = signs.next().context("missing clef")?;
        if let Some(id) = x.delayed.get(&m.id) {
            let a = n.parent().context("attributes")?;
            ensure!(
                field(n, "sign")? == "G" && n.attribute("number") == Some("2"),
                "clef identity"
            );
            let at = notes[event(p, *id).print_note.context("ordinal")?]
                .range()
                .start;
            edits.push((at..at, clef_xml(m.staff, "G2")));
            edits.push((
                if a.children().filter(|q| q.is_element()).count() == 1 {
                    a.range()
                } else {
                    n.range()
                },
                String::new(),
            ));
        }
    }
    let voice = (3..=u16::MAX)
        .map(|i| i.to_string())
        .find(|v| !p.events.iter().any(|e| e.voice == *v))
        .context("free voice")?;
    for id in &x.moved {
        let e = event(p, *id);
        let n = notes[e.print_note.context("note")?];
        let child = |k: &str| n.children().find(|q| q.has_tag_name(k)).context("field");
        edits.push((
            child("staff")?.range(),
            format!("<staff>{}</staff>", 3 - e.staff),
        ));
        if x.detached.contains(id) {
            let d = field(n, "duration")?.parse::<u64>()?;
            let at = n.range().start;
            edits.push((at..at, format!("<backup><duration>{d}</duration></backup>")));
            edits.push((child("chord")?.range(), String::new()));
            edits.push((child("voice")?.range(), format!("<voice>{voice}</voice>")));
        }
    }
    edits.sort_by_key(|(r, _)| (r.start, r.end));
    let mut xml = String::new();
    let mut pos = 0;
    for (r, value) in edits {
        ensure!(pos <= r.start, "register overlap");
        xml.push_str(&p.print_xml[pos..r.start]);
        xml.push_str(&value);
        pos = r.end;
    }
    xml.push_str(&p.print_xml[pos..]);
    let mut targets = Map::new();
    for (&id, &to) in &x.delayed {
        let a = event(p, to);
        targets.insert(id, (a.at, a.bar));
    }
    for e in &mut p.events {
        if let Some(&(t, b)) = targets.get(&e.id) {
            e.at = t;
            e.end = t;
            e.bar = b;
        }
        if let Some(c) = x.swaps.get(&e.id) {
            e.kind = EventKind::Clef(c.clone());
            e.voice.clear();
        }
        if x.moved.contains(&e.id) {
            e.staff = 3 - e.staff
        }
        if x.detached.contains(&e.id) {
            e.voice.clone_from(&voice);
            e.chord = None;
        }
        if let Some(w) = x.changed.get(&e.id)
            && let EventKind::Head { written, .. } = &mut e.kind
        {
            written.clone_from(w)
        }
    }
    p.events
        .retain(|e| !x.removed.contains(&e.id) || x.swaps.contains_key(&e.id));
    p.links
        .retain(|l| !matches!(l.kind, LinkKind::Octave(_)) || !x.removed.contains(&l.events[0]));
    p.print_xml = xml;
    info.push_str(&format!(
        " moved={} delayed={} octave_anchors_removed={} clefs={}",
        x.moved.len(),
        x.delayed.len(),
        x.removed.len(),
        x.swaps.len()
    ));
    guard(&old, p)?;
    Ok(x.detached.len())
}
// Full primary beams are indivisible. A change of staff may include
// neighbouring chord attacks when all fit in the receiving register.
// A whole-group transfer may not put two same-sided beams inside
// one another. Stem hints come from the already bound print notes.
fn nested_transfer(p:&Plan, group:&Set<Id>, target:u8)->Option<bool>{
 let beams=p.links.iter().filter(|l|l.kind==LinkKind::Beam(1)).collect::<Vec<_>>();
 for l in beams.iter().filter(|l|l.events.iter().any(|i|group.contains(i))){
  let a=event(p,l.events[0]);let b=event(p,*l.events.last()?);
  for other in &beams{
   let c=event(p,other.events[0]);let d=event(p,*other.events.last()?);
   if c.staff!=target||c.bar!=a.bar||!before(a.at,d.at)||!before(c.at,b.at){continue}
   if (before(a.at,c.at)&&before(b.at,d.at))||(before(c.at,a.at)&&before(d.at,b.at)){continue}
   let doc=document(&p.print_xml).ok()?;
   let notes=doc.descendants().filter(|n|n.has_tag_name("note")).collect::<Vec<_>>();
   let stem=|e:&Event|notes.get(e.print_note?)?.children().find(|x|x.has_tag_name("stem"))?.text();
   if stem(a).is_none()||stem(c).is_none()||stem(a)==stem(c){return Some(true)}
  }
 }
 Some(false)
}
fn transfer(
    p: &Plan,
    x: &Reading,
    ids: &Set<Id>,
    s: u8,
    spelled: &Map<Id, String>,
) -> Option<(Set<Id>, Map<Id, String>)> {
    let other = 3 - s;
    let mut group = ids.clone();
    for l in &p.links {
        if l.kind == LinkKind::Beam(1) && l.events.iter().any(|id| ids.contains(id)) {
            group.extend(&l.events);
        }
    }
    for e in &p.events {
        if e.chord.is_some_and(|id| group.contains(&id)) {
            group.insert(e.id);
        }
    }
    // A rest can bridge two beam anchors without being a link
    // member. A pitch-only move would leave that bridge behind.
    if nested_transfer(p,&group,other)? || locked(p, &group)
        || p.links.iter().any(|l| {
            matches!(l.kind, LinkKind::Beam(_))
                && l.events.iter().any(|i| group.contains(i))
                && l.events
                    .windows(2)
                    .any(|w| event(p, w[0]).end != event(p, w[1]).at)
        })
    {
        return None;
    }
    let mut dest = Map::new();
    for &id in &group {
        let e = event(p, id);
        if e.staff != s
            || e.grace.is_some()
            || !e.visible
            || x.moved.contains(&id)
            || (!ids.contains(&id) && shift(p, s, e.at) != 0)
        {
            return None;
        }
        let w = spelled.get(&id).map(String::as_str).or_else(|| letter(e))?;
        let offset = shift(p, other, e.at);
        let n = step(w)? / 7 - offset;
        if !(0..=9).contains(&n) || line_count(step(w)? - 7 * offset, bass(p, other, e.at)?) > 3 {
            return None;
        }
        if p.events.iter().any(|a|a.staff==other&&before(a.at,e.end)&&(
 (before(e.at,a.end)&&(a.voice==e.voice||matches!((&a.kind,&e.kind),(EventKind::Head{midi:m,..},EventKind::Head{midi:n,..}) if m==n)))||
 (before(e.at,a.at)&&matches!(&a.kind,EventKind::Other(k)if k.starts_with("octave:"))))){return None}
        // Do not move into a projected key/shift that will disappear.
        if p.links.iter().any(|l| {
            matches!(l.kind, LinkKind::Octave(_))
                && x.removed.contains(&l.events[0])
                && event(p, l.events[0]).staff == other
                && inside(
                    e.at,
                    event(p, l.events[0]).at,
                    event(p, *l.events.last().unwrap()).at,
                )
        }) {
            return None;
        }
        dest.insert(id, format!("{}{n}", &w[..w.len() - 1]));
    }
    Some((group, dest))
}
fn guard(old: &Plan, new: &Plan) -> Result<()> {
    let before_heads = old
        .events
        .iter()
        .filter(|e| pitched(e))
        .map(|e| (e.id, e))
        .collect::<Map<_, _>>();
    ensure!(
        new.events.iter().filter(|e| pitched(e)).count() == before_heads.len(),
        "Kopfzahl"
    );
    let positions = |p: &Plan| {
        let mut table = Map::new();
        for link in &p.links {
            if let LinkKind::Octave(n) = link.kind {
                let a = event(p, link.events[0]);
                let end = event(p, *link.events.last().unwrap()).at;
                for e in p
                    .events
                    .iter()
                    .filter(|e| pitched(e) && e.staff == a.staff && inside(e.at, a.at, end))
                {
                    ensure!(
                        !before(end, e.end) && table.insert(e.id, i32::from(n) / 12).is_none(),
                        "Überlappende Oktave"
                    );
                }
            }
        }
        Ok::<_, anyhow::Error>(table)
    };
    let a = positions(old)?;
    let b = positions(new)?;
    let spelling = |e: &Event, m: &Map<Id, i32>| -> Result<(String, i32, u8)> {
        let EventKind::Head { written, midi } = &e.kind else {
            bail!("Ton")
        };
        Ok((
            written[..written.len() - 1].to_owned(),
            step(written).context("Stufe")? + 7 * m.get(&e.id).copied().unwrap_or(0),
            *midi,
        ))
    };
    for e in new.events.iter().filter(|e| pitched(e)) {
        let v = before_heads.get(&e.id).context("Quellkopf")?;
        ensure!(
            (e.bar, e.at, e.end, &e.heads, e.visible, e.grace)
                == (v.bar, v.at, v.end, &v.heads, v.visible, v.grace)
                && spelling(v, &a)? == spelling(e, &b)?,
            "Registerbindung {}",
            e.id
        );
        let f = bass(old, v.staff, v.at);
        let g = bass(new, e.staff, e.at);
        if f != g || e.staff != v.staff || e.kind != v.kind {
            ensure!(
                lines(e, g.context("Zielschlüssel")?)
                    <= lines(v, f.context("Quellschlüssel")?).max(3),
                "Zusätzliche Hilfslinien {}",
                e.id
            );
        }
    }
    ensure!(
        old.links
            .iter()
            .filter(|l| !matches!(l.kind, LinkKind::Octave(_)))
            .map(|l| (&l.kind, &l.events))
            .eq(new
                .links
                .iter()
                .filter(|l| !matches!(l.kind, LinkKind::Octave(_)))
                .map(|l| (&l.kind, &l.events))),
        "Bindung oder Balkengruppe geändert"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t(n: i64) -> Time {
        Time::new(n, 1).unwrap()
    }
    fn head(id: Id, staff: u8, v: &str, a: i64, b: i64, w: &str) -> Event {
        Event {
            id,
            bar: 1,
            staff,
            voice: v.into(),
            at: t(a),
            end: t(b),
            heads: vec![id],
            kind: EventKind::Head {
                midi: 60,
                written: w.into(),
            },
            visible: true,
            print_note: None,
            chord: None,
            grace: None,
        }
    }
    fn score() -> Plan {
        let mut p = Plan {
            shared_stems: Default::default(),
            source: vec![],
            bindings: vec![],
            measures: vec![Bar {
                id: 1,
                start: t(0),
                end: t(4),
            }],
            events: vec![],
            links: vec![],
            warnings: vec![],
            master_xml: String::new(),
            print_xml: String::new(),
        };
        for (id, s, k) in [
            (1, 1, EventKind::Clef("G2".into())),
            (2, 2, EventKind::Clef("F4".into())),
            (3, 1, EventKind::Meter("4/4".into())),
        ] {
            let mut e = head(id, s, "", 0, 0, "");
            e.heads.clear();
            e.kind = k;
            p.events.push(e);
        }
        p
    }
    #[test]
    fn ledger_edges_and_written_alterations() {
        assert_eq!(step("B1"), Some(13));
        assert_eq!(step("Bbb1"), Some(13));
        assert_eq!((line_count(13, false), line_count(13, true)), (8, 2));
        assert_eq!((line_count(39, false), line_count(40, false)), (0, 1));
    }
    #[test]
    fn same_time_clef_precedes_head_and_stop_is_exclusive() {
        let mut p = score();
        let mut e = head(4, 2, "", 1, 1, "");
        e.kind = EventKind::Clef("G2".into());
        p.events.push(e);
        assert_eq!(bass(&p, 2, t(0)), Some(true));
        assert_eq!(bass(&p, 2, t(1)), Some(false));
        assert!(inside(t(1), t(1), t(2)));
        assert!(!inside(t(2), t(1), t(2)));
    }
    #[test]
    fn beam_with_intervening_rest_stays_on_its_staff() {
        let mut p = score();
        let mut r = head(5, 1, "1", 1, 2, "");
        r.kind = EventKind::Rest;
        r.heads.clear();
        p.events
            .extend([head(4, 1, "1", 0, 1, "C4"), r, head(6, 1, "1", 2, 3, "D4")]);
        p.links.push(Link {
            id: 1,
            kind: LinkKind::Beam(1),
            events: vec![4, 6],
        });
        assert!(transfer(&p, &Reading::default(), &Set::from([4]), 1, &Map::new()).is_none());
    }
    #[test]
    fn transfer_keeps_beam_whole_or_declines() {
        let mut p = score();
        p.events
            .extend([head(4, 1, "1", 0, 1, "C4"), head(5, 1, "1", 1, 2, "D4")]);
        p.links.push(Link {
            id: 1,
            kind: LinkKind::Beam(1),
            events: vec![4, 5],
        });
        let try_it = |p: &Plan| transfer(p, &Reading::default(), &Set::from([4]), 1, &Map::new());
        assert_eq!(try_it(&p).unwrap().0, Set::from([4, 5]));
        p.events.push(head(6, 2, "1", 1, 2, "G3"));
        assert!(try_it(&p).is_none());
    }
    #[test]
    fn crossing_tie_and_changed_spelling_are_rejected() {
        let mut p = score();
        p.events
            .extend([head(4, 1, "1", 0, 1, "C4"), head(5, 1, "1", 1, 2, "C4")]);
        p.links.push(Link {
            id: 1,
            kind: LinkKind::Tie,
            events: vec![4, 5],
        });
        assert!(locked(&p, &Set::from([4])));
        let mut q = p.clone();
        q.links.clear();
        assert!(guard(&p, &q).is_err());
        q = p.clone();
        q.events[4].kind = EventKind::Head {
            midi: 60,
            written: "B#3".into(),
        };
        assert!(guard(&p, &q).is_err());
        q = p.clone();
        q.events[3].end = t(2);
        assert!(guard(&p, &q).is_err());
    }
    #[test]
    fn secondary_padding_needs_complete_primary_coverage_and_no_inner_gap() -> Result<()> {
        let mut p = score();
        let mut r = head(5, 1, "3", 1, 2, "");
        r.kind = EventKind::Rest;
        r.heads.clear();
        r.print_note = Some(0);
        let mut a = head(4, 1, "1", 0, 2, "C4");
        a.print_note = Some(1);
        let mut b = head(6, 1, "3", 2, 3, "D4");
        b.print_note = Some(2);
        p.events.extend([a, r, b]);
        p.print_xml="<measure><note><rest><display-step>B</display-step><display-octave>4</display-octave></rest><duration>1</duration></note><note/><note/></measure>".into();
        assert_eq!(padding(&p)?, Set::from([5]));
        p.events[3].end = t(1);
        assert!(padding(&p)?.is_empty());
        p.events[3].end = t(2);
        let mut c = head(7, 1, "3", 0, 1, "E4");
        c.print_note = Some(3);
        p.events.push(c);
        assert!(padding(&p)?.is_empty());
        p.events.pop();
        p.links.push(Link {
            id: 1,
            kind: LinkKind::Slur,
            events: vec![5, 6],
        });
        assert!(padding(&p)?.is_empty());
        Ok(())
    }
    #[test]
    fn independent_register_candidates_retain_local_result() -> Result<()> {
        let mut p = score();
        for i in [0, 1] {
            let start = 4 * i;
            let z = 10 + i as u64 * 5;
            if i == 1 {
                p.measures.push(Bar {
                    id: 2,
                    start: t(4),
                    end: t(8),
                });
            }
            let mut a = head(z, 1, "1", start, start, "");
            let mut b = head(z + 1, 1, "1", start + 1, start + 1, "");
            a.kind = EventKind::Other("octave:start".into());
            b.kind = EventKind::Other("octave:stop".into());
            let mut c = head(z + 2, 1, "1", start, start + 1, "C4");
            c.kind = EventKind::Head {
                midi: 48,
                written: "C4".into(),
            };
            for e in [&mut a, &mut b, &mut c] {
                e.bar = i as u64 + 1;
            }
            p.events.extend([a, b, c]);
            p.links.push(Link {
                id: z,
                kind: LinkKind::Octave(-12),
                events: vec![z, z + 1],
            });
            let mut x = Reading::default();
            octaves(&p, &mut x)?;
            assert_eq!(x.moved.len(), i as usize + 1);
            assert!(x.moved.contains(&12));
            assert_eq!(x.changed[&12], "C3");
        }
        Ok(())
    }
    #[test]
    fn nested_beams_require_opposing_stems_for_transfer(){
        let mut p=score();
        for (i,(staff,n)) in [(1,1),(1,2),(2,0),(2,2)].into_iter().enumerate(){
            let mut x=head(10+i as u64,staff,if staff==1{"1"}else{"2"},n,n+1,"C4");
            x.print_note=Some(i);
            p.events.push(x);
        }
        p.links.push(Link{id:20,kind:LinkKind::Beam(1),events:vec![10,11]});
        p.links.push(Link{id:21,kind:LinkKind::Beam(1),events:vec![12,13]});
        let ids=Set::from([10,11]);
        for (dir,want) in [("up",true),("down",false)]{
            p.print_xml=format!("<measure><note><stem>up</stem></note><note><stem>up</stem></note><note><stem>{dir}</stem></note><note><stem>{dir}</stem></note></measure>");
            assert_eq!(nested_transfer(&p,&ids,2),Some(want));
        }
    }
}
