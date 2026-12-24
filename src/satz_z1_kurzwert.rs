//! Receipt for a printed eighth with a staccato dot. The source note ends
//! after a sixteenth and the master shows the equal rest behind it. Only
//! this pair of witnesses permits a printed end beyond the sounding end.
use super::*;

struct Row {
    at: Time,
    end: Time,
    bar: Time,
    staff: String,
    voice: String,
    kind: String,
    rest: bool,
    chord: bool,
    /// No dot, tie, tuplet, grace, slur or hidden ink.
    plain: bool,
    staccato: bool,
}
fn less(a: Time, b: Time) -> bool {
    i128::from(a.num) * i128::from(b.den) < i128::from(b.num) * i128::from(a.den)
}
fn add(a: Time, b: Time, sign: i64) -> Outcome<Time> {
    let den = a.den.checked_mul(b.den).ok_or_else(overflow)?;
    let num = i128::from(a.num) * i128::from(b.den)
        + i128::from(sign) * i128::from(b.num) * i128::from(a.den);
    Time::new(num.try_into().map_err(|_| overflow())?, den)
}
fn rows(xml: &str) -> Outcome<Vec<Row>> {
    let doc = Document::parse_with_options(
        xml,
        roxmltree::ParsingOptions {
            allow_dtd: true,
            ..Default::default()
        },
    )
    .map_err(|e| bad(e.to_string()))?;
    let mut out = Vec::<Row>::new();
    let mut start = Time::new(0, 1)?;
    let mut unit = 0u64;
    for m in doc.descendants().filter(|n| n.has_tag_name("measure")) {
        let (mut at, mut far, mut last) = (start, start, start);
        for n in m.children().filter(Node::is_element) {
            let text = |t: &str| {
                n.children()
                    .find(|c| c.has_tag_name(t))
                    .and_then(|c| c.text())
                    .map(str::trim)
            };
            let has = |t: &str| n.descendants().any(|c| c.has_tag_name(t));
            let tag = n.tag_name().name();
            if tag == "attributes" {
                if let Some(d) = text("divisions") {
                    unit = num(d)?;
                }
                continue;
            }
            if !matches!(tag, "note" | "forward" | "backup") {
                continue;
            }
            let len = if has("grace") {
                Time::new(0, 1)?
            } else {
                let d = text("duration").ok_or_else(|| bad("duration"))?;
                Time::new(num(d)?, unit)?
            };
            let chord = has("chord");
            let from = if chord { last } else { at };
            let end = add(from, len, if tag == "backup" { -1 } else { 1 })?;
            if !chord {
                last = at;
                at = end;
                if less(far, at) {
                    far = at;
                }
            }
            if tag != "note" {
                continue;
            }
            out.push(Row {
                at: from,
                end,
                bar: start,
                staff: text("staff").unwrap_or("1").to_owned(),
                voice: text("voice").unwrap_or("1").to_owned(),
                kind: text("type").unwrap_or_default().to_owned(),
                rest: has("rest"),
                chord,
                plain: n.attribute("print-object") != Some("no")
                    && !["dot", "tie", "tied", "slur", "time-modification", "grace"]
                        .iter()
                        .any(|t| has(t)),
                staccato: has("staccato"),
            });
        }
        start = far;
    }
    Ok(out)
}

/// Notes of the master which are a plain sixteenth on an eighth position
/// and are followed by a visible sixteenth rest of the same voice.
pub fn candidates(master: &str) -> Outcome<Set<usize>> {
    let rows = rows(master)?;
    let mut rests = Map::<(&str, &str, i64, u64), &Row>::new();
    for r in rows
        .iter()
        .filter(|r| r.rest && r.plain && r.kind == "16th")
    {
        rests.insert((&r.staff, &r.voice, r.at.num, r.at.den), r);
    }
    let mut out = Set::new();
    for (i, r) in rows.iter().enumerate() {
        if r.rest || !r.plain || r.kind != "16th" {
            continue;
        }
        let len = add(r.end, r.at, -1)?;
        let place = add(r.at, r.bar, -1)?;
        // place / (2 * len) is an integer
        let a = i128::from(place.num) * i128::from(len.den);
        let b = 2 * i128::from(len.num) * i128::from(place.den);
        if b > 0
            && a % b == 0
            && rests
                .get(&(&r.staff, &r.voice, r.end.num, r.end.den))
                .is_some_and(|s| add(r.end, len, 1) == Ok(s.end))
        {
            out.insert(i);
        }
    }
    Ok(out)
}

