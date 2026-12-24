use anyhow::Result;

/// The canonical rest writer owns these bytes before any line or page is chosen.
/// Neither a preview nor the final layout may create, move or relabel a rest.
/// Match on the complete part/measure/note course, not its shifted byte offset.
pub(crate) fn require_layout_rest_identity(before: &str, after: &str) -> Result<()> {
    fn rests(xml: &str) -> Result<Vec<(usize, usize, usize, &str)>> {
        let doc = roxmltree::Document::parse(xml)?;
        let mut rows = Vec::new();
        for (part, p) in doc
            .root_element()
            .children()
            .filter(|n| n.has_tag_name("part"))
            .enumerate()
        {
            for (bar, m) in p
                .children()
                .filter(|n| n.has_tag_name("measure"))
                .enumerate()
            {
                for (ordinal, n) in m.children().filter(|n| n.has_tag_name("note")).enumerate() {
                    if n.children().any(|r| r.has_tag_name("rest")) {
                        rows.push((part, bar, ordinal, &xml[n.range()]));
                    }
                }
            }
        }
        Ok(rows)
    }
    let old = rests(before)?;
    let new = rests(after)?;
    anyhow::ensure!(
        old.len() == new.len(),
        "RestLayout: count changed from {} to {}",
        old.len(),
        new.len()
    );
    for (a, b) in old.iter().zip(&new) {
        anyhow::ensure!(
            a == b,
            "RestLayout: post-plan rewrite at part {} measure {} note {}: {:?} -> {:?}",
            a.0 + 1,
            a.1 + 1,
            a.2 + 1,
            a,
            b
        );
    }
    eprintln!("RestLayout: verified={} changed=0 stage=layout", old.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::require_layout_rest_identity as check;

    #[test]
    fn layout_cannot_move_a_rest_at_a_direction_or_a_new_page() {
        for staff in [1, 2] {
            for step in ["D", "G"] {
                let rest = format!(
                    "<note><rest><display-step>{step}</display-step><display-octave>3</display-octave></rest><duration>24</duration><voice>{staff}</voice><staff>{staff}</staff></note>"
                );
                let before = format!(
                    "<score-partwise><part id=\"P\"><measure>{rest}<direction><direction-type><words>8va</words></direction-type></direction><note><pitch/></note>{rest}</measure></part></score-partwise>"
                );
                let layout = before.replace(
                    "<measure>",
                    "<measure width=\"42\"><print new-page=\"yes\"/>",
                );
                check(&before, &layout).unwrap();
                for candidate in [
                    layout.replacen(&format!(">{step}<"), ">A<", 1),
                    layout.replace(">3<", ">4<"),
                    layout.replacen(&rest, "", 1),
                    layout.replace("<note><pitch/></note>", &rest),
                    layout.replace("<note><pitch/></note>", ""),
                    layout.replace("<duration>24", "<duration>48"),
                    layout.replacen("<note>", "<note default-y=\"4\">", 1),
                ] {
                    assert!(check(&before, &candidate).is_err());
                }
            }
        }
    }

    #[test]
    fn content_and_placement_of_automatic_rests_are_immutable_too() {
        let source = "<score-partwise><part><measure><note><rest/></note></measure><measure/></part></score-partwise>";
        check(source, source).unwrap();
        assert!(
            check(
                source,
                &source.replace("<rest/>", "<rest><display-step>A</display-step></rest>")
            )
            .is_err()
        );
        assert!(check(source, &source.replace("<measure>", "<measure/><measure>")).is_err());
    }
}

