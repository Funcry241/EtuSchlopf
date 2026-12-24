//! Exact introduction of seed local-voice-rest custody through the preserved #65 writer.
use super::{binding_report_ir9, writer_identity, writer_image, REST_WRITER_STAGE};
use std::path::Path;

type SourceImage = (&'static str, Option<&'static str>, &'static str);

const KODEX_REVISION: &str = "r2055";
const INSTALLED_PARENT_REVISION: &str = "r2053";
const PRODUCT_REVISION: &str = "r2056";
const PRODUCT_NAME: &str = "LokaleNebenstimmenPausen";

// Only the reviewed warning closure may succeed the retained role reader.
pub(super) const CLEAN_STAGE: &str = "8d50e856bebddb9964ccc28fab09eb6218906c0763d9e66d3b5deaba6306a8eb";
const WARNING_PATH: &str = "src/owned_interior_role.rs";
const WARNING_SUCCESSOR: &str = "2e9deded85dadba86934a68740aae5a9554bd8cdaa31ec062306f366dd816eb1";

// The trusted author populates these only from the final reviewed product bytes.
// Stable images extend existing Checkpoint58 byte protections. Activation-only
// images close the first exact transition without pinning unrelated future work.
const STABLE_IMAGES: &[SourceImage] = &[
    ("src/owned_interior_role.rs", Some("9925e1e6e869a58e40aa71c6927930c2f17c858143c3b47301ab3cbc133ed985"), "b8802b5c69744079da631b91e23650540515dce20dccc139c022cec1729ae448"),
    ("src/owned_rhythmic_continuation.rs", Some("5f74de2c561fa7718f87b2909ecf26f65d37df1111813e9319b521c999c34e10"), "5f74de2c561fa7718f87b2909ecf26f65d37df1111813e9319b521c999c34e10"),
    ("src/pipeline_shards/pipeline_orchestrator_final_notation_support.rs", Some("b22d886a34a530bf6baf644df0d7955fadccf78e2860819492e2a1faabb07d4a"), "fd8cb3d4a0b7dc272ea3606894159125c03ff26629ad1160c943241ee23508b6"),
    ("src/pipeline_shards/staff_voice_rest_glyph_topology_tail.rs", Some("675163e8624d9a7cd7896414d5375c839fd8c9c31313607ba4ba0375cb95fdb7"), "f81e845501f7a9c89e65fc4ec7c3d571e5ee39d6b66b63418bf34d8df90d3745"),
    ("src/structural_write_authority/final_pdf_source_commit.rs", Some("0544630d4762bb9d98e8af263d09ffdc1cbcf568794ee597d8423b0085122a53"), "4fec6118ed6eb75eece7c7f237e26ff1fc640d3daf85f104ba6ede4f8d070ebc"),
    ("src/master_state_identity/interior_role_render.rs", Some("2ad3f5ca97b7516d9905ad8296ebf474d70f13accf0dd62bd32200da84e2f9f6"), "e26e1143de736fb2c60545576990c3d02f5ad98b9d97645e1c06e11cddae7d3d"),
    ("src/pipeline_shards/pipeline_orchestrator_initial_render_stage.rs", Some("e95c0e48900c8352ec158cc06cf8694d0513bd06979f87fe4c43acd46d25444a"), "0bd21fbfeff2c33fa7992f55ad70e41099d0f1dd4986e29c4cd285d8db6424c9"),
];
const ACTIVATION_IMAGES: &[SourceImage] = &[
    ("src/arrangement_rhythmic_courses.rs", Some("2b5f65015936f1d5a3d972efd600bc1bd2737a1d7282ac3cf4ef141a4be5f485"), "166d00ec7dbfad2287d7aa25accac94d45699ee14dddf8e8cf13ec83c8acc37e"),
    ("src/master_state_identity.rs", Some("00a13d941b157425dd7569db8d79b23da0f2a776d30dcff3e3430f5999c10ff8"), "21333d0f7165a2e833bba848fb264dc4d223e45837015fba348ce65c5d577962"),
    ("src/midi_seed.rs", Some("de8f4ce73f90cc8d35ca828339a8cc94e2e373552f2a1832db3783eaeb4b9c9d"), "0e8ef9b2ce36508024490480899f32064e7a3d927b7ce5f62d177bed8e007ec8"),
    ("src/midi_seed/boundary_rest_role.rs", Some("684f38e655de82660a04cc2f94acec7add6dfaface2bdb6943843fb83dc17216"), "dfa06e561861395f851e88c9dd104c9994c7c4e90b71bcad69d1c99b9a48af60"),
    ("src/midi_seed/local_voice_rest.rs", None, "a22fa0b68a4d412a5828fbd4679f3142dc7e305b620696ba4f40b8539ba9051a"),
    ("src/owned_local_voice_rest.rs", None, "96f369273efb66370fdae5938e4fe76b45ed0761b07337aaffb16978844accc9"),
    ("src/owned_rhythmic_final_export.rs", Some("6c3042ffdbff40a9bf963ebd6047af0fde1b63e31c86d48375e2b2aec49b0731"), "3a488e8ebd2c902299332280eb2313e07b0d77c70c288d6f17a19753e1a0438c"),
    ("src/render/silent_voice_visible_measure_coverage_render_writer.rs", Some("52889ed2f62d0014c27128868968768a28d26670e869934bcbdafc44c2bd993d"), "240459de1f5c3ce5bd7a974e7e51744b3b4c80a91b01003e410d7736451c88cb"),
    ("src/structural_write_authority/cross_bar_source_sustain.rs", Some("bcd8d2672df05731d3f9e8bad80b0ef7dc17c64379ff78cb78aecd6e3a24d582"), "6fe49271cf4aec57426ad3c60a17101bc52c7d089b324f28976d840ca1361d87"),
    ("src/structural_write_authority/final_chord_course_capture.rs", Some("dd44d40dcf5e7eaa7f2be53a71057ecc887fdcb84d669ba931b3f009f076db01"), "8574d4aadf3a68faf7c0cb1f30e1a75bad7380487aa37caf7e803122bb9732ad"),
    ("src/structural_write_authority/final_chord_local_voice_rest.rs", None, "42418c87c49d0f8cb8880a6bf3fc9786065faace213cc1c22ef314f4d9e35809"),
    ("src/structural_write_authority/serialization_plan.rs", Some("693fff5731b9d67dd6e6e8ade6ee02ceb731c6d8cbe34ef1b830c0ec3c74a9d1"), "0e97bc50053147533acc6f19c878312e2d1821a57c1fa45fa3bcc6763ff04f76"),
    ("docs/selector_derivation_contract_bound_local_side_line_rest_custody.md", None, "f6af481249ace8bfe234e2819ea9f8a781ae176a30556c4e9036ff965ec44e9e"),
    ("tests/unit/bound_key_spelling.rs", Some("e69a2a66bf903c3fef2f9013ee62881868c3e22a31de62e797af858a3d6051bb"), "cb0f98620492df30354655705d5b00aec9c10aad7638ffe6f11e57ac0ae35401"),
    ("tests/unit/final_chord_boundary_carrier.rs", Some("a7c2b7743e9ffa3a4aef564b9ae030e6a122a9be5c6b96c6b6e8fd7f35ffb7da"), "fd1b07c8c717ddceb9c66a2f8a765a72ed95b9f7b50fda2dfd767176ad0c317d"),
    ("tests/unit/final_chord_local_voice_rest.rs", None, "c6993134d12d62ebc72d01270bbbba0f39fc05bb22b52ee1c3de5eecf3e0e615"),
    ("tests/unit/final_rest_after_beam_voice.rs", Some("87e567b96e72d754e2673d993a717bd5a6c7278de79410a14042a182ee22c23f"), "a4cb9d8f4885c527dbbccc8124f04de89bb02005e8ad348628021c085c3d055f"),
    ("tests/unit/local_voice_metric_rest_transport.rs", None, "f3c9f39006246ce169721d25aa34c16629c0ec067d8a276cebb9b23704b79d71"),
    ("tests/unit/local_voice_transport.rs", None, "975749a48597cc2c7a637a2d3a8f63f04ef22d8841aeb3b374e62e327639c121"),
    ("tests/unit/typed_role_b3_guard.rs", Some("fbbc99f03b5e2b21285ec66362b3095660406ef573c2de41e3dc6cdbdc652421"), "3f7078fd4110d4367d94fd34b89ce7903ba08758efba34d12455ae89f3a6acdc"),
    ("tests/unit/typed_role_ir17_guard.rs", Some("ebe27b2bfa9d834b9d0d2b5f1d5effffc0eed85d692199c811b8d60ff432f61b"), "9dad5c77bb20258d369d78536a50def720af54837393234c3543e8552dd4d59c"),
    ("tests/unit/written_interior_rest_role.rs", Some("85fc0e131de74b0a5d5bab63b0251d3c3216951542ce3bfd3c388a2cf9fac7be"), "e7d2e0ec1894b58dc468826d9dde75f58cdebaaad0beb1d13416f45900994b06"),
    ("tests/unit/written_local_voice_rest.rs", None, "c4ebed61f98677f8811bb6fa12fd234fcbf458596f92955105d18ed5e62d9646"),
];

fn stable_image(path: &str) -> Option<&'static str> {
    STABLE_IMAGES.iter().find_map(|&(file, _, digest)| (path == file).then_some(digest))
}

