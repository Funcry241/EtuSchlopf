use super::*;
use roxmltree::{Document, Node};
pub(super) struct Note {
    pub bass: Option<bool>,
    pub key: Option<i8>,
    rank: u8,
    dots: usize,
    staccato: bool,
    up: Option<bool>,
    acc: Option<i8>,
    tie: bool,
    slash: bool,
    full: bool,
    rest_step: Option<i32>,
    primary: Option<Id>,
    levels: BTreeMap<u8, String>,
    xml: BTreeMap<u8, String>,
    scale: f64,
    width: f64,
    step: i32,
}
type Notes = BTreeMap<Id, Note>;
fn field<'a>(n: Node<'a, '_>, tag: &str) -> Option<&'a str> {
    n.children()
        .find(|x| x.has_tag_name(tag))?
        .text()
        .map(str::trim)
}
fn rank(s: &str) -> Option<u8> {
    [
        "whole", "half", "quarter", "eighth", "16th", "32nd", "64th", "128th", "256th", "512th",
        "1024th",
    ]
    .iter()
    .position(|v| *v == s)
    .map(|i| i as u8)
}
fn alter(a: &str) -> Option<i8> {
    match a {
        "flat-flat" => Some(-2),
        "flat" => Some(-1),
        "natural" => Some(0),
        "sharp" => Some(1),
        "double-sharp" => Some(2),
        _ => None,
    }
}
pub(super) fn read_notes(doc: &Document<'_>, es: &Events<'_>) -> Outcome<Notes> {
    let mut ids = BTreeMap::new();
    for &e in es.values() {
        if let Some(i) = e.print_note {
            if ids.insert(i, e).is_some()
                || !matches!(e.kind, EventKind::Rest | EventKind::Head { .. })
            {
                return Err(bad(e.id, "Druckordinal"));
            }
        } else if matches!(e.kind, EventKind::Rest | EventKind::Head { .. }) {
            return Err(bad(e.id, "fehlende Druckbindung"));
        }
    }
    let mut ns = Notes::new();
    let mut bass = [None; 2];
    let mut keys = [None; 2];
    let mut divisions = 0u64;
    for n in doc.descendants().filter(Node::is_element) {
        match n.tag_name().name() {
            "divisions" => {
                divisions = n
                    .text()
                    .and_then(|t| t.trim().parse().ok())
                    .filter(|&v| v > 0)
                    .ok_or_else(|| bad(0, "Zeitauflösung"))?;
                continue;
            }
            "clef" => {
                let i = n
                    .attribute("number")
                    .unwrap_or("1")
                    .parse::<usize>()
                    .ok()
                    .filter(|v| (1..=2).contains(v))
                    .ok_or_else(|| bad(0, "Schlüsselzeile"))?;
                bass[i - 1] = match (field(n, "sign"), field(n, "line")) {
                    (Some("G"), Some("2")) => Some(false),
                    (Some("F"), Some("4")) => Some(true),
                    _ => return Err(bad(0, "Schlüsseltyp")),
                };
                continue;
            }
            "key" => {
                let v = field(n, "fifths")
                    .and_then(|v| v.parse::<i8>().ok())
                    .filter(|v| (-7..=7).contains(v))
                    .ok_or_else(|| bad(0, "Vorzeichnung"))?;
                match n.attribute("number") {
                    Some("1") => keys[0] = Some(v),
                    Some("2") => keys[1] = Some(v),
                    None => keys = [Some(v); 2],
                    _ => return Err(bad(0, "Tonartzeile")),
                }
                continue;
            }
            "note" => {}
            _ => continue,
        }
        let &e = ids
            .get(&ns.len())
            .ok_or_else(|| bad(0, "ungebundene Drucknote"))?;
        let id = e.id;
        let s = usize::from(e.staff - 1);
        let has = |t: &str| n.children().any(|a| a.has_tag_name(t));
        if n.attribute("print-object") == Some("no")
            || has("cue")
            || has("notehead")
            || has("lyric")
            || has("unpitched")
            || has("chord") != e.chord.is_some()
            || has("grace") != e.grace.is_some()
            || has("rest") != matches!(e.kind, EventKind::Rest)
            || field(n, "staff").unwrap_or("1").parse::<u8>() != Ok(e.staff)
            || field(n, "voice").unwrap_or("1") != e.voice
            || n.descendants().any(|c| {
                matches!(c.tag_name().name(), "ornaments" | "technical" | "fermata")
                    || c.has_tag_name("articulations")
                        && (has("rest")
                            || !c.children().filter(Node::is_element).map(|x| x.tag_name().name()).eq(["staccato"]))
            })
        {
            return Err(bad(id, "Druckdetail oder Zuordnung"));
        }
        let full = n
            .children()
            .any(|c| c.has_tag_name("rest") && c.attribute("measure") == Some("yes"));
        let rank = if full {
            0
        } else {
            field(n, "type")
                .and_then(rank)
                .ok_or_else(|| bad(id, "Notenwert"))?
        };
        let dots = n.children().filter(|a| a.has_tag_name("dot")).count();
        if dots > 4 || full && dots > 0 {
            return Err(bad(id, "Punkte"));
        }
        if e.grace.is_none() {
            let len = field(n, "duration")
                .and_then(|t| t.parse::<u64>().ok())
                .filter(|v| *v > 0)
                .ok_or_else(|| bad(id, "Dauer fehlt"))?;
            let delta = (i128::from(e.end.num) * i128::from(e.at.den))
                .abs_diff(i128::from(e.at.num) * i128::from(e.end.den));
            let lhs = delta.checked_mul(divisions as u128);
            let rhs = (e.at.den as u128 * e.end.den as u128).checked_mul(len as u128);
            if lhs.is_none() || lhs != rhs {
                return Err(bad(id, "Dauer gegen Plan"));
            }
            if !full
                && !has("time-modification")
                && (len as u128) << (rank as usize + dots)
                    != (divisions as u128) * 4 * ((2u128 << dots) - 1)
            {
                return Err(bad(id, "Notenbild gegen Dauer"));
            }
        }
        let up = match field(n, "stem") {
            None => None,
            Some("up") => Some(true),
            Some("down") => Some(false),
            _ => return Err(bad(id, "Halsvorgabe")),
        };
        let tie = n.descendants().any(|x| {
            matches!(x.tag_name().name(), "tied" | "tie") && x.attribute("type") == Some("stop")
        });
        let slash = n
            .children()
            .any(|x| x.has_tag_name("grace") && x.attribute("slash") == Some("yes"));
        let acc = match field(n, "accidental") {
            None => None,
            Some(a) => Some(alter(a).ok_or_else(|| bad(id, "Vorzeichen"))?),
        };
        if let EventKind::Head { written, midi } = &e.kind {
            let p = n
                .children()
                .find(|x| x.has_tag_name("pitch"))
                .ok_or_else(|| bad(id, "Ton fehlt"))?;
            let (step, a) = pitch(written, id)?;
            if field(p, "step") != written.get(..1)
                || field(p, "alter").unwrap_or("0").parse::<i8>() != Ok(a)
                || field(p, "octave")
                    .and_then(|o| o.parse::<i32>().ok())
                    .is_none_or(|o| {
                        !(0..=9).contains(&o)
                            || (step / 7 - o).abs() > 2
                            || 12 * (o + 1)
                                + [0, 2, 4, 5, 7, 9, 11][step as usize % 7]
                                + i32::from(a)
                                != i32::from(*midi)
                    })
            {
                return Err(bad(id, "Schreibweise"));
            }
        }
        let mut xml = BTreeMap::new();
        for c in n.children().filter(|x| x.has_tag_name("beam")) {
            let l = c
                .attribute("number")
                .unwrap_or("1")
                .parse()
                .map_err(|_| bad(id, "Ebene"))?;
            if xml
                .insert(l, c.text().unwrap_or("").trim().to_owned())
                .is_some()
            {
                return Err(bad(id, "doppelte Ebene"));
            }
        }
        let mut rest_step = None;
        if let Some(r) = n.children().find(|x| x.has_tag_name("rest")) {
            match (field(r, "display-step"), field(r, "display-octave")) {
                (Some(a), Some(b)) if a.len() == 1 && b.len() == 1 => {
                    rest_step = Some(pitch(&format!("{a}{b}"), id)?.0)
                }
                (None, None) => {}
                _ => return Err(bad(id, "Pausenlage")),
            }
        }
        ns.insert(
            id,
            Note {
                bass: bass[s],
                key: keys[s],
                rank,
                dots,
                staccato: n.descendants().any(|c| c.has_tag_name("staccato")),
                up,
                acc,
                tie,
                slash,
                full,
                rest_step,
                primary: None,
                levels: BTreeMap::new(),
                xml,
                scale: if e.grace.is_some() { 0.7 } else { 1. },
                width: 0.,
                step: 0,
            },
        );
    }
    if ns.len() != ids.len() {
        return Err(bad(0, "unvollständige Ordinale"));
    }
    Ok(ns)
}
fn pitch(w: &str, id: Id) -> Outcome<(i32, i8)> {
    let mut chars = w.chars();
    let i = chars
        .next()
        .and_then(|c| "CDEFGAB".find(c))
        .ok_or_else(|| bad(id, "Stufe"))?;
    let o = chars
        .next_back()
        .and_then(|c| c.to_digit(10))
        .ok_or_else(|| bad(id, "Oktave"))?;
    let a = match chars.as_str() {
        "bb" => -2,
        "b" => -1,
        "" => 0,
        "#" => 1,
        "##" => 2,
        _ => return Err(bad(id, "Alteration")),
    };
    Ok((7 * o as i32 + i as i32, a))
}
// A single attack may be serialized as successive, tied beam members.
// The authenticated plan must bind both printed ordinals to that source.
fn continued_source(plan:&Plan,es:&Events<'_>,q:Id,left:Id,right:Id)->bool {
    let (a,b)=(es[&left],es[&right]);
    if left==right || a.heads!=[q] || b.heads!=[q] || a.end!=b.at
        || a.bar!=b.bar || a.staff!=b.staff || a.voice!=b.voice || a.kind!=b.kind
        || a.grace.is_some() || b.grace.is_some() {return false}
    let (Some(x),Some(y))=(a.print_note,b.print_note) else{return false};
    x<y && plan.bindings.iter().any(|r|r.source==q && r.print_notes.windows(2).any(|w|w==[x,y]))
        && plan.links.iter().filter(|l|l.kind==LinkKind::Tie && l.events==[left,right]).count()==1
}

