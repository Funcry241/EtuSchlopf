// Local diagnostics only. A matching normalized hash never approves a score.
use super::*;

fn mask(area: &mut [u8], prefix: &[u8], suffix: &[u8], size: usize) -> Option<()> {
    let mut hits = area
        .windows(prefix.len())
        .enumerate()
        .filter(|(_, w)| *w == prefix);
    let at = hits.next()?.0 + prefix.len();
    if hits.next().is_some() || !area.get(at + size..)?.starts_with(suffix) {
        return None;
    }
    let data = area.get_mut(at..at + size)?;
    if !data
        .iter()
        .all(|v| v.is_ascii_hexdigit() || b"-:+T'Z".contains(v))
    {
        return None;
    }
    data.fill(b'0');
    Some(())
}

// Qt/MuseScore profile only. Never skip a drawing stream or a whole XML packet.
fn pdf_key(bytes: &[u8]) -> Option<String> {
    if !bytes.starts_with(b"%PDF-") || !bytes.ends_with(b"%%EOF\n") {
        return None;
    }
    let mut data = bytes.to_vec();
    let mut rows = data.split_mut(|v| *v == b'\n');
    let mut area = 0;
    let mut seen = 0;
    for line in rows.by_ref().take(96) {
        match &*line{
            b"1 0 obj" if area==0=>area=1,
            b"/Type /Metadata /Subtype /XML" if area==1=>area=2,
            b"endstream" if area==2=>break,
            _ if area==1 && line.starts_with(b"/CreationDate (D:")=>{
                mask(line,b"/CreationDate (D:",b")",21)?;seen+=1;
            }
            _ if area==1 && line.starts_with(b"/ModDate (D:")=>{
                mask(line,b"/ModDate (D:",b")",21)?;seen+=1;
            }
            _ if area==2 && line.starts_with(br#"        <rdf:Description rdf:about="" xmp:CreatorTool="MuseScore Studio Version:"#)=>{
                for tag in [b"xmp:CreateDate=\"".as_slice(),b"xmp:ModifyDate=\"",b"xmp:MetadataDate=\""]{
                    mask(line,tag,b"\"",25)?;
                }
                seen+=1;
            }
            _ if area==2 && line.starts_with(br#"        <rdf:Description rdf:about="" xmpMM:DocumentID="uuid:"#)=>{
                mask(line,b"xmpMM:DocumentID=\"uuid:",b"\"",36)?;seen+=1;
            }
            _=>()
        }
    }
    if seen != 4 || area != 2 {
        return None;
    }
    let tail = data
        .rsplit_mut(|v| *v == b'\n')
        .take(14)
        .find(|line| line.starts_with(b"/ID [ <"))?;
    mask(tail, b"/ID [ <", b"> <", 72)?;
    mask(tail, b"> <", b"> ]", 72)?;
    Some(sha256::hex(&data))
}

pub(super) fn fingerprint(name: &str, data: &[u8]) -> String {
    let raw = sha256::hex(data);
    if name.ends_with(".pdf")
        && let Some(key) = pdf_key(data)
    {
        return format!("{raw}:{key}");
    }
    raw
}

pub(super) fn files(
    old: &Memory,
    now: &Memory,
    out: &mut Map<String, String>,
    aux: &mut Map<String, String>,
) {
    let (mut metadata, mut check, mut xml) = (Vec::new(), Vec::new(), Vec::new());
    for (name, digest) in &now.files {
        let prior = old.files.get(name);
        if prior == Some(digest) {
            continue;
        }
        if !name.ends_with(".pdf") {
            xml.push(q(name));
        } else if let Some((_, key)) = digest.split_once(':')
            && prior
                .and_then(|s| s.split_once(':'))
                .is_some_and(|(_, v)| v == key)
        {
            metadata.push(q(name));
        } else {
            check.push(q(name));
        }
    }
    out.insert("pdf_meta".into(), metadata.len().to_string());
    aux.insert(
        "pdf_metadata_only".into(),
        format!("[{}]", metadata.join(",")),
    );
    out.insert("pdf_check".into(), check.len().to_string());
    aux.insert("pdf_check".into(), format!("[{}]", check.join(",")));
    if !xml.is_empty() {
        out.insert("xml_changed".into(), format!("[{}]", xml.join(",")));
    }
}

