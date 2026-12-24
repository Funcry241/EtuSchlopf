//! Read-only publication evidence. The expected set comes from the current corpus manifest.
use std::{collections::BTreeMap, fmt::Write};

#[derive(Default)]
pub struct Probes(BTreeMap<String, String>);

fn status(row: &str) -> &'static str {
    if row == "missing" || row == "duplicate" {
        return if row == "missing" {
            "missing"
        } else {
            "duplicate"
        };
    }
    let mut fields = row.split_ascii_whitespace();
    if fields.next() != Some("status=verified")
        || !["pages=", "paths=", "coordinates="].iter().all(|key| {
            fields
                .next()
                .and_then(|f| f.strip_prefix(key))
                .and_then(|n| n.parse::<usize>().ok())
                .is_some_and(|n| n > 0)
        })
        || !fields
            .next()
            .and_then(|f| f.strip_prefix("sha256="))
            .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        || fields.next().is_some()
    {
        return "failed";
    }
    "verified"
}

impl Probes {
    pub fn observe(&mut self, project: &str, text: &str) {
        let mut rows = text
            .lines()
            .filter_map(|s| s.strip_prefix("RustPdfPrint: "));
        let row = match (rows.next(), rows.next()) {
            (None, _) => "missing",
            (_, Some(_)) => "duplicate",
            (Some(line), None) => line,
        };
        self.0
            .entry(project.to_owned())
            .and_modify(|r| *r = "duplicate".into())
            .or_insert_with(|| row.chars().take(240).collect());
    }

    pub fn append(&self, out: &mut String, expected: &[String]) {
        let mut counts = BTreeMap::new();
        for project in expected {
            let row = self.0.get(project).map_or("missing", String::as_str);
            let state = status(row);
            *counts.entry(state).or_insert(0usize) += 1;
            let _ = writeln!(out, "RustPdfProject: {project:?}\t{state}\t{row}");
        }
        let _ = write!(out, "RustPdfSummary: expected={}", expected.len());
        for key in ["verified", "failed", "missing", "duplicate"] {
            let _ = write!(
                out,
                " {key}={}",
                counts.get(key).copied().unwrap_or_default()
            );
        }
        out.push('\n');
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_single_complete_record_counts() {
        let mut p = Probes::default();
        let row = format!(
            "RustPdfPrint: status=verified pages=2 paths=8 coordinates=12 sha256={}",
            "a".repeat(64)
        );
        p.observe("A", &row);
        p.observe("B", &format!("{row}\n{row}"));
        p.observe("C", "RustPdfPrint: status=verified pages=0");
        p.observe("D", &row);
        p.observe("D", &row);
        p.observe("old", &row);
        let mut s = String::new();
        p.append(&mut s, &["A", "B", "C", "D", "E"].map(String::from));
        assert!(s.contains("expected=5 verified=1 failed=1 missing=1 duplicate=2"));
        assert!(!s.contains("old"));
    }
}