pub(super) fn links(
    plan: &Plan,
    es: &Events<'_>,
    ns: &mut Notes,
    groups: &BTreeMap<Id, Vec<Id>>,
    proof: Option<&crate::z1::projection::course::Reading<'_>>,
) -> Outcome<BTreeMap<Id, i8>> {
    if groups.keys().any(|id| {
        !plan
            .links
            .iter()
            .any(|l| l.id == *id && matches!(l.kind, LinkKind::Beam(_)))
    }) {
        return Err(bad(0, "verwaiste Originalgruppe"));
    }
    let mut oct = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut ranks = BTreeMap::<Id, BTreeSet<u32>>::new();
    for &e in es.values() {
        if let Some((id, r)) = e.grace {
            let t = es.get(&id).ok_or_else(|| bad(e.id, "Ziel"))?;
            if t.grace.is_some()
                || t.chord.is_some()
                || !matches!(t.kind, EventKind::Head { .. })
                || e.at != t.at
                || e.bar != t.bar
                || e.staff != t.staff
                || e.voice != t.voice
                || e.at != e.end
                || e.chord.is_some()
                || !ranks.entry(id).or_default().insert(r)
            {
                return Err(bad(e.id, "Vorschlagsbindung"));
            }
        }
        if let Some(id) = e.chord {
            let t = es.get(&id).ok_or_else(|| bad(e.id, "Akkordanker"))?;
            if !matches!(t.kind, EventKind::Head { .. })
                || !matches!(e.kind, EventKind::Head { .. })
                || t.chord.is_some()
                || t.grace.is_some()
                || e.at != t.at
                || e.bar != t.bar
                || e.staff != t.staff
                || e.voice != t.voice
                || e.print_note <= t.print_note
            {
                return Err(bad(e.id, "Akkordbindung"));
            }
        }
    }
    for (id, rs) in ranks {
        if rs.iter().copied().ne(0..rs.len() as u32) {
            return Err(bad(id, "Ranglücke"));
        }
    }
    for l in &plan.links {
        let mut ids = BTreeSet::new();
        if !seen.insert(l.id)
            || l.events.is_empty()
            || l.events
                .iter()
                .any(|id| !es.contains_key(id) || !ids.insert(*id))
        {
            return Err(bad(l.id, "Link"));
        }
        let first = es[&l.events[0]];
        let (level, hook) = match &l.kind {
            LinkKind::Beam(k) if l.events.len() > 1 => (*k, None),
            LinkKind::Other(s) if s.starts_with("hook:") && l.events.len() == 1 => {
                let (k, d) = s[5..].split_once(':').ok_or_else(|| bad(l.id, "Haken"))?;
                if !matches!(d, "forward" | "backward") {
                    return Err(bad(l.id, "Hakenseite"));
                }
                (
                    k.parse::<u8>()
                        .ok()
                        .filter(|n| *n > 1)
                        .ok_or_else(|| bad(l.id, "Hakenebene"))?,
                    Some(d),
                )
            }
            LinkKind::Octave(n) if l.events.len() >= 2 => {
                for (j, &id) in l.events.iter().enumerate() {
                    let label = if j == 0 {
                        "octave:start"
                    } else if j + 1 == l.events.len() {
                        "octave:stop"
                    } else {
                        "octave:continue"
                    };
                    if es[&id].kind != EventKind::Other(label.into())
                        || es[&id].staff != first.staff
                        || oct.insert(id, *n).is_some()
                        || j > 0 && cmp(es[&l.events[j - 1]].at, es[&id].at).is_gt()
                    {
                        return Err(bad(id, "Oktavfolge"));
                    }
                }
                continue;
            }
            LinkKind::Tie | LinkKind::Slur | LinkKind::Tuplet(..) => continue,
            _ => return Err(bad(l.id, "unbekannte Beziehung")),
        };
        if groups.contains_key(&l.id) || l.events.iter().any(|id| es[id].voice != first.voice) {
            let source = groups
                .get(&l.id)
                .ok_or_else(|| bad(l.id, "Originalgruppe fehlt"))?;
            let mut unique = BTreeSet::new();
            if source.len() != l.events.len()
                || source
                    .iter()
                    .zip(&l.events)
                    .enumerate().any(|(i,(&q,id))|es[id].heads!=[q] || !(unique.insert(q)
                        || i>0 && source[i-1]==q && proof.is_some_and(|p|p.projected && std::ptr::eq(p.plan,plan))
                        && continued_source(plan,es,q,l.events[i-1],*id)))
            {
                return Err(bad(l.id, "Originalgruppe oder Reihenfolge"));
            }
        }
        for (i, &id) in l.events.iter().enumerate() {
            let e = es[&id];
            if !matches!(e.kind, EventKind::Head { .. })
                || e.staff != first.staff
                || e.bar != first.bar
                || e.chord.is_some()
                || e.grace.is_some() != first.grace.is_some()
            {
                return Err(bad(id, "Balkenträger"));
            }
            if i > 0 {
                let prev = es[&l.events[i - 1]];
                let ordered = match (prev.grace, e.grace) {
                    (Some((a, r)), Some((b, t))) => a == b && r.checked_add(1) == Some(t),
                    (None, None) => {
                        cmp(prev.at, e.at).is_lt()
                            && (crate::z1::beam_rests(&plan.events, prev, e).is_some()
                                || proof.is_some_and(|p| p.confirms(plan, level, prev.id, e.id)))
                    }
                    _ => false,
                };
                if !ordered {
                    return Err(bad(id, "Balkenfolge"));
                }
            }
            let v = if let Some(d) = hook {
                format!("{d} hook")
            } else if i == 0 {
                "begin".into()
            } else if i + 1 == l.events.len() {
                "end".into()
            } else {
                "continue".into()
            };
            let note = ns.get_mut(&id).ok_or_else(|| bad(id, "Kopf fehlt"))?;
            if note.levels.insert(level, v).is_some() {
                return Err(bad(id, "Doppelbalken"));
            }
            if level == 1 {
                note.primary = Some(l.id);
            }
        }
    }
    let derived=crate::z1::projection::dotted_hooks(plan)?;
    for (&id, n) in ns.iter() {
        let mut expected=n.xml.clone();
        if derived.contains(&id) && n.levels.contains_key(&2){
            expected.insert(2,"backward hook".into());
        }
        if expected != n.levels
            || !n.xml.is_empty() && (n.rank < 3 || n.levels.keys().copied().ne(1..=n.rank - 2))
        {
            return Err(bad(id, "Balkenebenen gegen Druck"));
        }
        if let Some(p) = n.primary {
            let seq = &plan
                .links
                .iter()
                .find(|l| l.id == p)
                .ok_or_else(|| bad(id, "Primärgruppe"))?
                .events;
            for v in n.levels.values() {
                if v == "forward hook" && seq.last() == Some(&id)
                    || v == "backward hook" && seq.first() == Some(&id)
                {
                    return Err(bad(id, "Haken außerhalb"));
                }
            }
        }
    }
    for l in &plan.links {
        if matches!(l.kind, LinkKind::Beam(2..)) {
            let p = ns[&l.events[0]].primary;
            if l.events.iter().any(|id| ns[id].primary != p) {
                return Err(bad(l.id, "fremde Balkenebene"));
            }
        }
    }
    // Only the authenticated, complete primary chain may choose one
    // physical stem direction when its individual XML hints disagree.
    // A chord must remain internally consistent before any group choice.
    if proof.is_some_and(|p|p.projected && std::ptr::eq(p.plan,plan)){
        for l in &plan.links{
            if l.kind!=LinkKind::Beam(1) || !groups.contains_key(&l.id){continue}
            let mut hints=BTreeSet::new();
            let mut votes=0i64;
            let mut members=Vec::new();
            for &id in &l.events{
                let mut local=BTreeSet::new();
                for (&k,_) in es.iter().filter(|(_,e)|e.id==id || e.chord==Some(id)){
                    if let Some(up)=ns[&k].up{local.insert(up);}
                    members.push(k);
                }
                if local.len()>1{return Err(bad(id,"widersprüchliche Akkordhälse"))}
                if let Some(&v)=local.first(){votes+=if v{1}else{-1};}
                hints.extend(local);
            }
            if hints.len()>1{
                for k in members{ns.get_mut(&k).ok_or_else(||bad(k,"Halsanker"))?.up=(votes!=0).then_some(votes>0);}
            }
        }
    }
    Ok(oct)
}
// On a simultaneous chromatic inflection the normal, sequential
// accidental state is undefined. Require distinct voices. Ties inherit
// their spelling only from a proved predecessor and never set the state.
// All fresh attacks here, and the next fresh attack, carry explicit signs.
pub(super) fn split_steps(
    group: &[&Event],
    notes: &Notes,
    es: &Events<'_>,
    plan: &Plan,
) -> Outcome<BTreeSet<(u8, i32)>> {
    let mut pitches = BTreeMap::<_, Vec<_>>::new();
    for &e in group {
        if let EventKind::Head { written, .. } = &e.kind {
            let (step, a) = pitch(written, e.id)?;
            pitches.entry((e.staff, step)).or_default().push((e, a));
        }
    }
    let mut split = BTreeSet::new();
    for (pos, heads) in pitches {
        if heads.iter().all(|(_, a)| *a == heads[0].1) {
            continue;
        }
        let mut voices = BTreeSet::new();
        for &(e, a) in &heads {
            let n = notes
                .get(&e.id)
                .ok_or_else(|| bad(e.id, "Vorzeichenanker"))?;
            if n.tie {
                let mut links = plan
                    .links
                    .iter()
                    .filter(|l| l.kind == LinkKind::Tie && l.events.last() == Some(&e.id));
                let prev = links
                    .next()
                    .filter(|l| l.events.len() == 2)
                    .and_then(|l| es.get(&l.events[0]))
                    .ok_or_else(|| bad(e.id, "fehlende Bindung bei gleichzeitiger Alteration"))?;
                if links.next().is_some()
                    || prev.end != e.at
                    || prev.staff != e.staff
                    || prev.voice != e.voice
                    || prev.kind != e.kind
                    || prev.heads != e.heads
                    || e.heads.len() != 1
                    || prev.grace.is_some()
                {
                    return Err(bad(e.id, "Bindung bei gleichzeitiger Alteration"));
                }
            }
            if !voices.insert(&e.voice)
                || e.voice.is_empty()
                || e.grace.is_some()
                || n.acc.is_some_and(|v| v != a)
            {
                return Err(bad(e.id, "gleichzeitige Alteration"));
            }
        }
        split.insert(pos);
    }
    Ok(split)
}
pub(super) fn body(
    e: &Event,
    m: &mut Draft,
    n: &mut Note,
    bass: bool,
    key: i8,
    state: &mut BTreeMap<(u8, i32), (Option<i8>, Time)>,
    split: &BTreeSet<(u8, i32)>,
) -> Outcome<()> {
    let k = n.scale;
    if e.grace.is_none() && !cmp(e.at, e.end).is_lt() {
        return Err(bad(e.id, "leere Dauer"));
    }
    if let EventKind::Head { written, .. } = &e.kind {
        if e.heads.is_empty() {
            return Err(bad(e.id, "Quellkopf fehlt"));
        }
        let (step, a) = pitch(written, e.id)?;
        n.step = step;
        m.offset.y = f64::from(if bass { 22 } else { 34 } - step) * 0.5;
        let ix = step.rem_euclid(7) as usize;
        let signature = if key > 0 {
            [3, 0, 4, 1, 5, 2, 6]
        } else {
            [6, 2, 5, 1, 4, 0, 3]
        };
        let initial = if signature[..usize::from(key.unsigned_abs())].contains(&ix) {
            key.signum()
        } else {
            0
        };
        let pos = (e.staff, step);
        let prior = state.get(&pos).copied();
        if !split.contains(&pos)
            && prior.is_some_and(|(v, t)| v.is_some_and(|x| x != a) && t == e.at)
            && e.grace.is_none()
        {
            return Err(bad(e.id, "gleichzeitige Alteration"));
        }
        if n.acc.is_some_and(|v| v != a) {
            return Err(bad(e.id, "Vorzeichen widerspricht Ton"));
        }
        let old = prior.map_or(Some(initial), |v| v.0);
        if n.tie && split.contains(&pos) { n.acc = Some(a); }
        if !n.tie {
            if split.contains(&pos) || old != Some(a) {
                n.acc = Some(a)
            }
            state.insert(pos, ((!split.contains(&pos)).then_some(a), e.at));
        }
        let code = 0xe0a2 + u32::from(n.rank.min(2));
        n.width = put(m, code, 0., 0., k)?;
    } else {
        if n.up.is_some() || n.acc.is_some() || n.tie || e.grace.is_some() {
            return Err(bad(e.id, "Pausendetail"));
        }
        if let Some(step) = n.rest_step {
            m.offset.y = f64::from(if bass { 22 } else { 34 } - step) * 0.5;
        }
        let code = 0xe4e3 + u32::from(n.rank);
        n.width = put(m, code, 0., if n.rank == 0 { -1. } else { 0. }, k)?;
        if n.full && e.chord.is_some() {
            return Err(bad(e.id, "Taktpause"));
        }
    }
    Ok(())
}
fn accidental_shape(alter: i8) -> u32 {
    match alter {
        -2 => 0xe264,
        -1 => 0xe260,
        0 => 0xe261,
        1 => 0xe262,
        _ => 0xe263,
    }
}
fn flag_shape(rank: u8, up: bool) -> (u32, f64) {
    let code = 0xe240 + 2 * u32::from(rank - 3) + u32::from(!up);
    let anchor = [
        -0.04, 0.132, -0.088, 0.128, 0.376, -0.448, 1.172, -1.244, 1.9, -2.076, 2.592, -2.812,
        3.324, -3.608, 4.064, -4.684,
    ][(code - 0xe240) as usize];
    (code, anchor)
}
// Overlapping groups on one staff form a partial order. Two mutually
// interior stems cannot share a beam side. Keep a contained group inside
// the outer one and stagger coincident endpoints in opposite orders.
fn nested_beams(
    plan: &Plan,
    es: &Events<'_>,
    ns: &Notes,
    ms: &mut Signs,
    gap: f64,
    directions: &mut BTreeMap<Id, (bool, f64)>,
) -> Outcome<()> {
    let primaries = plan
        .links
        .iter()
        .filter(|l| l.kind == LinkKind::Beam(1))
        .collect::<Vec<_>>();
    let first = |l: &Link| l.events[0];
    let last = |l: &Link| l.events[l.events.len() - 1];
    let time = |id: &Id| es[id].at;
    let inside = |x: &Link, y: &Link| {
        x.events.iter().any(|id| {
            cmp(time(id), time(&first(y))).is_gt() && cmp(time(id), time(&last(y))).is_lt()
        })
    };
    let overlap = |a: &Link, b: &Link| {
        let (x, y) = (es[&first(a)], es[&first(b)]);
        x.bar == y.bar
            && x.staff == y.staff
            && x.voice != y.voice
            && cmp(x.at, time(&last(b))).is_lt()
            && cmp(y.at, time(&last(a))).is_lt()
    };
    let height =
        |a: &Link| a.events.iter().map(|id| ms[id].offset.y).sum::<f64>() / a.events.len() as f64;
    // If both beams point out through the same side and each has a
    // stem inside the other's span, vertical stacking alone cannot work.
    // Only the strictly enclosed, single-head group may turn away, and
    // only when the two complete pitch bands are disjoint.
    let mut turns = BTreeMap::<Id, BTreeSet<bool>>::new();
    for inner in &primaries {
        if inner.events.iter().any(|id|es.values().any(|e|e.chord==Some(*id))) {continue}
        let up=directions[&first(inner)].0;
        for outer in &primaries {
            if !overlap(inner,outer) || directions[&first(outer)].0!=up
                || !inside(inner,outer) || !inside(outer,inner)
                || cmp(time(&first(outer)),time(&first(inner))).is_gt()
                || cmp(time(&last(outer)),time(&last(inner))).is_lt()
                || (time(&first(inner))==time(&first(outer)) && time(&last(inner))==time(&last(outer))) {
                continue
            }
            let away=if up {1.}else{-1.};
            let near=inner.events.iter().map(|id|away*ms[id].offset.y).fold(f64::INFINITY,f64::min);
            let edge=es.values().filter(|e|outer.events.contains(&e.chord.unwrap_or(e.id)))
                .map(|e|away*ms[&e.id].offset.y).fold(f64::NEG_INFINITY,f64::max);
            if near-edge>=1. && away*directions[&first(inner)].1<edge+0.5+gap+0.25 {
                turns.entry(first(inner)).or_default().insert(!up);
            }
        }
    }
    for beam in &primaries {
        if let Some(&up)=turns.get(&first(beam)).and_then(|v|v.first()) {
            let away=if up {-1.}else{1.};
            let axis=beam.events.iter().map(|id|away*ms[id].offset.y+3.5*ns[id].scale+
                f64::from(ns[id].rank.saturating_sub(3))*0.75).fold(0.,f64::max);
            for id in &beam.events {directions.insert(*id,(up,away*axis));}
        }
    }
    let mut order = BTreeMap::new();
    for (i, &a) in primaries.iter().enumerate() {
        for &b in &primaries[..i] {
            let up = directions[&first(a)].0;
            if up != directions[&first(b)].0 || !overlap(a, b) {
                continue;
            }
            if inside(a, b) && inside(b, a) {
                continue;
            }
            let wider =
                cmp(time(&first(a)), time(&first(b))).then(cmp(time(&last(b)), time(&last(a))));
            let (outer, inner) = if wider.is_lt() || wider.is_eq() && (height(a) < height(b)) == up
            {
                (a, b)
            } else {
                (b, a)
            };
            if cmp(time(&last(outer)), time(&last(inner))).is_lt() {
                continue;
            }
            // The outer stem can coincide with an endpoint of the
            // enclosed group even if it is not the last outer stem.
            if let Some(&id)=outer.events.iter().find(|id|time(id)==time(&first(inner))) {
                order.insert(id, -1);
                order.insert(first(inner), 1);
            }
            if let Some(&id)=outer.events.iter().find(|id|time(id)==time(&last(inner))) {
                order.insert(id, 1);
                order.insert(last(inner), -1);
            }
            let distance = gap
                + 0.5
                + 0.75
                    * f64::from(
                        outer
                            .events
                            .iter()
                            .map(|i| ns[i].rank.saturating_sub(3))
                            .max()
                            .unwrap_or(0),
                    )
                + 0.05;
            let (outside, inside) = (directions[&first(outer)].1, directions[&first(inner)].1);
            let axis = if up {
                outside.min(inside - distance)
            } else {
                outside.max(inside + distance)
            };
            for id in &outer.events {
                directions.insert(*id, (up, axis));
            }
        }
    }
    // A single stem that attacks together with an end of a foreign beam on
    // the same side belongs before its first or behind its last stem.
    for (&id, &(up, _)) in directions.iter() {
        let n = &ns[&id];
        if n.primary.is_some() || n.rank == 0 { continue; }
        for beam in &primaries {
            let (a, z) = (first(beam), last(beam));
            if es[&a].staff != es[&id].staff || es[&a].bar != es[&id].bar || directions[&a].0 != up { continue; }
            for (end, start) in [(a, true), (z, false)] {
                if time(&end) == time(&id) {
                    ms.get_mut(&id).ok_or_else(|| bad(id, "Halsanker"))?.outside.push((end, start));
                }
            }
        }
    }
    for (id, rank) in order {
        ms.get_mut(&id).ok_or_else(|| bad(id, "Balkenanker"))?.rank = rank;
    }
    Ok(())
}
pub(super) fn stems(
    plan: &Plan,
    es: &Events<'_>,
    ns: &Notes,
    ms: &mut Signs,
    gap: f64,
    projected: bool,
) -> Outcome<()> {
    let mut chords: BTreeMap<Id, Vec<Id>> = BTreeMap::new();
    for &id in ns.keys() {
        let e = es[&id];
        if matches!(e.kind, EventKind::Head { .. }) {
            chords.entry(e.chord.unwrap_or(id)).or_default().push(id);
        }
    }
    let mut directions = BTreeMap::new();
    for &id in chords.keys() {
        let group = ns[&id].primary;
        if let Some(p) = group {
            let l = plan
                .links
                .iter()
                .find(|l| l.id == p)
                .ok_or_else(|| bad(id, "Balken"))?;
            if l.events[0] != id {
                continue;
            }
        }
        let members = group
            .and_then(|p| plan.links.iter().find(|l| l.id == p))
            .map_or_else(|| vec![id], |l| l.events.clone());
        let mut forced = None;
        let mut far = 0.0_f64;
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        let shortest_rank = members
            .iter()
            .map(|root| ns[root].rank)
            .max()
            .ok_or_else(|| bad(id, "leere Balkengruppe"))?;
        for root in &members {
            let root_n = &ns[root];
            for head in &chords[root] {
                let n = &ns[head];
                if n.rank != root_n.rank || n.dots != root_n.dots || n.staccato != root_n.staccato || es[head].end != es[root].end {
                    return Err(bad(*head, "getrennte Akkorddauern benötigen eigene Träger"));
                }
                if let Some(up) = n.up
                    && forced.replace(up).is_some_and(|prev| prev != up)
                {
                    return Err(bad(*head, "Halsrichtungen widersprechen sich"));
                }
                let y = ms[head].offset.y;
                lo = lo.min(y);
                hi = hi.max(y);
                if y.abs() > far.abs() || y.abs() == far.abs() && y < far {
                    far = y
                }
            }
        }
        let up = forced.unwrap_or(far > 0.);
        let flag_reserve = if ns[&id].primary.is_none()
            && shortest_rank >= 3
            && (if up { lo <= -3. } else { hi >= 3. })
        {
            gap
        } else {
            0.
        };
        let length =
            flag_reserve + if projected && ns[&id].primary.is_some() {
                // Half a beam lies beyond the axis. Two levels fit without
                // any extension, each further one adds its own distance.
                (3.25 + f64::from(shortest_rank.saturating_sub(4)) * 0.75) * ns[&id].scale
            } else {
                3.5 * ns[&id].scale + f64::from(shortest_rank.saturating_sub(3)) * 0.75
            };
        let mut axis = if up {
            (lo.min(hi) - length).min(0.)
        } else {
            (lo.max(hi) + length).max(0.)
        };
        // An accidental stands to the left of its own stem, hence below the
        // beam of every member but the first. Keep the innermost level clear.
        if projected && ns[&id].primary.is_some() {
            let depth = 0.25 + 0.75 * f64::from(shortest_rank.saturating_sub(3));
            for head in members.iter().skip(1).flat_map(|root| &chords[root]) {
                let Some(a) = ns[head].acc else { continue };
                let mut probe = empty(id);
                put(&mut probe, accidental_shape(a), 0., 0., ns[head].scale)?;
                extent(&mut probe);
                let y = ms[head].offset.y;
                if up {
                    axis = axis.min(y + probe.bounds.top - gap - depth);
                } else {
                    axis = axis.max(y + probe.bounds.bottom + gap + depth);
                }
            }
        }
        // A flag reaches back from the tip. Use its actual ink and
        // the nearest ledger row on its side of travel, before the stem is drawn.
        let single = &ns[&id];
        if projected
            && single.primary.is_none()
            && single.rank >= 3
            && (lo <= -3. || hi >= 3. || chords[&id].len() > 1)
        {
            let (glyph, anchor) = flag_shape(single.rank, up);
            let mut probe = empty(id);
            put(&mut probe, glyph, 0., anchor * single.scale, single.scale)?;
            extent(&mut probe);
            // The stroke adds half its thickness on both sides. A chord
            // can require both a ledger and a head constraint at once.
            if lo <= -3. || hi >= 3. {
                if up {
                    let top = if lo <= -3. { lo.ceil() } else { 3. };
                    axis = axis.min(top - gap - 0.08 - probe.bounds.bottom);
                } else {
                    let bottom = if hi >= 3. { hi.floor() } else { -3. };
                    axis = axis.max(bottom + gap + 0.08 - probe.bounds.top);
                }
            }
            if chords[&id].len() > 1 {
                if up {
                    axis = axis.min(lo - 0.5 * single.scale - gap - probe.bounds.bottom);
                } else {
                    axis = axis.max(hi + 0.5 * single.scale + gap - probe.bounds.top);
                }
            }
        }
        // The entire beam shares its axis. A visible rest in any lane
        // has real ink, even though no stem is attached to it. Clear exactly
        // the continuous levels between its two neighbouring carriers.
        for pair in members.windows(2).filter(|_| projected) {
            let (a, b) = (es[&pair[0]], es[&pair[1]]);
            if a.bar != b.bar || !cmp(a.at, b.at).is_lt() {
                continue;
            }
            let depth = plan
                .links
                .iter()
                .filter_map(|edge| match edge.kind {
                    LinkKind::Beam(k) if edge.events.windows(2).any(|p| p == pair) => Some(k),
                    _ => None,
                })
                .max()
                .ok_or_else(|| bad(id, "unbound beam depth"))?;
            let pad = gap + 0.25 + 0.75 * f64::from(depth.saturating_sub(1));
            for e in plan.events.iter().filter(|e| {
                e.bar == a.bar
                    && e.staff == a.staff
                    && e.kind == EventKind::Rest
                    && e.visible
                    && !cmp(e.at, a.at).is_lt()
                    && !cmp(e.at, b.at).is_gt()
            }) {
                if e.voice != a.voice && e.voice != b.voice { continue; }
                let r = &ms[&e.id];
                if up {
                    axis = axis.min(r.offset.y + r.bounds.top - pad);
                } else {
                    axis = axis.max(r.offset.y + r.bounds.bottom + pad);
                }
            }
        }
        for root in members {
            directions.insert(root, (up, axis));
        }
    }
    if projected {
        nested_beams(plan, es, ns, ms, gap, &mut directions)?;
    }
    for (&id, heads) in &mut chords {
        let (up, axis) = directions[&id];
        let n = &ns[&id];
        let k = n.scale;
        heads.sort_by_key(|i| if up { ns[i].step } else { -ns[i].step });
        let mut last = None;
        let mut flip = false;
        let stem_width = 0.12 * k;
        let stem_x = if up {
            n.width - stem_width / 2.
        } else {
            stem_width / 2.
        };
        let mut right = n.width;
        let mut left = 0.0_f64;
        for &head in heads.iter() {
            let step = ns[&head].step;
            if last == Some(step) {
                return Err(bad(head, "unbelegter gemeinsamer Kopf"));
            }
            flip = last.is_some_and(|s: i32| (s - step).abs() == 1) && !flip;
            let x = if flip {
                (n.width - 0.12 * k) * if up { 1. } else { -1. }
            } else {
                0.
            };
            let m = ms.get_mut(&head).ok_or_else(|| bad(head, "Metrik"))?;
            m.offset.x = x;
            right = right.max(x + n.width);
            left = left.min(x);
            last = Some(step);
        }
        let head_right = right;
        let base = ms[&heads[0]].offset.y;
        let root = ms.get_mut(&id).ok_or_else(|| bad(id, "Hals"))?;
        if n.rank != 0 {
            let x = stem_x - root.offset.x;
            let y = axis - root.offset.y;
            line(
                root,
                Point {
                    x,
                    y: base - root.offset.y + if up { -0.168 * k } else { 0.168 * k },
                },
                Point { x, y },
                stem_width,
                n.primary,
            );
            if n.rank >= 3 && n.primary.is_none() {
                let (code, anchor) = flag_shape(n.rank, up);
                let width = put(root, code, x - 0.06 * k, y + anchor * k, k)?;
                if let Some(path) = root.ink.last_mut() {
                    path.commands.insert(0, Command::Move(Point { x, y }));
                }
                right = right.max(stem_x + width);
            }
            if n.slash {
                line(
                    root,
                    Point {
                        x: x - 0.6,
                        y: y + if up { 1.7 } else { -0.7 },
                    },
                    Point {
                        x: x + 0.6,
                        y: y + if up { 0.7 } else { -1.7 },
                    },
                    0.12,
                    None,
                )
            }
        }
        // The dot stands beyond the head at the foot of the stem, in the
        // next free space. A staff or ledger line there moves it on by half.
        if n.staccato {
            let foot = ms.get_mut(&heads[0]).ok_or_else(|| bad(id, "Staccato"))?;
            let y = foot.offset.y;
            let away = if up { 1. } else { -1. };
            let lined = y.fract() == 0. && (y.abs() <= 2. || y * away < 0.);
            let (code, size) = (if up { 0xe4a3 } else { 0xe4a2 }, 0.4 * k);
            let dy = away * if lined { 1.5 } else { 1. };
            put(foot, code, (n.width - size) / 2., dy, k)?;
        }
        let ledgers = heads.iter().any(|id| ms[id].offset.y.abs() >= 3.);
        let mut accidental = if ledgers {
            left - 0.48 * k - gap - 0.02
        } else {
            left - if heads.len() > 1 { gap } else { 0.18 }
        };
        // A primary beam binds the stem independently of the accidental.
        // Reserve its stroke edge in chord coordinates before column layout.
        if n.primary.is_some() {
            let stem_left = stem_x - stem_width / 2.;
            accidental = accidental.min(stem_left - gap);
        }
        // Each row belongs to its nearest head. The whole chord sets the
        // horizontal span, excluding flags and dots.
        let mut ledger = BTreeMap::new();
        for &head in heads.iter() {
            let at = ms[&head].offset;
            for row in 3..=at.y.abs().floor() as i32 {
                let key = if at.y < 0. { -row } else { row };
                let owner = ledger.entry(key).or_insert(head);
                if at.y.abs() < ms[owner].offset.y.abs() {
                    *owner = head;
                }
            }
        }
        // A dot gets its final column only after voice offsets are known.
        // On its side leave one fifth of a space beyond the head before
        // the round line cap. The opposite end keeps its full extension.
        let mut dot_rows = BTreeSet::new();
        for &head in heads.iter() {
            let m = ms.get_mut(&head).ok_or_else(|| bad(head, "Kopf"))?;
            let x = m.offset.x;
            let y = m.offset.y;
            if let Some(a) = ns[&head].acc {
                let code = accidental_shape(a);
                let mut probe = empty(head);
                put(&mut probe, code, 0., 0., k)?;
                extent(&mut probe);
                let pos = accidental - probe.bounds.right;
                put(m, code, pos - x, 0., k)?;
                accidental = pos + probe.bounds.left - gap;
            }
            for row in 3..=y.abs().floor() as i32 {
                let key = row * if y < 0. { -1 } else { 1 };
                let owner = ledger[&key];
                let (x0, x1) = (left, head_right - n.width);
                if owner == head {
                    let excess = (1.5 - (x1 - x0)) * 0.5 - 0.08;
                    if projected && excess <= 0. {
                        return Err(bad(head, "ledger span"));
                    }
                    let overhang = if projected {
                        (0.4 * k).min(excess)
                    } else {
                        0.4 * k
                    };
                    let span = if projected {
                        head_right
                    } else {
                        right.min(n.width * 2.)
                    };
                    let h = f64::from(key) - y;
                    line(
                        m,
                        Point {
                            x: x0 - x - overhang,
                            y: h,
                        },
                        Point {
                            x: span - x + if n.dots>0 {overhang.min(0.2*k)} else {overhang},
                            y: h,
                        },
                        0.16,
                        None,
                    );
                }
            }
            let mut row = (y * 2.) as i32;
            if row % 2 == 0 {
                row -= 1
            }
            while !dot_rows.insert(row) {
                row += if up { 2 } else { -2 }
            }
            for j in 0..n.dots {
                put(
                    m,
                    0xe1e7,
                    head_right - x + gap + j as f64 * 0.55,
                    f64::from(row) * 0.5 - y,
                    k,
                )?;
            }
        }
    }
    for (&id, n) in ns {
        let m = ms.get_mut(&id).ok_or_else(|| bad(id, "Zeichen"))?;
        if matches!(es[&id].kind, EventKind::Rest) {
            for j in 0..n.dots {
                put(m, 0xe1e7, n.width + 0.25 + j as f64 * 0.55, -0.5, 1.)?;
            }
        }
        extent(m);
    }
    Ok(())
}

