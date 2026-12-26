//! Z2. Local engraving only. No process, cache or write authority.
use super::vertrag::*;
use std::collections::{BTreeMap, BTreeSet};
#[path = "satz_z2_ink.rs"]
mod ink;
#[path = "satz_z2_notes.rs"]
mod notes;
#[path = "satz_z2_space.rs"]
mod space;
use ink::*;
use notes::*;

fn bad(id: Id, reason: &str) -> Stop {
    Stop::Unresolved(format!("Z2 {id}: {reason}"))
}
fn cmp(a: Time, b: Time) -> std::cmp::Ordering {
    (i128::from(a.num) * i128::from(b.den)).cmp(&(i128::from(b.num) * i128::from(a.den)))
}
fn valid(t: Time) -> bool {
    Time::new(t.num, t.den) == Ok(t)
}
#[derive(Clone)]
struct Draft {
    rank:i8,
    /// Foreign beam ends on the same side: (chord at that end, end is the first)
    outside:Vec<(Id,bool)>,
    event: Id,
    offset: Point,
    bounds: Bounds,
    ink: Vec<Path>,
    uses: Vec<GlyphUse>,
}
fn empty(id: Id) -> Draft {
    Draft {
        rank:0,
        outside:vec![],
        uses: Vec::new(),
        event: id,
        offset: Point { x: 0., y: 0. },
        bounds: Bounds {
            left: 0.,
            right: 0.,
            top: 0.,
            bottom: 0.,
        },
        ink: vec![],
    }
}
fn order(e: &Event) -> (u8, u32, Id) {
    let seq = match e.kind {
        EventKind::Clef(_) => 0,
        EventKind::Key(_) => 1,
        EventKind::Meter(_) => 2,
        _ if e.grace.is_some() => 3,
        _ => 4,
    };
    (seq, e.grace.map_or(0, |x| x.1), e.id)
}
type Events<'a> = BTreeMap<Id, &'a Event>;
type Signs = BTreeMap<Id, Draft>;
pub fn measure(plan: &Plan, style: &Style) -> Outcome<Metrics> {
    Ok(measure_traced(plan, style)?.0)
}
pub fn measure_traced(plan: &Plan, style: &Style) -> Outcome<(Metrics, Vec<GlyphUse>)> {
    measure_with_groups(plan, style, &BTreeMap::new())
}
/// Independent original membership by link, as authenticated by Z1.
pub fn measure_with_groups(
    plan: &Plan,
    style: &Style,
    groups: &BTreeMap<Id, Vec<Id>>,
) -> Outcome<(Metrics, Vec<GlyphUse>)> {
    measure_inner(plan, style, groups, None)
}

