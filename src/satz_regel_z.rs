//! Rule Z is a reading of immutable, already admitted notation.
//! The source and its fragment bindings remain the witnesses for the new plan.
use super::*;
#[path="satz_register.rs"]
mod register;
#[path="satz_einsatzpause.rs"]
mod einsatzpause;
use std::collections::{BTreeMap as Map, BTreeSet as Set};

#[derive(Clone, Copy, Debug)]
struct Tone {
    id: Id,
    at: i128,
    end: i128,
    pitch: u8,
}

fn scale(p: &Plan) -> Option<i128> {
    let mut d = 1i128;
    for n in p
        .events
        .iter()
        .flat_map(|e| [e.at.den, e.end.den])
        .chain(p.measures.iter().flat_map(|m| [m.start.den, m.end.den]))
        .chain([16])
    {
        let (mut a, mut b) = (d, i128::from(n));
        while b != 0 {
            (a, b) = (b, a % b);
        }
        d = (d / a).checked_mul(n.into())?;
        if d > i128::from(i64::MAX) {
            return None;
        }
    }
    Some(d)
}
fn beat(m: &str, d: i128) -> Option<i128> {
    if m == "common" {
        return Some(d);
    }
    let (a, b) = m.split_once('/')?;
    let (a, b) = (a.parse::<u32>().ok()?, b.parse::<u32>().ok()?);
    if a == 0 || b == 0 {
        return None;
    }
    let n = if b == 8 && a.is_multiple_of(3) {
        12 * d
    } else {
        4 * d
    };
    (n % i128::from(b) == 0).then_some(n / i128::from(b))
}

type Axis = Map<i128, Vec<Tone>>;
fn rank(row: &[Tone], p: u8) -> Option<(usize, usize)> {
    (row.iter().filter(|x| x.pitch == p).count() == 1)
        .then(|| (row.len(), row.iter().filter(|x| x.pitch < p).count()))
}
// Only sounding times and ranks participate in recognition.
fn chain(on: &Axis, off: &Axis, lo: i128, len: i128) -> Option<Vec<Id>> {
    let slots = on.range(lo..lo + len).collect::<Vec<_>>();
    let n = slots.len() as i128;
    if n < 3 || len % n != 0 {
        return None;
    }
    let g = len / n;
    let mut out: Vec<Tone> = vec![];
    for (i, (&t, row)) in slots.into_iter().enumerate() {
        if t != lo + i as i128 * g {
            return None;
        }
        let mut options = row.iter().filter(|x| x.end - t == g).collect::<Vec<_>>();
        let prev = off.get(&t).map_or(&[][..], Vec::as_slice);
        if options.len() > 1 {
            for top in [false, true] {
                let key = |x: &&Tone| if top { 255 - x.pitch } else { x.pitch };
                if let Some(old) = prev.iter().min_by_key(key)
                    && t - old.at > g
                {
                    rank(prev, old.pitch)?;
                    let edge = row.iter().min_by_key(key)?;
                    rank(row, edge.pitch)?;
                    options.retain(|x| x.id != edge.id);
                }
            }
        }
        let [x] = options.as_slice() else { return None };
        if let Some(last) = out.last()
            && rank(prev, last.pitch)? != rank(row, x.pitch)?
        {
            return None;
        }
        out.push(**x);
    }
    Some(out.iter().map(|x| x.id).collect())
}