pub(super) fn row_id(line: &str) -> String {
    let fields = line.splitn(9, '\t').take(8).collect::<Vec<_>>().join("\t");
    format!(
        "{}:{}",
        &sha256::hex(fields.as_bytes())[..32],
        &sha256::hex(line.as_bytes())[..32]
    )
}

pub(super) fn positions(old: &[String], now: &[String]) -> [usize; 4] {
    let keys = |a: &[String]| {
        a.iter()
            .map(|s| s.split_once(':').map_or(s.as_str(), |p| p.0).to_owned())
            .collect::<Vec<_>>()
    };
    let [new, gone, shared] = counts(&keys(old), &keys(now));
    let same = counts(old, now)[2];
    [new, gone, shared, shared - same]
}

pub(super) fn groups(values: Map<String, Vec<String>>) -> String {
    object(
        &values
            .into_iter()
            .map(|(k, v)| (k, format!("[{}]", v.join(","))))
            .collect(),
    )
}

pub(super) fn tests(s: &str) -> Option<String> {
    let (exit, body) = s.split_once(" | ")?;
    let mut words = body.split_whitespace();
    if words.next()? != "ok." || exit != "0" {
        return None;
    }
    let mut result = Vec::new();
    for tag in ["passed;", "failed;", "ignored;"] {
        result.push(words.next()?.parse::<usize>().ok()?);
        if words.next()? != tag {
            return None;
        }
    }
    Some(format!("{result:?}"))
}

pub(super) fn reason(report: &str) -> Option<String> {
    let (index, line) = report
        .lines()
        .enumerate()
        .find(|(_, l)| l.starts_with("SourcePlanEarly:") && l.contains(" blocked "))?;
    let text = line.split_once(" blocked ")?.1.split(" route=").next()?;
    Some(format!(
        "[{},{}]",
        index + 1,
        q(&text.chars().take(400).collect::<String>())
    ))
}

pub(super) fn test_log(log: &str) -> String {
    let mut totals = [0usize; 3];
    let mut suites = 0;
    let mut failures = Vec::new();
    for (i, line) in log.lines().enumerate() {
        if line.starts_with("test ") && line.ends_with(" ... FAILED") && failures.len() < 5 {
            failures.push(format!("[{},{}]", i + 1, q(line)));
        }
        if let Some(result) = line.strip_prefix("test result: ") {
            let mut fields = result.split_whitespace();
            if !matches!(fields.next(), Some("ok." | "FAILED.")) {
                return "null".into();
            }
            for (tag, n) in ["passed;", "failed;", "ignored;"]
                .into_iter()
                .zip(&mut totals)
            {
                let Some(next) = fields
                    .next()
                    .and_then(|s| s.parse::<usize>().ok())
                    .and_then(|v| n.checked_add(v))
                else {
                    return "null".into();
                };
                if fields.next() != Some(tag) {
                    return "null".into();
                }
                *n = next;
            }
            suites += 1;
        }
    }
    if suites == 0 {
        return "null".into();
    }
    format!(
        r#"{{"suites":{suites},"passed_failed_ignored":{totals:?},"first_failures":[{}]}}"#,
        failures.join(",")
    )
}

