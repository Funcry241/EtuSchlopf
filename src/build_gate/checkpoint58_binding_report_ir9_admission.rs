//! Exact successors of the admitted B+C2 custody with independent report and IR9 transitions.
use super::{writer_identity, writer_image, REST_WRITER_STAGE};
use std::path::Path;

const REPORT_NAME: &str = "NativeInnenpauseBindungsbericht";
const IR9_NAME: &str = "InitialRenderIR9ProbeRueckzug";
const IR9_STAGE: &str = "e95c0e48900c8352ec158cc06cf8694d0513bd06979f87fe4c43acd46d25444a";
const REPORT_READERS: &[(&str, &str, &str)] = &[
    (
        "src/owned_interior_role.rs",
        "63a4290c9061b6ad76ab1b65379af7c7e158c9a14af6ec43d5bd30900c6d7d32",
        "9925e1e6e869a58e40aa71c6927930c2f17c858143c3b47301ab3cbc133ed985",
    ),
    (
        "src/owned_rhythmic_continuation.rs",
        "eb38bfafe05717d986499739530881a980c44126b6e8c491514481c885e04a97",
        "5f74de2c561fa7718f87b2909ecf26f65d37df1111813e9319b521c999c34e10",
    ),
];

pub(super) fn admits_ir9(digest: Option<&str>) -> bool {
    digest == Some(IR9_STAGE) || super::bprime::admits_successor_stage(digest)
}

pub(super) fn binding_report_readers(
    mut observed: impl FnMut(&str) -> Result<Option<String>, String>,
) -> Result<Option<bool>, String> {
    let mut existing = true;
    let mut report = true;
    for &(path, old, new) in REPORT_READERS {
        let actual = observed(path)?;
        existing &= actual.as_deref() == Some(old);
        report &= actual.as_deref() == Some(new);
    }
    Ok((existing || report).then_some(report))
}

pub(super) fn report_reader_image(path: &str) -> Option<&'static str> {
    REPORT_READERS.iter().find_map(|&(reader, _, digest)| (path == reader).then_some(digest))
}

pub(super) fn validate_transition(parent: &Path, child: &Path, class: &str) -> Result<(), String> {
    let before = writer_image(parent, REST_WRITER_STAGE.0)?;
    let after = writer_image(child, REST_WRITER_STAGE.0)?;
    let has_report = |root: &Path, stage: Option<&str>| -> Result<bool, String> {
        if super::bprime::complete_runtime(stage, |path| writer_image(root, path))? {
            Ok(true)
        } else if super::edge_rest_custody::admits_ir14_successor(stage) {
            binding_report_readers(|path| writer_image(root, path))?
                .ok_or_else(|| "Checkpoint58 binding report requires its complete exact reader pair".into())
        } else {
            Ok(false)
        }
    };
    let report_before = has_report(parent, before.as_deref())?;
    let report_after = has_report(child, after.as_deref())?;
    let ir9_before = admits_ir9(before.as_deref());
    let ir9_after = admits_ir9(after.as_deref());
    if report_before && !report_after || ir9_before && !ir9_after {
        return Err("Checkpoint58 binding report and IR9 transitions cannot revert".into());
    }

    if !report_before && report_after
        && (ir9_after
            || class != "GovernedChange"
            || !super::edge_rest_custody::admits_ir14_successor(before.as_deref())
            || !writer_identity(parent, "r2047", "r2046", "SscK2GovernanceRevisionKodex", "KodexOnly")?
            || !writer_identity(child, "r2048", "r2047", REPORT_NAME, class)?)
    {
        return Err("Checkpoint58 binding report requires the exact r2047 Kodex and its separate r2048 implementation".into());
    }
    if !ir9_before && ir9_after {
        let parent_identity = if report_before {
            writer_identity(parent, "r2048", "r2047", REPORT_NAME, "GovernedChange")?
        } else {
            writer_identity(parent, "r2047", "r2046", "SscK2GovernanceRevisionKodex", "KodexOnly")?
        };
        let parent_revision = if report_before { "r2048" } else { "r2047" };
        if class != "RefactorOnly"
            || !super::edge_rest_custody::admits_ir14_successor(before.as_deref())
            || !parent_identity
            || !writer_identity(child, "r2049", parent_revision, IR9_NAME, class)?
        {
            return Err("Checkpoint58 IR9 requires the exact r2047 fallback or r2048 successor and its separate r2049 implementation".into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn binding_report_rejects_foreign_or_mixed_reader_images() {
        let role_before = REPORT_READERS[0].1;
        let rhythm_before = REPORT_READERS[1].1;
        let role_after = REPORT_READERS[0].2;
        let rhythm_after = REPORT_READERS[1].2;
        for (role, rhythm, expected) in [
            (Some(role_before), Some(rhythm_before), Some(false)),
            (Some(role_after), Some(rhythm_after), Some(true)),
            (Some(role_before), Some(rhythm_after), None),
            (Some(role_after), Some(rhythm_before), None),
            (Some(role_after), Some("foreign"), None),
            (Some(role_after), None, None),
        ] {
            assert_eq!(
                binding_report_readers(|path| {
                    let value = if path == REPORT_READERS[0].0 { role } else { rhythm };
                    Ok(value.map(str::to_owned))
                }).unwrap(),
                expected,
            );
        }
    }
}