#[derive(Default)]
struct Choice {
    runs: Vec<Vec<Id>>,
    drop: Set<Id>,
}
fn recognize(p: &Plan) -> Option<Choice> {
    let d = scale(p)?;
    let tick = |t: Time| i128::from(t.num) * (d / i128::from(t.den));
    let es = p.events.iter().map(|e| (e.id, e)).collect::<Map<_, _>>();
    let mut next = Map::new();
    let mut tail = Set::new();
    for l in &p.links {
        if l.kind == LinkKind::Tie {
            for pair in l.events.windows(2) {
                if next.insert(pair[0], pair[1]).is_some() || !tail.insert(pair[1]) {
                    return None;
                }
            }
        }
    }
    let mut on = Axis::new();
    let mut off = Axis::new();
    for e in &p.events {
        let EventKind::Head { midi, .. } = e.kind else {
            continue;
        };
        if tail.contains(&e.id) || e.grace.is_some() {
            continue;
        }
        let mut last = e;
        while let Some(k) = next.get(&last.id) {
            let a = es.get(k)?;
            if a.at != last.end || tick(a.end) <= tick(a.at) {
                return None;
            }
            last = a;
        }
        let t = Tone {
            id: e.id,
            pitch: midi,
            at: tick(e.at),
            end: tick(last.end),
        };
        on.entry(t.at).or_default().push(t);
        off.entry(t.end).or_default().push(t);
    }
    let mut by_bar = Map::<Id, Vec<&Event>>::new();
    for e in &p.events {
        by_bar.entry(e.bar).or_default().push(e);
    }
    let mut result = Choice::default();
    let mut unit = None;
    for bar in &p.measures {
        let Some(events) = by_bar.get(&bar.id) else {
            continue;
        };
        for e in events {
            if let EventKind::Meter(m) = &e.kind {
                unit = beat(m, d);
            }
        }
        let Some(len) = unit else { continue };
        let start = tick(bar.start);
        let starts = on
            .range(start..tick(bar.end))
            .map(|(&t, _)| start + (t - start) / len * len)
            .collect::<Set<_>>();
        for lo in starts {
            let hi = lo + len;
            if hi > tick(bar.end) {
                continue;
            }
            let Some(ids) = chain(&on, &off, lo, len) else {
                continue;
            };
            let notes = ids.iter().map(|id| es[id]).collect::<Vec<_>>();
            if notes.iter().all(|e| e.staff == notes[0].staff)
                || notes
                    .iter()
                    .any(|e| !e.visible || e.heads.len() != 1 || next.contains_key(&e.id))
            {
                continue;
            }
            let overlaps = |e: &&&Event| tick(e.at) < hi && lo < tick(e.end);
            let mut voices = notes.iter().map(|e| &e.voice).collect::<Set<_>>();
            for e in events.iter().filter(overlaps) {
                if matches!(e.kind, EventKind::Head { .. }) && !ids.contains(&e.id) {
                    voices.remove(&e.voice);
                }
            }
            let rests = events
                .iter()
                .filter(overlaps)
                .filter(|e| {
                    e.kind == EventKind::Rest && tick(e.at) >= lo && voices.contains(&e.voice)
                })
                .collect::<Vec<_>>();
            if rests.iter().any(|e| {
                !e.visible || tick(e.end) > hi || p.links.iter().any(|l| l.events.contains(&e.id))
            }) {
                continue;
            }
            result.drop.extend(rests.iter().map(|e| e.id));
            result.runs.push(ids)
        }
    }
    Some(result)
}
fn field<'a>(n: roxmltree::Node<'a, '_>, name: &str) -> Result<&'a str> {
    n.children()
        .find(|c| c.has_tag_name(name))
        .and_then(|c| c.text())
        .context("Regel Z: Pflichtfeld")
}
fn lanes(p: &mut Plan, c: &Choice) -> Result<usize> {
    let notes = c.runs.iter().flatten().copied().collect::<Set<_>>();
    let voice = (3..=u16::MAX)
        .map(|v| v.to_string())
        .find(|v| !p.events.iter().any(|e| e.voice == *v))
        .context("Regel Z: keine freie Stimme")?;
    // A direct master may own a proven, implicit secondary hook. As soon
    // as the print reading diverges, its XML must spell out that exact hook.
    let inherited = if p.master_xml == p.print_xml {
        crate::z1::projection::dotted_hooks(p).map_err(error)?
    } else {
        Set::new()
    };
    let doc = document(&p.print_xml)?;
    let xml = doc
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .collect::<Vec<_>>();
    let at = p
        .events
        .iter()
        .filter_map(|e| Some((e.print_note?, e)))
        .collect::<Map<_, _>>();
    ensure!(at.len() == xml.len(), "Regel Z: Druckbestand");
    let es = p.events.iter().map(|e| (e.id, e)).collect::<Map<_, _>>();
    let mut edits = vec![];
    let mut rebuild = notes.clone();
    let mut next = p.links.iter().map(|l| l.id).max().unwrap_or(0);
    let mut links = vec![];
    for l in &p.links {
        if matches!(&l.kind,LinkKind::Other(s) if s.starts_with("hook:"))
            && l.events.iter().any(|id| notes.contains(id))
        {
            continue;
        }
        if matches!(l.kind, LinkKind::Beam(_)) && l.events.iter().any(|id| notes.contains(id)) {
            rebuild.extend(&l.events);
            for part in l
                .events
                .split(|id| notes.contains(id))
                .filter(|g| g.len() > 1)
            {
                next = next.checked_add(1).context("link")?;
                links.push(Link {
                    id: next,
                    kind: l.kind.clone(),
                    events: part.to_vec(),
                })
            }
        } else {
            links.push(l.clone())
        }
    }
    let mut beams = Map::<Id, String>::new();
    for run in &c.runs {
        let level = match field(xml[es[&run[0]].print_note.context("ordinal")?], "type")? {
            "eighth" => 1,
            "16th" => 2,
            "32nd" => 3,
            "64th" => 4,
            _ => bail!("Regel Z: Balkenwert"),
        };
        for g in run
            .chunk_by(|a, b| es[a].staff == es[b].staff)
            .filter(|g| g.len() > 1)
        {
            for k in 1..=level {
                next = next.checked_add(1).context("link")?;
                links.push(Link {
                    id: next,
                    kind: LinkKind::Beam(k),
                    events: g.to_vec(),
                })
            }
        }
    }
    for l in &links {
        if let LinkKind::Beam(level) = l.kind
            && l.events.iter().any(|id| rebuild.contains(id))
        {
            for (j, id) in l.events.iter().enumerate() {
                if !rebuild.contains(id) {
                    continue;
                }
                let label = if j == 0 {
                    "begin"
                } else if j + 1 == l.events.len() {
                    "end"
                } else {
                    "continue"
                };
                beams
                    .entry(*id)
                    .or_default()
                    .push_str(&format!("<beam number=\"{level}\">{label}</beam>"));
            }
        }
    }
    // Emit each chain once in metric order, at the last of its old slots.
    // Backups restore the surrounding cursor even when that slot is an
    // earlier attack in musical time. The old chord member used no time.
    let mut ends = Map::new();
    for run in &c.runs {
        let last = run
            .iter()
            .map(|id| es[id].print_note.context("ordinal"))
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .max()
            .context("run")?;
        ends.insert(last, run);
    }
    let mut staged = Map::new();
    let mut remap = Map::new();
    let mut split = Set::new();
    for (i, &n) in xml.iter().enumerate() {
        let e = at.get(&i).context("ordinal")?;
        let span = n.range();
        if c.drop.contains(&e.id) {
            ensure!(
                e.kind == EventKind::Rest
                    && e.heads.is_empty()
                    && n.children().filter(|x| x.is_element()).all(|x| matches!(
                        x.tag_name().name(),
                        "rest" | "duration" | "voice" | "type" | "dot" | "staff"
                    )),
                "Regel Z: funktionale Pause"
            );
            let d = field(n, "duration")?.parse::<u64>()?;
            edits.push((span, format!("<forward><duration>{d}</duration></forward>")));
            continue;
        }
        if !notes.contains(&e.id) {
            remap.insert(i, remap.len());
        }
        if !rebuild.contains(&e.id) {
            if inherited.contains(&e.id)
                && p.links.iter().any(|l| {
                    l.events == [e.id]
                        && matches!(&l.kind,LinkKind::Other(k) if k=="hook:2:backward")
                })
            {
                let edge = n
                    .children()
                    .find(|x| x.has_tag_name("beam"))
                    .context("Regel Z: Grundbalken")?
                    .range()
                    .end;
                edits.push((
                    edge..edge,
                    "<beam number=\"2\">backward hook</beam>".to_owned(),
                ));
            }
            continue;
        }
        let active = notes.contains(&e.id);
        let first = edits.len();
        if active && let Some(root) = e.chord {
            let parent = es[&root];
            ensure!(
                parent.at == e.at
                    && parent.end == e.end
                    && parent.staff == e.staff
                    && p.events.iter().filter(|x| x.chord == Some(root)).count() == 1,
                "Regel Z: Akkord"
            );
            split.insert(e.id);
        }
        for x in n.children().filter(|x| x.is_element()) {
            let text = match x.tag_name().name() {
                "chord" if active => String::new(),
                "voice" if active => format!("<voice>{voice}</voice>"),
                "stem" if active => if e.staff == 1 {
                    "<stem>down</stem>"
                } else {
                    "<stem>up</stem>"
                }
                .to_owned(),
                "staff" => {
                    let off = x.range().end;
                    if let Some(s) = beams.remove(&e.id) {
                        edits.push((off..off, s));
                    }
                    continue;
                }
                "beam"
                    if !active
                        && x.text().is_some_and(|v| v.ends_with(" hook"))
                        && links
                            .iter()
                            .any(|l| l.kind == LinkKind::Beam(1) && l.events.contains(&e.id)) =>
                {
                    continue;
                }
                "beam" => String::new(),
                _ => continue,
            };
            edits.push((x.range(), text));
        }
        if active {
            let mut item = String::new();
            let mut pos = span.start;
            for (r, value) in edits.drain(first..) {
                ensure!(pos <= r.start && r.end <= span.end, "Regel Z: Bereich");
                item.push_str(&p.print_xml[pos..r.start]);
                item.push_str(&value);
                pos = r.end;
            }
            item.push_str(&p.print_xml[pos..span.end]);
            let d = field(n, "duration")?.parse::<u64>()?;
            staged.insert(e.id, (i, item, d));
            let mut block = String::new();
            if let Some(run) = ends.get(&i) {
                let k = run.iter().position(|&id| id == e.id).context("position")?;
                let back = |slots: usize| -> Result<String> {
                    let duration = d.checked_mul(slots as u64).context("duration")?;
                    Ok(if slots == 0 {
                        String::new()
                    } else {
                        format!("<backup><duration>{duration}</duration></backup>")
                    })
                };
                block += &back(k + usize::from(e.chord.is_some()))?;
                for id in *run {
                    let (old, value, len) = staged.remove(id).context("Z-Stimme")?;
                    ensure!(len == d, "Regel Z: Rasterwechsel");
                    remap.insert(old, remap.len());
                    block += &value;
                }
                block += &back(run.len() - 1 - k)?;
            } else if e.chord.is_none() {
                block = format!("<forward><duration>{d}</duration></forward>");
            }
            edits.push((span, block));
        }
    }
    ensure!(staged.is_empty(), "Regel Z: unvollständige Kette");
    ensure!(beams.is_empty(), "Regel Z: Balkenanker");
    let mut s = String::new();
    let mut pos = 0;
    for (r, value) in edits {
        ensure!(pos <= r.start, "Regel Z: doppelte Änderung");
        s.push_str(&p.print_xml[pos..r.start]);
        s.push_str(&value);
        pos = r.end;
    }
    s.push_str(&p.print_xml[pos..]);
    p.print_xml = s;
    p.events.retain(|e| !c.drop.contains(&e.id));
    for e in &mut p.events {
        if let Some(i) = e.print_note {
            e.print_note = Some(remap[&i])
        }
        if notes.contains(&e.id) {
            e.voice.clone_from(&voice);
            e.chord = None
        }
    }
    p.events.sort_by_key(|e| e.print_note.unwrap_or(usize::MAX));
    for b in &mut p.bindings {
        for i in &mut b.print_notes {
            *i = *remap.get(i).context("Regel Z: Quelle")?;
        }
    }
    p.links = links;
    Ok(split.len())
}
impl Sheet {
    pub fn regel_z(mut self) -> Result<(Self, String)> {
        let mut r = self
            .committed_reading
            .take()
            .or_else(|| self.replay.take())
            .context("Regel Z: fehlender Ursprungsplan")?;
        let p = &mut r.plan;
        let mut c = recognize(p).context("Regel Z: Zeitachse")?;
        let mut info = format!(
            "RegelZ: chains={} heads={} rests={}",
            c.runs.len(),
            c.runs.iter().map(Vec::len).sum::<usize>(),
            c.drop.len()
        );

        // A reproducible diagnostic over musical facts, never a selector.
        let chosen = c.runs.iter().flatten().copied().collect::<Set<_>>();
        let mut rows = Vec::new();
        for e in p
            .events
            .iter()
            .filter(|e| chosen.contains(&e.id) || c.drop.contains(&e.id))
        {
            let key = match e.kind {
                EventKind::Head { midi, .. } => i16::from(midi),
                EventKind::Rest => -1,
                _ => bail!("Regel Z: Ereignistyp"),
            };
            rows.push(format!(
                "{}/{}-{}/{}:{}:{}\n",
                e.at.num, e.at.den, e.end.num, e.end.den, e.staff, key
            ));
        }
        rows.sort_unstable();
        let fingerprint = rows.concat().bytes().fold(0xcbf29ce484222325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
        info.push_str(&format!(" selection={fingerprint:016x}"));
        let old=p.clone();
        let initial=c.drop.len();
        c.drop.extend(register::padding(p)?);
        info.push_str(&format!(" padding={}",c.drop.len()-initial));
        let split = if c.runs.is_empty() && c.drop.is_empty(){0}else{lanes(p,&c)?};
        let extra=register::apply(p,&mut info)?;
        let split=split+extra;
        // A tentative reading is committed only after full engraving and
        // independent replay, including the neighbours of the affected bars.
        let admit=|p:&Plan,split:usize,omitted:usize,shared:usize| -> Result<Sheet> {
            let mut groups = Vec::new();
            let es = p.events.iter().map(|e| (e.id, e)).collect::<Map<_, _>>();
            for l in &p.links {
                if let LinkKind::Beam(level) = l.kind {
                    let mut members = vec![];
                    for id in &l.events {
                        let [source] = es[id].heads.as_slice() else {
                            bail!("Regel Z: Balkenherkunft")
                        };
                        members.push(*source)
                    }
                    groups.push(BeamGroup { level, members })
                }
            }
            let owners = crate::z1::beam_owners(p, &groups).map_err(error)?;
            let mut input=r.input.clone();
            input.print_xml.clone_from(&p.print_xml);
            input.bindings.clone_from(&p.bindings);
            let proof = r.transit.as_ref().map(|(trace, projected)| Trace {
                plan: p,
                trace,
                projected: *projected,
            });
            let q = prepare_bound(&input, p, &owners, proof.as_ref(), None).map_err(error)?;
            let mut checked = verify(
                &input,
                p,
                &q,
                &owners,
                &groups,
                &r.declared,
                (proof.as_ref(), None,Some(&old)),
            )?;
            ensure!(
                checked.chords + split == self.chords + shared && checked.rests + c.drop.len() + omitted == self.rests,
                "Regel Z: Mengen"
            );
            // This is a terminal reading, never a new authority for another alteration.
            checked.replay = None;
            Ok(checked)
        };
        let mut latest=None;
        let parts=register::regel_m::apply(p,&mut info,|plan,n|{
            latest=Some(admit(plan,split+n,0,0)?);
            Ok(())
        })?;
        // Rule O sees the lines which M has kept.
        let lines=register::regel_o::shorten(p)?;
        info.push_str(&format!(" RegelO={lines} detached={}",split+parts));
        // M may move a witness of coverage or partition a beam. Use the
        // committed plan, never the temporary candidates or the seed.
        if p.master_xml==p.print_xml {
            // An implicit hook must be spelled out before the texts diverge.
            ensure!(lanes(p,&Choice::default())?==0,"Regel E: Akkordtrennung");
        }
        let short=register::regel_e::apply(p)?;
        let replaced=short.len();
        if replaced>0 {
            let trim=Choice{drop:short,..Choice::default()};
            ensure!(lanes(p,&trim)?==0,"Regel E: Akkordtrennung");
        }
        let more=register::pausen::redundant(p)?;
        let margins=more.len();
        let omitted=replaced+margins;
        if margins>0 {
            let trim=Choice{drop:more,..Choice::default()};
            ensure!(lanes(p,&trim)?==0,"Randpausen: Akkordtrennung");
        }
        // Rule R spells only the rests which remain.
        let pairs=register::regel_r::join(p)?;
        let joined=pairs.len();
        let omitted=omitted+joined;
        if joined>0 {
            let trim=Choice{drop:pairs,..Choice::default()};
            ensure!(lanes(p,&trim)?==0,"Regel R: Akkordtrennung");
        }
        let halves=register::regel_r::compound(p)?;
        let graces=register::regel_v::join(p)?;
        let lent=register::regel_x::exchange(p)?;
        let stems=register::halsrichtung::apply(p)?;
        // Rule T needs the final directions and is the last reading change.
        let shared=register::hals_teilen::apply(p)?;
        // Rule D adds a second stem to a head. It reads the settled groups.
        let opened=register::regel_d::open(p)?;
        let openings=p.shared_stems.2.len();
        let retired=opened.len();
        let omitted=omitted+retired;
        if retired>0 {
            let trim=Choice{drop:opened,..Choice::default()};
            ensure!(lanes(p,&trim)?==0,"Regel D: Akkordtrennung");
        }
        info.push_str(&format!(" RegelE={replaced} Randpausen={margins} RegelR={joined}+{halves} RegelV={graces} RegelX={lent} RegelT={shared} RegelD={openings}/{retired} H={stems:?}"));
        if lines==0 && omitted==0 && halves==0 && graces==0 && lent==0 && stems.changed==0 && shared==0 && openings==0 && let Some(checked)=latest {
            return einsatzpause::finish(checked,p,info)
        }
        if c.runs.is_empty() && c.drop.is_empty() && p.print_xml==old.print_xml {return einsatzpause::finish(self,&old,info)}
        let checked=admit(p,split+parts,omitted,shared)?;
        einsatzpause::finish(checked,p,info)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn line(shift: u8) -> Vec<Tone> {
        (0..4)
            .map(|id| Tone {
                id,
                at: id.into(),
                end: i128::from(id) + 1,
                pitch: shift,
            })
            .collect()
    }
    fn selected(row: &[Tone], start: i128) -> Option<Vec<Id>> {
        let mut on = Axis::new();
        let mut off = Axis::new();
        for &e in row {
            on.entry(e.at).or_default().push(e);
            off.entry(e.end).or_default().push(e);
        }
        chain(&on, &off, start, 4)
    }
    #[test]
    fn duplicate_transpose_and_permute() {
        let mut row = line(45);
        let ids = selected(&row, 0).unwrap();
        row.extend(line(78).into_iter().map(|x| Tone {
            at: x.at + 4,
            end: x.end + 4,
            id: x.id + 4,
            ..x
        }));
        row.reverse();
        assert_eq!(selected(&row, 0), Some(ids));
        assert_eq!(selected(&row, 4), Some(vec![4, 5, 6, 7]));
    }
    #[test]
    fn incomplete_irregular_and_ambiguous() {
        let mut row = line(42);
        row.pop();
        assert!(selected(&row, 0).is_none());
        let mut row = line(42);
        row[3].end += 1;
        assert!(selected(&row, 0).is_none());
        let mut row = line(42);
        row.push(Tone { id: 5, ..row[2] });
        assert!(selected(&row, 0).is_none());
    }
    #[test]
    fn protect_crossing_and_count() {
        let mut row = line(52);
        row.push(Tone {
            id: 6,
            at: 0,
            end: 2,
            pitch: 70,
        });
        assert!(selected(&row, 0).is_none());
        row.push(Tone {
            id: 7,
            at: 2,
            end: 4,
            pitch: 41,
        });
        assert!(selected(&row, 0).is_none());
        row[5].pitch = 68;
        assert!(selected(&row, 0).is_some());
    }
    #[test]
    fn continuing_outer_voice() {
        let mut row = line(55);
        row.push(Tone {
            id: 6,
            at: 0,
            end: 3,
            pitch: 70,
        });
        row.push(Tone {
            id: 7,
            at: 3,
            end: 4,
            pitch: 69,
        });
        assert_eq!(selected(&row, 0), Some(vec![0, 1, 2, 3]));
        row[5].pitch = 55;
        assert!(selected(&row, 0).is_none());
    }
    #[test]
    fn dotted_pulses() {
        assert_eq!(beat("6/8", 96), Some(144));
        assert_eq!(beat("common", 96), Some(96));
        assert_eq!(beat("3/4", 96), Some(96));
        assert_eq!(beat("4/0", 96), None);
    }
    fn fixture() -> Plan {
        let time = |n| Time::new(n, 4).unwrap();
        let mut events = vec![];
        for (i, (a, b, staff, voice)) in [
            (0, 1, 2, "2"),
            (1, 2, 2, "2"),
            (2, 3, 1, "1"),
            (3, 4, 1, "1"),
            (0, 2, 1, "1"),
            (2, 4, 2, "2"),
            (0, 4, 1, "3"),
            (0, 4, 1, ""),
        ]
        .into_iter()
        .enumerate()
        {
            let id = i as Id + 1;
            let kind = match i {
                0..=3 => EventKind::Head {
                    midi: 60,
                    written: String::new(),
                },
                7 => EventKind::Meter("common".into()),
                _ => EventKind::Rest,
            };
            events.push(Event {
                id,
                heads: if i < 4 { vec![id] } else { vec![] },
                bar: 1,
                staff,
                voice: voice.to_owned(),
                at: time(a),
                end: time(b),
                kind,
                print_note: (i < 7).then_some(i),
                visible: true,
                grace: None,
                chord: None,
            });
        }
        Plan {
            shared_stems: Default::default(),
            source: vec![],
            bindings: vec![],
            events,
            measures: vec![Bar {
                id: 1,
                start: time(0),
                end: time(4),
            }],
            links: vec![],
            warnings: vec![],
            master_xml: String::new(),
            print_xml: String::new(),
        }
    }
    #[test]
    fn simultaneous_rest_of_other_voice_survives() {
        let mut p = fixture();
        assert_eq!(recognize(&p).unwrap().drop, Set::from([5, 6]));
        p.events.reverse();
        assert_eq!(recognize(&p).unwrap().drop, Set::from([5, 6]));
    }
    #[test]
    fn same_staff_and_tied_fragments_do_not_create_a_run() {
        let mut p = fixture();
        for e in &mut p.events {
            e.staff = 1;
        }
        assert!(recognize(&p).unwrap().runs.is_empty());
        let mut p = fixture();
        p.links.push(Link {
            id: 1,
            kind: LinkKind::Tie,
            events: vec![1, 2],
        });
        assert!(recognize(&p).unwrap().runs.is_empty());
    }
    #[test]
    fn other_voice_material_and_protected_rest() {
        let mut p = fixture();
        let mut extra = p.events[0].clone();
        extra.id = 9;
        extra.end = Time::new(1, 1).unwrap();
        extra.voice = "1".into();
        extra.kind = EventKind::Head {
            midi: 35,
            written: String::new(),
        };
        p.events.push(extra);
        assert_eq!(recognize(&p).unwrap().drop, Set::from([6]));
        p.events[5].visible = false;
        assert!(recognize(&p).unwrap().runs.is_empty());
    }
    #[test]
    fn cursor_and_fragment_receipts_follow_musical_order() -> Result<()> {
        let mut p = fixture();
        // Scramble the two system blocks. This tests cursor and identity, not pitch recognition.
        let order = [2, 3, 4, 0, 1, 5, 6];
        let mut text = String::new();
        for (i, j) in order.into_iter().enumerate() {
            let e = &mut p.events[j];
            e.print_note = Some(i);
            let d = e.end.num * 4 / e.end.den as i64 - e.at.num * 4 / e.at.den as i64;
            let body = if j < 4 {
                p.bindings.push(Binding {
                    source: e.id,
                    master_notes: vec![i],
                    print_notes: vec![i],
                });
                "<pitch/>"
            } else {
                "<rest/>"
            };
            let stem = if j < 4 { "<stem>up</stem>" } else { "" };
            text += &format!(
                "<note>{body}<duration>{d}</duration><voice>{}</voice><type>16th</type>{stem}<staff>{}</staff></note>",
                e.voice, e.staff
            );
        }
        p.print_xml = format!("<measure>{text}</measure>");
        let c = recognize(&p).unwrap();
        lanes(&mut p, &c)?;
        let doc = document(&p.print_xml)?;
        let written = doc
            .descendants()
            .filter(|n| n.has_tag_name("note"))
            .collect::<Vec<_>>();
        assert_eq!(written.len(), 5);
        for (i, n) in written.iter().take(4).enumerate() {
            assert_eq!(field(*n, "voice")?, "4");
            assert_eq!(field(*n, "stem")?, if i < 2 { "up" } else { "down" });
            let b = p.bindings.iter().find(|b| b.source == i as Id + 1).unwrap();
            assert_eq!(b.print_notes, [i]);
            assert_eq!(b.master_notes, [if i < 2 { i + 3 } else { i - 2 }]);
        }
        assert_eq!(field(written[4], "voice")?, "3");
        assert_eq!(p.links.len(), 4);
        assert!(
            p.links
                .iter()
                .all(|l| l.events == [1, 2] || l.events == [3, 4])
        );
        Ok(())
    }
    #[test]
    fn rest_from_prior_beat_is_not_shortened() {
        let mut p = fixture();
        let mut prior = p.events[4].clone();
        prior.id = 12;
        prior.at = Time::new(-1, 4).unwrap();
        prior.end = Time::new(1, 4).unwrap();
        p.events.push(prior);
        let c = recognize(&p).unwrap();
        assert_eq!(c.runs.len(), 1);
        assert_eq!(c.drop, Set::from([5, 6]));
    }
    #[test]
    fn carrier_with_independent_obligation_blocks_elision() {
        let mut p = fixture();
        p.links.push(Link {
            id: 1,
            kind: LinkKind::Other("attached".into()),
            events: vec![5],
        });
        assert!(recognize(&p).unwrap().drop.is_empty());
    }
}
