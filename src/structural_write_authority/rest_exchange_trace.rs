//! Read-only witness of proposed cursor exchanges at the two real writers.
//! Rejected candidates can have receipts too. Never infer adoption from
//! these observations and never use their hashes to authorize a forward.
use crate::master_state_identity::ExactTransformationReceipt;
use roxmltree::{Document, Node};
use std::collections::BTreeMap;

pub(in crate::structural_write_authority) enum Direction {
    Retire,
    Restore,
}
type Edits = Vec<(usize, usize, String)>;

pub(in crate::structural_write_authority) fn capture(
    edits: &[(usize, usize, String)],
) -> Option<Edits> {
    (!edits.is_empty()
        && std::env::var_os("ETUSCHLOPF_PERFORMANCE_TRACE").as_deref()
            == Some(std::ffi::OsStr::new("1")))
    .then(|| edits.to_vec())
}

#[derive(Debug)]
struct Slot {
    bar: usize,
    ordinal: usize,
    unit: u64,
    onset: u64,
    duration: u64,
    staff: String,
    voice: String,
    forward: bool,
}
type Slots = BTreeMap<(usize, usize), Slot>;

fn field<'a>(n: Node<'a, '_>, tag: &str) -> Option<&'a str> {
    let mut fields = n.children().filter(|x| x.has_tag_name(tag));
    let value = fields.next().map_or(Some(""), |x| x.text())?;
    fields.next().is_none().then_some(value)
}

fn scan(xml: &str) -> Option<Slots> {
    let doc = Document::parse(xml).ok()?;
    let mut parts = doc
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("part"));
    let part = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    let mut slots = Slots::new();
    let mut unit = 0u64;
    for (bar, m) in part
        .children()
        .filter(|n| n.has_tag_name("measure"))
        .enumerate()
    {
        let (mut cursor, mut ordinal) = (0u64, 0usize);
        for n in m.children().filter(Node::is_element) {
            let tag = n.tag_name().name();
            if tag == "attributes" {
                let divisions = field(n, "divisions")?;
                if !divisions.is_empty() {
                    if ordinal != 0 {
                        return None;
                    }
                    unit = divisions.parse().ok()?;
                }
            }
            if !matches!(tag, "backup" | "forward" | "note") {
                continue;
            }
            if unit == 0 {
                return None;
            }
            ordinal += 1;
            let has = |name| n.children().any(|c| c.has_tag_name(name));
            if tag == "note" && (has("chord") || has("grace")) {
                continue;
            }
            let duration = field(n, "duration")?.parse::<u64>().ok()?;
            if duration == 0 {
                return None;
            }
            if tag == "backup" {
                cursor = cursor.checked_sub(duration)?;
                continue;
            }
            if tag == "forward" || (has("rest") && !has("pitch")) {
                let range = n.range();
                let staff = field(n, "staff")?;
                let voice = field(n, "voice")?;
                if n.attribute("print-object").unwrap_or("yes") == "yes"
                    && [staff, voice].iter().all(|v| {
                        v.bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b"-_".contains(&c))
                    })
                {
                    slots.insert(
                        (range.start, range.end),
                        Slot {
                            bar: bar + 1,
                            ordinal,
                            unit,
                            onset: cursor,
                            duration,
                            staff: staff.into(),
                            voice: voice.into(),
                            forward: tag == "forward",
                        },
                    );
                }
            }
            cursor = cursor.checked_add(duration)?;
        }
    }
    Some(slots)
}

// Only XML indentation may surround an element. It is still part of the
// exact edit. A restoration can write a contiguous sequence of rests.
fn element(xml: &str, start: usize, end: usize) -> Option<(usize, usize)> {
    let source = xml.get(start..end)?;
    let white = [' ', '\n', '\r', '\t'];
    let body = source.trim_matches(white);
    if body.is_empty() {
        return None;
    }
    Some((
        end - source.trim_start_matches(white).len(),
        start + source.trim_end_matches(white).len(),
    ))
}

