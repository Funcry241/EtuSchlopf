//! Read-only explanation for --all. No status, exit code or release
//! decision is inferred here. Never combine a current failure with an older run.
use super::corpus_run_manifest::{
    self, CORPUS_RUN_MANIFEST_FILE, CORPUS_RUN_MANIFEST_SCHEMA_VERSION, CorpusRunManifest,
    CorpusRunProjectEvidence,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::time::SystemTime;

#[path = "corpus_proofs.rs"]
mod proofs;

const REPORT: &str = "corpus_emergence.result.txt";

pub(super) fn explain(
    output: &Path,
    version: &str,
    started: SystemTime,
    child_id: Option<u32>,
) -> Option<String> {
    let manifest =
        corpus_run_manifest::read_manifest(&output.join(CORPUS_RUN_MANIFEST_FILE)).ok()?;
    let earliest = started
        .duration_since(SystemTime::UNIX_EPOCH)
        .ok()?
        .as_secs();
    let latest = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .ok()?
        .as_secs();
    if !current_run(&manifest, version, earliest, latest, child_id?) {
        return None;
    }

    let report = output.join(REPORT);
    let binding = manifest.report.as_ref()?;
    if binding.file != REPORT
        || !fs::symlink_metadata(&report).ok()?.is_file()
        || corpus_run_manifest::file_evidence(&report)
            .ok()?
            .ne(binding)
    {
        return None;
    }
    let run_line = format!("RunId: {}", manifest.run_id);
    if !BufReader::new(fs::File::open(report).ok()?.take(4096))
        .lines()
        .map_while(Result::ok)
        .take(12)
        .any(|line| line == run_line)
    {
        return None;
    }

    summarize(&manifest, |row| {
        let path = output.join(&row.result_file);
        let meta = fs::symlink_metadata(&path).ok()?;
        if !meta.is_file() || meta.len() != row.result_bytes {
            return None;
        }
        fs::read_to_string(path).ok()
    })
}

fn current_run(m: &CorpusRunManifest, version: &str, earliest: u64, latest: u64, pid: u32) -> bool {
    m.schema_version == CORPUS_RUN_MANIFEST_SCHEMA_VERSION
        && m.version == version
        && m.completed
        && (earliest..=latest).contains(&m.started_unix_seconds)
        && m.completed_unix_seconds
            .is_some_and(|end| (m.started_unix_seconds..=latest).contains(&end))
        && m.run_id == format!("corpus-{version}-{}-{pid}", m.started_unix_seconds)
}

#[derive(Default)]
struct Counts {
    blockers: u64,
    warnings: u64,
    hints: u64,
}

impl Counts {
    fn parse(line: &str) -> Option<Self> {
        let mut parts = line.split(" | ");
        let mut read = |key: &str| parts.next()?.strip_prefix(key)?.parse::<u64>().ok();
        let counts = Self {
            blockers: read("Blocker: ")?,
            warnings: read("Warnungen: ")?,
            hints: read("Hinweise: ")?,
        };
        parts.next().is_none().then_some(counts)
    }

    fn add(&mut self, other: &Self) -> Option<()> {
        self.blockers = self.blockers.checked_add(other.blockers)?;
        self.warnings = self.warnings.checked_add(other.warnings)?;
        self.hints = self.hints.checked_add(other.hints)?;
        Some(())
    }

    fn display(&self) -> String {
        format!(
            "Blocker {} · Warnungen {} · Hinweise {}",
            self.blockers, self.warnings, self.hints
        )
    }
}

// RuleIdHistogram covers *all* severities. Only show a complete histogram
// in its own right. Never interpret a rule ID as the cause of a warning.
fn histogram(text: &str, counts: &Counts) -> Option<BTreeMap<String, u64>> {
    let mut rules = BTreeMap::new();
    let expected = counts
        .blockers
        .checked_add(counts.warnings)?
        .checked_add(counts.hints)?;
    if expected == 0 {
        return Some(rules);
    }
    let line = text
        .lines()
        .take(32)
        .find_map(|s| s.strip_prefix("RuleIdHistogram: "))?;
    let mut sum = 0u64;
    for entry in line.strip_suffix('.')?.split("; ") {
        let (rule, n) = entry.split_once(' ')?;
        let n = n.parse::<u64>().ok()?;
        if rule.is_empty()
            || rule.len() > 48
            || !rule.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
            || n == 0
            || rules.insert(rule.to_owned(), n).is_some()
        {
            return None;
        }
        sum = sum.checked_add(n)?;
    }
    (sum == expected).then_some(rules)
}

fn rule_text(rules: &BTreeMap<String, u64>) -> String {
    rules
        .iter()
        .map(|(rule, n)| format!("{rule} {n}"))
        .collect::<Vec<_>>()
        .join(", ")
}

// Display the audit's arithmetic only. An equal number of events does not
// prove that the correct MIDI events survived, or explain an omission.
#[derive(Default)]
struct Attacks {
    source: u64,
    before: u64,
    within: u64,
}

impl Attacks {
    fn parse(text: &str) -> Option<Self> {
        let mut rows = text
            .lines()
            .filter_map(|s| s.strip_prefix("MaterialConservation: "));
        let mut fields = rows.next()?.split("; ");
        if rows.next().is_some() {
            return None;
        }
        let mut field = |key: &str| fields.next()?.strip_prefix(key)?.parse::<u64>().ok();
        let source = field("canonical ")?;
        let lineage = field("lineage ")?;
        let active = field("active ")?;
        let visible = field("visible_master ")?;
        let hidden = field("hidden_master ")?;
        let within = field("inactive_within_lineage ")?;
        let before = field("removed_before_lineage ")?;
        let missing = field("canonical_inactive ")?;
        let grace = field("active_grace ")?;
        (fields.next()? == "lineage_identity true"
            && fields.next()? == "canonical_identity true"
            && active == visible.checked_add(hidden)?.checked_add(grace)?
            && lineage == active.checked_add(within)?
            && source == lineage.checked_add(before)?
            && before.checked_add(within)? == missing)
            .then_some(Self {
                source,
                before,
                within,
            })
    }

    fn add(&mut self, row: &Self) -> Option<()> {
        self.source = self.source.checked_add(row.source)?;
        self.before = self.before.checked_add(row.before)?;
        self.within = self.within.checked_add(row.within)?;
        Some(())
    }

    fn display(&self) -> String {
        format!(
            "{} von {} inaktiv · vor der Zuordnung {} · innerhalb der Zuordnung {}",
            self.before + self.within,
            self.source,
            self.before,
            self.within
        )
    }
}

fn summarize(
    m: &CorpusRunManifest,
    mut load: impl FnMut(&CorpusRunProjectEvidence) -> Option<String>,
) -> Option<String> {
    let mut remaining = m.expected_projects.iter().collect::<BTreeSet<_>>();
    if remaining.is_empty()
        || remaining.len() != m.expected_project_count
        || m.expected_projects.len() != remaining.len()
        || m.projects.len() != remaining.len()
    {
        return None;
    }
    let mut counts = Counts::default();
    let mut all_rules = BTreeMap::<String, u64>::new();
    let mut complete_rules = true;
    let mut details = Vec::new();
    let mut balance = Some(Attacks::default());
    let mut inactive = Vec::new();
    let mut plans = proofs::Plans::default();
    let mut explained = true;
    let mut unbound = Vec::new();
    for row in &m.projects {
        let name = &row.project;
        if !remaining.remove(name)
            || name.is_empty()
            || name.contains(['/', '\\', ':'])
            || name.chars().any(char::is_control)
            || row.result_file != format!("{name}.result.txt")
            || row.result_version != m.version
            || row.evidence_mode != "fresh_generated_after_delete"
            || !row.outputs_complete
            || row.pipeline_exit_code != Some(0)
        {
            return None;
        }
        let text = load(row)?;
        let actual = corpus_run_manifest::project_evidence(
            name,
            Path::new(&row.result_file),
            &text,
            row.pipeline_exit_code,
            row.outputs_complete,
        );
        if &actual != row
            || !text
                .lines()
                .take(10)
                .any(|s| s.strip_prefix("Partitur: ") == Some(name))
        {
            return None;
        }
        if let Some(attacks) = Attacks::parse(&text) {
            balance = balance.and_then(|mut total| {
                total.add(&attacks)?;
                Some(total)
            });
            match proofs::playback_only(&text, &attacks) {
                Some(0) => (),
                Some(n) => inactive.push(format!(
                    "  {name} · {} MIDI-Anschläge · {} zur Notation · {n} nur Wiedergabe · 0 ungeklärte Auslassungen",
                    attacks.source, attacks.source - n
                )),
                None => {
                    explained = false;
                    inactive.push(format!("  {name} · {} · Einzelbelege unvollständig oder widersprüchlich", attacks.display()));
                }
            }
        } else {
            balance = None;
            unbound.push(name.as_str());
        }
        let row_counts =
            Counts::parse(text.lines().take(10).find(|s| s.starts_with("Blocker: "))?)?;
        plans.observe(
            name,
            &text,
            row.result_status == "OK" && row_counts.blockers == 0 && row_counts.warnings == 0,
        );
        counts.add(&row_counts)?;
        let mut suffix = String::new();
        if let Some(rules) = histogram(&text, &row_counts) {
            for (id, value) in &rules {
                let total = all_rules.entry(id.clone()).or_default();
                *total = total.checked_add(*value)?;
            }
            if !rules.is_empty() {
                suffix = format!(" · Regeln {}", rule_text(&rules));
            }
        } else {
            complete_rules = false;
        }
        let status = match row.result_status.as_str() {
            "OK" if row_counts.blockers == 0 && row_counts.warnings == 0 => continue,
            "OK" => "OK (Zähler widersprechen dem Status)",
            "WARNUNG" => "WARNUNG",
            "BLOCKIERT" => "BLOCKIERT",
            _ => "ungeklärter Status",
        };
        details.push(format!(
            "  {name} · {status} · {}{suffix}",
            row_counts.display()
        ));
    }
    let mut lines = Vec::new();
    if !details.is_empty() {
        lines.push(format!(
            "Korpus · alle {} Projekte mit Exit 0 · {} auffällige Projektberichte",
            m.expected_project_count,
            details.len()
        ));
        let mut summary = counts.display();
        if complete_rules && !all_rules.is_empty() {
            summary.push_str(&format!(" · Regeln gesamt {}", rule_text(&all_rules)));
        }
        lines.push(summary);
        lines.extend(details);
    }
    lines.push(plans.summary(m.expected_project_count));
    if !inactive.is_empty() || balance.is_none() {
        lines.push(match balance {
            Some(total) if explained => format!(
                "Quellanschläge · {} · alle inaktiven ausdrücklich nur zur Wiedergabe",
                total.display()
            ),
            Some(total) => format!(
                "Quellanschläge · {} · Quelltreue ungeklärt",
                total.display()
            ),
            None if !unbound.is_empty() => format!(
                "Anschlagbilanz unvollständig · ohne eindeutigen Beleg für {}",
                unbound.join(", ")
            ),
            None => "Anschlagbilanz nicht summierbar".to_owned(),
        });
        lines.extend(inactive);
    }
    (!lines.is_empty()).then(|| lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BALANCE: &str = "MaterialConservation: canonical 9; lineage 8; active 6; visible_master 3; hidden_master 1; inactive_within_lineage 2; removed_before_lineage 1; canonical_inactive 3; active_grace 2; lineage_identity true; canonical_identity true; identity_kind cardinality_only_not_a_late_source_binding.";

    #[test]
    fn zero_warnings_do_not_hide_inactive_attacks_or_count_grace_and_hidden_as_lost() {
        let mut m =
            CorpusRunManifest::started("v", "corpus-v-10-25".into(), 10, vec!["Delta".into()]);
        let text = format!(
            "{}{}\n",
            report(
                "Delta",
                "OK",
                "Blocker: 0 | Warnungen: 0 | Hinweise: 0",
                "none"
            ),
            BALANCE
        );
        m.upsert_project(corpus_run_manifest::project_evidence(
            "Delta",
            Path::new("Delta.result.txt"),
            &text,
            Some(0),
            true,
        ));
        let result = summarize(&m, |_| Some(text.clone())).unwrap();
        assert!(result.contains("3 von 9 inaktiv") && result.contains("Delta"));
        assert!(!result.contains("abgelehnt") && !result.contains("WARNUNG"));
        assert_eq!(m.projects[0].result_status, "OK");
    }

    #[test]
    fn ambiguous_or_contradictory_material_counts_never_prove_source_fidelity() {
        assert!(Attacks::parse(&format!("{BALANCE}\n{BALANCE}")).is_none());
        for (from, to) in [
            ("active 6", "active 5"),
            ("lineage 8", "lineage 6"),
            ("canonical_inactive 3", "canonical_inactive 4"),
            ("identity true", "identity false"),
            ("canonical 9", "canonical 18446744073709551616"),
        ] {
            assert!(Attacks::parse(&BALANCE.replace(from, to)).is_none());
        }
    }

    fn report(name: &str, status: &str, counts: &str, rules: &str) -> String {
        format!(
            "Werkzeug: etuschlopf v\nPartitur: {name}\nErgebnis: {status}\n{counts}\nRuleIdHistogram: {rules}.\n"
        )
    }

    fn sample() -> (CorpusRunManifest, BTreeMap<String, String>) {
        let cases = [
            (
                "Alpha",
                "OK",
                "Blocker: 0 | Warnungen: 0 | Hinweise: 1",
                "HIN 1",
            ),
            (
                "Beta",
                "WARNUNG",
                "Blocker: 0 | Warnungen: 2 | Hinweise: 1",
                "R1 2; HIN 1",
            ),
            (
                "Gamma",
                "BLOCKIERT",
                "Blocker: 1 | Warnungen: 1 | Hinweise: 0",
                "R1 1; R2 1",
            ),
        ];
        let mut m = CorpusRunManifest::started(
            "v",
            "corpus-v-10-25".into(),
            10,
            cases.iter().map(|(name, ..)| name.to_string()).collect(),
        );
        let mut files = BTreeMap::new();
        for (name, status, counts, rules) in cases {
            let text = report(name, status, counts, rules);
            let path = format!("{name}.result.txt");
            m.upsert_project(corpus_run_manifest::project_evidence(
                name,
                Path::new(&path),
                &text,
                Some(0),
                true,
            ));
            files.insert(name.to_string(), text);
        }
        m.completed = true;
        m.completed_unix_seconds = Some(12);
        (m, files)
    }

    #[test]
    fn report_display_keeps_all_severity_totals_separate_and_never_mutates_results() {
        let (m, files) = sample();
        let original = m.clone();
        let text = summarize(&m, |row| files.get(&row.project).cloned()).unwrap();
        assert!(text.contains("Blocker 1 · Warnungen 3 · Hinweise 2"));
        assert!(text.contains("Regeln gesamt HIN 2, R1 3, R2 1"));
        assert!(text.contains("Beta · WARNUNG") && text.contains("Gamma · BLOCKIERT"));
        assert!(!text.contains("Alpha ·"));
        assert_eq!(original, m);
    }

    #[test]
    fn reporting_requires_matching_child_time_version_and_completion() {
        let (mut m, _) = sample();
        assert!(current_run(&m, "v", 10, 12, 25));
        assert!(!current_run(&m, "v", 11, 12, 25));
        assert!(!current_run(&m, "v", 10, 11, 25));
        assert!(!current_run(&m, "v", 10, 12, 26));
        assert!(!current_run(&m, "other", 10, 12, 25));
        m.completed = false;
        assert!(!current_run(&m, "v", 10, 12, 25));
    }

    #[test]
    fn unrelated_missing_or_unbound_results_cannot_supply_a_total() {
        let (mut m, mut files) = sample();
        assert!(summarize(&m, |_| None).is_none());
        let raw = files["Beta"].clone();
        files.insert(
            "Beta".to_owned(),
            raw.replace("Warnungen: 2", "Warnungen: 3"),
        );
        assert!(summarize(&m, |row| files.get(&row.project).cloned()).is_none());
        files.insert("Beta".to_owned(), raw);
        m.projects[0].pipeline_exit_code = Some(1);
        assert!(summarize(&m, |row| files.get(&row.project).cloned()).is_none());
        m.projects[0].pipeline_exit_code = Some(0);
        m.projects[0].result_file = "../Alpha.result.txt".into();
        assert!(summarize(&m, |_| panic!("unexpected path read")).is_none());
        m.projects[0].result_file = "Alpha.result.txt".into();
        m.expected_projects[0] = m.expected_projects[1].clone();
        assert!(summarize(&m, |_| panic!("duplicate set read")).is_none());
    }

    #[test]
    fn rule_frequency_cannot_reclassify_or_erase_warnings() {
        let counts = Counts::parse("Blocker: 0 | Warnungen: 2 | Hinweise: 0").unwrap();
        for value in [
            "R 1",
            "R 1; R 1",
            "R 2; X 1",
            "R 18446744073709551615; X 3",
            "R\t 2",
        ] {
            assert!(histogram(&format!("RuleIdHistogram: {value}."), &counts).is_none());
        }
        let (mut m, mut files) = sample();
        let text = files["Beta"].replace("R1 2; HIN 1", "R1 1");
        m.upsert_project(corpus_run_manifest::project_evidence(
            "Beta",
            Path::new("Beta.result.txt"),
            &text,
            Some(0),
            true,
        ));
        files.insert("Beta".to_owned(), text);
        let output = summarize(&m, |row| files.get(&row.project).cloned()).unwrap();
        assert!(output.contains("Beta · WARNUNG · Blocker 0 · Warnungen 2"));
        assert!(!output.contains("Regeln gesamt"));
    }
}