pub(super) fn expected_stable_image(path: &str, digest: Option<&str>) -> Option<&'static str> {
    if path == REST_WRITER_STAGE.0 && digest == Some(CLEAN_STAGE) { return Some(CLEAN_STAGE); }
    if path == WARNING_PATH && digest == Some(WARNING_SUCCESSOR) {
        Some(WARNING_SUCCESSOR)
    } else {
        stable_image(path)
    }
}

pub(super) fn admits_successor_stage(digest: Option<&str>) -> bool {
    digest == Some(CLEAN_STAGE) || digest.is_some_and(|digest| stable_image(REST_WRITER_STAGE.0) == Some(digest))
}

fn complete_images(
    images: &[SourceImage],
    mut observed: impl FnMut(&str) -> Result<Option<String>, String>,
) -> Result<bool, String> {
    let mut complete = true;
    let mut signalled = false;
    for &(path, before, after) in images {
        let matches = observed(path)?.as_deref() == Some(after);
        complete &= matches;
        signalled |= before != Some(after) && matches;
    }
    if !signalled {
        return Ok(false);
    }
    if !complete {
        return Err("Checkpoint58 Bprime requires its complete exact custody tuple".into());
    }
    Ok(true)
}

pub(super) fn complete_runtime(
    stage: Option<&str>,
    mut observed: impl FnMut(&str) -> Result<Option<String>, String>,
) -> Result<bool, String> {
    if !binding_report_ir9::admits_ir9(stage) {
        return Ok(false);
    }
    complete_images(STABLE_IMAGES, |path| {
        let actual = observed(path)?;
        if (path == REST_WRITER_STAGE.0 && actual.as_deref() == Some(CLEAN_STAGE))
            || (path == WARNING_PATH && actual.as_deref() == Some(WARNING_SUCCESSOR)) {
            Ok(stable_image(path).map(str::to_owned))
        } else {
            Ok(actual)
        }
    })
}

