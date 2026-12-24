//! Exact Checkpoint58 custody for boundary rests through the chosen release source.
use super::{REST_WRITER_STAGE, rest_retirement, writer_identity, writer_image};
use std::path::Path;

const B_STAGE: &str = "aa3c82cf8b7518a63590845390348438853966323dd27a309806d78aa6f6fede";
const B_NAME: &str = "SichtbareRandpauseOwner";
const B_C2_STAGE: &str = "c3d1450ffe7f4fc9e445be9900e654be0a40c3842966a73fdedf84ad299c1238";
const B_C2_NAME: &str = "InitialRenderIR14Pausenschutz";
const RELEASE_EXIT: (&str, &str) = (
    "src/pipeline_shards/pipeline_orchestrator_release_report_exit_stage.rs",
    "690c14517392532df6fdab4d3074504b6fb690bf78b9f972115d91ef429d9621",
);
const COMPANIONS: &[(&str, &str)] = &[
    ("src/owned_interior_role.rs", "63a4290c9061b6ad76ab1b65379af7c7e158c9a14af6ec43d5bd30900c6d7d32"),
    (
        "src/structural_write_authority/staff_voice_rest_glyph_topology_tail_receipt_ownership.rs",
        "e69ba5cdc14485aeb40aade7ae19656075a736cfc38cddeac42f6cd5aefd5bac",
    ),
    (
        "src/structural_write_authority/render_polish_hidden_rest_readability_tail_receipt_ownership.rs",
        "25f76d1def75631500aebb1bae4789e0855002b6b842b922a2ac0f4b2a5d2ce6",
    ),
    (
        "src/master_state_identity/interior_role_render.rs",
        "2ad3f5ca97b7516d9905ad8296ebf474d70f13accf0dd62bd32200da84e2f9f6",
    ),
];

pub(super) fn admits_stage(digest: Option<&str>) -> bool {
    digest == Some(B_STAGE) || admits_ir14_successor(digest)
}

pub(super) fn admits_ir14_successor(digest: Option<&str>) -> bool {
    digest == Some(B_C2_STAGE) || super::binding_report_ir9::admits_ir9(digest)
}

pub(super) fn release_exit_image(stage: Option<&str>) -> Option<(&'static str, &'static str)> {
    admits_stage(stage).then_some(RELEASE_EXIT)
}

pub(super) fn expected_companion(
    path: &str,
    original: &'static str,
    stage: Option<&str>,
) -> &'static str {
    if stage == Some(super::bprime::CLEAN_STAGE) && path == "src/structural_write_authority/render_polish_hidden_rest_readability_tail_receipt_ownership.rs" { return "e368ca82c1f1d292a4faf1f04d806f7026adcedcf5fc22629bd61d5d5229e860"; }
    if !admits_stage(stage) {
        return original;
    }
    COMPANIONS
        .iter()
        .chain(std::iter::once(&RELEASE_EXIT))
        .find_map(|&(companion, digest)| (companion == path).then_some(digest))
        .unwrap_or(original)
}

