//! Read-only summary of the already bound child reports. Never issue a print permission.
use super::{Attacks, BTreeSet};

fn one<'a>(lines: &[&'a str], prefix: &str) -> Option<&'a str> {
    let mut found = lines.iter().filter_map(|s| s.strip_prefix(prefix));
    let value = found.next()?;
    found.next().is_none().then_some(value)
}

fn number(field: &str, prefix: &str) -> Option<u64> {
    field.strip_prefix(prefix)?.parse().ok()
}

// Count an omission as explained only if the two ledgers agree on identity,
// raw onset, duration and key. Never subtract an unexplained difference.
pub(super) fn playback_only(text: &str, counts: &Attacks) -> Option<u64> {
    let mut inventory = None;
    let mut ids = BTreeSet::new();
    let mut removed = BTreeSet::new();
    let mut inactive = BTreeSet::new();
    for line in text.lines() {
        if let Some(record) = line.strip_prefix("AttackInventory ") {
            if inventory.replace(record).is_some() {
                return None;
            }
        } else if let Some(record) = line.strip_prefix("MaterialSource: ") {
            let mut fields = record.split("; ");
            let id = number(fields.next()?, "source_ordinal ")?;
            if id >= counts.source || !ids.insert(id) {
                return None;
            }
            let at = number(fields.next()?, "raw_source_onset ")?;
            let len = number(fields.next()?, "raw_source_duration ")?;
            let key = number(fields.next()?, "raw_source_midi ")?;
            match (fields.next()?, fields.next()?) {
                ("state active", "removal_reason None") => (),
                (
                    "state removed_before_lineage",
                    "removal_reason Some(\"declared_playback_only\")",
                ) => {
                    removed.insert((id, at, len, key));
                }
                _ => return None,
            }
        } else if let Some(record) = line.strip_prefix("AttackInactive ") {
            let mut fields = record.split_whitespace();
            let id = number(fields.next()?, "source=")?;
            if fields.next()? != "stage=selection"
                || fields.next()? != "cause=declared_playback_only"
            {
                return None;
            }
            let at = number(fields.next()?, "raw_at=")?;
            let len = number(fields.next()?, "raw_duration=")?;
            let key = number(fields.next()?, "key=")?;
            if fields.next().is_some() || !inactive.insert((id, at, len, key)) {
                return None;
            }
        }
    }
    let mut fields = inventory?.split_whitespace();
    (counts.within == 0
        && ids.len() as u64 == counts.source
        && removed == inactive
        && removed.len() as u64 == counts.before
        && number(fields.next()?, "sources=")? == counts.source
        && number(fields.next()?, "active=")? == counts.source.checked_sub(counts.before)?
        && number(fields.next()?, "inactive=")? == counts.before
        && number(fields.next()?, "selection=")? == counts.before
        && fields.next()? == "entry_rest=0"
        && fields.next()? == "disabled=0"
        && fields.next()? == "unexplained=0"
        && number(fields.next()?, "raw_divisions=")? > 0
        && fields.next()? == "release_authority=none"
        && fields.next().is_none())
    .then_some(counts.before)
}