fn installed(root: &Path) -> Result<bool, String> {
    let stage = writer_image(root, REST_WRITER_STAGE.0)?;
    complete_runtime(stage.as_deref(), |path| writer_image(root, path))
}

pub(super) fn bound_image(root: &Path, path: &str, digest: &str) -> Result<bool, String> {
    Ok(expected_stable_image(path, Some(digest)) == Some(digest) && installed(root)?)
}

fn validate_warning_successor(parent: &Path, child: &Path, class: &str) -> Result<(), String> {
    let before = writer_image(parent, WARNING_PATH)?;
    let after = writer_image(child, WARNING_PATH)?;
    if before == after {
        return Ok(());
    }
    if before.as_deref() == Some(WARNING_SUCCESSOR) {
        return Err("Checkpoint58 Bprime warning closure cannot revert".into());
    }
    if before.as_deref() != stable_image(WARNING_PATH)
        || after.as_deref() != Some(WARNING_SUCCESSOR)
        || class != "RefactorOnly"
        || !writer_identity(parent, "r2057", "r2056", "SscK2GovernanceRevisionKodex", "KodexOnly")?
        || !writer_identity(child, "r2058", "r2057", "BPrimeWarnungsbereinigung", "RefactorOnly")?
    {
        return Err("Checkpoint58 Bprime warning closure requires its exact r2057 antecedent and r2058 RefactorOnly successor".into());
    }
    let manifest = super::read(child, "src/build_gate/take_change_class.txt")?;
    let manifest = std::str::from_utf8(&manifest).map_err(|error| error.to_string())?;
    let paths = manifest.lines().filter_map(|line| line.strip_prefix("change="))
        .filter_map(|row| row.split('|').nth(1)).collect::<Vec<_>>();
    if !manifest.lines().any(|line| line == "warning_debt_closure=closed_current_warning_debt_v1")
        || paths.len() != 2 || !paths.contains(&WARNING_PATH) || !paths.contains(&"ZIP_KIND.txt")
    {
        return Err("Checkpoint58 Bprime warning closure admits only the exact reader source change".into());
    }
    Ok(())
}