// This never releases a scene. Keep a positive sequence receipt even
// when the independent measurement later stops at another sign.
pub(crate) fn probe_bound(
    proof: &crate::z1::projection::course::Reading<'_>,
    groups: &BTreeMap<Id, Vec<Id>>,
) -> Outcome<Outcome<(usize, usize)>> {
    let plan = proof.plan;
    let es = plan
        .events
        .iter()
        .map(|e| (e.id, e))
        .collect::<Events<'_>>();
    let doc = roxmltree::Document::parse(&plan.print_xml)
        .map_err(|why| Stop::Invalid(why.to_string()))?;
    let mut notes = read_notes(&doc, &es)?;
    links(plan, &es, &mut notes, groups, Some(proof))?;
    let style = crate::satz_druck::original_style();
    Ok(measure_inner(plan, &style, groups, Some(proof))
        .map(|(m, _)| (m.signs.len(), m.columns.len())))
}
pub(crate) fn measure_inner(
    plan: &Plan,
    style: &Style,
    groups: &BTreeMap<Id, Vec<Id>>,
    proof: Option<&crate::z1::projection::course::Reading<'_>>,
) -> Outcome<(Metrics, Vec<GlyphUse>)> {
    // Final placement adds the column, offset and contour coordinates on
    // either side, then subtracts the two edges. Budget sixteen rounded
    // operations at page scale, never subtract a tolerance in inspection.
    let page = style.paper_mm[0].max(style.paper_mm[1]) / style.sp_mm;
    let gap = spacing_gap(style);
    // Geometry for a separately witnessed projection may expose a later
    // obstacle. The inspection is incapable of changing a live print order.
    let projected = proof.is_some_and(|r| r.projected && std::ptr::eq(plan, r.plan));
    if !page.is_finite() || page <= 0. || style.gap_sp < 0. {
        return Err(bad(0, "Papierbreite"));
    }
    if !gap.is_finite()
        || !(0.0..=100.).contains(&gap)
        || !style.sp_mm.is_finite()
        || style.sp_mm <= 0.
        || plan.measures.is_empty()
    {
        return Err(Stop::Invalid("Z2 Stil/Takte".into()));
    }
    let mut bars = BTreeMap::new();
    let mut end = None;
    for b in &plan.measures {
        if !valid(b.start)
            || !valid(b.end)
            || !cmp(b.start, b.end).is_lt()
            || end.is_some_and(|t| t != b.start)
            || bars.insert(b.id, b).is_some()
        {
            return Err(bad(b.id, "Taktfolge"));
        }
        end = Some(b.end);
    }
    let mut es = Events::new();
    let mut by_bar: BTreeMap<Id, Vec<&Event>> = BTreeMap::new();
    for e in &plan.events {
        let b = bars.get(&e.bar).ok_or_else(|| bad(e.id, "Takt fehlt"))?;
        if !e.visible
            || !(1..=2).contains(&e.staff)
            || !valid(e.at)
            || !valid(e.end)
            || cmp(e.at, b.start).is_lt()
            || cmp(e.end, b.end).is_gt()
            || cmp(e.end, e.at).is_lt()
            || es.insert(e.id, e).is_some()
        {
            return Err(bad(e.id, "Sichtbarkeit, Identität oder Zeit"));
        }
        by_bar.entry(e.bar).or_default().push(e);
    }
    let doc =
        roxmltree::Document::parse(&plan.print_xml).map_err(|e| Stop::Invalid(e.to_string()))?;
    let mut notes = read_notes(&doc, &es)?;
    let oct = links(plan, &es, &mut notes, groups, proof)?;
    let mut signs = Signs::new();
    let mut clefs = [None; 2];
    let mut clef_ids = [None; 2];
    let mut keys = [None; 2];
    let mut repeats = BTreeMap::new();
    let mut columns = vec![];
    for b in &plan.measures {
        let items = by_bar
            .get_mut(&b.id)
            .ok_or_else(|| bad(b.id, "leerer Takt"))?;
        items.sort_by(|a, b| cmp(a.at, b.at).then_with(|| order(a).cmp(&order(b))));
        let mut state = BTreeMap::new();
        let mut extra = [0.0_f64; 2];
        for (s, amount) in extra.iter_mut().enumerate() {
            for k in 0..2 {
                if !items.iter().any(|e| {
                    e.at == b.start
                        && usize::from(e.staff) == s + 1
                        && matches!(
                            (&e.kind, k),
                            (EventKind::Clef(_), 0) | (EventKind::Key(_), 1)
                        )
                }) {
                    *amount += repeats.get(&(s, k)).copied().unwrap_or(0.);
                }
            }
        }
        for group in items.chunk_by(|a, b| a.at == b.at) {
            let mut attrs = BTreeSet::new();
            let split = split_steps(group, &notes, &es, plan)?;
            for &e in group {
                let mut m = empty(e.id);
                let s = usize::from(e.staff - 1);
                let role = order(e).0;
                if role < 3 && !attrs.insert((s, role)) {
                    return Err(bad(e.id, "doppeltes Attribut"));
                }
                match &e.kind {
                    EventKind::Clef(c) => {
                        let (code, y) = match c.as_str() {
                            "G2" => (0xe050, 1.),
                            "F4" => (0xe062, -1.),
                            _ => return Err(bad(e.id, "Schlüssel")),
                        };
                        clefs[s] = Some(c == "F4");
                        clef_ids[s] = Some(e.id);
                        let cue=if projected && e.at!=b.start{0.72}else{1.};put(&mut m, code, 0., y, cue)?;
                    }
                    EventKind::Key(k) => {
                        let new = k
                            .parse::<i8>()
                            .ok()
                            .filter(|v| (-7..=7).contains(v))
                            .ok_or_else(|| bad(e.id, "Tonart"))?;
                        let old = keys[s].unwrap_or(0);
                        let bass = clefs[s].ok_or_else(|| bad(e.id, "Schlüssel für Tonart"))?;
                        signature(&mut m, old, new, bass)?;
                        for u in &mut m.uses {
                            u.clef = clef_ids[s];
                        }
                        let mut repeat = empty(e.id);
                        signature(&mut repeat, 0, new, bass)?;
                        extent(&mut repeat);
                        repeats.insert(
                            (s, 1),
                            if new == 0 {
                                0.
                            } else {
                                repeat.bounds.right - repeat.bounds.left + gap
                            },
                        );
                        keys[s] = Some(new);
                        state.retain(|(staff, _), _| *staff != e.staff);
                    }
                    EventKind::Meter(v) => meter(&mut m, v, gap)?,
                    EventKind::Barline if e.at == b.end => {}
                    EventKind::Other(v) if v.starts_with("octave:") => {
                        let n = *oct.get(&e.id).ok_or_else(|| bad(e.id, "Oktavbindung"))?;
                        m.offset.y = if n > 0 { -5. } else { 5. };
                        if v == "octave:start" {
                            word(
                                &mut m,
                                match n {
                                    12 => "8va",
                                    -12 => "8vb",
                                    24 => "15ma",
                                    -24 => "15mb",
                                    _ => return Err(bad(e.id, "Oktavwert")),
                                },
                                true,
                                projected,
                            )?;
                        }
                    }
                    EventKind::Tempo(v) => tempo(&mut m, v)?,
                    EventKind::Text(v) => {
                        let italic = matches!(v.as_str(), "8va" | "8vb" | "15ma" | "15mb");
                        m.offset.y = if italic && v.ends_with('b') {
                            5.
                        } else if italic {
                            -5.
                        } else {
                            -6.5
                        };
                        word(&mut m, v, italic, projected)?;
                    }
                    EventKind::Head { .. } | EventKind::Rest => {
                        let note = notes.get_mut(&e.id).ok_or_else(|| bad(e.id, "Drucknote"))?;
                        let bass = clefs[s]
                            .or(note.bass)
                            .ok_or_else(|| bad(e.id, "Schlüssel"))?;
                        let key = keys[s]
                            .or(note.key)
                            .ok_or_else(|| bad(e.id, "Tonart fehlt"))?;
                        body(e, &mut m, note, bass, key, &mut state, &split)?;
                    }
                    _ => return Err(bad(e.id, "fehlende Zeichenmetrik")),
                }
                extent(&mut m);
                if role == 0 {
                    repeats.insert((s, 0), m.bounds.right - m.bounds.left + gap);
                }
                signs.insert(e.id, m);
            }
            columns.push(Column {
                id: columns.len() as Id + 1,
                bar: b.id,
                at: group[0].at,
                events: group.iter().map(|e| e.id).collect(),
                left: 0.,
                right: 0.,
            });
        }
        repeats.insert((2, b.id), extra[0].max(extra[1]));
    }
    stems(plan, &es, &notes, &mut signs, gap, projected)?;
    place_tempi(&es, &mut signs, &columns, gap)?;
    if projected {
        space::beam_clearance(plan, &es, &mut signs, &columns, gap)?;
    }
    // Place rests before measuring the continuous octave line. A rest
    // displaced by the final stems can extend beyond its original row.
    let bands = space::Bands::new(plan, &es, &signs);
    for column in &columns {
        space::place_attacks(column,&es,&mut signs,gap,&bands,projected);
    }
    place_tempi(&es, &mut signs, &columns, gap)?;
    double_stems(plan, &mut signs)?;
    // Committed stem changes also affect the ordinary two-document route.
    place_octaves(plan, &es, &mut signs, gap)?;
    let uses = signs
        .values_mut()
        .flat_map(|m| std::mem::take(&mut m.uses))
        .collect();
    Ok((
        space::finish(plan, &es, signs, columns, &repeats, (gap,projected,style.paper_mm[0]/style.sp_mm-style.margins_sp[0]-style.margins_sp[2]))?,
        uses,
    ))
}
// The held head which opens a figure gets a second stem on its other side.
// It ends on the common axis of the beam. The slope and the band between
// this stem and the figure follow from the final horizontal positions.
fn double_stems(plan: &Plan, signs: &mut Signs) -> Outcome<()> {
    for &id in &plan.shared_stems.2 {
        let o = crate::z1::opening(plan, id, None).ok_or_else(|| bad(id, "Doppelhals ohne Beleg"))?;
        let tip = signs
            .get(&o.next)
            .and_then(|m| {
                m.ink.iter().find_map(|p| match p.commands.as_slice() {
                    [Command::Move(_), Command::Line(t)] if p.link == Some(o.beam) => {
                        Some(m.offset.y + t.y)
                    }
                    _ => None,
                })
            })
            .ok_or_else(|| bad(id, "Hals der Figur"))?;
        let m = signs.get_mut(&id).ok_or_else(|| bad(id, "Doppelhals"))?;
        let mut stems = m.ink.iter().filter_map(|p| match p.commands.as_slice() {
            [Command::Move(a), Command::Line(b)] if a.x == b.x => Some((*a, *b, p.stroke_sp?)),
            _ => None,
        });
        let (foot, own, width) = stems.next().ok_or_else(|| bad(id, "Hals der gehaltenen Note"))?;
        if stems.next().is_some() {
            return Err(bad(id, "dritter Hals"));
        }
        let y = tip - m.offset.y;
        let out = (y - foot.y).signum();
        if out == (own.y - foot.y).signum() || (y - foot.y).abs() < 1. {
            return Err(bad(id, "gleichgerichtete Hälse"));
        }
        // Mirror the foot at the centre of the head.
        let head = {
            let mut t = empty(id);
            t.ink.push(m.ink[0].clone());
            extent(&mut t);
            t.bounds
        };
        let x = head.left + head.right - foot.x;
        line(m, Point { x, y: -foot.y }, Point { x, y }, width, None);
        extent(m);
    }
    Ok(())
}
// A complete octave line has one signed height. Reserve the actual text
// and inward hook, even if a later line break falls inside its span.
fn place_octaves(plan: &Plan, es: &Events<'_>, signs: &mut Signs, gap: f64) -> Outcome<()> {
    for link in &plan.links {
        let LinkKind::Octave(n) = link.kind else {
            continue;
        };
        let first = es[link
            .events
            .first()
            .ok_or_else(|| bad(link.id, "Oktavanfang"))?];
        let last = es[link
            .events
            .last()
            .ok_or_else(|| bad(link.id, "Oktavende"))?];
        let side = -f64::from(n.signum());
        let mut labels: BTreeSet<_> = link.events.iter().copied().collect();
        for e in &plan.events {
            if let EventKind::Text(word) = &e.kind
                && matches!(word.as_str(), "8va" | "8vb" | "15ma" | "15mb")
                && word.ends_with('b') == (n < 0)
                && e.staff == first.staff
                && link
                    .events
                    .iter()
                    .any(|id| es[id].at == e.at && es[id].bar == e.bar)
            {
                labels.insert(e.id);
            }
        }
        let inward = labels
            .iter()
            .filter_map(|id| signs.get(id))
            .map(|s| {
                if n > 0 {
                    s.bounds.bottom
                } else {
                    -s.bounds.top
                }
            })
            .fold(1.05, f64::max);
        let mut distance = 5.0_f64;
        for e in &plan.events {
            if !e.visible
                || e.staff != first.staff
                || labels.contains(&e.id)
                || cmp(e.at, last.at).is_gt()
                || cmp(e.end, first.at).is_lt()
                || !matches!(
                    e.kind,
                    EventKind::Head { .. }
                        | EventKind::Rest
                        | EventKind::Clef(_)
                        | EventKind::Key(_)
                        | EventKind::Meter(_)
                        | EventKind::Tempo(_)
                )
            {
                continue;
            }
            if let Some(m) = signs.get(&e.id) {
                let edge = if n > 0 {
                    -m.bounds.top
                } else {
                    m.bounds.bottom
                };
                // The outermost level is a half-space band about the stem
                // tip. Its contour extends beyond the cap of the stem.
                let rim = if m.ink.iter().any(|p| p.link.is_some()) {
                    0.25
                } else {
                    0.
                };
                distance = distance.max(side * m.offset.y + edge + inward + gap + rim);
            }
        }
        for id in labels {
            signs
                .get_mut(&id)
                .ok_or_else(|| bad(id, "Oktavzeichen"))?
                .offset
                .y = side * distance;
        }
    }
    Ok(())
}
/// Bravura 1.482 engravingDefaults, left stroke, clearance, right stroke.
pub const LIGHT_HEAVY: (f64, f64, f64) = (0.16, 0.40, 0.50);
pub use ink::GlyphUse;

