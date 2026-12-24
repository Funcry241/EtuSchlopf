//! Independent, read-only decision over the three live inputs.
//! No fallback can turn an unverified preparation into a print receipt.
use anyhow::Result;
use etuschlopf::{
    satz_druck::{self, Prepared},
    vertrag::{Input, Source},
    z1::{self, Snapshot},
};

pub(super) fn prepare(
    source: &[Source],
    warnings: &[String],
    origin: Snapshot<'_>,
    master: Snapshot<'_>,
    print: Snapshot<'_>,
) -> Result<Prepared> {
    let (a, b) = (master.xml, print.xml);
    let plan = z1::plan_with_origin(source, warnings, origin, master, print)
        .map_err(|why| anyhow::anyhow!("Quellplan {why:?}"))?;
    let input = Input {
        source: source.to_vec(),
        master_xml: a.into(),
        print_xml: b.into(),
        bindings: plan.bindings.clone(),
        warnings: warnings.to_vec(),
    };
    satz_druck::prepare(&input, &plan).map_err(|why| anyhow::anyhow!("Geometrie {why:?}"))
}

pub(super) struct Projection {
    pub(super) prepared:Prepared,
    pub(super) summary:String,
    pub(super) permission:Result<satz_druck::zulassung::Sheet>,
}
pub(super) fn project(
    sources: &[Source],
    warnings: &[String],
    origin: &Snapshot<'_>,
    master: &Snapshot<'_>,
    print: &Snapshot<'_>,
    pair: &[Vec<z1::WrittenAdvance>; 2],
    owners: (
        &crate::structural_write_authority::FrozenSerializedVoicePlan,
        &crate::midi::notation_time::NotationTimePlan,
    ),
) -> Result<Projection> {
    let (voices, clock) = owners;
    let (input, plan, groups, counts, original) = z1::projection::project(
        sources,
        warnings,
        origin,
        master,
        print,
        pair,
        |id, voice| {
            usize::try_from(id)
                .ok()
                .and_then(|i| voices.label_for_source(i))
                == Some(voice)
        },
    )
    .map_err(|why| anyhow::anyhow!("Quelle {why:?}"))?;
    let mut audit = etuschlopf::vertrag::Audit {
        failures: vec![],
        unverified: vec![],
    };
    let members = original
        .iter()
        .map(|g| (g.level, g.members.iter().map(|id| vec![*id]).collect()))
        .collect::<Vec<_>>();
    etuschlopf::z6::beams(&mut audit, &plan, &members);
    anyhow::ensure!(
        audit.failures.is_empty() && audit.unverified.is_empty() && groups.len() == original.len(),
        "unconfirmed beam membership"
    );
    let prepared = satz_druck::prepare_with_groups(&input, &plan, &groups)
        .map_err(|why| anyhow::anyhow!("Satz {why:?}"))?;
    let [voices, spellings, display, whole] = counts;
    let summary = format!(
        "voices={voices} spelling={spellings} rest_display={display} whole={whole} groups={} pages={} pending={} transport=native",
        groups.len(),
        prepared.scene().pages.len(),
        prepared.audit().unverified.len()
    );
    let declared=declarations(sources,clock)?;
    let permission = satz_druck::zulassung::certify_timed(
        &input, &plan, &prepared, &groups, &original, &declared,
    );
    Ok(Projection {
        prepared,
        summary,
        permission,
    })
}

fn digest(b: &[u8]) -> String {
    crate::sha256::hex(b)
}

// A geometrically prepared scene is still distinct from a verified print.
// Only the digest of a real scene may be called a plan hash.
pub(super) struct Decision {
    planned_source: String,
    separate: bool,
    scene: Option<String>,
    outcome: String,
}

