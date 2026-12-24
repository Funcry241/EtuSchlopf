use super::*;

fn bar(lower: &[u8; 8], held: bool) -> String {
    let upper = if held {
        "<pitch><step>C</step><octave>6</octave></pitch>"
    } else {
        "<rest/>"
    };
    let mut notes = String::new();
    for &midi in lower {
        let step = match midi % 12 {
            0 => "C",
            2 => "D",
            _ => panic!("unexpected synthetic pitch"),
        };
        let octave = midi / 12 - 1;
        notes.push_str(&format!(
            "<note><pitch><step>{step}</step><octave>{octave}</octave></pitch>\
             <duration>48</duration><voice>2</voice><type>eighth</type><staff>2</staff></note>"
        ));
    }
    format!(
        "<attributes><divisions>96</divisions><time><beats>4</beats><beat-type>4</beat-type></time>\
         <staves>2</staves></attributes><note>{upper}<duration>384</duration><voice>1</voice>\
         <type>whole</type><staff>1</staff></note><backup><duration>384</duration></backup>{notes}"
    )
}

fn checked(lead: usize, last: &str) -> CheckReport {
    let mut body = String::new();
    let single = bar(&[36, 36, 60, 60, 60, 60, 60, 60], true);
    for (index, content) in std::iter::repeat_n(single.as_str(), lead)
        .chain(std::iter::once(last))
        .enumerate()
    {
        body.push_str(&format!(r#"<measure number="b{index}">{content}</measure>"#));
    }
    let xml = format!(
        r#"<score-partwise version="4.0"><part-list><score-part id="P1"><part-name>Test</part-name></score-part></part-list><part id="P1">{body}</part></score-partwise>"#
    );
    let score = parse_musicxml(&xml).unwrap();
    let report = run_checks(&score, &CheckOptions { strict: true });
    assert_eq!(report.summary.blockers, 0);
    report
}

fn verify(mut report: CheckReport) -> Vec<String> {
    let before = format!("{report:?}");
    refresh_report_summary(&mut report);
    log_han03_diagnostics(&report);
    assert_eq!(format!("{report:?}"), before);
    han03_rows(&report).collect()
}

#[test]
fn held_upper_note_and_silence_both_preserve_the_jump() {
    for held in [true, false] {
        let report = checked(0, &bar(&[36, 36, 60, 60, 60, 60, 60, 60], held));
        assert_eq!(report.summary.status, ReportStatus::Warn);
        assert_eq!(report.summary.warnings, 1);
        let rows = verify(report);
        assert_eq!(rows.len(), 1);
        assert!(rows[0].contains("System 2 | Stimme 2"));
        assert!(rows[0].contains("MIDI 36, Beginn 48, Dauer 48"));
        assert!(rows[0].contains("MIDI 60, Beginn 96, Dauer 48"));
    }
}

#[test]
fn repeated_intervals_keep_their_own_endpoints_in_report_order() {
    let report = checked(0, &bar(&[36, 60, 48, 36, 60, 60, 60, 60], true));
    assert_eq!(report.summary.warnings, 2);
    assert_eq!(report.issues[0].details, report.issues[1].details);
    let common = format!("Gruppenschlüssel {}", issue_scope_hash(&report.issues[0]));
    let rows = verify(report);
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row.contains(&common)));
    assert!(rows[0].contains("Beginn 0,") && rows[0].contains("Beginn 48,"));
    assert!(rows[1].contains("Beginn 144,") && rows[1].contains("Beginn 192,"));
}

#[test]
fn late_occurrences_survive_the_former_sample_boundary() {
    for lead in [22, 23, 24] {
        let report = checked(lead, &bar(&[36, 36, 60, 48, 36, 36, 36, 60], true));
        assert_eq!(report.summary.warnings, lead + 2);
        let rows = verify(report);
        assert_eq!(rows.len(), lead + 2);
        assert!(rows[lead].contains("Beginn 48,"));
        assert!(rows[lead + 1].contains("Beginn 288,"));
        assert!(rows[lead + 1].contains("Beginn 336,"));
    }
}

#[test]
fn unresolved_duplicate_and_unrelated_issues_are_preserved() {
    let mut report = checked(0, &bar(&[36, 36, 60, 60, 60, 60, 60, 60], true));
    let jump = report.issues[0].clone();
    let mut other = jump.clone();
    other.han03_jump_identity = None;
    other.issue_type = "OTHER".to_owned();
    other.rule_id = "OTHER".to_owned();
    other.severity = Severity::Blocker;
    report.issues.insert(0, other.clone());
    other.severity = Severity::Hint;
    report.issues.push(other);
    let mut unresolved = jump.clone();
    unresolved.han03_jump_identity = None;
    report.issues.extend([unresolved, jump]);
    refresh_report_summary(&mut report);
    assert_eq!(report.summary.status, ReportStatus::Blocked);
    assert_eq!(report.summary.warnings, 3);
    let rows = verify(report);
    assert_eq!(rows.len(), 3);
    assert!(rows[0].starts_with("HAN03 #2 "));
    assert!(rows[1].starts_with("HAN03 #4 ") && rows[1].contains("Endpunkte ungeklärt"));
    assert!(rows[2].starts_with("HAN03 #5 "));
    assert_eq!(rows[0].split_once('|').unwrap().1, rows[2].split_once('|').unwrap().1);
}

#[test]
fn an_empty_jump_list_leaves_an_ok_report_alone() {
    let report = checked(0, &bar(&[48; 8], false));
    assert_eq!(report.summary.status, ReportStatus::Ok);
    assert!(verify(report).is_empty());
}