#[cfg(test)]
mod simultaneous_tests {
    use super::*;
    fn plan(offset: u16) -> Outcome<Plan> {
        let mut i = crate::beispiel::shifted_input(offset);
        let extension = "<backup><duration>4</duration></backup><note><pitch><step>E</step><alter>-1</alter><octave>5</octave></pitch><duration>2</duration><voice>3</voice><type>quarter</type><staff>1</staff></note><note><pitch><step>E</step><octave>5</octave></pitch><duration>2</duration><voice>3</voice><type>quarter</type><staff>1</staff></note>";
        for s in [&mut i.master_xml, &mut i.print_xml] {
            *s = s.replace(
                "</measure></part>",
                &format!("{extension}</measure></part>"),
            );
        }
        for (id, midi, t, j) in [(106, 75, 2, 8), (107, 76, 3, 9)] {
            i.source.push(Source {
                id,
                midi,
                onset: Time::new(t, 1)?,
                end: Time::new(t + 1, 1)?,
                inactive: None,
            });
            i.bindings.push(Binding {
                source: id,
                master_notes: vec![j],
                print_notes: vec![j],
            });
        }
        crate::z1::plan(&i)
    }
    #[test]
    fn chromatic_attack_beside_tied_note_requires_a_bound_predecessor() -> Outcome<()> {
        for offset in [0, 33] {
            let mut p = plan(offset)?;
            let style = crate::beispiel::style();
            let (_, marks) = measure_traced(&p, &style)?;
            let signs = marks
                .iter()
                .filter(|x| matches!(x.code, 0xe260..=0xe264))
                .map(|x| (x.event, x.code))
                .collect::<Vec<_>>();
            // Tied natural at the split, fresh flat and subsequent cancellation.
            assert_eq!(signs, [(6,0xe261),(9, 0xe260), (10, 0xe261)]);
            let mut lost = p.clone();
            lost.links.retain(|l| l.kind != LinkKind::Tie);
            assert!(measure(&lost, &style).is_err());
            let mut duplicate = p.clone();
            let mut tie = duplicate
                .links
                .iter()
                .find(|l| l.kind == LinkKind::Tie)
                .unwrap()
                .clone();
            tie.id = duplicate.links.len() as Id + 1;
            duplicate.links.push(tie);
            assert!(measure(&duplicate, &style).is_err());
            p.events[5].heads = vec![106];
            assert!(measure(&p, &style).is_err());
        }
        Ok(())
    }
}

