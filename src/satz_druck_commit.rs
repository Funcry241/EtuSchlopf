//! Only transfer stem hints across the verified, order-preserving
//! voice partition and rest-to-cursor transactions. The earlier XML
//! owns all ordinals, beam proofs and bindings used during replay.
use super::*;
pub(super) struct Replay {
    pub input: Input,
    pub plan: Plan,
    pub groups: BTreeMap<Id, Vec<Id>>,
    pub beams: Vec<BeamGroup>,
    pub declared: BTreeMap<Id, Declaration>,
    pub transit: Option<(crate::z1::projection::course::Transit, bool)>,
}
fn hint(n: roxmltree::Node<'_, '_>) -> Result<Option<bool>> {
    let mut stems = n.children().filter(|c| c.has_tag_name("stem"));
    let Some(s) = stems.next() else {
        return Ok(None);
    };
    ensure!(
        stems.next().is_none() && s.attributes().len() == 0 && s.children().count() == 1,
        "ambiguous stem"
    );
    match s.text() {
        Some("up") => Ok(Some(true)),
        Some("down") => Ok(Some(false)),
        _ => bail!("invalid stem"),
    }
}
fn transfer(before: &str, final_xml: &str) -> Result<String> {
    let a = document(before)?;
    let b = document(final_xml)?;
    let pitched = |n: &roxmltree::Node<'_, '_>| {
        n.has_tag_name("note") && n.children().any(|c| c.has_tag_name("pitch"))
    };
    let mut target = b.descendants().filter(pitched);
    let mut out = String::new();
    let mut pos = 0;
    for n in a.descendants().filter(pitched) {
        let t = target.next().context("missing committed head")?;
        let dir = hint(t)?;
        if hint(n)? == dir {
            continue;
        }
        let span = if let Some(s) = n.children().find(|c| c.has_tag_name("stem")) {
            s.range()
        } else {
            let end = n
                .children()
                .find(|c| {
                    matches!(
                        c.tag_name().name(),
                        "notehead" | "staff" | "beam" | "notations" | "lyric"
                    )
                })
                .map(|c| c.range().start)
                .unwrap_or(n.range().end - 7);
            end..end
        };
        out.push_str(&before[pos..span.start]);
        if let Some(up) = dir {
            out.push_str(if up {
                "<stem>up</stem>"
            } else {
                "<stem>down</stem>"
            })
        }
        pos = span.end;
    }
    ensure!(target.next().is_none(), "extra committed head");
    out.push_str(&before[pos..]);
    ensure!(signature(before)? == signature(&out)?, "non-stem edit");
    Ok(out)
}
impl Sheet {
    /// A signed partition may already have rebound self.render, but never
    /// changes the pitched sequence. No scene escapes on failed re-admission.
    pub fn commit_stems(&mut self, committed: &str) -> Result<()> {
        ensure!(
            signature(&self.render)? == signature(committed)?,
            "unbound render change"
        );
        let mut replay = self.replay.take().context("already committed")?;
        let xml = transfer(&replay.input.print_xml, committed)?;
        if xml != replay.input.print_xml {
            replay.plan.print_xml.clone_from(&xml);
            replay.input.print_xml = xml;
            let plan = &replay.plan;
            let proof = replay.transit.as_ref().map(|(trace, projected)| Trace {
                plan,
                trace,
                projected: *projected,
            });
            let q = prepare_bound(&replay.input, plan, &replay.groups, proof.as_ref(), None)
                .map_err(error)?;
            let checked = verify(
                &replay.input,
                plan,
                &q,
                &replay.groups,
                &replay.beams,
                &replay.declared,
                (proof.as_ref(), None, None),
            )?;
            ensure!(
                (
                    checked.anchors,
                    checked.chords,
                    checked.groups,
                    checked.rests
                ) == (self.anchors, self.chords, self.groups, self.rests),
                "changed population"
            );
            self.prepared = checked.prepared;
        }
        self.committed_reading = Some(replay);
        self.render = committed.to_owned();
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pitched_order_survives_retired_rest() -> Result<()> {
        let a = "<m><note><rest/></note><note><pitch/><stem>up</stem></note><note><pitch/><staff>1</staff></note></m>";
        let b = "<m><forward/><note><pitch/><stem>down</stem></note><note><pitch/><stem>up</stem><staff>1</staff></note></m>";
        assert_eq!(
            transfer(a, b)?,
            b.replace("<forward/>", "<note><rest/></note>")
        );
        assert!(
            transfer(
                a,
                &b.replace("<stem>up</stem>", "<stem>up</stem><stem>down</stem>")
            )
            .is_err()
        );
        assert!(transfer(a, "<m/>").is_err());
        Ok(())
    }
}