/// Bravura 1.482 U+E000 cubic ink extrema in sp at 4 sp/em.
const BRACE_TOP: f64 = 4.002440491736326;
const BRACE_HEIGHT: f64 = BRACE_TOP + 0.0025306122448979593;
pub fn brace_width(height: f64) -> Outcome<f64> {
    if !height.is_finite() || height <= 0. || height > 1.0e6 {
        return Err(bad(0, "Akkoladenhöhe"));
    }
    Ok(height * 0.2774149546409591 / BRACE_HEIGHT)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Regular,
    Italic,
    Bold,
    Music,
}
// Only the title's visible paths may substitute missing characters.
// The binding and the original metadata retain the complete UTF-8 string.
pub fn title_face(event: Id, text: &str, em: f64, width: f64) -> Outcome<(Metric, Vec<GlyphUse>)> {
    if !width.is_finite() || width <= 0. {
        return Err(bad(event, "Titelbreite"));
    }
    let mut visible = String::new();
    for c in text.chars() {
        if regular_char(c) {
            visible.push(c);
        } else {
            visible.push_str(&format!("[U+{:04X}]", c as u32));
        }
    }
    let full = label_face(event, &visible, em, Face::Regular)?;
    let span = full.0.bounds.right - full.0.bounds.left;
    if span <= width {
        return Ok(full);
    }
    let size = em * (width * 0.99 / span).max(0.5);
    let mut remaining = visible.trim();
    let mut block = empty(event);
    let mut top = 0.;
    while !remaining.is_empty() {
        let mut line = remaining;
        let (m, glyphs) = loop {
            let row = label_face(event, line, size, Face::Regular)?;
            let w = row.0.bounds.right - row.0.bounds.left;
            if w <= width { break row; }
            let n = line.chars().count();
            if n < 2 { return Err(bad(event, "Titelbreite")); }
            let count = ((n as f64 * width / w).floor() as usize).clamp(1, n - 1);
            let end = line.char_indices().nth(count).ok_or_else(|| bad(event, "Titelumbruch"))?.0;
            let prefix = &line[..end];
            let split = prefix.rfind(char::is_whitespace).filter(|&i| i >= end / 2).unwrap_or(end);
            line = prefix[..split].trim_end();
        };
        let dx = -(m.bounds.left + m.bounds.right) / 2.;
        let dy = top - m.bounds.top;
        for g in glyphs {
            put(&mut block, g.code, g.origin.x + dx, g.origin.y + dy, g.scale)?;
        }
        top += m.bounds.bottom - m.bounds.top + size * 0.35;
        remaining = remaining[line.len()..].trim_start();
    }
    extent(&mut block);
    Ok((Metric { event, offset: block.offset, bounds: block.bounds, ink: block.ink }, block.uses))
}

