//! Closed admission for the IR15/IR18 retirement and IR14 read-only custody.
use super::{REST_WRITER_STAGE, read, writer_image};
use std::path::Path;

const C_STAGE_SHA256: &str = "5ded9f5b5d792016829d1349abcb34255f4645fb8ba60d7b400939153ad80c31";
const C2_STAGE_SHA256: &str = "807ca8a1876442fb6dde11c1c837a15e394655601bd864f5cc96936173e1980f";
const C_CONTRACT: (&str, &str) = (
    "docs/authority_retirement_contract_initial_render_ir15_ir18.md",
    "728362e1554178498a0ae05bce06fa995f1a420d3ba607a0476335bf3914557a",
);
const C2_WRITER: (&str, &str) = (
    "src/structural_write_authority/strict_staff_visible_lane_rest_rewrite_tail_receipt_ownership.rs",
    "4941daf5b25e35f92ea05d7af82c17b01beaa77d0eb09bf4cc34862f0ba9fe6a",
);
const C2_CONTRACT: (&str, &str) = (
    "docs/selector_derivation_contract_ir14_bound_rest_protection.md",
    "08da2c72688ec76bb6a9306aa5360facec48bc2713cb81b0d43f88ba9664b5b0",
);
pub(super) const B_IR14_WRITER: &str = "c64ffbaf4d83066df15856fb2b3139cb239bc86f79ed520df97a058c0feb6a50";
const B_C2_WRITER: &str = "dfce57a0ca4dbc326ac013a002df68ac39c28fb9c42bf4bba0cb20876bc14229";
const B_C2_CONTRACT: &str = "92926f15a7b353e2d5969fe6e99e735f3b51e7ba58fabefd1b5f100c43335617";
#[cfg(test)]
pub(super) const IR14_COMPANION_PATHS: [&str; 2] = [C2_WRITER.0, C2_CONTRACT.0];

const REMOVED_ADOPTION_CONTROLS: &[&str] = &[
    "let strict_staff_local_release_completeness_trial = if final_render_source_available {",
    "if let Some(candidate) = candidate.as_deref() {",
    ").with_context(|| \"IR15 StrictStaff adoption\")?;",
    "let external_feedback_safe_notation_write_audit = if final_render_source_available {",
    "if let Some(candidate) = candidate.as_deref() {",
    ").with_context(|| \"IR18 external feedback adoption\")?;",
];

const K1_IDENTITY: &[u8] = b"kind=EtuSchlopfTake\nversion=0.10.1839\nrevision=r2040\nname=SscK2GovernanceRevisionKodex\nparent_revision=r2039\nchange_class=KodexOnly\n";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stage {
    RetiredWriters,
    ProtectedIr14,
    BoundaryRetention,
    BoundaryRetentionProtectedIr14,
}

pub(super) fn classify(digest: Option<&str>) -> Option<Stage> {
    match digest {
        Some(C_STAGE_SHA256) => Some(Stage::RetiredWriters),
        Some(C2_STAGE_SHA256) => Some(Stage::ProtectedIr14),
        digest if super::edge_rest_custody::admits_ir14_successor(digest) => {
            Some(Stage::BoundaryRetentionProtectedIr14)
        }
        digest if super::edge_rest_custody::admits_stage(digest) => Some(Stage::BoundaryRetention),
        _ => None,
    }
}