fn members<'a>(doc: &str, slots: &'a Slots, (start, end): (usize, usize)) -> Option<Vec<&'a Slot>> {
    let mut list = Vec::new();
    let mut left = start;
    for (&(at, limit), slot) in slots.range((start, 0)..(end, 0)) {
        if limit > end
            || !doc
                .get(left..at)?
                .trim_matches([' ', '\n', '\r', '\t'])
                .is_empty()
        {
            return None;
        }
        list.push(slot);
        left = limit;
    }
    (left == end && !list.is_empty()).then_some(list)
}

// Only an entire, duration-preserving exchange can be a candidate.
// Empty time, a matching neighbour and an inserted alignment lane are not edits
// of the original displayed rest. Compare every untouched byte as well.
fn read(before: &str, after: &str, mut edits: Edits, direction: Direction) -> Option<Vec<String>> {
    let (a, b) = (scan(before)?, scan(after)?);
    let mut result = Vec::new();
    let (mut left, mut right) = (0usize, 0usize);
    edits.sort_by_key(|e| e.0);
    for (start, end, text) in edits {
        let unchanged = before.get(left..start)?;
        let at = right.checked_add(unchanged.len())?;
        let limit = at.checked_add(text.len())?;
        if after.get(right..at)? != unchanged || after.get(at..limit)? != text {
            return None;
        }
        let (from, to) = element(before, start, end)?;
        let (begin, finish) = element(after, at, limit)?;
        let (rests, advance) = match direction {
            Direction::Retire => (vec![a.get(&(from, to))?], b.get(&(begin, finish))?),
            Direction::Restore => (members(after, &b, (begin, finish))?, a.get(&(from, to))?),
        };
        let rest = *rests.first()?;
        if !advance.forward || rest.staff.is_empty() || rest.voice.is_empty() {
            return None;
        }
        let mut tick = advance.onset;
        for r in &rests {
            if r.forward
                || r.staff != rest.staff
                || r.voice != rest.voice
                || r.bar != advance.bar
                || r.unit != advance.unit
                || r.onset != tick
            {
                return None;
            }
            tick = tick.checked_add(r.duration)?;
        }
        if tick != advance.onset.checked_add(advance.duration)? {
            return None;
        }
        let (prior, next) = match direction {
            Direction::Retire => (rest.ordinal, advance.ordinal),
            Direction::Restore => (advance.ordinal, rest.ordinal),
        };
        result.push(format!("bar={} ordinal={prior} divisions={} at={} duration={} staff={} voice={} before={from}..{to} after={begin}..{finish} next={next} rests={}",
            rest.bar,rest.unit,rest.onset,advance.duration,rest.staff,rest.voice,rests.len()));
        (left, right) = (end, limit);
    }
    (before.get(left..)? == after.get(right..)?).then_some(result)
}