#[cfg(test)]
#[test]
fn title_width_and_fallback_are_local_to_titles() {
    let normal = label_face(1, "Prélude", 4., Face::Regular).unwrap();
    assert_eq!(title_face(1, "Prélude", 4., 90.).unwrap().0.bounds, normal.0.bounds);
    for text in ["W".repeat(90), "Čeněk ピアノ曲 🎹".into()] {
        let (m, g) = title_face(1, &text, 4., 50.).unwrap();
        assert!(m.bounds.right - m.bounds.left <= 50. && !g.is_empty());
    }
    assert!(label_face(1, "🎹", 4., Face::Regular).is_err());
}

pub fn label_face(
    event: Id,
    text: &str,
    em_sp: f64,
    face: Face,
) -> Outcome<(Metric, Vec<GlyphUse>)> {
    let offset = match face {
        Face::Regular => 0,
        Face::Italic => 65536,
        Face::Bold => 131072,
        Face::Music => return Err(bad(event, "Musikschrift für Text")),
    };
    if text.trim().is_empty() || !em_sp.is_finite() || !(0.01..=100.).contains(&em_sp) {
        return Err(bad(event, "Beschriftung"));
    }
    let mut d = empty(event);
    let mut x = 0.0_f64;
    let mut right: Option<f64> = None;
    for c in text.chars() {
        if c >= '\u{e000}' {
            return Err(bad(event, "Textcode"));
        }
        let mut glyph = empty(event);
        put(&mut glyph, c as u32 + offset, 0., 0., em_sp / 1.8)?;
        if !glyph.ink.is_empty() {
            extent(&mut glyph);
            if let Some(edge) = right {
                x = x.max(edge + em_sp / 64. - glyph.bounds.left);
            }
            right = Some(x + glyph.bounds.right);
        }
        x += put(&mut d, c as u32 + offset, x, 0., em_sp / 1.8)?;
    }
    extent(&mut d);
    Ok((
        Metric {
            event,
            offset: d.offset,
            bounds: d.bounds,
            ink: d.ink,
        },
        d.uses,
    ))
}
pub fn brace_local() -> Outcome<(Path, Bounds)> {
    let mut d = empty(0);
    put(&mut d, 0xe000, 0., 0., 1.)?;
    Ok((
        d.ink.pop().ok_or_else(|| bad(0, "Akkolade"))?,
        Bounds {
            left: 0.,
            top: -BRACE_TOP,
            right: 0.2774149546409591,
            bottom: 0.0025306122448979593,
        },
    ))
}

