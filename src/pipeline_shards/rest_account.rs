// Only the independently certified three-document projection may explain
// raw differences. This module cannot supply a projection or a print permit.
use etuschlopf::{satz_druck::zulassung::Sheet, z1::WrittenAdvance};
use roxmltree::{Document, Node};
use std::collections::BTreeMap;

type Cursor = (usize, u8, String, i64, i64, i64);
#[derive(Default)]
struct Frame {
    // (bar, one-based cursor ordinal) -> (byte, staff, voice, start, end, divisions)
    cursors: BTreeMap<(u64, usize), Cursor>,
    rests: BTreeMap<usize, (u64, String)>,
    counts: BTreeMap<u64, usize>,
}
fn text<'a>(n: Node<'a, '_>, tag: &str) -> Option<&'a str> {
    let mut it = n.children().filter(|x| x.has_tag_name(tag));
    let s = it.next()?.text()?;
    it.next().is_none().then_some(s)
}
fn frame(xml: &str, proof: &[WrittenAdvance]) -> Option<Frame> {
    let doc = Document::parse(xml).ok()?;
    let mut frame = Frame::default();
    let mut receipts = proof.iter();
    let mut unit = 0;
    let mut id = 0;
    for (index, m) in doc
        .descendants()
        .filter(|n| n.has_tag_name("measure"))
        .enumerate()
    {
        let bar = index as u64 + 1;
        let mut tick = 0i64;
        let mut ordinal = 0;
        for n in m.children().filter(Node::is_element) {
            let has = |tag: &str| n.children().any(|x| x.has_tag_name(tag));
            let kind = n.tag_name().name();
            if kind == "attributes" && has("divisions") {
                unit = text(n, "divisions")?.parse::<i64>().ok()?;
            }
            if kind == "note" {
                id += 1;
                if has("rest") {
                    // Keep all non-display fields including spelling, dots,
                    // voice, duration and staff. Only vertical coordinates vary.
                    let r = n.children().find(|x| x.has_tag_name("rest"))?;
                    let other = n
                        .children()
                        .filter(|x| x.is_element() && !x.has_tag_name("rest"))
                        .map(|x| &xml[x.range()])
                        .collect::<String>();
                    frame.rests.insert(
                        id,
                        (
                            bar,
                            format!("{}|{other}", r.attribute("measure").unwrap_or("no")),
                        ),
                    );
                    *frame.counts.entry(bar).or_default() += 1;
                }
                if has("grace") || has("chord") {
                    continue;
                }
            }
            if !matches!(kind, "note" | "forward" | "backup") {
                continue;
            }
            let len = text(n, "duration")?.parse::<i64>().ok()?;
            if len <= 0 || unit <= 0 {
                return None;
            }
            if kind == "backup" {
                tick = tick.checked_sub(len).filter(|v| *v >= 0)?;
                continue;
            }
            let end = tick.checked_add(len)?;
            if kind == "forward" {
                ordinal += 1;
                let w = receipts.next()?;
                if w.bytes != n.range()
                    || (w.bar, w.at, w.end, w.unit) != (bar, tick, end, unit)
                    || w.staff == 0
                    || w.voice.is_empty()
                {
                    return None;
                }
                if (has("voice") || has("staff"))
                    && (text(n, "voice")? != w.voice
                        || text(n, "staff")?.parse::<u8>().ok()? != w.staff)
                {
                    return None;
                }
                frame.cursors.insert(
                    (bar, ordinal),
                    (w.bytes.start, w.staff, w.voice.clone(), tick, end, unit),
                );
            }
            tick = end;
        }
    }
    receipts.next().is_none().then_some(frame)
}
fn proof_for(f: &[&str], a: &Frame, b: &Frame) -> Option<String> {
    if f.len() != 7 || f[1] != "Sperre" {
        return None;
    }
    let bar = f[2].parse::<u64>().ok()?;
    match (f[0], f[4], f[5]) {
        ("M" | "E", "Vorschub", "Pausenprojektion") => {
            let src = if f[0] == "M" { a } else { b };
            let ordinal = f[3].strip_prefix('F')?.parse().ok()?;
            let (byte, staff, voice, start, end, unit) = src.cursors.get(&(bar, ordinal))?;
            if f[6].split_whitespace().next()? != format!("byte={byte}") {
                return None;
            }
            Some(format!(
                "System={staff} Stimme={voice:?} Zeit={start}..{end}/{unit}"
            ))
        }
        ("M-E", "Pausenform", "Pausenprojektion") => {
            let left = f[6]
                .split_whitespace()
                .next()?
                .strip_prefix("links=")?
                .parse()
                .ok()?;
            let right = f[3].parse().ok()?;
            let before = a.rests.get(&left)?;
            (before.0 == bar && before == b.rests.get(&right)?).then(|| "Anzeigelage".into())
        }
        ("M-E", "Bestand", "Pause") => {
            let n = a.counts.get(&bar).copied().unwrap_or_default();
            let m = b.counts.get(&bar).copied().unwrap_or_default();
            (n != m).then(|| format!("zeitgleiche Pausenaufteilung {n}->{m}"))
        }
        _ => None,
    }
}
fn reconcile(rows: &mut [String], a: &Frame, b: &Frame) -> usize {
    let mut proved = 0;
    for row in rows {
        let f = row.split('\t').collect::<Vec<_>>();
        if let Some(why) = proof_for(&f, a, b) {
            *row = format!(
                "{}\tBelegt\t{}\t{}\t{}\t{}\t{why} | {}",
                f[0], f[2], f[3], f[4], f[5], f[6]
            );
            proved += 1;
        }
    }
    proved
}
pub(in super::super) fn explain(
    rows: &mut [String],
    sheet: &Sheet,
    master: &str,
    print: &str,
    forecast: &str,
    proof: [&[WrittenAdvance]; 2],
) -> Option<usize> {
    sheet.verify_xml(master, forecast).ok()?;
    let a = frame(master, proof[0])?;
    let b = frame(print, proof[1])?;
    let preview = frame(forecast, proof[1])?;
    if b.cursors != preview.cursors || b.rests != preview.rests {
        return None;
    }
    Some(reconcile(rows, &a, &b))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn score(body: &str) -> String {
        format!(
            "<score-partwise><part><measure><attributes><divisions>4</divisions></attributes>{body}</measure></part></score-partwise>"
        )
    }
    const FORWARD: &str = "<forward><duration>4</duration></forward>";
    const REST: &str = "<note><rest/><duration>4</duration><voice>2</voice><type>quarter</type><staff>1</staff></note>";
    fn receipt(s: &str) -> WrittenAdvance {
        let at = s.find(FORWARD).unwrap();
        WrittenAdvance {
            bytes: at..at + FORWARD.len(),
            bar: 1,
            at: 0,
            end: 4,
            unit: 4,
            staff: 1,
            voice: "2".into(),
        }
    }
    #[test]
    fn cursor_consumes_one_receipt_at_its_real_byte_and_time() {
        let s = score(&format!(
            "{REST}<backup><duration>4</duration></backup>{FORWARD}"
        ));
        let r = receipt(&s);
        assert!(frame(&s, &[]).is_none());
        assert!(frame(&s, &[r.clone(), r.clone()]).is_none());
        for i in 0..7 {
            let mut x = r.clone();
            match i {
                0 => x.bytes.end += 1,
                1 => x.bar += 1,
                2 => x.unit += 1,
                3 => x.at += 1,
                4 => x.end += 1,
                5 => x.voice.clear(),
                _ => x.staff = 0,
            }
            assert!(frame(&s, &[x]).is_none());
        }
        let mut rows = [format!(
            "E\tSperre\t1\tF1\tVorschub\tPausenprojektion\tbyte={} Test",
            r.bytes.start
        )];
        let f = frame(&s, &[r]).unwrap();
        assert_eq!(reconcile(&mut rows, &Frame::default(), &f), 1);
        assert_eq!(reconcile(&mut rows, &Frame::default(), &f), 0);
        assert!(rows[0].contains("Zeit=0..4/4"));
    }
    #[test]
    fn only_display_may_differ_in_a_rest_shape_receipt() {
        let mid = frame(&score(REST), &[]).unwrap();
        let show = REST.replace(
            "<rest/>",
            "<rest><display-step>B</display-step><display-octave>4</display-octave></rest>",
        );
        for (i, s) in [
            show.clone(),
            show.replace("quarter", "half"),
            show.replace("<voice>2", "<voice>3"),
            show.replace("<staff>1", "<staff>2"),
            show.replace("<duration>4", "<duration>3"),
            show.replace("<rest>", "<rest measure=\"yes\">"),
        ]
        .into_iter()
        .enumerate()
        {
            let end = frame(&score(&s), &[]).unwrap();
            let mut rows = [
                "M-E\tSperre\t1\t1\tPausenform\tPausenprojektion\tlinks=1 Test".into(),
                "M-E\tSperre\t1\t1\tZeit\tZeitplan\tlinks=1 Test".into(),
            ];
            assert_eq!(reconcile(&mut rows, &mid, &end), usize::from(i == 0));
            assert!(rows[1].contains("Sperre"));
        }
    }
    #[test]
    fn no_inference_from_ordinal_or_neighbouring_bar() {
        let xml = score(FORWARD);
        let b = frame(&xml, &[receipt(&xml)]).unwrap();
        for (edge, bar, id, at) in [
            ("O", 1, 1, 0),
            ("E", 2, 1, 0),
            ("E", 1, 2, 0),
            ("E", 1, 1, 0),
        ] {
            let mut lines = [format!(
                "{edge}\tSperre\t{bar}\tF{id}\tVorschub\tPausenprojektion\tbyte={at}"
            )];
            assert_eq!(reconcile(&mut lines, &Frame::default(), &b), 0);
        }
    }
}
