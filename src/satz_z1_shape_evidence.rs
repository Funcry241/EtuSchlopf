//! Only changes to independently observed fields may leave the open list.
use super::*;

#[derive(Default, PartialEq)]
struct Shape {
    fixed: String,
    stem: Option<bool>,
    beams: Vec<String>,
}

fn parts(value: &str) -> Option<Shape> {
    let xml = format!("<shape>{value}</shape>");
    let doc = Document::parse(&xml).ok()?;
    let mut out = Shape::default();
    for n in doc.root_element().children() {
        let raw = &xml[n.range()];
        match raw {
            "<stem>up</stem>" | "<stem>down</stem>" => {
                if out.stem.replace(raw == "<stem>up</stem>").is_some() {
                    return None;
                }
            }
            _ if n.has_tag_name("beam") => {
                if n.attributes()
                    .any(|a| a.name() != "number" || a.namespace().is_some())
                    || n.children().count() != 1
                    || !n.first_child()?.is_text()
                {
                    return None;
                }
                out.beams.push(raw.into());
            }
            _ => out.fixed.push_str(raw),
        }
    }
    Some(out)
}

pub(super) fn explain(
    before: &str,
    after: &str,
    stems: bool,
    course: bool,
) -> Option<(&'static str, &'static str)> {
    let (a, b) = (parts(before)?, parts(after)?);
    if a.fixed != b.fixed {
        return None;
    }
    let stem = a.stem != b.stem;
    let beam = a.beams != b.beams;
    if stem && (!stems || a.stem.is_none() || b.stem.is_none()) || beam && !course {
        return None;
    }
    match (stem, beam) {
        (true, true) => Some(("Hals und Balken", "Halsrichtung und Balkenverlauf geprüft")),
        (true, false) => Some(("Halsplanung", "Halsrichtung am Quellfragment geprüft")),
        (false, true) => Some(("Balkenplanung", "geprüfter Balkenverlauf")),
        _ => None,
    }
}

// Compare all bytes outside the two display coordinates. An arbitrary rest
// annotation, duration, placement attribute or changed measure flag is not a coordinate.
fn rest_base(note: Node<'_, '_>, xml: &str) -> Option<String> {
    if note.attributes().len() != 0
        || note.children().filter(|n| n.has_tag_name("rest")).count() != 1
    {
        return None;
    }
    let r = note.children().find(|n| n.has_tag_name("rest"))?;
    if r.attributes()
        .any(|a| a.name() != "measure" || a.namespace().is_some())
    {
        return None;
    }
    let elements = r
        .children()
        .filter(|c| !c.is_text() || c.text().is_none_or(|s| !s.trim().is_empty()))
        .collect::<Vec<_>>();
    match elements.as_slice() {
        [] => (),
        [step, oct]
            if step.has_tag_name("display-step")
                && oct.has_tag_name("display-octave")
                && elements.iter().all(|n| {
                    n.attributes().len() == 0
                        && n.children().count() == 1
                        && n.first_child().is_some_and(|c| c.is_text())
                })
                && matches!(step.text()?, "A" | "B" | "C" | "D" | "E" | "F" | "G")
                && oct.text()?.parse::<u8>().ok()? <= 9 => {}
        _ => return None,
    }
    // Exclude only whitespace between direct child elements. Preserve
    // every scalar, attribute, nested element and the rest position.
    let fields = note
        .children()
        .filter(|c| !c.is_text() || c.text().is_none_or(|t| !t.trim().is_empty()))
        .map(|c| {
            if c == r {
                format!("rest:{:?}", r.attribute("measure"))
            } else {
                xml[c.range()].to_owned()
            }
        })
        .collect::<Vec<_>>();
    Some(format!("{fields:?}"))
}

pub(super) fn rests(doc: &Document<'_>, xml: &str) -> Map<Id, String> {
    doc.descendants()
        .filter(|n| n.has_tag_name("note"))
        .enumerate()
        .filter_map(|(i, n)| Some((i as Id + 1, rest_base(n, xml)?)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    const UP: &str = "<type>16th</type><stem>up</stem>";
    const DOWN: &str = "<type>16th</type><stem>down</stem>";
    #[test]
    fn mixed_change_requires_both_receipts() {
        let new = format!("{DOWN}<beam number=\"1\">begin</beam>");
        for (s, b) in [(true, true), (false, true), (true, false), (false, false)] {
            assert_eq!(explain(UP, &new, s, b).is_some(), s && b);
        }
    }
    #[test]
    fn neither_colour_nor_dots_nor_head_glyphs_are_stems() {
        for changed in [
            DOWN.replace("<stem>", "<stem color=\"red\">"),
            format!("{DOWN}<dot/>"),
            format!("{DOWN}<notehead>diamond</notehead>"),
            DOWN.replace("16th", "eighth"),
            format!("{DOWN}<stem>up</stem>"),
            DOWN.replace("<stem>down</stem>", ""),
        ] {
            assert!(explain(UP, &changed, true, true).is_none());
        }
    }
    #[test]
    fn only_a_plain_owned_stem_may_reverse() {
        assert!(explain(UP, DOWN, true, false).is_some());
        assert!(explain(UP, DOWN, false, true).is_none());
        assert!(explain(UP, UP, true, true).is_none());
    }
    #[test]
    fn beam_only_and_unverified_engraving_attributes() {
        assert!(explain(UP, &format!("{UP}<beam>begin</beam>"), false, true).is_some());
        assert!(
            explain(
                UP,
                &format!("{UP}<beam color=\"red\">begin</beam>"),
                true,
                true
            )
            .is_none()
        );
    }
    #[test]
    fn rest_position_preserves_every_other_byte() {
        let plain = "<note><rest/><duration>1</duration></note>";
        let moved = plain.replace(
            "<rest/>",
            "<rest><display-step>B</display-step><display-octave>4</display-octave></rest>",
        );
        let base = |s: &str| rests(&Document::parse(s).unwrap(), s).remove(&1);
        assert!(base(plain).is_some());
        assert_eq!(base(plain), base(&moved));
        assert_eq!(base(plain), base(&moved.replace("</rest>", "</rest>  \n ")));
        assert_ne!(base(plain), base(&moved.replace(">1<", "> 1<")));
        for other in [
            moved.replace(">4<", ">14<"),
            moved.replace(">B<", ">H<"),
            moved.replace(">1<", ">2<"),
            moved.replace("<rest>", "<rest measure=\"yes\">"),
            moved.replace("<rest>", "<rest><dot/>"),
        ] {
            assert_ne!(base(plain), base(&other));
        }
    }
}