/// A repeated signature is bound to the clef at the destination, never to a
/// cancellation sequence taken from the original occurrence.
pub fn repeat_key(plan: &Plan, key: Id, clef: Id) -> Outcome<(Metric, Vec<GlyphUse>)> {
    let find = |id| {
        let mut it = plan.events.iter().filter(|e| e.id == id);
        let e = it.next().ok_or_else(|| bad(id, "fehlendes Attribut"))?;
        if !e.visible || it.next().is_some() {
            return Err(bad(id, "Attributbindung"));
        }
        Ok(e)
    };
    let k = find(key)?;
    let c = find(clef)?;
    if k.staff != c.staff || !(1..=2).contains(&c.staff) {
        return Err(bad(key, "fremde Zeile"));
    }
    let (EventKind::Key(v), EventKind::Clef(name)) = (&k.kind, &c.kind) else {
        return Err(bad(key, "Rolle"));
    };
    let n = v
        .parse::<i8>()
        .ok()
        .filter(|x| (-7..=7).contains(x))
        .ok_or_else(|| bad(key, "Vorzeichnung"))?;
    let bass = match name.as_str() {
        "G2" => false,
        "F4" => true,
        _ => return Err(bad(clef, "Schlüssel")),
    };
    let mut d = empty(key);
    signature(&mut d, 0, n, bass)?;
    extent(&mut d);
    for u in &mut d.uses {
        u.clef = Some(clef)
    }
    Ok((
        Metric {
            event: key,
            offset: d.offset,
            bounds: d.bounds,
            ink: d.ink,
        },
        d.uses,
    ))
}
fn spacing_gap(style: &Style) -> f64 {
    let page = (style.paper_mm[0].max(style.paper_mm[1]) / style.sp_mm).max(1.);
    style.gap_sp + 16. * (page.next_up() - page)
}
/// Prospective end-of-system cues. The caller supplies one complete,
/// source-authorized transition set and chooses the actual break.
pub fn announcement(
    plan: &Plan,
    metrics: &Metrics,
    style: &Style,
    bar: Id,
    changes: &[(Id, Id)],
) -> Outcome<Vec<Metric>> {
    let index = plan
        .measures
        .iter()
        .position(|b| b.id == bar)
        .filter(|i| *i > 0)
        .ok_or_else(|| bad(bar, "kein Folgetakt"))?;
    let t = plan.measures[index].start;
    let gap = spacing_gap(style);
    if !gap.is_finite() || style.gap_sp < 0. {
        return Err(bad(bar, "Abstand"));
    }
    let mut expected = BTreeMap::new();
    for e in plan
        .events
        .iter()
        .filter(|e| e.bar == bar && e.at == t && order(e).0 < 3)
    {
        let role = order(e).0;
        let prev = plan
            .events
            .iter()
            .filter(|f| f.staff == e.staff && order(f).0 == role && cmp(f.at, t).is_lt())
            .max_by(|a, b| cmp(a.at, b.at))
            .ok_or_else(|| bad(e.id, "Vorwert fehlt"))?;
        if prev.kind != e.kind {
            expected.insert((e.staff, role), (prev.id, e.id));
        }
    }
    if expected.len() != changes.len()
        || expected.values().copied().collect::<BTreeSet<_>>() != changes.iter().copied().collect()
    {
        return Err(bad(bar, "Ankündigungen unvollständig oder fremd"));
    }
    let mut out = vec![];
    let mut start = [0.; 2];
    for ((staff, _), (_, id)) in expected {
        let mut matching = metrics.signs.iter().filter(|m| m.event == id);
        let mut m = matching
            .next()
            .ok_or_else(|| bad(id, "Ankündigungsmetrik"))?
            .clone();
        if matching.next().is_some() {
            return Err(bad(id, "mehrdeutige Ankündigungsmetrik"));
        }
        let current = plan
            .events
            .iter()
            .find(|e| e.id == id)
            .ok_or_else(|| bad(id, "Ankündigungsereignis fehlt"))?;
        if let EventKind::Meter(value) = &current.kind {
            // A stale metric can retain the same owner after a form change.
            let mut required = empty(id);
            meter(&mut required, value, gap)?;
            extent(&mut required);
            if m.ink != required.ink
                || m.bounds != required.bounds
                || m.offset.y != required.offset.y
            {
                return Err(bad(id, "falsche Taktartdarstellung"));
            }
        }
        if m.ink.is_empty() || !(1..=2).contains(&staff) || m.ink.iter().any(|p| p.owners != [id]) {
            return Err(bad(id, "Ankündigungsbeleg"));
        }
        let x = &mut start[usize::from(staff - 1)];
        m.offset.x = *x - m.bounds.left;
        *x = m.offset.x + m.bounds.right + gap;
        out.push(m);
    }
    Ok(out)
}