impl Decision {
    pub(super) fn new(master: &str, print: Option<&str>, result: Result<Prepared>) -> Self {
        let (scene, outcome) = match result {
            Err(why) => (None, format!("blocked {why:#}")),
            Ok(p) => (
                Some(digest(p.snapshot())),
                format!("prepared pending={:?}", p.audit().unverified),
            ),
        };
        Self {
            planned_source: digest(print.unwrap_or(master).as_bytes()),
            separate: print.is_some(),
            scene,
            outcome,
        }
    }
    pub(super) fn report(&self) -> String {
        format!(
            "SourcePlanEarly: separate={} source_sha256={} scene_sha256={} {} route=checked_existing authority=none",
            self.separate,
            self.planned_source,
            self.scene.as_deref().unwrap_or("none"),
            self.outcome
        )
    }
    pub(super) fn compare_commit(&self, xml: &str, independent: Option<&Prepared>) -> String {
        let h = digest(xml.as_bytes());
        let next = independent.map(|x| digest(x.snapshot()));
        let same = match (self.scene.as_ref(), next.as_ref()) {
            (Some(a), Some(b)) if a == b => "equal",
            (Some(_), Some(_)) => "different",
            _ => "unavailable",
        };
        format!(
            "SourcePlanCommit: source_sha256={h} same_source={} scene_sha256={} comparison={same} authority=none",
            self.planned_source == h,
            next.as_deref().unwrap_or("none")
        )
    }
    pub(super) fn finish(self, separate: bool, source: Option<&str>) -> String {
        let hash = source.map(|x| digest(x.as_bytes()));
        let comparison = match hash.as_deref() {
            None => "unavailable",
            Some(_) if separate != self.separate => "route_changed",
            Some(h) if h == self.planned_source => "equal",
            Some(_) => "different",
        };
        format!(
            "SourcePlanRoute: source_sha256={} comparison={comparison} authority=none",
            hash.as_deref().unwrap_or("none")
        )
    }
}

