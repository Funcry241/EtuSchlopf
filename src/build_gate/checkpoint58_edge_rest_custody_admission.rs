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

    const C: &[u8] = include_bytes!("checkpoint58_rest_retirement_stage_c.txt");
    const C2: &[u8] = include_bytes!("checkpoint58_rest_retirement_stage_c2.txt");
    const STAGE: &[u8] = include_bytes!("checkpoint58_edge_rest_custody_stage_r2044.txt");
    const READER: &[u8] = include_bytes!("checkpoint58_edge_rest_custody_reader_r2044.txt");
    const IR16: &[u8] = include_bytes!("checkpoint58_edge_rest_custody_ir16_r2044.txt");
    const IR17: &[u8] = include_bytes!("checkpoint58_edge_rest_custody_ir17_r2044.txt");
    const RENDER_READER: &[u8] =
        include_bytes!("checkpoint58_edge_rest_custody_render_reader_r2044.txt");
    const TERMINAL: &[u8] = include_bytes!("checkpoint58_edge_rest_custody_release_exit_r2044.txt");
    const B_C2: &[u8] = include_bytes!("checkpoint58_edge_rest_custody_ir14_stage_r2046.txt");
    const B_C2_WRITER: &[u8] = include_bytes!("checkpoint58_edge_rest_custody_ir14_writer_r2046.txt");
    const B_C2_CONTRACT: &[u8] = include_bytes!("checkpoint58_edge_rest_custody_ir14_contract_r2046.txt");

    #[test]
    fn ir14_successor_only_adds_the_r2044_root_read_and_writer_argument() {
        let b = std::str::from_utf8(STAGE).unwrap();
        let mut expected = b.to_owned();
        for (anchor, addition) in [
            (
                "            let root = render_state.require_state_root(\"IR14 upper duplicate rest\");\n",
                "            let interior = render_state.interior_reads_for_root(&root)?;\n",
            ),
            (
                "                &render_xml_before_upper_duplicate_rewrite,\n                24,\n",
                "                &interior,\n",
            ),
        ] {
            assert_eq!(expected.matches(anchor).count(), 1);
            expected = expected.replacen(anchor, &format!("{anchor}{addition}"), 1);
        }
        assert_eq!(expected.as_bytes(), B_C2);
        assert_eq!(crate::sha256::hex(B_C2), B_C2_STAGE);
        assert!(admits_ir14_successor(Some(B_C2_STAGE)));
        assert!(!admits_ir14_successor(Some(B_STAGE)));
    }

    #[test]
    fn ir14_transition_requires_the_exact_r2045_and_r2046_identities() {
        let base = std::env::temp_dir().join(format!(
            "checkpoint58-b-c2-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos(),
        ));
        let before = base.join("parent");
        let after = base.join("child");
        let write = |root: &Path, stage: &[u8], revision, parent, name, class| {
            let path = root.join(REST_WRITER_STAGE.0);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, stage).unwrap();
            std::fs::write(root.join("ZIP_KIND.txt"), format!(
                "kind=EtuSchlopfTake\nversion=0.10.1839\nrevision={revision}\nname={name}\nparent_revision={parent}\nchange_class={class}\n",
            )).unwrap();
        };
        let kodex = "SscK2GovernanceRevisionKodex";
        write(&before, STAGE, "r2045", "r2044", kodex, "KodexOnly");
        write(&after, B_C2, "r2046", "r2045", B_C2_NAME, "GovernedChange");
        assert!(validate_transition(&before, &after, "GovernedChange").is_ok());
        assert!(validate_transition(&before, &after, "KodexOnly").is_err());
        assert!(validate_transition(&after, &before, "GovernedChange").is_err());
        write(&before, STAGE, "r2044", "r2043", B_NAME, "GovernedChange");
        assert!(validate_transition(&before, &after, "GovernedChange").is_err());
        write(&before, C, "r2045", "r2044", kodex, "KodexOnly");
        assert!(validate_transition(&before, &after, "GovernedChange").is_err());
        write(&before, STAGE, "r2045", "r2044", kodex, "KodexOnly");
        write(&after, B_C2, "r2047", "r2045", B_C2_NAME, "GovernedChange");
        assert!(validate_transition(&before, &after, "GovernedChange").is_err());
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn exact_b_stage_preserves_the_source_outside_the_handoff_and_its_release_projection() {
        assert_eq!(crate::sha256::hex(STAGE), B_STAGE);
        assert!(admits_stage(Some(B_STAGE)));
        assert!(!admits_stage(Some(&crate::sha256::hex(
            &[STAGE, b"\n"].concat()
        ))));
        for (&(_, expected), bytes) in COMPANIONS.iter().zip([READER, IR16, IR17, RENDER_READER]) {
            assert_eq!(crate::sha256::hex(bytes), expected);
        }
        assert_eq!(crate::sha256::hex(TERMINAL), RELEASE_EXIT.1);

        let c = std::str::from_utf8(C).unwrap();
        let b = std::str::from_utf8(STAGE).unwrap();
        let start = "    // v0.10.1786:";
        let end =
            "    let _ = (\n        build_external_notation_feedback_safe_write_audit_prepared,";
        assert_eq!(c.matches(start).count(), 1);
        assert_eq!(b.matches(start).count(), 1);
        let (c_before, c_inside) = c.split_once(start).unwrap();
        let (b_before, b_inside) = b.split_once(start).unwrap();
        let (_, c_after) = c_inside.split_once(end).unwrap();
        let (b_handoff, b_after) = b_inside.split_once(end).unwrap();
        let release_field =
            "    retained_boundary_roots: BTreeSet<crate::midi_seed::RhythmicCreationIdentity>,\n";
        let release_handoff = "            retained_boundary_roots,\n";
        assert_eq!(b_before.matches(release_field).count(), 1);
        assert_eq!(b_after.matches(release_handoff).count(), 1);
        assert_eq!(c_before, b_before.replacen(release_field, "", 1));
        assert_eq!(c_after, b_after.replacen(release_handoff, "", 1));
        for call in [
            "render_state.require_state_root(\"IR16 visible rest role\")",
            "render_state.require_state_root(\"IR17 final rest closure\")",
            "write_visible_rest_role_checkpoint_authorized(path, post)",
            "write_strict_visible_rest_arithmetic_trial_authorized(pre, post, path)",
        ] {
            assert_eq!(b_handoff.matches(call).count(), 1);
        }
    }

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
        let writer_digest = crate::sha256::hex(B_C2_WRITER);
        let contract_digest = crate::sha256::hex(B_C2_CONTRACT);
        let mut b_c2 = b.clone();
        b_c2.insert(stage, B_C2_STAGE);
        assert!(!test_tuple(&b_c2));
        b_c2.insert(ir14_writer, &writer_digest);
        assert!(!test_tuple(&b_c2));
        b_c2.insert(ir14_contract, &contract_digest);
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
        let c = crate::sha256::hex(C);
        let c2 = crate::sha256::hex(C2);
        for stage_image in [REST_WRITER_STAGE.1, &c, &c2] {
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