/// Style-bound two-staff brace (#2362). Create once before vertical expansion.
/// Vertical extent and ink width are independent after construction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixedBrace {
    width: f64,
}
impl FixedBrace {
    pub fn new(style: &Style) -> Outcome<Self> {
        let gap = style.staff_gap_sp;
        if !gap.is_finite() || gap < 0. {
            return Err(bad(0, "Stilabstand"));
        }
        Ok(Self {
            width: brace_width(8. + gap)?,
        })
    }
    pub fn width(self) -> f64 {
        self.width
    }
    pub fn draw(self, right: f64, top: f64, height: f64, owners: Vec<Id>) -> Outcome<Path> {
        if !right.is_finite()
            || !top.is_finite()
            || right.abs() > 1.0e6
            || top.abs() > 1.0e6
            || !height.is_finite()
            || !(8.0..=1.0e6).contains(&height)
            || owners.iter().collect::<BTreeSet<_>>().len() != owners.len()
        {
            return Err(bad(0, "Akkoladenrahmen"));
        }
        let (mut path, b) = brace_local()?;
        let transform = |p: &mut Point| {
            p.x = right + self.width * (p.x - b.right) / (b.right - b.left);
            p.y = top + height * (p.y - b.top) / (b.bottom - b.top);
        };
        for c in &mut path.commands {
            match c {
                Command::Move(p) | Command::Line(p) => transform(p),
                Command::Cubic(p, q, r) => {
                    transform(p);
                    transform(q);
                    transform(r);
                }
                Command::Close => {}
            }
        }
        path.owners = owners;
        Ok(path)
    }
}