// Absence, unreadable content, an empty score and a non-empty but unbound
// forward population have different meanings. Never infer ownership here.
pub(super) fn population(xml: Option<&str>, check: impl FnOnce() -> Result<usize>) -> String {
    let Some(text) = xml else {
        return "absent".into();
    };
    let Ok(doc) = roxmltree::Document::parse(text) else {
        return "unreadable".into();
    };
    let root = doc.root_element();
    if !root.has_tag_name("score-partwise")
        || !root
            .children()
            .any(|n| n.has_tag_name("part") && n.children().any(|m| m.has_tag_name("measure")))
    {
        return "unreadable".into();
    }
    let count = root
        .descendants()
        .filter(|n| n.has_tag_name("forward"))
        .count();
    if count == 0 {
        return "empty".into();
    }
    match check() {
        Ok(n) if n == count => format!("checked({n})"),
        Ok(n) => format!("different({count},{n})"),
        Err(e) => format!("unresolved({count},{e:#})"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn blocked(s: Option<&str>) -> Decision {
        Decision::new("x", s, Err(anyhow::anyhow!("unresolved")))
    }
    #[test]
    fn equal_documents_cannot_substitute_for_a_missing_scene() {
        let d = blocked(Some("x"));
        assert!(d.report().contains("scene_sha256=none"));
        assert!(
            d.compare_commit("x", None)
                .contains("comparison=unavailable")
        );
        assert!(d.finish(true, Some("x")).contains("comparison=equal"));
    }
    #[test]
    fn route_change_missing_and_byte_drift_are_distinct() {
        for (now, src, expected) in [
            (false, Some("x"), "route_changed"),
            (true, None, "unavailable"),
            (true, Some("x "), "different"),
            (true, Some("x"), "equal"),
        ] {
            assert!(
                blocked(Some("x"))
                    .finish(now, src)
                    .contains(&format!("comparison={expected}"))
            );
        }
        assert!(
            blocked(None)
                .finish(true, Some("x"))
                .contains("route_changed")
        );
    }
    #[test]
    fn missing_receipts_do_not_erase_or_invent_advances() {
        let score = |body: &str| {
            format!("<score-partwise><part><measure>{body}</measure></part></score-partwise>")
        };
        assert_eq!(population(None, || panic!()), "absent");
        assert_eq!(population(Some("<broken"), || panic!()), "unreadable");
        assert_eq!(
            population(Some("<score-partwise/>"), || panic!()),
            "unreadable"
        );
        assert_eq!(
            population(Some(&score("<!--<forward/>-->")), || panic!()),
            "empty"
        );
        for n in [1, 2, 5] {
            let xml = score(&"<forward><duration>1</duration></forward>".repeat(n));
            assert_eq!(population(Some(&xml), || Ok(n)), format!("checked({n})"));
            assert!(population(Some(&xml), || Ok(n + 1)).starts_with("different("));
            assert!(
                population(Some(&xml), || anyhow::bail!("no proof")).starts_with("unresolved(")
            );
        }
    }
}


fn declarations(sources:&[Source],clock:&crate::midi::notation_time::NotationTimePlan)
 ->Result<std::collections::BTreeMap<etuschlopf::vertrag::Id,satz_druck::zulassung::Declaration>>{
    use crate::midi::notation_time::NotationEventKind as Kind;
    use satz_druck::zulassung::Declaration;
    let mut declared = std::collections::BTreeMap::new();
    anyhow::ensure!(clock.events.len() == sources.len(), "clock coverage");
    for (i, s) in sources.iter().enumerate() {
        let raw = clock.source_event(i)?;
        let written = clock.event(i)?;
        anyhow::ensure!(
            s.id == i as u64
                && u8::try_from(raw.midi)? == s.midi
                && raw.pos >= 0
                && raw.len > 0
                && raw.pos.checked_add(raw.len).is_some()
                && written.source_ordinal == i,
            "clock row"
        );
        let value = match written.kind {
            Kind::Regular if written.len > 0 => continue,
            Kind::PlaybackOnly if clock.declared_playback(i) => {
                Declaration::Playback { midi: s.midi }
            }
            Kind::Grace { host }
                if written.len == 0
                    && clock.event(host)?.pos == written.pos
                    && clock.event(host)?.kind == Kind::Regular =>
            {
                Declaration::Grace { host: host as u64 }
            }
            _ => anyhow::bail!("unconfirmed source clock"),
        };
        anyhow::ensure!(
            declared.insert(s.id, value).is_none(),
            "duplicate source clock"
        );
    }

    Ok(declared)
}
pub(super) fn compare_at_breaks(
    sources:&[Source], proof:&z1::projection::course::Printed,
    clock:&crate::midi::notation_time::NotationTimePlan,
    prior:&satz_druck::Prepared,
) -> Result<etuschlopf::vertrag::Scene> {
    satz_druck::zulassung::compare_at_breaks(proof,&declarations(sources,clock)?,prior)
}

pub(super) fn project_printed(
    sources:&[Source], proof:&z1::projection::course::Printed,
    clock:&crate::midi::notation_time::NotationTimePlan,
) -> Result<Projection> {
    let declared=declarations(sources,clock)?;
    let (prepared,sheet)=satz_druck::zulassung::printed(proof,&declared)?;
    let summary=format!("course=printed groups={} pages={} pending={} transport=native",
        sheet.groups,prepared.scene().pages.len(),prepared.audit().unverified.len());
    Ok(Projection{prepared,summary,permission:Ok(sheet)})
}

pub(super) fn project_direct(
    sources: &[Source],
    warnings: &[String],
    origin: &Snapshot<'_>,
    master: &Snapshot<'_>,
    print: &Snapshot<'_>,
    steps: &[z1::WrittenAdvance],
    owners: (
        Option<&z1::projection::stem_course::MasterPass<'_>>,
        &crate::structural_write_authority::FrozenSerializedVoicePlan,
        &crate::midi::notation_time::NotationTimePlan,
    ),
) -> Result<(Projection,z1::projection::course::Printed)> {
    let (stems,voices, clock) = owners;
    let output = z1::projection::course::direct_printed(
        sources,
        warnings,
        [origin,master,print],
        steps,stems,
        |id, voice| {
            usize::try_from(id)
                .ok()
                .and_then(|i| voices.label_for_source(i))
                == Some(voice)
        },
    )
    .map_err(|why| anyhow::anyhow!("Quelle {why:?}"))?;
    Ok((project_printed(sources,&output,clock)?,output))
}