pub(super) fn validate_transition(parent: &Path, child: &Path, class: &str) -> Result<(), String> {
    let before_stage = writer_image(parent, REST_WRITER_STAGE.0)?;
    let after_stage = writer_image(child, REST_WRITER_STAGE.0)?;
    let before = before_stage.as_deref();
    let after = after_stage.as_deref();
    if (admits_stage(before) && !admits_stage(after))
        || (admits_ir14_successor(before) && !admits_ir14_successor(after))
    {
        return Err("Checkpoint58 edge-rest custody cannot revert".into());
    }
    if admits_ir14_successor(after)
        && !admits_ir14_successor(before)
        && (before != Some(B_STAGE)
            || class != "GovernedChange"
            || !writer_identity(
                parent,
                "r2045",
                "r2044",
                "SscK2GovernanceRevisionKodex",
                "KodexOnly",
            )?
            || !writer_identity(child, "r2046", "r2045", B_C2_NAME, "GovernedChange")?)
    {
        return Err("Checkpoint58 IR14 requires the admitted r2045 parent and its separate GovernedChange implementation".into());
    }
    if !admits_stage(before)
        && after == Some(B_STAGE)
        && (rest_retirement::classify(before) != Some(rest_retirement::Stage::RetiredWriters)
            || class != "GovernedChange"
            || !writer_identity(
                parent,
                "r2043",
                "r2042",
                "SscK2GovernanceRevisionKodex",
                "KodexOnly",
            )?
            || !writer_identity(child, "r2044", "r2043", B_NAME, "GovernedChange")?)
    {
        return Err("Checkpoint58 edge-rest custody requires the admitted r2043 parent and its separate GovernedChange implementation".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::{
        FINAL_LAYOUT_ROLE_READERS, INNER_ROLE_IMAGES, REST_WRITER_IMAGES, rest_writer_images_match,
    };
    use super::*;
    use std::collections::BTreeMap;


    #[test]
    fn stage_and_companion_images_cannot_be_mixed() {
        let mut baseline = BTreeMap::new();
        baseline.extend(INNER_ROLE_IMAGES.iter().copied());
        baseline.extend(FINAL_LAYOUT_ROLE_READERS.iter().copied());
        baseline.extend(REST_WRITER_IMAGES.iter().copied());
        let stage = REST_WRITER_STAGE.0;
        let render = INNER_ROLE_IMAGES[0].0;
        let test_tuple = |images: &BTreeMap<&str, &str>| {
            rest_writer_images_match(images.get(render).copied(), |path| {
                Ok(images.get(path).map(|image| (*image).to_owned()))
            })
            .unwrap()
        };

        let mut b = baseline.clone();
        b.extend(COMPANIONS.iter().copied());
        b.insert(RELEASE_EXIT.0, RELEASE_EXIT.1);
        let [ir14_writer, ir14_contract] = rest_retirement::IR14_COMPANION_PATHS;
        b.insert(ir14_writer, rest_retirement::B_IR14_WRITER);
        b.insert(stage, B_STAGE);
        assert!(test_tuple(&b));
        for path in b.keys() {
            let mut missing = b.clone();
            missing.remove(path);
            assert!(!test_tuple(&missing), "missing {path}");
        }
        for &(path, _) in COMPANIONS {
            let mut mixed = b.clone();
            mixed.insert(path, baseline[path]);
            assert!(!test_tuple(&mixed), "mixed companion {path}");
        }
        let writer_digest = rest_retirement::B_C2_WRITER;
        let contract_digest = rest_retirement::B_C2_CONTRACT;
        let mut b_c2 = b.clone();
        b_c2.insert(stage, B_C2_STAGE);
        assert!(!test_tuple(&b_c2));
        b_c2.insert(ir14_writer, writer_digest);
        assert!(!test_tuple(&b_c2));
        b_c2.insert(ir14_contract, contract_digest);
        assert!(test_tuple(&b_c2));
        for path in b_c2.keys() {
            let mut missing = b_c2.clone();
            missing.remove(path);
            assert!(!test_tuple(&missing), "missing {path} in B+C2");
        }
        b_c2.insert(stage, B_STAGE);
        assert!(!test_tuple(&b_c2));
        b_c2.insert(stage, B_C2_STAGE);
        b_c2.insert(ir14_writer, rest_retirement::B_IR14_WRITER);
        assert!(!test_tuple(&b_c2));
        for stage_image in [
            REST_WRITER_STAGE.1,
            rest_retirement::C_STAGE_SHA256,
            rest_retirement::C2_STAGE_SHA256,
        ] {
            let mut old = baseline.clone();
            old.insert(stage, stage_image);
            assert!(test_tuple(&old));
            for &(path, new) in COMPANIONS {
                let mut mixed = old.clone();
                mixed.insert(path, new);
                assert!(!test_tuple(&mixed), "new companion {path} on old stage");
            }
        }
    }
}
