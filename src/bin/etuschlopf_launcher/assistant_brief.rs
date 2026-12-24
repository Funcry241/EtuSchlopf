//! Read-only projection. A direct route has no independent third plan.
use super::{Map, object, q, value};

pub(super) fn plan(text: &str) -> Option<&str> {
    if let Some(line) = value(text, "SourcePlanThree:") {
        return line.split_whitespace().next();
    }
    (value(text, "SourcePlanCompanion:")? == "separate=false route=direct authority=none"
        && value(text, "SourcePlanInput: stage=print ")? == "separate_source=absent authority=none"
        && value(text, "SourcePlanRoute:")?
            .split_whitespace()
            .any(|f| f == "comparison=equal")
        && value(text, "SourcePlanCommit:")?
            .split_whitespace()
            .any(|f| f == "same_source=true"))
    .then_some("direct")
}

pub(super) fn counts(text: &str) -> Option<[usize; 3]> {
    let line = value(text, "Blocker:")?;
    let (b, rest) = line.split_once(" | Warnungen: ")?;
    let (w, h) = rest.split_once(" | Hinweise: ")?;
    Some([b.parse().ok()?, w.parse().ok()?, h.parse().ok()?])
}

// The displayed list can be capped by the report. Never infer totals from it.
pub(super) fn evidence(text: &str) -> (String, String) {
    let mut samples = Map::<String, Vec<usize>>::new();
    let mut details = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if let Some((kind, tail)) = line.strip_prefix("- [").and_then(|s| s.split_once("] ["))
            && let Some((code, _)) = tail.split_once(']')
        {
            let key = format!("{kind}/{code}");
            let hits = samples.entry(key).or_default();
            if hits.len() < 3 {
                hits.push(i + 1);
            }
        }
        if (line.starts_with("SourceTimeProof:") && !line.contains(" verified ")
            || line.starts_with("SourcePlanCompanion: blocked")
            || line.starts_with("SourcePlanPair:") && line.contains("Err(")
            || line.starts_with("error:"))
            && details.len() < 8
        {
            details.push(format!(
                "[{},{}]",
                i + 1,
                q(&line.chars().take(240).collect::<String>())
            ));
        }
    }
    let entries = samples
        .into_iter()
        .map(|(k, v)| (k, format!("{v:?}")))
        .collect();
    (object(&entries), format!("[{}]", details.join(",")))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn direct_requires_consistent_route_evidence() {
        let s = "SourcePlanCompanion: separate=false route=direct authority=none\nSourcePlanInput: stage=print separate_source=absent authority=none\nSourcePlanRoute: comparison=equal authority=none\nSourcePlanCommit: same_source=true";
        assert_eq!(plan(s), Some("direct"));
        for bad in [
            "comparison=equal",
            "same_source=true",
            "route=direct",
            "separate_source=absent",
        ] {
            assert_eq!(plan(&s.replace(bad, "missing")), None);
        }
        assert_eq!(plan("SourcePlanThree: sealed ok"), Some("sealed"));
    }
    #[test]
    fn capped_examples_do_not_reduce_totals() {
        let s = "Blocker: 1 | Warnungen: 2 | Hinweise: 19\n- [HINWEIS] [A] x\nSourceTimeProof: target=print unresolved";
        assert_eq!(counts(s), Some([1, 2, 19]));
        let (lines, proof) = evidence(s);
        assert!(lines.contains("[2]") && proof.contains("[3,"));
        assert_eq!(counts("Blocker: 0"), None);
    }
}