/// Printed ends of all marked sources. A mark without both witnesses is an
/// error, so the dot can never excuse any other difference in time.
pub fn printed_ends(
    master: &str,
    print: &str,
    source: &[Source],
    bindings: &[Binding],
) -> Outcome<Map<Id, Time>> {
    let mut out = Map::new();
    if !print.contains("<staccato") {
        return Ok(out);
    }
    let witnesses = candidates(master)?;
    let rows = rows(print)?;
    let lookup = source.iter().map(|s| (s.id, s)).collect::<Map<_, _>>();
    let mut owner = Map::new();
    for b in bindings {
        for &n in &b.print_notes {
            require(owner.insert(n, b).is_none(), "staccato owner")?;
        }
    }
    let mut lanes = Map::<(&str, &str), Vec<&Row>>::new();
    for r in &rows {
        lanes.entry((&r.staff, &r.voice)).or_default().push(r);
    }
    for (i, r) in rows.iter().enumerate() {
        let root = (0..=i).rev().find(|&j| !rows[j].chord);
        require(
            root.is_some_and(|j| rows[j].staccato == r.staccato),
            "staccato splits a chord",
        )?;
        if !r.staccato {
            continue;
        }
        let b = owner
            .get(&i)
            .ok_or_else(|| bad("staccato without source"))?;
        let s = lookup
            .get(&b.source)
            .ok_or_else(|| bad("staccato source"))?;
        let len = add(s.end, s.onset, -1)?;
        let [m] = b.master_notes.as_slice() else {
            return Err(bad("staccato on a tied source"));
        };
        require(
            b.print_notes == [i]
                && witnesses.contains(m)
                && r.plain
                && !r.rest
                && r.kind == "eighth"
                && r.at == s.onset
                && r.end == add(s.end, len, 1)?,
            "staccato without rest witness",
        )?;
        require(
            lanes[&(r.staff.as_str(), r.voice.as_str())]
                .iter()
                .all(|x| {
                    x.at == r.at && x.end == r.end || !less(x.at, r.end) || !less(r.at, x.end)
                }),
            "staccato overlaps its voice",
        )?;
        out.insert(s.id, r.end);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn note(body: &str, len: u8, kind: &str, tail: &str) -> String {
        format!(
            "<note>{body}<duration>{len}</duration><voice>1</voice><type>{kind}</type><staff>1</staff>{tail}</note>"
        )
    }
    const PITCH: &str = "<pitch><step>D</step><octave>5</octave></pitch>";
    const DOT: &str = "<notations><articulations><staccato/></articulations></notations>";
    fn score(notes: &str) -> String {
        format!(
            "<score-partwise><part><measure><attributes><divisions>4</divisions></attributes>{notes}</measure></part></score-partwise>"
        )
    }
    fn check(before: &str, tail: &str, print: &str) -> Outcome<Map<Id, Time>> {
        let n = u8::from(!before.is_empty());
        let t = |x: i64| Time::new(x, 4).unwrap();
        let master = score(&format!("{before}{}{tail}", note(PITCH, 1, "16th", "")));
        let at = i64::from(n);
        let source = [Source {
            id: 7,
            onset: t(at),
            end: t(at + 1),
            midi: 74,
            inactive: None,
        }];
        let bindings = [Binding {
            source: 7,
            master_notes: vec![n.into()],
            print_notes: vec![n.into()],
        }];
        printed_ends(
            &master,
            &score(&format!("{before}{print}")),
            &source,
            &bindings,
        )
    }
    #[test]
    fn dot_needs_the_equal_rest_of_the_master() {
        let rest = note("<rest/>", 1, "16th", "");
        let good = note(PITCH, 2, "eighth", DOT);
        assert_eq!(
            check("", &rest, &good).unwrap()[&7],
            Time::new(1, 2).unwrap()
        );
        assert!(check("", &note("<rest/>", 2, "eighth", ""), &good).is_err());
        assert!(check("", &note(PITCH, 1, "16th", ""), &good).is_err());
        assert!(check("", "", &good).is_err());
        // off the eighth position
        assert!(check(&rest, &rest, &good).is_err());
        // wrong printed value, or a tie
        assert!(check("", &rest, &note(PITCH, 4, "quarter", DOT)).is_err());
        assert!(
            check(
                "",
                &rest,
                &note(PITCH, 2, "eighth", &format!("<tie type=\"start\"/>{DOT}"))
            )
            .is_err()
        );
        // the rest may not remain beside the longer note
        assert!(
            check(
                "",
                &rest,
                &format!("{good}<backup><duration>1</duration></backup>{rest}")
            )
            .is_err()
        );
        // without a dot there is no permission
        assert!(
            check("", &rest, &note(PITCH, 2, "eighth", ""))
                .unwrap()
                .is_empty()
        );
    }
}