#[cfg(test)]
mod ledger_flag_tests {
    use super::*;
    #[test]
    fn ledger_length_excludes_the_flag_and_clears_its_outline() -> Outcome<()> {
        for offset in [0, 29] {
            for (step, octave, midi, direction) in [("C", 4, 60, "up"), ("A", 5, 81, "down")] {
                let mut input = crate::beispiel::shifted_input(offset);
                input.source[0].midi = midi;
                for xml in [&mut input.master_xml, &mut input.print_xml] {
                    *xml = xml
                        .replacen(
                            "<step>C</step><octave>5</octave>",
                            &format!("<step>{step}</step><octave>{octave}</octave>"),
                            1,
                        )
                        .replacen("<stem>down</stem>", &format!("<stem>{direction}</stem>"), 1)
                        .replace("<beam number=\"1\">begin</beam>", "")
                        .replace("<beam number=\"1\">end</beam>", "");
                }
                let p = crate::z1::plan(&input)?;
                let style = crate::beispiel::style();
                let before = measure_traced(&p, &style)?;
                let (metrics, uses) =
                    crate::z1::projection::course::projected_metrics_for_test(&p, &style)?;
                let after = measure_traced(&p, &style)?;
                assert!(
                    before
                        .0
                        .signs
                        .iter()
                        .zip(&after.0.signs)
                        .all(|(a, b)| a.event == b.event && a.ink == b.ink && a.offset == b.offset)
                );
                let event = p.events.iter().find(|e| e.heads == [101]).unwrap().id;
                let glyph = uses
                    .iter()
                    .find(|g| g.event == event && (0xe240..=0xe24f).contains(&g.code))
                    .unwrap();
                let sign = metrics.signs.iter().find(|s| s.event == event).unwrap();
                let mut flag = empty(event);
                flag.ink.push(sign.ink[glyph.path].clone());
                extent(&mut flag);
                let mut found = false;
                for path in &sign.ink {
                    if let [Command::Move(u), Command::Line(v)] = path.commands.as_slice()
                        && u.y == v.y
                    {
                        assert!(u.x < 0. && v.x > 1. && v.x - u.x < 2.1);
                        let distance = if direction == "up" {
                            u.y - flag.bounds.bottom
                        } else {
                            flag.bounds.top - u.y
                        };
                        assert!(distance >= style.gap_sp + 0.08);
                        found = true;
                    }
                }
                assert!(found);
            }
        }
        Ok(())
    }
    #[test]
    fn successive_italic_outlines_respect_internal_spacing() -> Outcome<()> {
        for s in ["8va", "8vb", "15ma", "15mb"] {
            let mut m = empty(1);
            word(&mut m, s, true, true)?;
            assert_eq!(m.uses.len(), s.len());
            let mut edge = f64::NEG_INFINITY;
            for path in m.ink {
                let mut one = empty(1);
                one.ink.push(path);
                extent(&mut one);
                assert!(one.bounds.left >= edge + 0.15);
                edge = one.bounds.right;
            }
        }
        Ok(())
    }
}
