//! Only classify raw differences. Never provide an input to the scene gate.
use etuschlopf::z1::WrittenAdvance;
use roxmltree::{Document, Node};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct Lane(u64, usize, i64, u8, String);
#[derive(Default)]
struct Grid {
    cut_xml: BTreeMap<(Lane, i64, i64), String>,
    mirrored: BTreeSet<(u64, usize)>,
    values: BTreeSet<usize>,
    rests: BTreeMap<usize, (Lane, i64, i64)>,
    steps: BTreeMap<(u64, usize), (usize, Lane, i64, i64)>,
    invalid: BTreeSet<u64>,
}
fn value<'a>(n: Node<'a, '_>, tag: &str) -> Option<&'a str> {
    let mut it = n.children().filter(|x| x.has_tag_name(tag));
    let s = it.next()?.text()?.trim();
    (it.next().is_none() && !s.is_empty()).then_some(s)
}
// A changed written value must itself spell the claimed duration.
// Restrict the local proof to plain binary values with at most three dots.
fn notated(n: Node<'_, '_>, unit: i64, len: i64) -> bool {
    if n.attributes().len() != 0
        || n.children().filter(Node::is_element).any(|c| {
            !matches!(
                c.tag_name().name(),
                "rest" | "duration" | "voice" | "type" | "staff" | "dot"
            ) || c.attributes().len() != 0
                || c.children().any(|x| x.is_element())
        })
    {
        return false;
    }
    let divisor = match value(n, "type") {
        Some("whole") => 1,
        Some("half") => 2,
        Some("quarter") => 4,
        Some("eighth") => 8,
        Some("16th") => 16,
        Some("32nd") => 32,
        Some("64th") => 64,
        Some("128th") => 128,
        _ => return false,
    };
    let dots = n.children().filter(|x| x.has_tag_name("dot")).count();
    if dots > 3 {
        return false;
    }
    let scale = 1i128 << dots;
    i128::from(len) * divisor * scale == 4 * i128::from(unit) * (2 * scale - 1)
}
fn grid(xml: &str, proof: &[WrittenAdvance], master: Option<&Grid>) -> Option<Grid> {
    let doc = Document::parse(xml).ok()?;
    let mut g = Grid::default();
    let mut parts = doc
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("part"));
    let part = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    let (mut id, mut unit) = (0, 0i64);
    for (i, m) in part
        .children()
        .filter(|n| n.has_tag_name("measure"))
        .enumerate()
    {
        let bar = i as u64 + 1;
        let (mut tick, mut run, mut ord) = (0i64, 0, 0);
        for n in m.children().filter(Node::is_element) {
            let has = |tag: &str| n.children().any(|x| x.has_tag_name(tag));
            let kind = n.tag_name().name();
            if kind == "attributes" && has("divisions") {
                unit = value(n, "divisions")?.parse().ok()?;
            }
            if !matches!(kind, "note" | "forward" | "backup") {
                continue;
            }
            if kind == "note" {
                id += 1;
                if has("chord") || has("grace") {
                    if has("rest") {
                        g.invalid.insert(bar);
                    }
                    continue;
                }
            }
            let len = value(n, "duration")?.parse::<i64>().ok()?;
            if len <= 0 || unit <= 0 {
                return None;
            }
            if kind == "backup" {
                tick = tick.checked_sub(len).filter(|x| *x >= 0)?;
                run += 1;
                continue;
            }
            let at = tick;
            tick = tick.checked_add(len)?;
            if kind == "forward" {
                ord += 1;
                let mut hits = proof.iter().filter(|p| p.bytes == n.range());
                if let Some(p) = hits.next()
                    && hits.next().is_none()
                    && (p.bar, p.at, p.end, p.unit) == (bar, at, tick, unit)
                    && matches!(p.staff, 1 | 2)
                    && !p.voice.is_empty()
                    && (!has("staff") || value(n, "staff")?.parse::<u8>().ok()? == p.staff)
                    && (!has("voice") || value(n, "voice")? == p.voice)
                {
                    if has("staff") && has("voice") {
                        g.cut_xml.insert(
                            (Lane(bar, run, unit, p.staff, p.voice.clone()), at, tick),
                            xml[n.range()].into(),
                        );
                    }
                    g.steps.insert(
                        (bar, ord),
                        (
                            n.range().start,
                            Lane(bar, run, unit, p.staff, p.voice.clone()),
                            at,
                            tick,
                        ),
                    );
                } else if let Some(m) = master
                    && !proof.iter().any(|p| p.bytes == n.range())
                    && has("staff")
                    && has("voice")
                    && !m.invalid.contains(&bar)
                    && let Some(lane) = value(n, "staff")
                        .and_then(|v| v.parse::<u8>().ok())
                        .zip(value(n, "voice"))
                        .map(|(staff, voice)| Lane(bar, run, unit, staff, voice.into()))
                    && m.cut_xml
                        .get(&(lane.clone(), at, tick))
                        .is_some_and(|raw| raw == &xml[n.range()])
                {
                    // Local comparison only. Never issue a new writer receipt.
                    g.steps
                        .insert((bar, ord), (n.range().start, lane, at, tick));
                    g.mirrored.insert((bar, ord));
                } else {
                    g.invalid.insert(bar);
                }
            } else if has("rest") {
                let staff = value(n, "staff")?.parse().ok()?;
                if !matches!(staff, 1 | 2)
                    || has("pitch")
                    || n.attribute("print-object").unwrap_or("yes") != "yes"
                {
                    g.invalid.insert(bar);
                    continue;
                }
                if notated(n, unit, len) {
                    g.values.insert(id);
                }
                g.rests.insert(
                    id,
                    (
                        Lane(bar, run, unit, staff, value(n, "voice")?.into()),
                        at,
                        tick,
                    ),
                );
            }
        }
    }
    Some(g)
}
impl Grid {
    fn spans(&self, bar: u64) -> Option<Vec<(Lane, i64, i64)>> {
        if self.invalid.contains(&bar) {
            return None;
        }
        let mut spans = self
            .rests
            .values()
            .filter(|(l, _, _)| l.0 == bar)
            .cloned()
            .collect::<Vec<_>>();
        spans.extend(
            self.steps
                .values()
                .filter(|(_, l, _, _)| l.0 == bar)
                .map(|(_, l, a, b)| (l.clone(), *a, *b)),
        );
        spans.sort();
        let mut out = Vec::<(Lane, i64, i64)>::new();
        for (l, a, b) in spans {
            if let Some((prev, _, end)) = out.last_mut()
                && *prev == l
            {
                if a < *end {
                    return None;
                }
                if a == *end {
                    *end = b;
                    continue;
                }
            }
            out.push((l, a, b));
        }
        Some(out)
    }
}
// Rebind only an identical labelled master cut in its exact run. Neutral
// movements still need the independent print journal. Never publish this list.
pub(in super::super) fn mixed_steps(master:&str,print:&str,left:&[WrittenAdvance],right:&[WrittenAdvance])->Option<Vec<WrittenAdvance>> {
    if left.is_empty() || right.is_empty(){return None}
    let m=grid(master,left,None)?;
    let e=grid(print,right,Some(&m))?;
    if !m.invalid.is_empty() || !e.invalid.is_empty() || m.steps.len()!=left.len()
        || e.steps.len()!=right.len()+e.mirrored.len(){return None}
    // An adopted neutral retirement may already be in the print journal
    // at a labelled master's position. Count that interval exactly once.
    for (_,lane,a,b) in m.steps.values(){
        // A single interior cut needs measured rests on both sides.
        let measured=|from,to| m.rests.iter().any(|(id,(r,u,v))|
            r==lane && *u==from && *v==to && m.values.contains(id));
        if e.steps.values().filter(|(_,l,x,y)| l==lane && x<=a && b<=y
            && (x==a || measured(*x,*a))
            && (y==b || (x<a && measured(*b,*y)))).count()!=1
            || m.spans(lane.0)?!=e.spans(lane.0)? {return None}
    }
    let mut rows=right.to_vec();
    let mut used=BTreeSet::new();
    for key in &e.mirrored{
        let (start,l,a,b)=e.steps.get(key)?;
        if m.spans(l.0)?!=e.spans(l.0)? || !used.insert((l.clone(),*a,*b)){return None}
        let raw=m.cut_xml.get(&(l.clone(),*a,*b))?;
        let bytes=*start..start.checked_add(raw.len())?;
        if print.get(bytes.clone())?!=raw{return None}
        rows.push(WrittenAdvance{bytes,bar:l.0,unit:l.2,at:*a,end:*b,staff:l.3,voice:l.4.clone()});
    }
    rows.sort_by_key(|r|r.bytes.start);
    Some(rows)
}

