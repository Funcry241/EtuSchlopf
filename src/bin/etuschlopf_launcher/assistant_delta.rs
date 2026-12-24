// Diagnostic projection only. Never decides whether a take or a score passes.
use super::{
    generated_json_string_field as field, handoff_projection_scalar as scalar, json_escape, sha256,
};
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    fs, io,
    path::Path,
};

#[path = "assistant_brief.rs"]
mod brief;
#[path = "assistant_digest.rs"]
mod digest;
pub(super) const FILES: [&str; 3] = [
    "assistant_delta.json",
    "assistant_causes.json",
    "assistant_debug.json",
];
const REPORT: &str = "corpus_emergence.result.txt";
fn q(s: &str) -> String {
    format!("\"{}\"", json_escape(s))
}
fn object(entries: &Map<String, String>) -> String {
    format!(
        "{{{}}}",
        entries
            .iter()
            .map(|(k, v)| format!("{}:{v}", q(k)))
            .collect::<Vec<_>>()
            .join(",")
    )
}
fn lines(path: &Path, file: &str) -> Option<String> {
    fs::read_to_string(path.join(file)).ok()
}
fn value<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    s.lines()
        .find_map(|l| l.strip_prefix(prefix))
        .map(str::trim)
}
fn number(s: &str, key: &str) -> Option<usize> {
    s.split_whitespace()
        .find_map(|w| w.strip_prefix(key))?
        .parse()
        .ok()
}
#[derive(Default)]
struct Census {
    groups: Map<String, Vec<String>>,
    examples: Map<String, Vec<usize>>,
    projects: Set<String>,
    totals: Map<String, usize>,
}
fn census(s: &str) -> Option<Census> {
    let header = value(s, "SourceCensus: ")?;
    let mut c = Census::default();
    let mut follow = 0;
    for (i, line) in s.lines().enumerate() {
        let f = line.splitn(9, '\t').collect::<Vec<_>>();
        match f[0] {
            "Satzstand" => {
                if f.len() != 4 || !c.projects.insert(f[1].into()) {
                    return None;
                }
            }
            "Satzbefund" if f.len() == 9 && f[3] == "Folge" => follow += 1,
            "Satzbefund" => {
                if f.len() != 9 || f[3] != "Sperre" || !c.projects.contains(f[1]) {
                    return None;
                }
                let k = format!("{} / {}", f[6], f[7]);
                *c.totals.entry(f[6].into()).or_default() += 1;
                let sample = c.examples.entry(k.clone()).or_default();
                if sample.len() < 3 {
                    sample.push(i + 1);
                }
                c.groups.entry(k).or_default().push(digest::row_id(line));
            }
            _ => {}
        }
    }
    for ids in c.groups.values_mut() {
        ids.sort();
    }
    (s.lines().any(|l| l == "SourceCensusEndCorpus")
        && !c.projects.is_empty()
        && number(header, "projects=")? == c.projects.len()
        && number(header, "complete=")? == c.projects.len()
        && number(header, "findings=")? == c.totals.values().sum::<usize>()
        && number(header, "dependent=")? == follow)
        .then_some(c)
}
fn counts(old: &[String], now: &[String]) -> [usize; 3] {
    let (mut i, mut j, mut same) = (0, 0, 0);
    while i < old.len() && j < now.len() {
        match old[i].cmp(&now[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                same += 1;
                i += 1;
                j += 1;
            }
        }
    }
    [now.len() - same, old.len() - same, same]
}
#[derive(Default)]
struct Memory {
    seconds: u64,
    processes: u64,
    files: Map<String, String>,
    states: Map<String, String>,
    rows: Map<String, Vec<String>>,
}
impl Memory {
    fn encode(&self, sha: &str) -> String {
        let mut s = format!("v2\t{sha}\t{}\t{}\n", self.seconds, self.processes);
        for (k, v) in &self.files {
            s.push_str(&format!("file\t{k}\t{v}\n"));
        }
        for (k, v) in &self.states {
            s.push_str(&format!("state\t{k}\t{v}\n"));
        }
        for (k, v) in &self.rows {
            s.push_str(&format!("rows\t{k}\t{}\n", v.join(" ")));
        }
        format!("{}\n{s}", sha256::hex(s.as_bytes()))
    }
    fn decode(text: &str, sha: &str) -> Option<Self> {
        let (digest, s) = text.split_once('\n')?;
        if digest != sha256::hex(s.as_bytes()) {
            return None;
        }
        let mut rows = s.lines();
        let mut h = rows.next()?.split('\t');
        if h.next()? != "v2" || h.next()? != sha {
            return None;
        }
        let mut m = Self {
            seconds: h.next()?.parse().ok()?,
            processes: h.next()?.parse().ok()?,
            ..Self::default()
        };
        for l in rows {
            let (kind, rest) = l.split_once('\t')?;
            let (k, v) = rest.split_once('\t')?;
            match kind {
                "state" => {
                    if m.states.insert(k.into(), v.into()).is_some() {
                        return None;
                    }
                }
                "file" => {
                    if m.files.insert(k.into(), v.into()).is_some() {
                        return None;
                    }
                }
                "rows" => {
                    let ids = v.split_whitespace().map(String::from).collect::<Vec<_>>();
                    if !ids.is_sorted()
                        || ids
                            .iter()
                            .any(|id| id.len() != 65 || id.as_bytes()[32] != b':')
                        || m.rows.insert(k.into(), ids).is_some()
                    {
                        return None;
                    }
                }
                _ => return None,
            }
        }
        Some(m)
    }
}
fn timing(console: &str) -> Option<(u64, u64)> {
    let (min, sec) = value(console, "KorpusExecutionTiming: Wall ")?
        .split_whitespace()
        .next()?
        .split_once(':')?;
    let time = min
        .parse::<u64>()
        .ok()?
        .checked_mul(60)?
        .checked_add(sec.parse().ok()?)?;
    Some((
        time,
        value(console, "RendererProcesses=")?
            .split(';')
            .next()?
            .parse()
            .ok()?,
    ))
}
fn sites(root: &Path, mut classes: Set<String>) -> String {
    let mut by_path = Map::new();
    for file in [
        "satz_z1_inventory",
        "satz_z1_read",
        "satz_z1_gap",
        "satz_z1",
        "satz_druck",
        "satz_z1_printed",
    ] {
        if classes.is_empty() {
            break;
        }
        let path = format!("src/{file}.rs");
        let Some(source) = lines(root, &path) else {
            continue;
        };
        let mut found = Map::new();
        classes.retain(|class| {
            let needle = q(class);
            if let Some(i) = source
                .lines()
                .take_while(|l| !l.trim().starts_with("#[cfg(test)]"))
                .position(|l| l.contains(&needle))
            {
                found.insert(class.clone(), (i + 1).to_string());
                return false;
            }
            true
        });
        if !found.is_empty() {
            by_path.insert(path, object(&found));
        }
    }
    if !classes.is_empty() {
        by_path.insert(
            "unlocated".into(),
            format!(
                "[{}]",
                classes.iter().map(|s| q(s)).collect::<Vec<_>>().join(",")
            ),
        );
    }
    object(&by_path)
}
fn compare(
    c: &Census,
    now: &Memory,
    old: Option<&Memory>,
    root: &Path,
    out: &mut Map<String, String>,
    aux: &mut Map<String, String>,
) -> String {
    let mut detail = Map::new();
    let mut total = [0; 4];

    let mut locations = Set::new();
    let keys = now
        .rows
        .keys()
        .chain(old.into_iter().flat_map(|x| x.rows.keys()))
        .collect::<Set<_>>();
    for k in keys {
        let ids = now.rows.get(k).map_or(&[][..], Vec::as_slice);
        let sample = c.examples.get(k).map_or(&[][..], Vec::as_slice);
        let class = k.split(" / ").next().unwrap_or(k);
        locations.insert(class.to_owned());
        let mut diff = "null".to_owned();
        if let Some(b) = old {
            let d = digest::positions(b.rows.get(k).map_or(&[][..], Vec::as_slice), ids);
            for j in 0..4 {
                total[j] += d[j];
            }

            if d[0] + d[1] + d[3] > 0 {
                diff = format!("{d:?}");
            }
        }
        detail.insert(k.clone(), format!("[{},{diff},{sample:?}]", ids.len()));
    }
    if let Some(b) = old {
        out.insert("delta".into(), format!("{total:?}"));

        aux.insert(
            "wall_s_change".into(),
            (i128::from(now.seconds) - i128::from(b.seconds)).to_string(),
        );
        aux.insert(
            "renderer_change".into(),
            (i128::from(now.processes) - i128::from(b.processes)).to_string(),
        );
        digest::files(b, now, out, aux);
        let switches = now
            .states
            .iter()
            .filter_map(|(name, state)| {
                let previous = b.states.get(name)?;
                (previous != state).then(|| (name.clone(), q(&format!("{previous} -> {state}"))))
            })
            .collect::<Map<_, _>>();
        out.insert("status_changes".into(), object(&switches));
    }
    let mut causes = Map::new();
    if let Some(exception) = aux.remove("exceptions") {
        causes.insert("exceptions".into(), exception);
    }
    causes.insert(
        "columns".into(),
        r#"["count","new_gone_shared_textChanged","report_lines_1_based"]"#.into(),
    );
    aux.insert("report".into(), q(REPORT));
    aux.insert("classification_sites".into(), sites(root, locations));
    causes.insert("groups".into(), object(&detail));
    object(&causes)
}
fn scores(
    dir: &Path,
    c: &Census,
    now: &mut Memory,
    out: &mut Map<String, String>,
    aux: &mut Map<String, String>,
) -> Option<()> {
    let mut stats = Map::<String, usize>::new();
    let mut exceptions = Map::<String, Vec<String>>::new();
    let mut why = Map::new();
    let mut projects = Map::new();
    let mut evidence = Map::new();
    for p in &c.projects {
        if p.contains(['/', '\\', ':', '\t']) || p.is_empty() {
            return None;
        }
        let text = lines(dir, &format!("{p}.result.txt"))?;
        if value(&text, "Partitur:")? != p {
            return None;
        }
        let counts = brief::counts(&text)?;
        for (label, n) in ["Blocker", "Warnungen", "Hinweise"].into_iter().zip(counts) {
            *stats.entry(label.to_owned()).or_default() += n;
        }
        let status = value(&text, "Ergebnis:")?;
        let plan = brief::plan(&text)?;
        let companion = value(&text, "SourcePlanCompanion:")
            .and_then(|s| s.split_whitespace().next())
            .unwrap_or("absent");
        let proof = value(&text, "SourceTimeProof: target=print ")?
            .split_whitespace()
            .next()?;
        for (k, v) in [
            ("result", status),
            ("plan", plan),
            ("companion", companion),
            ("print_time", proof),
        ] {
            *stats.entry(format!("{k}.{v}")).or_default() += 1;
        }
        let (samples, reasons) = brief::evidence(&text);
        let state = format!(
            "{status}/{plan}/{proof}/{companion}/{}/{}/{}",
            counts[0], counts[1], counts[2]
        );
        projects.insert(
            p.clone(),
            format!(
                "[{},{},{},{},{},{},{}]",
                q(status),
                q(plan),
                q(proof),
                q(companion),
                counts[0],
                counts[1],
                counts[2]
            ),
        );
        evidence.insert(
            p.clone(),
            format!(r#"{{"samples":{samples},"details":{reasons}}}"#),
        );
        now.states.insert(p.clone(), state);
        if status != "OK" || plan != "sealed" || proof != "verified" {
            exceptions
                .entry(format!("{status}/{plan}/{proof}"))
                .or_default()
                .push(q(p));
            if let Some(reason) = digest::reason(&text) {
                why.insert(p.clone(), reason);
            }
        }
        for ext in ["pdf", "render.musicxml", "musicxml"] {
            let name = format!("{p}.{ext}");
            now.files.insert(
                name.clone(),
                digest::fingerprint(&name, &fs::read(dir.join(&name)).ok()?),
            );
        }
    }
    out.insert(
        "scores".into(),
        object(&stats.into_iter().map(|(k, v)| (k, v.to_string())).collect()),
    );
    aux.insert(
        "project_fields".into(),
        q("result,plan,print_proof,companion,blockers,warnings,hints"),
    );
    aux.insert("projects".into(), object(&projects));
    aux.insert("report_evidence".into(), object(&evidence));
    aux.insert("exceptions".into(), digest::groups(exceptions));
    aux.insert("early_plan_line_reason".into(), object(&why));
    Some(())
}
fn project(root: &Path, dir: &Path) -> Option<(String, String, String)> {
    let manifest = lines(dir, "manifest.txt")?;
    let console = lines(dir, "etuschlopf.console.txt")?;
    let history = lines(dir, "transition_history.json")?;
    let (seconds, processes) = timing(&console)?;
    let census_header = lines(dir, REPORT)?;
    let c = census(&census_header)?;
    let n = c.projects.len();
    if value(&manifest, "ManifestValid:")? != "true"
        || value(&manifest, "FullCorpus:")? != "true"
        || value(&manifest, "ProjectEvidence:")? != format!("{n}/{n}")
        || value(&manifest, "ReportEvidenceValid:")? != "true"
        || scalar(&history, "projection_issue_count")? != "0"
    {
        return None;
    }
    let head = field(&history, "canonical_history_through_revision")?;
    let sha = field(&history, "canonical_history_through_sha256")?;
    let current = history
        .split_once("\"current_in_flight\": {")?
        .1
        .split_once("\"candidate_intent\":")?
        .0;
    let active = scalar(current, "marker_present")? == "true";
    let rev = value(&lines(root, "ZIP_KIND.txt")?, "revision=")?.to_owned();
    let mut out = Map::new();
    if active && field(current, "take_revision")? != rev {
        return None;
    }
    let mut aux = Map::new();
    out.insert("schema".into(), "2".into());
    out.insert("source".into(), q(&rev));
    out.insert("parent".into(), q(&head));
    out.insert("advisory".into(), "true".into());
    aux.insert("source".into(), q(&rev));
    let tests = value(&manifest, "LauncherTests:")?;
    if let Some(log) = lines(dir, "visual_preflight.strict-tests.txt") {
        aux.insert("test_log".into(), digest::test_log(&log));
    }
    if let Some(result) = digest::tests(tests) {
        out.insert("passed_failed_ignored".into(), result);
    } else {
        out.insert("LauncherTests".into(), q(tests));
    }
    let exits = ["BuildExit", "ClippyExit", "LauncherTests", "FinalExit"]
        .iter()
        .map(|key| {
            Some(q(value(&manifest, &format!("{key}:"))?
                .split_whitespace()
                .next()?))
        })
        .collect::<Option<Vec<_>>>()?;
    out.insert(
        "build_clippy_test_exit".into(),
        format!("[{}]", exits.join(",")),
    );
    for (name, key) in [
        ("sounding", "SoundingEventMutation:"),
        ("declared", "DeclaredMusicMutation:"),
    ] {
        out.insert(name.into(), q(value(&manifest, key)?));
    }
    out.insert(
        "clippy_warnings".into(),
        q(value(
            &lines(dir, "corpus_emergence.strict-clippy.txt")?,
            "TotalWarnings:",
        )?),
    );
    let metrics = value(&census_header, "SourceCensus: ")?;
    out.insert(
        "dependent".into(),
        number(metrics, "dependent=")?.to_string(),
    );
    out.insert("wall_s".into(), seconds.to_string());
    out.insert("renderer".into(), processes.to_string());
    out.insert(
        "attacks".into(),
        q(value(&console, "Quellanschläge ·").unwrap_or("unknown")),
    );
    out.insert(
        "findings".into(),
        object(
            &c.totals
                .iter()
                .map(|(k, v)| (k.clone(), v.to_string()))
                .collect(),
        ),
    );
    out.insert("total".into(), c.totals.values().sum::<usize>().to_string());
    let mut now = Memory {
        seconds,
        processes,
        rows: c.groups.clone(),
        ..Memory::default()
    };
    scores(dir, &c, &mut now, &mut out, &mut aux)?;
    let cache = root.join("target/assistant_memory_v2");
    let valid = |id: &str| id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit());
    let mut old = None;
    if active && valid(&sha) && value(&lines(root, "ZIP_KIND.txt")?, "parent_revision=")? == head {
        let id = field(current, "candidate_sha256")?;
        if valid(&id) && id != sha && scalar(current, "transaction_state") == Some("\"reexec\"") {
            old = lines(&cache, &sha)
                .and_then(|t| Memory::decode(&t, &sha))
                .or_else(|| {
                    lines(root, "docs/assistant_memory/initial_census.md")
                        .and_then(|t| Memory::decode(&t, &sha))
                })
                .filter(|m| {
                    m.files.keys().eq(now.files.keys()) && m.states.keys().eq(now.states.keys())
                });
            if fs::create_dir_all(&cache)
                .and_then(|()| fs::write(cache.join(&id), now.encode(&id)))
                .is_err()
            {
                out.insert("cache".into(), q("write failed"));
            }
        }
    }
    out.insert("delta".into(), "null".into());
    if old.is_some() {
        out.insert("baseline_sha256".into(), q(&sha));
    }
    if old.is_none() {
        out.insert("comparison".into(), q("no matching parent snapshot"));
    }
    if old.is_none() {
        out.insert("exceptions".into(), aux["exceptions"].clone());
    }
    let detail = compare(&c, &now, old.as_ref(), root, &mut out, &mut aux);
    Some((object(&out), detail, object(&aux)))
}
pub(super) fn stage(root: &Path, dir: &Path) -> io::Result<()> {
    let (summary, detail, debug) = project(root, dir).unwrap_or_else(|| {
        (
            r#"{"delta":null,"status":"incomplete; inspect manifest.txt and original reports"}"#
                .into(),
            "null".into(),
            "null".into(),
        )
    });
    fs::write(dir.join(FILES[0]), summary)?;
    fs::write(dir.join(FILES[1]), detail)?;
    fs::write(dir.join(FILES[2]), debug)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replacement_and_duplicates_are_not_hidden_by_equal_totals() {
        let a = ["a", "a", "b"].map(String::from);
        let b = ["a", "b", "c"].map(String::from);
        assert_eq!(counts(&a, &b), [1, 1, 2]);
        assert_eq!(counts(&a, &[]), [0, 3, 0]);
    }
    #[test]
    fn wrong_parent_and_truncation_cannot_be_a_baseline() {
        let s = Memory::default().encode("a");
        assert!(Memory::decode(&s, "a").is_some());
        assert!(Memory::decode(&s, "b").is_none());
        assert!(Memory::decode(s.trim_end(), "a").is_none());
    }
    #[test]
    fn incomplete_census_is_unknown() {
        assert!(census("SourceCensus: projects=1 complete=0 findings=0 dependent=0\nSatzstand\tp\t-\t-\nSourceCensusEndCorpus").is_none());
    }
}