#[cfg(test)]
mod checks {
    use super::*;
    fn row(id: &str, text: &str) -> String {
        row_id(&format!(
            "Satzbefund\tProbe\tO-M\tSperre\t-\t{id}\tForm\tQuelle\t{text}"
        ))
    }
    #[test]
    fn diagnostic_edit_has_one_shared_location() {
        assert_eq!(
            positions(&[row("a", "old")], &[row("a", "expanded")]),
            [0, 0, 1, 1]
        );
        assert_eq!(
            positions(&[row("a", "old")], &[row("b", "old")]),
            [1, 1, 0, 0]
        );
    }
    #[test]
    fn duplicates_preserve_exact_matches_first() {
        let a = row("x", "short");
        let mut b = [a.clone(), row("x", "long")];
        b.sort();
        assert_eq!(positions(&[a.clone(), a], &b), [0, 0, 2, 1]);
        assert_eq!(positions(&b, &[]), [0, 2, 0, 0]);
    }
    #[test]
    fn incomplete_or_failed_test_receipts_never_turn_green() {
        assert!(tests("1 | FAILED. 2 passed; 1 failed; 0 ignored;").is_none());
        assert!(tests("0 | ok. 2 passed;").is_none());
        assert_eq!(
            tests("0 | ok. 2 passed; 0 failed; 1 ignored;").as_deref(),
            Some("[2, 0, 1]")
        );
        assert_eq!(test_log("test result: ok. truncated"), "null");
        let log =
            test_log("test abc ... FAILED\ntest result: FAILED. 2 passed; 1 failed; 0 ignored;");
        assert!(log.contains("[2, 1, 0]") && log.contains("abc"));
    }
    #[test]
    fn unknown_pdfs_and_altered_scores_remain_visible() {
        let mut old = Memory::default();
        let mut now = Memory::default();
        for name in ["a.pdf", "a.musicxml"] {
            old.files.insert(name.into(), fingerprint(name, b"unknown"));
            now.files.insert(name.into(), fingerprint(name, b"changed"));
        }
        let mut out = Map::new();
        files(&old, &now, &mut out, &mut Map::new());
        assert_eq!(out["pdf_meta"], "0");
        assert_eq!(out["pdf_check"], "1");
        assert!(out["xml_changed"].contains("a.musicxml"));
    }
    #[test]
    fn only_dated_fields_are_masked() {
        let mut line = b"/CreationDate (D:20260101010101+01'00')/Title (unchanged)".to_vec();
        mask(&mut line, b"/CreationDate (D:", b")", 21).unwrap();
        assert!(line.ends_with(b"/Title (unchanged)"));
        assert!(mask(&mut line, b"/Title (", b")", 9).is_none());
    }
    #[test]
    fn structural_pdf_bytes_are_never_metadata() {
        let pdf = |date: &str, ink: &str| {
            format!(
                "%PDF-1.4\n1 0 obj\n/CreationDate (D:{date})\n/ModDate (D:{date})\n/Type /Metadata /Subtype /XML\n        <rdf:Description rdf:about=\"\" xmp:CreatorTool=\"MuseScore Studio Version: test\" xmp:CreateDate=\"{0}\" xmp:ModifyDate=\"{0}\" xmp:MetadataDate=\"{0}\"/>\n        <rdf:Description rdf:about=\"\" xmpMM:DocumentID=\"uuid:{1}\"/>\nendstream\n{ink}\n/ID [ <{2}> <{2}> ]\n%%EOF\n",
                "0".repeat(25),
                "1".repeat(36),
                "2".repeat(72)
            )
        };
        let a = pdf("20260101010101+01'00'", "one");
        let b = pdf("20260102010101+01'00'", "one");
        let c = pdf("20260102010101+01'00'", "two");
        assert!(pdf_key(a.as_bytes()).is_some());
        assert_eq!(pdf_key(a.as_bytes()), pdf_key(b.as_bytes()));
        assert_ne!(pdf_key(a.as_bytes()), pdf_key(c.as_bytes()));
    }
    #[test]
    fn early_reason_is_bound_to_the_actual_line() {
        assert_eq!(
            reason("x\nSourcePlanEarly: test blocked conflict route=a").as_deref(),
            Some("[2,\"conflict\"]")
        );
        assert!(reason("SourcePlanEarly: sealed").is_none());
    }
}