pub(super) fn validate_transition(parent: &Path, child: &Path, class: &str) -> Result<(), String> {
    let before = installed(parent)?;
    let after = installed(child)?;
    if before && !after {
        return Err("Checkpoint58 Bprime custody cannot revert".into());
    }
    if before {
        return validate_warning_successor(parent, child, class);
    }
    if !after {
        return Ok(());
    }
    if class != "GovernedChange"
        || !writer_identity(
            parent, KODEX_REVISION, INSTALLED_PARENT_REVISION,
            "SscK2GovernanceRevisionKodex", "KodexOnly",
        )?
        || !writer_identity(child, PRODUCT_REVISION, KODEX_REVISION, PRODUCT_NAME, class)?
    {
        return Err("Checkpoint58 Bprime requires its exact antecedent Kodex and separate implementation".into());
    }
    for &(path, before, after) in STABLE_IMAGES.iter().chain(ACTIVATION_IMAGES) {
        if writer_image(parent, path)?.as_deref() != before
            || writer_image(child, path)?.as_deref() != Some(after)
        {
            return Err(format!("Checkpoint58 Bprime activation image differs: {path}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bprime_images_are_all_or_nothing() {
        const IMAGES: &[SourceImage] = &[
            ("role_reader", Some("old_role"), "new_role"),
            ("rhythmic_reader", Some("same_rhythm"), "same_rhythm"),
            ("final_notation", Some("old_notation"), "new_notation"),
        ];
        let check = |values: [Option<&str>; 3]| {
            complete_images(IMAGES, |name| {
                let index = IMAGES.iter().position(|image| image.0 == name).unwrap();
                Ok(values[index].map(str::to_owned))
            })
        };
        assert!(!check([Some("old_role"), Some("same_rhythm"), Some("old_notation")]).unwrap());
        assert!(check([Some("new_role"), Some("same_rhythm"), Some("new_notation")]).unwrap());
        assert!(check([Some("old_role"), Some("same_rhythm"), Some("new_notation")]).is_err());
        assert!(check([Some("new_role"), None, Some("new_notation")]).is_err());
        assert!(check([Some("new_role"), Some("same_rhythm"), Some("foreign")]).is_err());
    }
}