pub(super) fn ir14_companions_match(
    stage_digest: Option<&str>,
    mut observed: impl FnMut(&str) -> Result<Option<String>, String>,
) -> Result<bool, String> {
    let stage = classify(stage_digest);
    for ((path, c2), (b, b_c2)) in [
        (C2_WRITER, (Some(B_IR14_WRITER), B_C2_WRITER)),
        (C2_CONTRACT, (None, B_C2_CONTRACT)),
    ] {
        let actual = observed(path)?;
        let matching = match stage {
            Some(Stage::ProtectedIr14) => actual.as_deref() == Some(c2),
            Some(Stage::BoundaryRetention) => actual.as_deref() == b,
            Some(Stage::BoundaryRetentionProtectedIr14) => actual.as_deref() == Some(b_c2),
            _ => !matches!(actual.as_deref(), Some(digest) if digest == c2 || digest == b_c2),
        };
        if !matching {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(super) fn validate_companion(root: &Path, stage_digest: Option<&str>) -> Result<(), String> {
    if !ir14_companions_match(stage_digest, |path| writer_image(root, path))? {
        return Err("Checkpoint58 IR14 requires the complete exact custody tuple".into());
    }
    Ok(())
}

pub(super) fn removed_adoption_controls(
    parent: &Path,
    child: &Path,
    source_path: &str,
    contract_path: &str,
) -> Result<&'static [&'static str], String> {
    if source_path != REST_WRITER_STAGE.0
        || contract_path != C_CONTRACT.0
        || writer_image(parent, source_path)?.as_deref() != Some(REST_WRITER_STAGE.1)
        || writer_image(child, source_path)?.as_deref() != Some(C_STAGE_SHA256)
        || writer_image(child, contract_path)?.as_deref() != Some(C_CONTRACT.1)
    {
        return Ok(&[]);
    }
    validate_transition(parent, child, "MusicMutation")?;
    Ok(REMOVED_ADOPTION_CONTROLS)
}

fn revision(value: &str) -> Option<u64> {
    let digits = value.strip_prefix('r')?;
    let number: u64 = digits.parse().ok()?;
    (number.to_string() == digits).then_some(number)
}

fn linked_identity(parent: &[u8], child: &[u8], class: &str) -> bool {
    fn get<'a>(input: &'a str, key: &str) -> Option<&'a str> {
        let mut values = input.lines().filter_map(|line| {
            let (name, value) = line.split_once('=')?;
            (name == key).then_some(value)
        });
        let value = values.next()?;
        values.next().is_none().then_some(value)
    }

    let (Ok(parent), Ok(child)) = (std::str::from_utf8(parent), std::str::from_utf8(child)) else {
        return false;
    };
    let Some(parent_revision) = get(parent, "revision") else {
        return false;
    };
    let Some((before, after)) =
        revision(parent_revision).zip(get(child, "revision").and_then(revision))
    else {
        return false;
    };
    get(parent, "kind") == Some("EtuSchlopfTake")
        && get(child, "kind") == Some("EtuSchlopfTake")
        && get(parent, "version") == Some("0.10.1839")
        && get(child, "version") == Some("0.10.1839")
        && get(child, "parent_revision") == Some(parent_revision)
        && get(child, "change_class") == Some(class)
        && before < after
}

fn implementation_class(
    before: Option<&str>,
    after: Option<&str>,
) -> Result<Option<&'static str>, String> {
    match (classify(before), classify(after)) {
        (left, right) if left == right => Ok(None),
        (None, Some(Stage::RetiredWriters)) if before == Some(REST_WRITER_STAGE.1) => {
            Ok(Some("MusicMutation"))
        }
        (Some(Stage::RetiredWriters), Some(Stage::ProtectedIr14 | Stage::BoundaryRetention)) => {
            Ok(Some("GovernedChange"))
        }
        (Some(Stage::BoundaryRetention), Some(Stage::BoundaryRetentionProtectedIr14)) => {
            Ok(Some("GovernedChange"))
        }
        _ => Err("Checkpoint58 rest retirement and IR14 custody must advance in order".into()),
    }
}