pub(in crate::structural_write_authority) fn observe(
    before: &str,
    after: &str,
    edits: Edits,
    receipt: &ExactTransformationReceipt,
    direction: Direction,
) {
    use super::super::render_measure_articulation_authority::MissingRestRenderExactMint;
    let (owner, bound) = match direction {
        Direction::Retire => ("role", receipt.minted_by::<super::RenderRow31ExactMint>()),
        Direction::Restore => ("restore", receipt.minted_by::<MissingRestRenderExactMint>()),
    };
    let count = edits.len();
    let start = crate::sha256::hex(before.as_bytes());
    let finish = crate::sha256::hex(after.as_bytes());
    let lines = bound
        .then(|| receipt.operation_readback(before).ok())
        .flatten()
        .filter(|r| r.post_document() == after)
        .and_then(|_| read(before, after, edits, direction));
    let n = lines.as_ref().map_or(0, Vec::len);
    eprintln!(
        "RestExchangeWriter: owner={owner} pre={start} post={finish} edits={count} checked={n} adoption=unchecked authority=none"
    );
    for line in lines.into_iter().flatten() {
        eprintln!("RestExchangeSlot: owner={owner} post={finish} {line} authority=none");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const R: &str = "<note><rest/><duration>6</duration><voice>2</voice><staff>1</staff></note>";
    const F: &str = "<forward><duration>6</duration></forward>";
    fn score(body: &str) -> String {
        format!(
            "<score-partwise><part id='x'><measure><attributes><divisions>12</divisions></attributes>{body}</measure></part></score-partwise>"
        )
    }
    fn edit(doc: &str, old: &str, new: &str) -> (usize, usize, String) {
        let start = doc.find(old).unwrap();
        (start, start + old.len(), new.to_string())
    }
    #[test]
    fn exact_rest_retirements_keep_their_own_slots_after_shifts() {
        let a = score(&format!("{R}{F}{R}"));
        let b = score(&F.repeat(3));
        let z = edit(&a, R, F);
        let last = a.rfind(R).unwrap();
        let edits = vec![(last, last + R.len(), F.into()), z];
        let rows = read(&a, &b, edits, Direction::Retire).unwrap();
        assert_eq!(rows.len(), 2);
        assert!(rows[0].contains("ordinal=1 divisions=12 at=0 duration=6"));
        assert!(rows[1].contains("ordinal=3 divisions=12 at=12 duration=6"));
    }
    #[test]
    fn same_endpoint_is_not_a_licence_to_infer_origin() {
        let a = score(R);
        let b = score(F);
        assert!(read(&a, &b, vec![edit(&a, R, F)], Direction::Retire).is_some());
        assert!(read(&b, &a, vec![edit(&b, F, R)], Direction::Restore).is_some());
        assert!(read(&b, &a, vec![edit(&b, F, R)], Direction::Retire).is_none());
        assert!(read(&a, &b, vec![], Direction::Retire).is_none());
        assert!(
            read(
                &a,
                &b,
                vec![edit(&a, R, F), edit(&a, R, F)],
                Direction::Retire
            )
            .is_none()
        );
        assert!(read(&b, &b, vec![edit(&b, F, F)], Direction::Retire).is_none());
        let insert = score("");
        let at = insert.find("</measure>").unwrap();
        assert!(read(&insert, &b, vec![(at, at, F.into())], Direction::Retire).is_none());
    }
    #[test]
    fn no_partial_foreign_or_unowned_exchange() {
        for old in [
            R.replace(">6<", ">7<"),
            R.replace("<rest/>", "<pitch/>"),
            R.replace("<voice>2</voice>", ""),
            R.replace("<note>", "<note print-object='no'>"),
            R.replace("<rest/>", "<rest/><chord/>"),
        ] {
            let a = score(&old);
            assert!(read(&a, &score(F), vec![edit(&a, &old, F)], Direction::Retire).is_none());
        }
        let a = score(R);
        let b = score(F).replace("12", "48");
        assert!(read(&a, &b, vec![edit(&a, R, F)], Direction::Retire).is_none());
        assert!(
            read(
                &a,
                &score(F),
                vec![edit(&a, "<rest/>", F)],
                Direction::Retire
            )
            .is_none()
        );
    }
    #[test]
    fn exact_indentation_and_metric_rest_partition_are_preserved() {
        let a = score(&format!("{R}{R}"));
        let indented = format!("\n      {F}");
        let mut pair = edit(&a, R, &indented);
        let b = score(&format!("{indented}{R}"));
        let row = read(&a, &b, vec![pair.clone()], Direction::Retire).unwrap();
        assert!(row[0].contains(&format!(
            "after={}..{}",
            b.find(F).unwrap(),
            b.find(F).unwrap() + F.len()
        )));
        pair.2 = F.to_string();
        assert!(read(&a, &b, vec![pair], Direction::Retire).is_none());
        let half = R.replace(">6<", ">3<");
        let back = format!("\n  {half}\n  {half}\n");
        let seq = score(&format!("{back}{R}"));
        let result = read(
            &b,
            &seq,
            vec![edit(&b, &indented, &back)],
            Direction::Restore,
        )
        .unwrap();
        assert!(result[0].contains("rests=2"));
        let foreign = format!("{half}<!-- foreign -->{half}");
        assert!(
            read(
                &score(F),
                &score(&foreign),
                vec![edit(&score(F), F, &foreign)],
                Direction::Restore
            )
            .is_none()
        );
    }
}