fn digest(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

#[derive(Default)]
pub(super) struct Plans {
    prepared: usize,
    printed: usize,
    open: usize,
    direct: usize,
    matched: usize,
    uncertain: Vec<String>,
}

impl Plans {
    pub(super) fn observe(&mut self, name: &str, text: &str, ok: bool) {
        let mut rows = 0;
        let mut complete = true;
        let mut lines = Vec::new();
        for l in text.lines() {
            if let Some(row) = l.strip_prefix("SourceCensusRow\t") {
                rows += 1;
                complete &= row.split('\t').nth(1) == Some("Belegt");
            } else if l.starts_with("U0Artifact\t")
                || l.starts_with("Source")
                || l.starts_with("DirectSceneCommit:")
                || l.starts_with("RustPdfPrint:")
            {
                lines.push(l);
            }
        }
        let census = one(&lines, "SourceCensusEnd\t").is_some_and(|s| {
            let mut f = s.split('\t');
            f.next().is_some_and(digest)
                && f.next() == Some("vorbereitet")
                && f.next().and_then(|n| n.parse::<usize>().ok()) == Some(rows)
                && f.next() == Some("equal")
                && f.next() == Some("authority=none")
                && f.next().is_none()
        });
        let printed = one(&lines, "SourcePlanPrint: ").and_then(|s| {
            let (body, end) = s.split_once(" pdf_sha256=")?;
            let hash = end.strip_suffix(" launches=0 after_owner_writes=0 renderer=rust")?;
            let (dims, details) = body.split_once(" groups=")?;
            let (_, render) = details.split_once(" render_sha256=")?;
            let master = one(&lines, "U0Artifact\tmaster\t")?;
            let xml = one(&lines, "U0Artifact\trender\t")?;
            let expected = if xml == "not_applicable" { master } else { xml };
            let check = one(&lines, "RustPdfPrint: ")?.strip_prefix("status=verified ")?;
            Some(
                digest(hash)
                    && digest(master)
                    && digest(render)
                    && render == expected
                    && check == format!("{dims} sha256={hash}"),
            )
        }) == Some(true);
        let master = one(&lines, "SourceTimeProof: target=master ")
            .is_some_and(|v| v.starts_with("verified "));
        let companion = one(&lines, "SourcePlanCompanion: ");
        let direct = companion == Some("separate=false route=direct authority=none");
        let (seal, other) = if direct {
            ("DirectSceneCommit: ", "SourcePlanThree: ")
        } else {
            ("SourcePlanThree: ", "DirectSceneCommit: ")
        };
        let sealed = one(&lines, seal).is_some_and(|v| {
            v.strip_prefix("sealed scene_sha256=")
                .and_then(|s| s.strip_suffix(" transport=native authority=scene"))
                .is_some_and(digest)
        }) && !lines.iter().any(|l| l.starts_with(other));
        let clock = one(&lines, "SourceTimeProof: target=print ");
        let route = if direct {
            one(&lines, "U0Artifact\trender\t") == Some("not_applicable")
                && clock
                    == Some("unresolved no separate print source selected print_permission=none")
                && one(&lines, "SourcePlanInput: stage=print ")
                    == Some("separate_source=absent authority=none")
                && one(&lines, "SourcePlanRoute: ")
                    .is_some_and(|l| l.ends_with(" comparison=equal authority=none"))
                && one(&lines, "SourcePlanCommit: ").is_some_and(|l| {
                    l.contains(" same_source=true ")
                        && l.ends_with(" comparison=equal authority=none")
                })
        } else {
            one(&lines, "U0Artifact\trender\t").is_some_and(digest)
                && clock.is_some_and(|v| v.starts_with("verified "))
        };
        let prepared = ok && census && complete && master && route && sealed;
        self.prepared += usize::from(prepared);
        self.printed += usize::from(ok && printed);
        match companion {
            Some(v) if v.starts_with("blocked ") && v.ends_with(" authority=none") => {
                self.open += 1
            }
            _ if direct && prepared => self.direct += 1,
            Some(v) if prepared && v.starts_with("heads=") && v.ends_with(" authority=none") => {
                self.matched += 1
            }
            _ => {
                self.uncertain.push(name.to_owned());
                return;
            }
        }
        if !prepared || !printed {
            self.uncertain.push(name.to_owned());
        }
    }

    pub(super) fn summary(&self, total: usize) -> String {
        let mut out = format!(
            "Satzvorprüfung belegt {}/{total} · Eigener Druck bestätigt {}/{total}\nStrenger Zusatzvergleich · {} offen · {} direkt aus dem Master · {} übereinstimmend",
            self.prepared, self.printed, self.open, self.direct, self.matched
        );
        if !self.uncertain.is_empty() {
            out.push_str(&format!(
                "\nPrüfstatus unvollständig oder widersprüchlich · {}",
                self.uncertain.join(", ")
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_unique_matching_removal_explains_a_playback_event() {
        let text = concat!(
            "MaterialSource: source_ordinal 0; raw_source_onset 0; raw_source_duration 3; raw_source_midi 60; state active; removal_reason None; restified_at_entry Some(false); printed_source_binding not_claimed.\n",
            "MaterialSource: source_ordinal 1; raw_source_onset 4; raw_source_duration 2; raw_source_midi 64; state removed_before_lineage; removal_reason Some(\"declared_playback_only\"); restified_at_entry None; printed_source_binding not_claimed.\n",
            "AttackInactive source=1 stage=selection cause=declared_playback_only raw_at=4 raw_duration=2 key=64\n",
            "AttackInventory sources=2 active=1 inactive=1 selection=1 entry_rest=0 disabled=0 unexplained=0 raw_divisions=96 release_authority=none\n"
        );
        let counts = Attacks {
            source: 2,
            before: 1,
            within: 0,
        };
        assert_eq!(playback_only(text, &counts), Some(1));
        for (old, new) in [
            ("source=1 ", "source=0 "),
            ("key=64", "key=61"),
            ("raw_at=4", "raw_at=5"),
            ("raw_duration=2", "raw_duration=3"),
            ("unexplained=0", "unexplained=1"),
            ("stage=selection", "stage=other"),
            ("sources=2", "sources=3"),
            ("source_ordinal 0", "source_ordinal 1"),
            ("cause=declared_playback_only", "cause=other"),
            ("AttackInactive", "missing"),
            ("AttackInventory", "missing"),
        ] {
            assert_eq!(
                playback_only(&text.replace(old, new), &counts),
                None,
                "{old}"
            );
        }
        for row in text.lines() {
            assert_eq!(playback_only(&format!("{text}{row}"), &counts), None);
        }
        assert_eq!(
            playback_only(
                text,
                &Attacks {
                    source: 2,
                    before: 0,
                    within: 1
                }
            ),
            None
        );
    }

    fn sample() -> String {
        let hash = "a".repeat(64);
        format!("SourceCensusRow\tE\tBelegt\t1\t1\tVorschub\tPausenprojektion\tProbe\nSourceCensusEnd\t{hash}\tvorbereitet\t1\tequal\tauthority=none
SourceTimeProof: target=master verified TimeProof
SourceTimeProof: target=print verified TimeProof
SourcePlanThree: sealed scene_sha256={hash} transport=native authority=scene
SourcePlanCompanion: blocked Quellplan Unresolved(Fehlender Beleg) authority=none
U0Artifact\tmaster\t{hash}
U0Artifact\trender\t{hash}
SourcePlanPrint: pages=1 paths=8 coordinates=12 groups=2 scene_sha256={hash} render_sha256={hash} pdf_sha256={hash} launches=0 after_owner_writes=0 renderer=rust
RustPdfPrint: status=verified pages=1 paths=8 coordinates=12 sha256={hash}\n")
    }
    fn observe(text: &str) -> Plans {
        let mut p = Plans::default();
        p.observe("Probe", text, true);
        p
    }
    #[test]
    fn a_sealed_plan_can_have_an_unresolved_independent_comparison() {
        let text = sample();
        let p = observe(&text);
        assert_eq!((p.prepared, p.printed, p.open, p.matched), (1, 1, 1, 0));
        assert!(p.uncertain.is_empty());
        for (a, b) in [
            ("equal", "different"),
            ("vorbereitet", "gesperrt"),
            ("Belegt", "Sperre"),
            ("SourceCensusRow", "removed"),
            ("sealed", "blocked"),
            ("target=print verified", "target=print unresolved"),
            ("target=master verified", "target=master unresolved"),
        ] {
            let p = observe(&text.replace(a, b));
            assert_eq!((p.prepared, p.open, p.matched), (0, 1, 0), "{a}");
            assert_eq!(p.uncertain.len(), 1);
        }
        for (a, b) in [
            ("launches=0", "launches=1"),
            ("pdf_sha256=a", "pdf_sha256=b"),
            ("render_sha256=a", "render_sha256=b"),
            ("renderer=rust", "renderer=other"),
            ("status=verified", "status=unknown"),
        ] {
            assert_eq!(observe(&text.replace(a, b)).printed, 0, "{a}");
        }
        for v in ["unbekannt", "separate=false route=direct"] {
            let p = observe(&text.replace("blocked Quellplan Unresolved(Fehlender Beleg)", v));
            assert_eq!((p.direct, p.matched, p.uncertain.len()), (0, 0, 1));
        }
    }

    #[test]
    fn direct_requires_an_independent_master_route_and_no_second_source() {
        let mut text = sample()
            .replace("SourcePlanThree:", "DirectSceneCommit:")
            .replace(
                "blocked Quellplan Unresolved(Fehlender Beleg)",
                "separate=false route=direct",
            )
            .replace(
                "target=print verified TimeProof",
                "target=print unresolved no separate print source selected print_permission=none",
            )
            .replace(
                &format!("render\t{}", "a".repeat(64)),
                "render\tnot_applicable",
            );
        text.push_str("SourcePlanInput: stage=print separate_source=absent authority=none\nSourcePlanRoute: source_sha256=x comparison=equal authority=none\nSourcePlanCommit: source_sha256=x same_source=true comparison=equal authority=none\n");
        let p = observe(&text);
        assert_eq!((p.direct, p.open, p.matched, p.printed), (1, 0, 0, 1));
        for (a, b) in [
            ("same_source=true", "same_source=false"),
            ("comparison=equal", "comparison=different"),
            ("separate_source=absent", "separate_source=present"),
            ("DirectSceneCommit", "SourcePlanThree"),
        ] {
            assert_eq!(observe(&text.replace(a, b)).direct, 0, "{a}");
        }
    }
}