pub(super) fn validate_transition(parent: &Path, child: &Path, class: &str) -> Result<(), String> {
    let before = writer_image(parent, REST_WRITER_STAGE.0)?;
    let after = writer_image(child, REST_WRITER_STAGE.0)?;
    let Some(required_class) = implementation_class(before.as_deref(), after.as_deref())? else {
        return Ok(());
    };
    let parent_identity = read(parent, "ZIP_KIND.txt")?;
    let child_identity = read(child, "ZIP_KIND.txt")?;
    if class != required_class
        || !linked_identity(&parent_identity, &child_identity, required_class)
        || (required_class == "MusicMutation" && parent_identity != K1_IDENTITY)
    {
        return Err(format!(
            "Checkpoint58 requires the admitted parent and a separate {required_class} implementation"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASIS: &[u8] = include_bytes!("checkpoint58_rest_retirement_stage_parent_r2039.txt");
    const C: &[u8] = include_bytes!("checkpoint58_rest_retirement_stage_c.txt");
    const C2: &[u8] = include_bytes!("checkpoint58_rest_retirement_stage_c2.txt");

    fn replace_block(
        source: &str,
        successor: &str,
        before_start: &str,
        after_start: &str,
        end: &str,
    ) -> String {
        assert_eq!(source.matches(before_start).count(), 1);
        assert_eq!(successor.matches(after_start).count(), 1);
        let (prefix, old) = source.split_once(before_start).unwrap();
        let (_, suffix) = old.split_once(end).unwrap();
        let (_, new) = successor.split_once(after_start).unwrap();
        let (replacement, _) = new.split_once(end).unwrap();
        assert!(!replacement.contains("require_state_root"));
        assert!(!replacement.contains("adopt_transition"));
        format!("{prefix}{after_start}{replacement}{end}{suffix}")
    }

    #[test]
    fn c_changes_only_the_two_frozen_dispatch_blocks() {
        let basis = std::str::from_utf8(BASIS).unwrap();
        let successor = std::str::from_utf8(C).unwrap();
        let without_ir15 = replace_block(
            basis,
            successor,
            "    let strict_staff_local_release_completeness_trial = if final_render_source_available {",
            "    // Keep the historical implementation and its tests without invoking its writer.\n    let _ = (\n        build_strict_staff_local_release_completeness_with_transient_wav_gate_trial_prepared,",
            "    // v0.10.1786:",
        );
        let without_ir18 = replace_block(
            &without_ir15,
            successor,
            "    let external_feedback_safe_notation_write_audit = if final_render_source_available {",
            "    let _ = (\n        build_external_notation_feedback_safe_write_audit_prepared,",
            "    complete_initial_render_transaction_stage(",
        );
        assert_eq!(without_ir18, successor);

        for &line in REMOVED_ADOPTION_CONTROLS {
            let before = basis.lines().filter(|source| source.trim() == line).count();
            let after = successor
                .lines()
                .filter(|source| source.trim() == line)
                .count();
            let erased = REMOVED_ADOPTION_CONTROLS
                .iter()
                .filter(|&&entry| entry == line)
                .count();
            assert_eq!(before - after, erased);
        }
    }

    #[test]
    fn c2_only_reads_the_existing_ir14_role_custody_and_passes_it_to_the_writer() {
        let parent = std::str::from_utf8(C).unwrap();
        let edits = [
            (
                "            let root = render_state.require_state_root(\"IR14 upper duplicate rest\");\n",
                "            let interior = render_state.interior_reads_for_root(&root)?;\n",
            ),
            (
                "                &render_xml_before_upper_duplicate_rewrite,\n                24,\n",
                "                &interior,\n",
            ),
        ];
        let mut expected = parent.to_owned();
        for (anchor, addition) in edits {
            assert_eq!(expected.matches(anchor).count(), 1);
            expected = expected.replacen(anchor, &format!("{anchor}{addition}"), 1);
        }
        assert_eq!(expected.as_bytes(), C2);
    }

    #[test]
    fn exact_stage_images_require_separate_one_way_implementations() {
        let digest = crate::sha256::hex;
        assert_eq!(digest(BASIS), REST_WRITER_STAGE.1);
        assert_eq!(digest(C), C_STAGE_SHA256);
        assert_eq!(digest(C2), C2_STAGE_SHA256);

        let basis = Some(REST_WRITER_STAGE.1);
        let c = Some(C_STAGE_SHA256);
        let c2 = Some(C2_STAGE_SHA256);
        assert_eq!(
            implementation_class(basis, c).unwrap(),
            Some("MusicMutation")
        );
        assert_eq!(implementation_class(c, c2).unwrap(), Some("GovernedChange"));
        assert_eq!(implementation_class(c2, c2).unwrap(), None);
        for (before, after) in [(basis, c2), (c, basis), (c2, basis), (c2, c), (None, c)] {
            assert!(implementation_class(before, after).is_err());
        }
        for image in [C, C2] {
            let mut extended = image.to_vec();
            extended.push(b'\n');
            assert_eq!(classify(Some(&digest(&extended))), None);
        }
    }

    #[test]
    fn take_identity_requires_a_real_parent_revision_and_class() {
        let good = b"kind=EtuSchlopfTake\nversion=0.10.1839\nrevision=r2041\nparent_revision=r2040\nchange_class=MusicMutation\n";
        assert!(linked_identity(K1_IDENTITY, good, "MusicMutation"));
        assert!(!linked_identity(K1_IDENTITY, good, "KodexOnly"));
        for (old, new) in [
            ("r2041", "r2040"),
            ("r2041", "r2041a"),
            ("r2040", "r2039"),
            ("r2040", "r2040\nparent_revision=r2040"),
        ] {
            let invalid = std::str::from_utf8(good).unwrap().replace(old, new);
            assert!(!linked_identity(
                K1_IDENTITY,
                invalid.as_bytes(),
                "MusicMutation"
            ));
        }
    }
}
