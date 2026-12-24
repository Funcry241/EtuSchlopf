// Keep the original one-based report index, including repeated jumps at
// different times and records that have no canonical endpoints.
fn han03_rows(report: &CheckReport) -> impl Iterator<Item = String> + '_ {
    let kind = crate::rule_id::ValidatorIssueKind::PianoFastLargeJump.as_str();
    report.issues.iter().enumerate()
        .filter(move |(_, issue)| issue.issue_type == kind)
        .map(|(index, issue)| {
            // The older trace printed this grouping key. It is not unique:
            // expose it for log comparisons only, never for a lookup or decision.
            let location = format!(
                "HAN03 #{} | {} | Part {} | Takt {} | System {} | Stimme {} | Gruppenschlüssel {}",
                index + 1,
                match issue.severity {
                    Severity::Blocker => "Blocker",
                    Severity::Warning => "Warnung",
                    Severity::Hint => "Hinweis",
                },
                issue.part_id,
                issue.measure,
                issue.staff.as_deref().unwrap_or("?"),
                issue.voice.as_deref().unwrap_or("*"),
                issue_scope_hash(issue),
            );
            let Some(jump) = &issue.han03_jump_identity else {
                return format!("{location} | Endpunkte ungeklärt | {}", issue.details);
            };
            let from = &jump.from;
            let to = &jump.to;
            format!(
                "{location} | {} | {} (MIDI {}, Beginn {}, Dauer {}) → {} (MIDI {}, Beginn {}, Dauer {})",
                jump.line_kind, from.pitch_label, from.midi, from.start, from.duration,
                to.pitch_label, to.midi, to.start, to.duration,
            )
        })
}

// Report rows cannot be removed, relabelled or merged by this reader.
// A diagnostic is emitted for each occurrence, including identical repeats.
fn log_han03_diagnostics(report: &CheckReport) {
    for row in han03_rows(report) {
        console_progress(row);
    }
}

#[cfg(test)]
#[path = "../../tests/unit/han03_release.rs"]
mod han03_release_tests;