fn reason(f: &[&str], o: &Grid, m: &Grid, e: Option<&Grid>) -> Option<String> {
    if f.len() != 7 || f[1] != "Sperre" {
        return None;
    }
    let bar = f[2].parse().ok()?;
    match (f[0], f[4], f[5]) {
        ("M" | "E", "Vorschub", "Pausenprojektion") => {
            let g = if f[0] == "M" { m } else { e? };
            let ord = f[3].strip_prefix('F')?.parse().ok()?;
            let (byte, l, a, b) = g.steps.get(&(bar, ord))?;
            if f[6].split_whitespace().next()? != format!("byte={byte}") {
                return None;
            }
            let how = if g.mirrored.contains(&(bar, ord)) {
                let spans = m.spans(bar)?;
                if spans != g.spans(bar)? {
                    return None;
                }
                "Master-Schreibbeleg, identische Druckbytes und vollständige Pausenzeit"
            } else {
                "Schreibbeleg"
            };
            Some(format!("{how} {l:?} {a}..{b}"))
        }
        ("O-M" | "M-E", "Bestand", "Pause") => {
            let (left, right) = if f[0] == "O-M" { (o, m) } else { (m, e?) };
            let spans = left.spans(bar)?;
            (!spans.is_empty() && spans == right.spans(bar)?).then(|| {
                format!(
                    "Gleiche Pausenzeit in {} Abschnitten je Lauf, System und Stimme",
                    spans.len()
                )
            })
        }
        ("O-M", "Zeit", "Zeitplan") | ("O-M", "Pausenform", "Pausenprojektion" | "Notenwert") => {
            let left = f[6]
                .split_whitespace()
                .next()?
                .strip_prefix("links=")?
                .parse()
                .ok()?;
            if f[5] == "Notenwert"
                && !(o.values.contains(&left) && m.values.contains(&f[3].parse().ok()?))
            {
                return None;
            }
            let (l, a, b) = o.rests.get(&left)?;
            let (q, x, y) = m.rests.get(&f[3].parse().ok()?)?;
            if l.0 != bar || l != q || o.spans(bar)? != m.spans(bar)? {
                return None;
            }
            if x > a && y == b {
                let (&(_, ord), _) = m
                    .steps
                    .iter()
                    .find(|(_, (_, lane, start, end))| lane == l && start == a && end == x)?;
                return Some(format!("Pausenteilung F{ord} {a}..{x} + {x}..{b} {l:?}"));
            }
            if a != x || y >= b {
                return None;
            }
            let (&(_, ord), _) = m
                .steps
                .iter()
                .find(|(_, (_, lane, start, end))| lane == l && start == y && end == b)?;
            Some(format!("Pausenteilung {a}..{y} + F{ord} {y}..{b} {l:?}"))
        }
        _ => None,
    }
}
pub(in super::super) fn explain(
    rows: &mut [String],
    origin: &str,
    master: &str,
    print: Option<&str>,
    left: &[WrittenAdvance],
    right: &[WrittenAdvance],
) -> usize {
    let (Some(a), Some(b)) = (grid(origin, &[], None), grid(master, left, None)) else {
        return 0;
    };
    let c = print.and_then(|s| grid(s, right, Some(&b)));
    let mut count = 0;
    for row in rows {
        let f = row.split('\t').collect::<Vec<_>>();
        if let Some(why) = reason(&f, &a, &b, c.as_ref()) {
            *row = format!(
                "{}\tBelegt\t{}\t{}\t{}\t{}\t{why} | {}",
                f[0], f[2], f[3], f[4], f[5], f[6]
            );
            count += 1;
        }
    }
    count
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mixed_inventory_counts_joined_tail_once() {
        let label="<forward><duration>1</duration><voice>A</voice><staff>1</staff></forward>";
        let neutral="<forward><duration>4</duration></forward>";
        let doc=|tail:&str|format!("<score-partwise><part><measure><attributes><divisions>4</divisions></attributes>{tail}</measure></part></score-partwise>");
        let prefix="<note><rest/><duration>3</duration><voice>A</voice><type>eighth</type><dot/><staff>1</staff></note>";
        let master=doc(&format!("{prefix}{label}"));
        let print=doc(neutral);
        let at=master.find(label).unwrap();
        let left=[WrittenAdvance{bytes:at..at+label.len(),bar:1,staff:1,voice:"A".into(),at:3,end:4,unit:4}];
        let pos=print.find(neutral).unwrap();
        let right=[WrittenAdvance{bytes:pos..pos+neutral.len(),bar:1,staff:1,voice:"A".into(),at:0,end:4,unit:4}];
        assert_eq!(mixed_steps(&master,&print,&left,&right).unwrap().len(),1);
        assert!(mixed_steps(&master.replace("<dot/>","       "),&print,&left,&right).is_none());
    }

    #[test]
    fn mixed_requires_both_exact_receipts(){
        let label="<forward><duration>2</duration><voice>A</voice><staff>1</staff></forward>";
        let neutral="<forward><duration>2</duration></forward>";
        let doc=|tail:&str|format!("<score-partwise><part><measure><attributes><divisions>4</divisions></attributes>{label}{tail}</measure></part></score-partwise>");
        let master=doc("<note><rest/><duration>2</duration><voice>A</voice><type>eighth</type><staff>1</staff></note>");
        let print=doc(neutral);
        let at=master.find(label).unwrap();
        let left=[WrittenAdvance{bytes:at..at+label.len(),bar:1,staff:1,voice:"A".into(),at:0,end:2,unit:4}];
        let pos=print.find(neutral).unwrap();
        let mut right=[WrittenAdvance{bytes:pos..pos+neutral.len(),bar:1,staff:1,voice:"A".into(),at:2,end:4,unit:4}];
        assert_eq!(mixed_steps(&master,&print,&left,&right).unwrap().len(),2);
        assert!(mixed_steps(&master,&print,&left,&[]).is_none());
        assert!(mixed_steps(&master,&print,&[],&right).is_none());
        right[0].voice="B".into();
        assert!(mixed_steps(&master,&print,&left,&right).is_none());
        right[0].voice="A".into();
        right[0].bytes.start+=1;
        assert!(mixed_steps(&master,&print,&left,&right).is_none());
    }

    #[test]
    fn projection_readback_is_local_and_byte_exact() {
        let step = "<forward><duration>2</duration><voice>A</voice><staff>1</staff></forward>";
        let doc = format!(
            "<score-partwise><part><measure><attributes><divisions>4</divisions></attributes>{step}</measure></part></score-partwise>"
        );
        let at = doc.find(step).unwrap();
        let proof = WrittenAdvance {
            bytes: at..at + step.len(),
            bar: 1,
            staff: 1,
            voice: "A".into(),
            at: 0,
            end: 2,
            unit: 4,
        };
        let m = grid(&doc, &[proof], None).unwrap();
        let check = |xml: &str| grid(xml, &[], Some(&m)).unwrap().mirrored.len();
        assert_eq!(check(&doc), 1);
        assert_eq!(check(&doc.replace(">A<", ">B<")), 0);
        assert_eq!(check(&doc.replace(">2<", ">3<")), 0);
        assert_eq!(check(&doc.replace("<voice>", " <voice>")), 0);
        assert_eq!(check(&doc.replace(">4<", ">8<")), 0);
    }
    #[test]
    fn dots_must_match_the_exact_written_value() {
        let doc = Document::parse("<note><rest/><type>eighth</type><dot/></note>").unwrap();
        assert!(notated(doc.root_element(), 96, 72));
        assert!(!notated(doc.root_element(), 96, 48));
    }
    #[test]
    fn split_needs_same_lane_end_and_exact_bytes() {
        let doc = |len, tail: &str| {
            format!(
                "<score-partwise><part><measure><attributes><divisions>4</divisions></attributes><note><rest/><duration>{len}</duration><voice>A</voice><staff>2</staff></note>{tail}</measure></part></score-partwise>"
            )
        };
        let tail = "<forward><duration>1</duration></forward>";
        let orig = doc(4, "");
        let new = doc(3, tail);
        let at = new.find(tail).unwrap();
        let mut step = WrittenAdvance {
            bytes: at..at + tail.len(),
            bar: 1,
            staff: 2,
            voice: "A".into(),
            at: 3,
            end: 4,
            unit: 4,
        };
        let test = |p: &WrittenAdvance, o: &str| {
            let mut rows = [
                "O-M\tSperre\t1\t1\tZeit\tZeitplan\tlinks=1".into(),
                "O-M\tSperre\t1\t-\tBestand\tPause\tlinks=[1]".into(),
                format!("M\tSperre\t1\tF1\tVorschub\tPausenprojektion\tbyte={at}"),
            ];
            explain(&mut rows, o, &new, None, std::slice::from_ref(p), &[])
        };
        assert_eq!(test(&step, &orig), 3);
        assert_eq!(test(&step, &doc(5, "")), 1);
        step.staff = 1;
        assert_eq!(test(&step, &orig), 1);
        step.bytes.start += 1;
        assert_eq!(test(&step, &orig), 0);
    }
}