// Tempo stays on its onset. Reserve vertical clearance before the preliminary
// column pass and again after beam correction, before placing octave lanes.
fn tempo_y(current: f64, bottom: f64, top: f64, gap: f64) -> f64 {
    let limit = top - gap - bottom;
    if current + bottom + gap > top {
        // Round outward so recomputing the two sums cannot lose the gap.
        limit.next_down().next_down()
    } else {
        current
    }
}

fn place_tempi(es: &Events<'_>, signs: &mut Signs, columns: &[Column], gap: f64) -> Outcome<()> {
    for column in columns {
        for &id in &column.events {
            let e = es[&id];
            if !matches!(e.kind, EventKind::Tempo(_)) || signs[&id].ink.is_empty() {
                continue;
            }
            let mut y = signs[&id].offset.y;
            let bottom = signs[&id].bounds.bottom;
            let top = signs[&id].bounds.top;
            let mut contact = false;
            for other in &column.events {
                let body = es[other];
                if body.staff != e.staff || !matches!(body.kind, EventKind::Head { .. } | EventKind::Rest) {
                    continue;
                }
                let m = &signs[other];
                if !m.ink.is_empty() {
                    contact |= signs[&id].offset.y + top < m.offset.y + m.bounds.bottom + gap
                        && m.offset.y + m.bounds.top < signs[&id].offset.y + bottom + gap;
                    y = tempo_y(y, bottom, m.offset.y + m.bounds.top, gap);
                }
            }
            if !contact {
                continue;
            }
            if !y.is_finite() {
                return Err(bad(id, "Tempoabstand"));
            }
            signs.get_mut(&id).ok_or_else(|| bad(id, "Tempoanker"))?.offset.y = y;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tempo_extent_tests {
    use super::*;
    #[test]
    fn clear_and_touching_extents_remain_fixed() {
        for y in [-7.0, -6.5] {
            assert_eq!(tempo_y(y, 1., -5., 0.5), y);
        }
    }
    #[test]
    fn reserve_actual_clearance_in_both_orders() {
        for edges in [[-5.31, -6.2], [-6.2, -5.31]] {
            let reserve = |y, top| tempo_y(y, 1.01248, top, 0.50000242);
            let y = edges.into_iter().fold(-6.5, reserve);
            assert!(y + 1.01248 + 0.50000242 <= -6.2);
            assert_eq!(edges.into_iter().fold(y, reserve), y);
        }
    }
}

#[cfg(test)]
mod octave_extent_test {
    use super::*;
    #[test]
    fn one_height_for_all_anchors_on_each_side() -> Outcome<()> {
        for n in [-24, -12, 12, 24] {
            let item = |id, t, staff, kind| Event {
                id,
                heads: vec![],
                bar: 4,
                staff,
                voice: "7".into(),
                at: Time::new(t, 1).unwrap(),
                end: Time::new(t, 1).unwrap(),
                kind,
                print_note: None,
                visible: true,
                grace: None,
                chord: None,
            };
            let events = vec![
                item(1, 1, 1, EventKind::Other("octave:start".into())),
                item(2, 2, 1, EventKind::Other("octave:continue".into())),
                item(3, 3, 1, EventKind::Other("octave:stop".into())),
                item(4, 2, 1, EventKind::Rest),
                item(5, 2, 2, EventKind::Rest),
                item(6, 4, 1, EventKind::Rest),
                item(
                    7,
                    2,
                    1,
                    EventKind::Text(if n > 0 { "8va" } else { "8vb" }.into()),
                ),
            ];
            let plan = Plan {
                shared_stems: Default::default(),
                source: vec![],
                bindings: vec![],
                measures: vec![],
                events,
                links: vec![Link {
                    id: 10,
                    kind: LinkKind::Octave(n),
                    events: vec![1, 2, 3],
                }],
                warnings: vec![],
                master_xml: String::new(),
                print_xml: String::new(),
            };
            let es = plan.events.iter().map(|e| (e.id, e)).collect();
            let mut signs: Signs = plan.events.iter().map(|e| (e.id, empty(e.id))).collect();
            for id in 4..=6 {
                let b = &mut signs.get_mut(&id).unwrap().bounds;
                b.top = if id == 4 { -7. } else { -40. };
                b.bottom = -b.top;
            }
            place_octaves(&plan, &es, &mut signs, 0.5)?;
            for id in [1, 2, 3, 7] {
                assert_eq!(signs[&id].offset.y, -f64::from(n.signum()) * 8.55);
            }
            assert_eq!(signs[&4].offset.y, 0.);
            signs.remove(&2);
            assert!(place_octaves(&plan, &es, &mut signs, 0.5).is_err());
        }
        Ok(())
    }
}

#[path="satz_z2_attack.rs"]
mod attack;
pub(crate) use attack::AIR;
/// Every active voice must be accounted for over the whole silent interval.
/// This includes a note held across the onset and invisible source events.
pub(crate) fn silent_group<'a>(events:impl Iterator<Item=&'a Event>,ids:&[Id],r:&Event)->bool{
    let mut voices=BTreeSet::new();
    let mut resting=BTreeSet::new();
    for e in events.filter(|e|e.staff==r.staff && e.bar==r.bar && e.grace.is_none() && matches!(e.kind,EventKind::Head{..}|EventKind::Rest)){
        voices.insert(&e.voice);
        if cmp(e.at, r.end).is_lt() && cmp(r.at, e.end).is_lt()
            && (e.kind != EventKind::Rest || !e.visible || e.at != r.at || e.end != r.end
                || !ids.contains(&e.id) || !resting.insert(&e.voice))
        {
            return false;
        }
    }
    resting.len()==ids.len() && voices==resting
}

// The same head edges are compared in local and page coordinates. Translation
// can turn tangency into a one-ULP overlap. Only allow adjacent finite floats.
pub(crate) fn heads_clear(a: Bounds, b: Bounds) -> bool {
    let apart = |end: f64, start: f64| {
        end.is_finite() && start.is_finite() && end <= start.next_up()
    };
    apart(a.right, b.left) || apart(b.right, a.left)
        || apart(a.bottom, b.top) || apart(b.bottom, a.top)
}

#[cfg(test)]
mod head_edge_tests {
    use super::*;

    #[test]
    fn translated_tangent_heads_keep_their_axis() {
        for edge in [-32.0_f64, 0.0, 31.9329728794, 128.0] {
            let a = Bounds { left: 0., right: 1., top: edge - 1., bottom: edge };
            let b = Bounds { top: edge.next_down(), bottom: edge + 1., ..a };
            assert!(heads_clear(a, b) && heads_clear(b, a));
            assert!(heads_clear(a, Bounds { top: edge, ..b }));
            assert!(!heads_clear(a, Bounds { top: b.top.next_down(), ..b }));
            assert!(!heads_clear(a, Bounds { top: edge - 0.01, ..b }));
        }
    }

    #[test]
    fn horizontal_tangency_does_not_allow_real_head_overlap() {
        let a = Bounds { left: 0., right: 1., top: 0., bottom: 1. };
        let b = Bounds { left: 1.0_f64.next_down(), right: 2., ..a };
        assert!(heads_clear(a, b) && heads_clear(b, a));
        assert!(!heads_clear(a, Bounds { left: b.left.next_down(), ..b }));
        assert!(!heads_clear(a, a));
    }
}
