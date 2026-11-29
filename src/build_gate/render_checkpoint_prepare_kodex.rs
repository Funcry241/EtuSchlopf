//! Exact parent-bound preparation of the existing #58 event before its sink.
//! No generic pin exception, musical selector or new writer authority.
use std::path::Path;
#[path = "c3_initial_stage_admission.rs"]
mod c3_stage;
#[path = "checkpoint58_rest_retirement_admission.rs"]
mod rest_retirement;
#[path = "checkpoint58_edge_rest_custody_admission.rs"]
mod edge_rest_custody;
#[path = "checkpoint58_binding_report_ir9_admission.rs"]
mod binding_report_ir9;
#[path = "checkpoint58_bprime_admission.rs"]
mod bprime;
const MARKER: &str = "docs/final_notation_checkpoint_preparation_r1460.md";
const SUCCESSORS: &[(&str, &str)] = &[
    ("docs/final_notation_checkpoint_preparation_r1460.md", "40ca4fee8cd6ed4fecdd9c1eacc96122123a716db8a0a399d6008780eff9eb47"),
    ("docs/selector_derivation_contract_checkpoint58_preparation.md", "f53591c573286496130a2b74e2e37cca4af1fc38121662eb580424b77942f2af"),
    ("src/pipeline_shards/pipeline_orchestrator_final_notation_support.rs", "8c8ee03bc4e84c8f2c503e4b4c34311efbf9f022059fe6deb66a9255b0bba193"),
    ("src/pipeline_shards/pipeline_orchestrator_initial_render_stage.rs", "72a4088ddbdde09c7961e9be6d9026658ae117685a632f3fd3dff6379523801c"),
    ("src/structural_write_authority/final_notation_phrase_projection_transaction.rs", "2668d319715ba9434a0f165adb76087423b2a4616060c476b1c83af3a7982c28"),
    ("src/structural_write_authority/final_pdf_source_commit.rs", "2de96a90cb3cd02b864a5c69c02993cdc559832d1825e82ed2b5991a4afdbbca"),
    ("src/structural_write_authority/master_adoption/render_adopted_state.rs", "9f8bb3e6d95b0d8af3a2bf7829a1d32647e23d0cf9092b0a2f812e39821920c7"),
    ("src/structural_write_authority/master_adoption/render_adopted_state_tests.rs", "72f719c5e267b43d1b2b865af274da6f96c9fb127d2b6fce56dde63ac90267e1"),
    ("src/structural_write_authority/mod.rs", "810f90ed9d23ece0193fb17fdac5fcc929268298c053cd15beb367fe92051fbc"),
    ("src/structural_write_authority/orchestrator_artifact_sink_authority.rs", "469e9fea533c47196cbdef1bff8e20d56f3d2bdd6a71f9a7d5daa520cf0fe0e7"),
];
const PARENTS: &[(&str, &str)] = &[
    ("src/pipeline_shards/pipeline_orchestrator_final_notation_support.rs", "1d2e7a03743139be98bb4dc5e84778d7e7ce2d49755a95032502d6c30f83e9b1"),
    ("src/pipeline_shards/pipeline_orchestrator_initial_render_stage.rs", "c8e3ab28bb11574b5a72c00ff9e1cb038f3a97d413ece3e624528a645c1e28cd"),
    ("src/structural_write_authority/final_notation_phrase_projection_transaction.rs", "4f40c408bf01fdc0fe79e560a9acf9cbc0a6506f3f377ba97037fa0af840b111"),
    ("src/structural_write_authority/final_pdf_source_commit.rs", "c41307b755e0f0bce865ef34f1635671d0dbecbc440498bae95de5082d168840"),
    ("src/structural_write_authority/master_adoption/render_adopted_state.rs", "36705d704c0307e85347c6bbb1dbb69df2e53d8575ff53f79d71be0ad1f59c85"),
    ("src/structural_write_authority/master_adoption/render_adopted_state_tests.rs", "9a932b5f5badbcf758af43dc4562d512033cfee627a2642badd7eee5be1a1dc3"),
    ("src/structural_write_authority/mod.rs", "8683a04cd67a61b4c809126795756aa1fc2ae5a0cd1e8e49ab7aa9ed3dd5e13f"),
    ("src/structural_write_authority/orchestrator_artifact_sink_authority.rs", "9f2096067d0dcfa2eefe56551b006eb3ba7b25f7cb203d0ae5ce24e3e4900e4f"),
];
pub(crate) fn render_successor(bytes: &[u8]) -> bool { crate::sha256::hex(bytes)=="9f8bb3e6d95b0d8af3a2bf7829a1d32647e23d0cf9092b0a2f812e39821920c7" }
pub(crate) fn stage_successor(bytes: &[u8]) -> bool {
    let digest = crate::sha256::hex(bytes);
    digest == "72a4088ddbdde09c7961e9be6d9026658ae117685a632f3fd3dff6379523801c"
        || digest == INNER_ROLE_STAGE.1 || digest == REST_WRITER_STAGE.1 || c3_stage::accepts(bytes)
        || rest_retirement::classify(Some(&digest)).is_some()
}
fn installed(root: &Path) -> bool {
    root.join(MARKER).exists() || std::fs::read(root.join("src/structural_write_authority/master_adoption/render_adopted_state.rs")).is_ok_and(|bytes| render_successor(&bytes))
        || std::fs::read(root.join("src/pipeline_shards/pipeline_orchestrator_initial_render_stage.rs")).is_ok_and(|bytes| stage_successor(&bytes))
}
fn read(root: &Path, path: &str) -> Result<Vec<u8>, String> {
    std::fs::read(root.join(path)).or_else(|error| {
        if path=="ZIP_KIND.txt" && error.kind()==std::io::ErrorKind::NotFound {
            std::fs::read(root.join("root_files/ZIP_KIND.txt"))
        } else { Err(error) }
    }).map_err(|error| format!("Checkpoint58 {path}: {error}"))
}
// The original exact E007 images and the single exact C3 Shadow successor
// below may succeed the accepted pins; every other #58 binding stays exact.
fn phrase_transport_successor(path: &str, digest: &str) -> bool {
    const EXACT: &[(&str, &str)] = &[
        // Satzfix 4: exact E007 placement preview and PDF course successor.
        ("src/structural_write_authority/final_notation_phrase_projection_transaction.rs", "2986d57d4b4fb2fbd2df66d1cda8bb3477ee31196d0b17762260a50a17b02d95"),
        ("src/structural_write_authority/final_pdf_source_commit.rs", "0544630d4762bb9d98e8af263d09ffdc1cbcf568794ee597d8423b0085122a53"),
        ("src/structural_write_authority/final_notation_phrase_projection_transaction.rs", "c0576f715e0e38e9a70873f719069fead8b19be426c83ef8a2a5017254b09397"),
        ("src/structural_write_authority/mod.rs", "5d550e4ca788a368e740c65c76ff92d8194caf9bdba9638f5e4ed04c2d402b44"),
        ("src/structural_write_authority/final_notation_phrase_projection_transaction.rs", "dfda2487c5f9e6306f498b17454d60b7052a6b192254f721f0d030dbaf20a168"),
        ("src/structural_write_authority/final_notation_phrase_projection_transaction.rs", "c174c1d328c01d0628fd1675043bc856db5b735c96f29047017a89e01c899057"),
        ("src/structural_write_authority/final_pdf_source_commit.rs", "b6ca7c96cdaab00a246b18916c7c6a69463c00ad751f3a93102ef149a59cfc47"),
        ("src/structural_write_authority/final_pdf_source_commit.rs", "5876b5f2c4d3e4d35433667d30f42bd068330003bc9e60721bdc782e84383ed7"),
        ("src/structural_write_authority/final_pdf_source_commit.rs", "cf90e7b1f6c45020062a386d983092117cbb4858e304ae4c3786118d1627c63b"), // Exact C3 Shadow partial closure successor only.
    ];
    EXACT.iter().any(|(bound_path, bound_digest)| path == *bound_path && digest == *bound_digest)
}
// The bridge companion requires these two prepared, reviewed byte images
// together. This is no editable checksum file or generic transport exception.
const BRIDGE_TRANSPORT_SUCCESSORS: &[(&str, &str)] = &[
    ("src/pipeline_shards/pipeline_orchestrator_final_notation_support.rs", "b96623d3f09f026acd026aed1e22afb885b230b0b53b8344275763b1ba29a26b"),
    ("src/structural_write_authority/mod.rs", "b4035a8ad5c0b35e934e6aef38d737863238a7d4f19a2877a25d537bde98ed68"),
];
fn bridge_transport_pair(observed: &[(&str, &str)]) -> Result<bool, String> {
    let matches = BRIDGE_TRANSPORT_SUCCESSORS.iter().filter(|(path, digest)|
        observed.iter().any(|(actual_path, actual_digest)| path == actual_path && digest == actual_digest)).count();
    if matches == 0 { return Ok(false); }
    if matches != BRIDGE_TRANSPORT_SUCCESSORS.len() || observed.len() != BRIDGE_TRANSPORT_SUCCESSORS.len() {
        return Err("Checkpoint58 bridge transport requires the complete exact two-path successor".into());
    }
    Ok(true)
}

// Closed prerequisite for the required unchanged XML product. The separate
// RefactorOnly successor must match this complete reviewed implementation;
// no generic pin renewal or new Render origin is admitted.
const REQUIRED_PRODUCT_IMAGES: &[(&str, &str)] = &[
    ("src/structural_write_authority/master_adoption/render_adopted_state.rs", "5c5906371898fbe88a380546345e3f1967ba37c9beaca2defc8485f5220a9b09"),
    ("src/structural_write_authority/master_adoption/required_render_product.rs", "d0b85f406fc49e18329f398945c8b12a544ee750cc7970d8068a9a12202c8f31"),
    ("src/pipeline_shards/pipeline_orchestrator_release_report_exit_stage.rs", "f2f0744120ea8ef19cc2db4a12ce565c3802350e9dbc19d2beddca6d0788be87"),
    ("docs/selector_derivation_contract_required_render_product_implementation.md", "91d0feef6749a5b02be0f363428b2daaa7e440f185152276db4fbd790c5ed147"),
];
fn required_product_tuple_matches(observed: &[(&str,Option<&str>)]) -> bool {
    observed.len()==REQUIRED_PRODUCT_IMAGES.len() && REQUIRED_PRODUCT_IMAGES.iter().all(|(path,digest)|
        observed.iter().filter(|(p,_)|p==path).count()==1
        && observed.iter().any(|(p,d)|p==path && *d==Some(*digest)))
}
fn required_product_state(root: &Path) -> Result<bool, String> {
    let stage = writer_image(root, REST_WRITER_STAGE.0)?;
    let boundary_retention = edge_rest_custody::admits_stage(stage.as_deref());
    if boundary_retention {
        rest_retirement::validate_companion(root, stage.as_deref())?;
    }
    let observed = REQUIRED_PRODUCT_IMAGES.iter().map(|(path,_)|
        writer_image(root,path).map(|digest|(*path,digest))).collect::<Result<Vec<_>,_>>()?;
    let signalled = boundary_retention || observed.iter().zip(REQUIRED_PRODUCT_IMAGES).any(|((path,actual),(_,expected))|
        actual.as_deref()==Some(*expected) || (*path==REQUIRED_PRODUCT_IMAGES[1].0 && actual.is_some()));
    if !signalled { return Ok(false); }
    let refs=observed.iter().map(|(p,d)|(*p,d.as_deref())).collect::<Vec<_>>();
    let sister_feedback_retired = installed_sister_feedback_retirement(root)?;
    let exact_retired_product = sister_feedback_retired.is_some()
        && REQUIRED_PRODUCT_IMAGES.iter().all(|(path, digest)| {
            let expected = edge_rest_custody::expected_companion(path, digest, stage.as_deref());
            observed.iter().any(|(actual_path, actual_digest)| path == actual_path
                && actual_digest.as_deref().is_some_and(|actual| actual == expected
                    || (*path == REQUIRED_PRODUCT_IMAGES[0].0
                        && sister_feedback_retirement_bound_image(path, actual, sister_feedback_retired))))
        });
    if !(!boundary_retention && required_product_tuple_matches(&refs) || exact_retired_product) {
        return Err("RequiredRenderProduct requires its complete exact source-bound implementation; partial or drifted images are forbidden".into());
    }
    Ok(true)
}
fn required_product_bound_image(root: &Path, path: &str, digest: &str) -> Result<bool,String> {
    if bprime::bound_image(root, path, digest)? {
        return Ok(true);
    }
    if (path, digest) == INNER_ROLE_STAGE {
        let render = writer_image(root, INNER_ROLE_IMAGES[0].0)?;
        return interior_role_images(root, render.as_deref());
    }
    if REST_WRITER_IMAGES.contains(&(path, digest))
        || (path == REST_WRITER_STAGE.0 && rest_retirement::classify(Some(digest)).is_some()) {
        let render = writer_image(root, INNER_ROLE_IMAGES[0].0)?;
        return rest_writer_images_match(render.as_deref(), |p| writer_image(root, p));
    }
    if path == "src/pipeline_shards/pipeline_orchestrator_initial_render_stage.rs" && c3_stage::accepts(&read(root,path)?) {
        return Ok(true);
    }
    let stage = writer_image(root, REST_WRITER_STAGE.0)?;
    Ok(REQUIRED_PRODUCT_IMAGES.iter().any(|(p,d)| *p == path
        && edge_rest_custody::expected_companion(p, d, stage.as_deref()) == digest)
        && required_product_state(root)?)
}
fn required_product_transition(parent: &Path, child: &Path, class: &str) -> Result<(),String> {
    let before=required_product_state(parent)?;
    let after=required_product_state(child)?;
    if before && !after { return Err("RequiredRenderProduct admitted implementation cannot disappear".into()); }
    if !before && after && (class!="RefactorOnly"
        || !writer_identity(parent,"r1529","r1528","SscK2GovernanceRevisionKodex","KodexOnly")?
        || !writer_identity(child,"r1530","r1529","RequiredRenderProductRealization","RefactorOnly")?) {
        return Err("RequiredRenderProduct requires the exact admitted prerequisite parent and separate RefactorOnly successor".into());
    }
    Ok(())
}

pub(crate) fn validate_tree(root: &Path) -> Result<(), String> {
    if !installed(root) { return Ok(()); }
    validate_rest_writer_images(root)?;
    let writer_retired = writer_retirement_state(root)?;
    if metric_continuation_checkpoint_images_match(root, true)? {
        validate_metric_continuation_retired_authorities(root)?;
    }
    let sister_feedback_retired = if writer_retired { installed_sister_feedback_retirement(root)? } else { None };
    let bridge_observed = BRIDGE_TRANSPORT_SUCCESSORS.iter().map(|(path,_)|
        Ok((*path, crate::sha256::hex(&read(root,path)?)))).collect::<Result<Vec<_>,String>>()?;
    let bridge_refs = bridge_observed.iter().map(|(path,digest)|(*path,digest.as_str())).collect::<Vec<_>>();
    let bridge_complete = if writer_retired { false } else { bridge_transport_pair(&bridge_refs)? };
    for (path, expected) in SUCCESSORS {
        let digest = crate::sha256::hex(&read(root,path)?);
        let bridge_bound = bridge_complete && BRIDGE_TRANSPORT_SUCCESSORS.iter()
            .any(|(bound_path,bound_digest)|path==bound_path && digest==*bound_digest);
        let writer_bound = writer_retired && WRITER_RETIREMENT_IMAGES.iter().any(|(p,_,after)|p==path && after.is_some_and(|sha|sha==digest));
        if digest != *expected
            && !sister_feedback_retirement_bound_image(path, &digest, sister_feedback_retired)
            && !phrase_transport_successor(path, &digest) && !bridge_bound && !writer_bound && !required_product_bound_image(root, path, &digest)? {
            return Err(format!("Checkpoint58 exact prepared successor changed: {path}"));
        }
    }
    Ok(())
}
pub(crate) fn applies(parent: &Path, child: &Path) -> bool {
    installed(parent) || installed(child)
}
pub(crate) fn initial_render_retirement_dispatch_lines(
    parent: &Path,
    child: &Path,
    source_path: &str,
    contract_path: &str,
) -> Result<&'static [&'static str], String> {
    rest_retirement::removed_adoption_controls(parent, child, source_path, contract_path)
}
pub(crate) fn validate_transition(parent: &Path, child: &Path, class: &str) -> Result<(), String> {
    rest_retirement::validate_transition(parent, child, class)?;
    edge_rest_custody::validate_transition(parent, child, class)?;
    binding_report_ir9::validate_transition(parent, child, class)?;
    bprime::validate_transition(parent, child, class)?;
    required_product_transition(parent,child,class)?;
    writer_retirement_transition(parent,child,class)?;
    let sister_feedback_before = sister_feedback_retirement_images_match(parent)?;
    let sister_feedback_after = sister_feedback_retirement_images_match(child)?;
    if sister_feedback_before && !sister_feedback_after {
        return Err("Checkpoint58 SisterFeedbackBeam retirement cannot revert".into());
    }
    if !sister_feedback_before && sister_feedback_after {
        validate_sister_feedback_retirement_transition(parent, child, class)?;
    }
    let metric_before = metric_continuation_checkpoint_images_match(parent, true)?;
    let metric_after = metric_continuation_checkpoint_images_match(child, true)?;
    if metric_before && !metric_after {
        return Err("Checkpoint58 metric continuation cutover cannot revert".into());
    }
    if !metric_before && metric_after {
        validate_metric_continuation_checkpoint_transition(parent, child, class)?;
    }
    let before=installed(parent);let after=installed(child);
    if before && !after { return Err("Checkpoint58 prepared event cannot disappear".into()); }
    if !before && after {
        if class!="RefactorOnly" { return Err("Checkpoint58 requires exact RefactorOnly successor".into()); }
        let identity=String::from_utf8(read(parent,"ZIP_KIND.txt")?).map_err(|error| error.to_string())?;
        if identity!="kind=EtuSchlopfTake\nversion=0.10.1839\nrevision=r1459\nname=SscK2GovernanceRevisionKodex\nparent_revision=r1458\nchange_class=KodexOnly\n" {
            return Err("Checkpoint58 requires exact accepted r1459 parent identity".into());
        }
        let child_identity=String::from_utf8(read(child,"ZIP_KIND.txt")?).map_err(|error| error.to_string())?;
        if child_identity!="kind=EtuSchlopfTake\nversion=0.10.1839\nrevision=r1460\nname=FinalNotationCheckpointPrepareBeforeWrite\nparent_revision=r1459\nchange_class=RefactorOnly\n" {
            return Err("Checkpoint58 requires exact r1460 successor identity".into());
        }
        let declared=String::from_utf8(read(child,"src/build_gate/take_change_class.txt")?).map_err(|error| error.to_string())?;
        let paths=declared.lines().filter_map(|line| line.strip_prefix("change="))
            .filter_map(|line| line.split('|').nth(1)).map(str::to_owned).collect();
        if !exact_changed_paths(&paths) { return Err("Checkpoint58 complete changed-path set differs".into()); }
        for (path, expected) in PARENTS {
            if crate::sha256::hex(&read(parent,path)?)!=*expected {
                return Err(format!("Checkpoint58 original parent changed: {path}"));
            }
        }
        if parent.join(MARKER).exists() { return Err("Checkpoint58 marker already present".into()); }
    }
    validate_tree(child)
}
pub(crate) fn exact_changed_paths(paths: &std::collections::BTreeSet<String>) -> bool {
    let expected=SUCCESSORS.iter().map(|(path,_)| (*path).to_owned())
        .chain(["ZIP_KIND.txt".to_owned()]).collect();
    paths==&expected
}

const WRITER_RETIREMENT_IMAGES: &[(&str, Option<&str>, Option<&str>)] = &[
    ("ZIP_KIND.txt", Some("5a2d136c3d16503fa4fe44e3ffb03d59c25de0989496f352ed0301bacd5c0fa5"), Some("9e61f2e71efa67aa3c65144bbd573de1a28efd5ebc2396b70acdfdfebceb6702")),
    ("docs/four_beam_writer_retirement_r1487.md", None, Some("6872d752b5ce5448c66d7d1ad3f3310f10abadaa66bc93bc320bbb858bb037f7")),
    ("src/audit_only/notation_voice_pre_serialization_constraint_closure_audit.rs", Some("dc36b7eae7f169210510c058c3cdc2def0f29342adff9c4bc88ee83e080943cc"), Some("c096470040b83d86057852f8765719e11e961d9f50204baf94ba01dde0720647")),
    ("src/audit_only/writer_trace.rs", Some("c6fbee8957b3402ac351069c34120bdfe75c020b80a95c355bbfb23c4a0c5700"), Some("41213f6830d5190eb02b5c14e6e3a8aecf8299a36d754c9a58a0a1e78e63e06f")),
    ("src/build_gate/destructive_transformation_exclusions_v1.tsv", Some("a5b3fc6b277de4ff5aab555fc89e80f46f81bb2d379ea7c9d20712c9a1c2ee2b"), Some("8b9da465f15e0aa5c533508afb2b6c34f22df8e2e0be5baf192c8b4de7eaf89f")),
    ("src/build_gate/destructive_transformation_surface_baseline_v1.tsv", Some("2b4824a188c380c4fe03bd66a9c8628c564ed1b72b5fe67020d505100f548999"), Some("ed4d144dbdd424e2360d40b7c05b96fc02a9f203e3be77ee983aa573183a36de")),
    ("src/build_gate/render_legacy_selection_v1.tsv", Some("664b86a3dba3aa08fdfb5138eebc6122a1d5e126555bc6ffb119c72502c51032"), Some("6513dd0667439ed2e82a9a99ab03b6885e9744a15ddc011f9bb44cf2859962d9")),
    ("src/build_gate/render_origins_v1.tsv", Some("c2702e3971d92c247c5789a3750bb1a3c154011cd1133445fdc7f3c7f7e959c8"), Some("625d59e3ba5b4f0db25ada01ff6ec7d8c5076b610a424a33cebfda9917eeb767")),
    ("src/build_gate/ssc_containment_envelopes_v1.tsv", Some("535fcedabf3a867c28d732f15722cd843a26d219eb48ffdd157bbd25033825f9"), Some("bf48f878e4aafb71f257bbe5b599e01b9110d26125604525e16973246dea9c4c")),
    ("src/build_gate/ssc_proof_bundle_preserving_direction_contract_v1.txt", Some("d21581d8f3bb59d67be1e6225ad8c0ebd6b9959b56fc6010e2b4ce4b753b1355"), Some("bffcacd603c36eae35c082b90325fc0fb32866df23bf6fe1639880f299a73901")),
    ("src/master_state_identity.rs", Some("49a9757503c5ff6ede3ce7308f1bd07c013fcdf8f49f2264183a89979cbc8932"), Some("e3244aba7b97d3bc2baaaf9b6212469231ed5cc13b0b678bd5af8e553301b7ed")),
    ("src/master_state_identity/render_lineage.rs", Some("f06c4704e15a8a5bcdf133acd938274a7c0d72060a4a3a34f7cb7b8de605d628"), Some("5afa9340a021e5561806a6765bd8f7448e8ed66d6cfa76f969547c967c266928")),
    ("src/master_state_identity/tests.rs", Some("5f76922456d7ce8e10f2a9509a07363e912c890bb4a1cec628a6eec0d7e10899"), Some("0aafb3438d9019539f2ed6292b55929ba25d3eb40f878da3edd3e0c4a897c79d")),
    ("src/pipeline_shards/composer_beam_candidate_materialization_core.rs", Some("998def5996a6421a6e88695947eeb493f6bdef4208ced5daed7699315c97c064"), Some("23d6e97c2e4cf3efb96aa51fe833f40c5d8c10c261e778b1ccbb49814dfc4002")),
    ("src/pipeline_shards/composer_metric_beam_planning_core.rs", Some("05ab121313089f9cb0bb2e6965da0b54bd459396a5d8c73b993d77a6e26542a0"), Some("64e9cb5ac42c3b5ca59cb61bd2b479a98da00ef1377a31c2205b154530bc162c")),
    ("src/pipeline_shards/composer_recovery_octave_beam_export_tail.rs", Some("a0d39f17e679050e3d524d2ee382800c9d7fc763cece3928d303e4dac923e9af"), Some("b02ec606893c2ab12c3431bca17eb7a516ad8e515397dcecb6b389195107c94f")),
    ("src/pipeline_shards/final_report_projection_owner.rs", Some("1d65b3e78bfc96db47bbbaf7ee9c5cc991b8bfcd8b792d8a0bd27ca30de5afe8"), Some("7ebf6a940617c1fb499fc5cda175fb641842a9c83dd53b26196863fbd9e5b7f0")),
    ("src/pipeline_shards/lower_dual_edge_beat_beam_continuity_repair.rs", Some("74de06586f3e902904e6aea64c5fe75ab2f96bb6a7ffbde9d839199f68befb56"), Some("c08fdb1307cdaf0fdcbbb664dc33d48d6fc71dcea553fd3fdf57a4b6c2476d35")),
    ("src/pipeline_shards/pipeline_orchestrator_final_notation_support.rs", Some("b96623d3f09f026acd026aed1e22afb885b230b0b53b8344275763b1ba29a26b"), Some("45881d2ad13012e1a809eeab8fa1d06cda2b75024e441f16975ea9333f81c9b2")),
    ("src/pipeline_shards/pipeline_orchestrator_metric_final_notation_stage.rs", Some("85150dd6972d0f21e2660bd4fe99151f985893de270f4ee96a5b2724129154d2"), Some("b10cdbed4f48e880010499acc958b3de17ae1ae9621e72046d2b6703c4e41647")),
    ("src/pipeline_shards/pipeline_orchestrator_release_report_exit_stage.rs", Some("9bff3ee977aa56743b8e7b785db63c155cd3c473f76c7428f72413c764d8d142"), Some("fab6af93c2761a17e42f685f5a36df6a8e3fe981797ed6ca157869edca8ee908")),
    ("src/ssc_evidence_proof.rs", Some("5540cfc75db0f398ed3a3879c5ec35f688563248f9ed10daea354c0898436064"), Some("847b5dbd6cb0f4934c9dc5ade0eada97dc0aa375d797825adf519e7f8c6c0478")),
    ("src/structural_write_authority/beam_plan.rs", Some("b0c675533e51b066f172cfc74a8ae212123caff1af6795f275f7dde88654f5a3"), Some("c6603385567752a60c3bf611af52d625331d15a26560b9de5d6e3b9af97d8c46")),
    ("src/structural_write_authority/final_complete_beat_primary_beam_continuity.rs", Some("740df2ca65178dc8a9e7f8906e18b1f353b9547699021ae252fc4e51bbda7667"), None),
    ("src/structural_write_authority/gould_metric_beam_authorized_writer.rs", Some("d90127369670ce8aed2f958eea591a7056d66b3e7f9a9d3e731d88efc8dd9106"), None),
    ("src/structural_write_authority/gould_metric_beam_central_authorization.rs", Some("0249acf5d558c9f3f6bae08a02e493cce0205d3e07bf07c42195028c6ced3c0f"), None),
    ("src/structural_write_authority/gould_metric_beam_detector.rs", Some("a47b518ee079a98a833c85e1228cad1ec6462976278de2928541c7961ebbf8a4"), None),
    ("src/structural_write_authority/master_adoption/render_adopted_state.rs", Some("9f8bb3e6d95b0d8af3a2bf7829a1d32647e23d0cf9092b0a2f812e39821920c7"), Some("3d1cb04f1bc935ef1ef596d85b97855d32fff57f8780c5490d0c9355ca38f7ed")),
    ("src/structural_write_authority/master_adoption/render_adopted_state_tests.rs", Some("72f719c5e267b43d1b2b865af274da6f96c9fb127d2b6fce56dde63ac90267e1"), Some("6269191178e9aa9577cc7aae1760fcb3f4e35a61ae4376ff3cca18ef5f03b9a7")),
    ("src/structural_write_authority/materialization_verifier.rs", Some("16698cdab435fc425e320ca49680bde6a7a61e70d318e6537772bcd9ad9b2c50"), Some("d7c688ba68ab88fb765b23eaa110d1738c2e4aae05b20586016421cc0958a8ce")),
    ("src/structural_write_authority/metric_sovereign_caller_tests.rs", Some("7de7f9d1ca42d677e3a4ba95ce497a66f6f47dbc339c21373f6ef0742d326c28"), Some("65025ee9279e263c1cbe5272d3a2b79393ebd28bce9c836417baeb493667d200")),
    ("src/structural_write_authority/mod.rs", Some("b4035a8ad5c0b35e934e6aef38d737863238a7d4f19a2877a25d537bde98ed68"), Some("bd63d4abfc4821c026d075e5f3b35647a7ffb566f7c4a1650235bdd37631cb1d")),
    ("src/structural_write_authority/orchestrator_artifact_sink_authority.rs", Some("469e9fea533c47196cbdef1bff8e20d56f3d2bdd6a71f9a7d5daa520cf0fe0e7"), Some("6465337b6aa6f832f6f410ed6028550497c5837a06b874cb0ba2d468e5bca40b")),
    ("src/structural_write_authority/renderer_direction_relocation_writer_boundary.rs", Some("b5db2222a5d17bf3a505f3ba812acc2c82d14bc92bfc7791b85f09607fe0577d"), Some("406adcfedd2a641c48893d8daee65d770885fc7fd3a501ec0a020974c1f7b105")),
    ("src/structural_write_authority/ssc_proof_bundle_tests.rs", Some("af26683cce3c935f73d75abfde26ad5a959ddc459d86f0dbd51f4430416f5ef7"), Some("3cf8fb26d7b536b3dbcaf6620a1c3fe512aff04d0d558f64c676b7360d5422b8")),
    ("tests/support/bridge_frozen_voice_compatibility.rs", Some("922bc9fb9e3a5cace7eb1b165360e2dba4a33fe62ce1a17022e689f92fec6a60"), Some("f41d698a58caa0ccfebd86cc8e0bea08a4a4c2913bde20d53dc1f147c1875a08")),
    ("tests/support/render_authority/m1_real_lower_candidate_receipt_and_checkpoint_commit.rs", Some("039fe9c3eb4d1513bcd2e1bb679766afa1d86eeb36a48b81e8dd0d9f98a32695"), None),
    ("tests/support/render_authority/m3_actual_closure_receipt_and_checkpoint_commit.rs", Some("cc7e3b5641ab5aebb886c8d7bd0ec28be637ff8f6a5c7fc1dfe33437a4870c42"), None),
    ("tests/support/same_beat_existing_beam_edge_protection.rs", Some("52b29488e032e24cbed5e898cfb4f739d0d32c5a673455908a5e54273f97af4d"), Some("cdd14a6ea760f1dcd02bd0698f2d26b10af4e2c9a959e261aef572fc853997f7")),
 ];
const WRITER_RETIREMENT_ANCHOR_LINES: &[(&str, &str)] = &[
    ("const _: () = assert!(RENDER_ORIGINS_V1_FNV1A64 == 0x1a478383a778765a || RENDER_ORIGINS_V1_FNV1A64 == 0x81e20fee4cbb052b);", "const _: () = assert!(RENDER_ORIGINS_V1_FNV1A64 == 0xc0dbba030b26e185);"),
    ("const _: () = assert!(RENDER_LEGACY_SELECTION_V1_FNV1A64 == 0x3809ad499de8a062);", "const _: () = assert!(RENDER_LEGACY_SELECTION_V1_FNV1A64 == 0x5621ccf7cc7b1977);"),
    ("const _: () = assert!(DESTRUCTIVE_TRANSFORMATION_EXCLUSIONS_V1_FNV1A64 == 0xc8fefaa66e688b64);", "const _: () = assert!(DESTRUCTIVE_TRANSFORMATION_EXCLUSIONS_V1_FNV1A64 == 0x2fa140d9eaee8d66);"),
    ("const _: () = assert!(DESTRUCTIVE_TRANSFORMATION_SURFACE_BASELINE_V1_FNV1A64 == 0x0bb8e11dacf3320d);", "const _: () = assert!(DESTRUCTIVE_TRANSFORMATION_SURFACE_BASELINE_V1_FNV1A64 == 0xcc02d2ddd91aa3dc);"),
    ("const _: () = assert!(fnv1a64(K2_PROOF_BUNDLE_CONTRACT_BYTES) == 0xfa91f33dcf980c19);", "const _: () = assert!(fnv1a64(K2_PROOF_BUNDLE_CONTRACT_BYTES) == 0x882ee2ee2c665196);"),
 ];
const WRITER_RETIREMENT_ANCHOR: &str = "src/identity_gate_trust_anchor.rs";
fn writer_image(root: &Path, path: &str) -> Result<Option<String>, String> {
    match std::fs::read(root.join(path)) {
        Ok(bytes) => Ok(Some(crate::sha256::hex(&bytes))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("Checkpoint58 writer retirement {path}: {error}")),
    }
}
fn writer_tuple_matches(observed: &[(&str,Option<&str>)], successor: bool) -> bool {
    let expected=WRITER_RETIREMENT_IMAGES.iter().filter(|(p,_,_)|*p!="ZIP_KIND.txt").collect::<Vec<_>>();
    observed.len()==expected.len() && expected.iter().all(|(path,before,after)|
        observed.iter().filter(|(p,_)|p==path).count()==1
        && observed.iter().any(|(p,sha)|p==path && sha==if successor { after } else { before }))
}
fn writer_images_match(root: &Path, successor: bool) -> Result<bool, String> {
    let observed=WRITER_RETIREMENT_IMAGES.iter().filter(|(p,_,_)|*p!="ZIP_KIND.txt")
        .map(|(p,_,_)|Ok((*p,writer_image(root,p)?))).collect::<Result<Vec<_>,String>>()?;
    let refs=observed.iter().map(|(p,sha)|(*p,sha.as_deref())).collect::<Vec<_>>();
    Ok(writer_tuple_matches(&refs,successor))
}
// r1488: tokens of the retired authority (sinks, branch/fork, mints, descriptors,
// entry points). After installation they must stay absent from every runtime source.
const WRITER_RETIREMENT_ABSENT: &[&str] = &[
    "StructuralLowerBeam", "LowerBeeQueenBeam", "GouldMetricBeamCommit", "FinalCompleteBeat", "FinalNotationB2",
    "FinalCompleteBeatPreservingMint", "GouldMetricBeamPreservingMint", "ScorewideMetricBeamPreservingMint",
    "StructuralBeamClosurePreservingMint", "FINAL_COMPLETE_BEAT_PRESERVING", "GOULD_METRIC_BEAM_PRESERVING",
    "SCOREWIDE_METRIC_BEAM_PRESERVING", "STRUCTURAL_BEAM_CLOSURE_PRESERVING",
    "materialize_final_complete_beat_primary_beam_plan_authorized", "apply_authorized_gould_metric_beam_write",
    "commit_verified_gould_metric_beam_candidate", "build_gould_central_write_authority_cutover",
    "resolve_scorewide_metric_beam_continuity_candidates", "materialize_lower_metric_beam_continuity_candidate",
    "close_structural_beam_gestures", "write_structural_lower_beam_checkpoint_authorized",
    "write_lower_bee_queen_beam_checkpoint_authorized",
];
// Paths whose retired image stays exact after installation: the six closed kodex data
// tables and the files that were already exact Checkpoint58 successors before r1486.
fn writer_retirement_exact_after_installation(path: &str) -> bool {
    path.starts_with("src/build_gate/") || SUCCESSORS.iter().any(|(p,_)|*p==path)
}
// This reviewed successor removes the SisterFeedbackBeam sink from production.
const SISTER_FEEDBACK_RETIREMENT_IMAGES: &[(&str, &str)] = &[
    ("src/structural_write_authority/master_adoption/render_adopted_state.rs", "b5500a96005251c266d89484e2aaacac1895cb8e7e0c6d0eaf39f64350e09747"),
    ("src/structural_write_authority/mod.rs", "70d2b9588d16d56d21aefca321cba7609e8e1d56c8096033652e62e639429571"),
    ("src/structural_write_authority/orchestrator_artifact_sink_authority.rs", "0b88aaaef7740312c1617797b80fc172b34adf5a20ce2eeec61599a2e9d2fc54"),
];

// The protected part of the r1642 cutover. Remaining runtime sources are
// subject to the normal diff, owner, and selector gates.
const METRIC_CONTINUATION_CHECKPOINT_IMAGES: &[(&str, &str, &str)] = &[
    ("src/structural_write_authority/master_adoption/render_adopted_state.rs", "5c5906371898fbe88a380546345e3f1967ba37c9beaca2defc8485f5220a9b09", "26b7b3b5fbc42662053a071c2847e4020037d31dcb704103c3b449dd06c29267"),
    ("src/structural_write_authority/mod.rs", "bd63d4abfc4821c026d075e5f3b35647a7ffb566f7c4a1650235bdd37631cb1d", "0c23dd43abc497bfe92e88a2a1faeaae14efbc742e5b9b6d0428b85136386016"),
    ("src/structural_write_authority/orchestrator_artifact_sink_authority.rs", "6465337b6aa6f832f6f410ed6028550497c5837a06b874cb0ba2d468e5bca40b", "f726d2369c953c2b069ec05fcbe536e1fa6694771eecedd39d6008ab529adc77"),
    ("src/build_gate/ssc_containment_envelopes_v1.tsv", "bf48f878e4aafb71f257bbe5b599e01b9110d26125604525e16973246dea9c4c", "c119d64268eedf92f9c982447b9fd936c2d97010600f00bc3c53733c1672a602"),
];

// The cursor gate recognizes the exact IR16 call. Checkpoint58 binds that call
// and its original writer to the same authenticated role reader and transport.
// The existing retired authorities and all sibling bindings remain mandatory.
const INNER_ROLE_STAGE: (&str, &str) = ("src/pipeline_shards/pipeline_orchestrator_initial_render_stage.rs", "48845aa41965007fd114733c99c944f450b8ec9a9dcb62a4999956e37f836bc2");
const INNER_ROLE_IMAGES: &[(&str,&str)] = &[
    ("src/structural_write_authority/master_adoption/render_adopted_state.rs", "d070fa9f8f052c4cc2ac7f0189ee0f2d7be3a6a1545a04f59b93878f0198aa38"),
    ("src/master_state_identity/render_lineage.rs", "fc53c4b0c5a7b387968794ea7b50b832dec1b1cc39c2ed4d4d71595d221a9e60"),
    ("src/master_state_identity/interior_role_render.rs", "4cd654087debbf18c35a2c64d558dcc5519cd9cd45cb483d65860942b1412674"),
    ("src/structural_write_authority/master_adoption/adopted_state.rs", "7cc5ad4f27cfe9126c6cf5032bab1a31bc2821849e4c016028def6c6bbe3d98d"),
    ("src/owned_rhythmic_continuation.rs", "eb38bfafe05717d986499739530881a980c44126b6e8c491514481c885e04a97"),
    ("src/owned_interior_role.rs", "3353198af7c02e782adb7c9dfad86a2a67f73fc57e2d43543df194d8d3f8856e"),
    ("src/rhythmic_representation_transport.rs", "8fc69f444e73d5cbb528a02081b7de4ef2ea97ea32904c676a562b39eee8685c"),
    ("docs/selector_derivation_contract_owned_inner_rest_role.md", "55a52916a2619f9a7923bc059753b921d4c9754eee3a5fa87c58418fb48a031d"),
    INNER_ROLE_STAGE,
    ("src/structural_write_authority/staff_voice_rest_glyph_topology_tail_receipt_ownership.rs", "eedc141cf004f7d848dc587a4e065e6f885ccc3cd3cabe808892eb94cf52da3e"),
];
// The final-layout reader uses the signed E007 copy and phrase plan. Its
// partner follows the received rhythmic roots across emitted fragments.
// Both images form one successor. The other eight IR16 dependencies stay exact.
const FINAL_LAYOUT_ROLE_READERS: &[(&str, &str)] = &[
    ("src/master_state_identity/interior_role_render.rs", "6a37a090210319c7bf1b7030f32ddea7be63970bb473ca4cccb5ebea60d8e15f"),
    ("src/owned_interior_role.rs", "4e32b76e9e7322018ed7457ebdfec0743657db6644fc114a76c66282fc9bf730"),
];

// The complete signed successor adds read-only custody to IR17 and B3.
// The changed call sites and their unpinned reader and owner counterparts
// must match this tuple. Every unchanged IR16 participant stays bound.
const REST_WRITER_STAGE: (&str, &str) =
    ("src/pipeline_shards/pipeline_orchestrator_initial_render_stage.rs", "ecb9eb3b6d23907892639f639cd31f3adf5689a0a7a053087b7da5db2e4b0ec8");
const REST_WRITER_IMAGES: &[(&str, &str)] = &[
    REST_WRITER_STAGE,
    ("src/master_state_identity/interior_role_render.rs", "e15e03486247badc0d924cc6d3a59318b3bf4dfdef492725913022259955e7fa"),
    ("src/pipeline_shards/pipeline_orchestrator_final_notation_support.rs", "b22d886a34a530bf6baf644df0d7955fadccf78e2860819492e2a1faabb07d4a"),
    ("src/pipeline_shards/staff_voice_rest_glyph_topology_tail.rs", "675163e8624d9a7cd7896414d5375c839fd8c9c31313607ba4ba0375cb95fdb7"),
    ("src/structural_write_authority/master_adoption/render_adopted_state.rs", "828c7e88a6c209d3acf58d2265b2dc2674a6974cf747327c0ebdfe7697b42ef7"),
    ("src/structural_write_authority/render_polish_hidden_rest_readability_tail_receipt_ownership.rs", "01c50a6341e565c40e61b7367dacc3a7313a972512165bc2d6a0e2bf65b53eeb"),
];

fn match_interior_role_images(
    digest: Option<&str>, mut observed: impl FnMut(&str) -> Result<Option<String>, String>,
) -> Result<bool, String> {
    if digest != Some(INNER_ROLE_IMAGES[0].1) { return Ok(false); }
    let mut original = true;
    let mut with_final_layout = true;
    for &(path, expected) in &INNER_ROLE_IMAGES[1..] {
        let actual = observed(path)?;
        let successor = FINAL_LAYOUT_ROLE_READERS.iter().find(|&&(changed, _)| changed == path)
            .map_or(expected, |&(_, digest)| digest);
        original &= actual.as_deref() == Some(expected);
        with_final_layout &= actual.as_deref() == Some(successor);
        if !original && !with_final_layout { return Ok(false); }
    }
    Ok(original || with_final_layout)
}

fn rest_writer_images_match(
    render_digest: Option<&str>,
    mut observed: impl FnMut(&str) -> Result<Option<String>, String>,
) -> Result<bool, String> {
    let render_path = INNER_ROLE_IMAGES[0].0;
    let render = REST_WRITER_IMAGES.iter().find(|&&(path, _)| path == render_path);
    if !render.is_some_and(|&(_, digest)| Some(digest) == render_digest) {
        return Ok(false);
    }
    let stage = observed(REST_WRITER_STAGE.0)?;
    if stage.as_deref() != Some(REST_WRITER_STAGE.1)
        && rest_retirement::classify(stage.as_deref()).is_none() {
        return Ok(false);
    }
    let bprime = bprime::complete_runtime(stage.as_deref(), &mut observed)?;
    let binding_report = if bprime {
        true
    } else if edge_rest_custody::admits_ir14_successor(stage.as_deref()) {
        let Some(report) = binding_report_ir9::binding_report_readers(&mut observed)? else {
            return Ok(false);
        };
        report
    } else {
        false
    };
    let unchanged_roles = INNER_ROLE_IMAGES.iter().copied()
        .filter(|(path, _)| !REST_WRITER_IMAGES.iter().any(|(changed, _)| changed == path))
        .map(|(path, historical)| {
            let digest = FINAL_LAYOUT_ROLE_READERS.iter().find(|&&(changed, _)| changed == path)
                .map_or(historical, |&(_, digest)| digest);
            (path, digest)
        });
    for (path, digest) in REST_WRITER_IMAGES.iter().copied().chain(unchanged_roles) {
        if path == render_path || path == REST_WRITER_STAGE.0 {
            continue;
        }
        let actual = observed(path)?;
        let expected = if bprime {
            bprime::expected_stable_image(path, actual.as_deref())
        } else if binding_report {
            binding_report_ir9::report_reader_image(path)
        } else {
            None
        }.unwrap_or_else(|| edge_rest_custody::expected_companion(path, digest, stage.as_deref()));
        if actual.as_deref() != Some(expected) {
            return Ok(false);
        }
    }
    if let Some((path, digest)) = edge_rest_custody::release_exit_image(stage.as_deref())
        && observed(path)?.as_deref() != Some(digest) {
        return Ok(false);
    }
    if edge_rest_custody::admits_stage(stage.as_deref())
        && !rest_retirement::ir14_companions_match(stage.as_deref(), observed)? {
        return Ok(false);
    }
    Ok(true)
}

fn validate_rest_writer_images(root: &Path) -> Result<(), String> {
    let stage = writer_image(root, REST_WRITER_STAGE.0)?;
    rest_retirement::validate_companion(root, stage.as_deref())?;
    let mut signalled = rest_retirement::classify(stage.as_deref()).is_some();
    for (path, digest) in REST_WRITER_IMAGES {
        signalled |= writer_image(root, path)?.as_deref() == Some(*digest);
    }
    if signalled {
        let render = writer_image(root, INNER_ROLE_IMAGES[0].0)?;
        if !rest_writer_images_match(render.as_deref(), |p| writer_image(root, p))? {
            return Err("Checkpoint58 rest writer requires its complete exact custody tuple".into());
        }
    }
    Ok(())
}

fn interior_role_images(root: &Path, digest: Option<&str>) -> Result<bool, String> {
    Ok(match_interior_role_images(digest, |path| writer_image(root, path))?
        || rest_writer_images_match(digest, |path| writer_image(root, path))?)
}

fn metric_continuation_checkpoint_images_match(root: &Path, successor: bool) -> Result<bool, String> {
    for (path, before, after) in METRIC_CONTINUATION_CHECKPOINT_IMAGES {
        let expected = if successor { after } else { before };
        let actual = writer_image(root, path)?;
        let expression_successor = successor && *path == "src/structural_write_authority/mod.rs"
            && matches!(actual.as_deref(), Some("ea24a8bb1944bb4c5f52fb28218d7c387d3d48c050b89047385a4b9b65d5742e" | "d3075cd8f2a161599d76201159c0aa61140170429c0adfc2a989039516e37863"));
        let role_successor = successor && *path == INNER_ROLE_IMAGES[0].0
            && interior_role_images(root, actual.as_deref())?;
        if actual.as_deref() != Some(*expected) && !expression_successor && !role_successor {
            return Ok(false);
        }
    }
    Ok(true)
}

#[derive(Clone, Copy)]
enum SisterFeedbackRetirementImages {
    Historical,
    MetricContinuation,
    MetricInteriorRole,
    MetricInteriorRestWriter,
}

fn installed_sister_feedback_retirement(root: &Path) -> Result<Option<SisterFeedbackRetirementImages>, String> {
    if sister_feedback_retirement_images_match(root)? {
        return Ok(Some(SisterFeedbackRetirementImages::Historical));
    }
    if metric_continuation_checkpoint_images_match(root, true)? {
        let render = writer_image(root, INNER_ROLE_IMAGES[0].0)?;
        let kind = if rest_writer_images_match(render.as_deref(), |p| writer_image(root, p))? {
            SisterFeedbackRetirementImages::MetricInteriorRestWriter
        } else if render.as_deref() == Some(INNER_ROLE_IMAGES[0].1) {
            SisterFeedbackRetirementImages::MetricInteriorRole
        } else { SisterFeedbackRetirementImages::MetricContinuation };
        return Ok(Some(kind));
    }
    Ok(None)
}

fn sister_feedback_retirement_images_match(root: &Path) -> Result<bool, String> {
    for (path, expected) in SISTER_FEEDBACK_RETIREMENT_IMAGES {
        if writer_image(root, path)?.as_deref() != Some(*expected) {
            return Ok(false);
        }
    }
    Ok(true)
}

fn sister_feedback_retirement_bound_image(path: &str, digest: &str, installed: Option<SisterFeedbackRetirementImages>) -> bool {
    match installed {
        Some(SisterFeedbackRetirementImages::Historical) => SISTER_FEEDBACK_RETIREMENT_IMAGES.iter()
            .any(|(bound_path, bound_digest)| *bound_path == path && *bound_digest == digest),
        Some(SisterFeedbackRetirementImages::MetricInteriorRole)
            if path == INNER_ROLE_IMAGES[0].0 && digest == INNER_ROLE_IMAGES[0].1 => true,
        Some(SisterFeedbackRetirementImages::MetricInteriorRestWriter)
            if REST_WRITER_IMAGES.contains(&(path, digest)) => true,
        Some(SisterFeedbackRetirementImages::MetricContinuation
            | SisterFeedbackRetirementImages::MetricInteriorRole
            | SisterFeedbackRetirementImages::MetricInteriorRestWriter) => METRIC_CONTINUATION_CHECKPOINT_IMAGES.iter()
            .any(|(bound_path, _, after)| *bound_path == path && *after == digest)
            || (path == "src/structural_write_authority/mod.rs"
                && matches!(digest, "ea24a8bb1944bb4c5f52fb28218d7c387d3d48c050b89047385a4b9b65d5742e" | "d3075cd8f2a161599d76201159c0aa61140170429c0adfc2a989039516e37863")),
        None => false,
    }
}

fn writer_installed_images_match(root: &Path) -> Result<bool, String> {
    let sister_feedback_retired = installed_sister_feedback_retirement(root)?;
    for (path, _, after) in WRITER_RETIREMENT_IMAGES {
        if *path == "ZIP_KIND.txt" || path.starts_with("docs/") { continue; }
        let actual = writer_image(root,path)?;
        let bound = after.is_none() || writer_retirement_exact_after_installation(path);
        if bound && actual.as_deref() != *after {
            let product_bound = match actual.as_deref() {
                Some(digest) => sister_feedback_retirement_bound_image(path, digest, sister_feedback_retired)
                    || required_product_bound_image(root,path,digest)?,
                None => false,
            };
            if !product_bound { return Ok(false); }
        }
    }
    Ok(true)
}
pub(crate) fn writer_retirement_state(root: &Path) -> Result<bool, String> {
    // Content defines the state; metadata alone never grants authority. The signal is
    // unchanged from r1486: any exact retired source/data image. The six closed kodex
    // tables keep that image permanently, so the signal survives later living changes.
    let mut signalled = false;
    for (path, before, after) in WRITER_RETIREMENT_IMAGES {
        if path.starts_with("src/") && before != after && after.is_some()
            && writer_image(root,path)?.as_deref() == *after { signalled = true; break; }
    }
    if !signalled { return Ok(false); }
    // r1488: the installed retirement binds the closed kodex data, the six absences and the
    // earlier Checkpoint58 successors exactly, and keeps the retired authority absent. Other
    // living runtime files are no longer frozen to their r1487 bytes; their ordinary gates apply.
    // The first transition r1486 -> r1487 still demands the complete tuple (see below).
    if !writer_installed_images_match(root)? {
        return Err("Checkpoint58 writer retirement requires the exact retired kodex data, absences and Checkpoint58 successors; partial/mixed/drifted images are forbidden".into());
    }
    super::absent(&super::runtime_sources(root)?, WRITER_RETIREMENT_ABSENT)?;
    Ok(true)
}
fn writer_anchor_successor(before: &str, after: &str) -> bool {
    let mut expected = before.to_owned();
    for (old, new) in WRITER_RETIREMENT_ANCHOR_LINES {
        // Match complete lines, once each. Unrelated literals and every other byte
        // remain parent-owned, including all validator pins installed by r1486.
        let old = format!("{old}\n");
        if expected.lines().filter(|line| *line == old.trim_end_matches('\n')).count()!=1 { return false; }
        expected = expected.replacen(&old, &format!("{new}\n"), 1);
    }
    expected == after
}
fn writer_identity(root: &Path, revision: &str, parent: &str, name: &str, class: &str) -> Result<bool,String> {
    Ok(read(root,"ZIP_KIND.txt")? == format!("kind=EtuSchlopfTake\nversion=0.10.1839\nrevision={revision}\nname={name}\nparent_revision={parent}\nchange_class={class}\n").as_bytes())
}
pub(crate) fn writer_retirement_transition(parent: &Path, child: &Path, class: &str) -> Result<bool,String> {
    let before = writer_retirement_state(parent)?;
    let after = writer_retirement_state(child)?;
    if before && !after { return Err("Checkpoint58 writer retirement cannot revert".into()); }
    if before { return Ok(false); }
    if !after { return Ok(false); }
    if !writer_images_match(child,true)? {
        return Err("Checkpoint58 writer retirement requires the complete exact successor; partial/mixed/drifted images are forbidden".into());
    }
    if class != "GovernedChange" || !writer_images_match(parent,false)?
        || !writer_identity(parent,"r1486","r1485","SscK2GovernanceRevisionKodex","KodexOnly")?
        || !writer_identity(child,"r1487","r1486","FourBeamWriterRetirement","GovernedChange")? {
        return Err("Checkpoint58 writer retirement requires the exact r1486 parent and GovernedChange r1487 child".into());
    }
    let before = String::from_utf8(read(parent,WRITER_RETIREMENT_ANCHOR)?).map_err(|e|e.to_string())?;
    let after = String::from_utf8(read(child,WRITER_RETIREMENT_ANCHOR)?).map_err(|e|e.to_string())?;
    if !writer_anchor_successor(&before,&after) { return Err("Checkpoint58 writer retirement anchor must be the exact parent-derived successor".into()); }
    writer_retirement_manifest_paths(child)?;
    Ok(true)
}
pub(crate) fn writer_retirement_bound_path(parent: &Path, child: &Path, path: &str, class: &str) -> bool {
    (path == WRITER_RETIREMENT_ANCHOR || WRITER_RETIREMENT_IMAGES.iter().any(|(p,_,_)|*p==path))
        && writer_retirement_transition(parent,child,class)==Ok(true)
}
pub(crate) fn writer_retirement_kodex_surface(path: &str) -> bool {
    // The Take path gate must independently prove the complete parent-bound
    // transition before any of these data surfaces can pass semantic diff policy.
    WRITER_RETIREMENT_IMAGES.iter().any(|(p,_,_)|*p==path && p.starts_with("src/build_gate/"))
}

fn writer_retirement_manifest_paths(root: &Path) -> Result<(),String> {
    let manifest=String::from_utf8(read(root,"src/build_gate/take_change_class.txt")?).map_err(|e|e.to_string())?;
    let paths=manifest.lines().filter_map(|line|line.strip_prefix("change="))
        .filter_map(|line|line.split('|').nth(1)).collect::<std::collections::BTreeSet<_>>();
    let expected=WRITER_RETIREMENT_IMAGES.iter().map(|(p,_,_)|*p)
        .chain([WRITER_RETIREMENT_ANCHOR]).collect::<std::collections::BTreeSet<_>>();
    if paths != expected { return Err("Checkpoint58 writer retirement complete changed-path set differs".into()); }
    Ok(())
}
pub(crate) fn writer_retirement_installed_manifest(root: &Path, class: &str) -> Result<bool,String> {
    if class!="GovernedChange" || !writer_identity(root,"r1487","r1486","FourBeamWriterRetirement","GovernedChange")? { return Ok(false); }
    if !writer_retirement_state(root)? { return Ok(false); }
    writer_retirement_manifest_paths(root)?;
    // Installed hashes are checked by TakeChangeControl first. The exact anchor
    // transition was admitted by the running parent before transactional install;
    // the compiled anchor independently enforces the sole final pin values.
    Ok(true)
}

#[cfg(test)]
mod bridge_transport_tests {
    use super::*;
    #[test]
    fn exact_transport_pair_is_closed_and_order_independent() {
        assert_eq!(bridge_transport_pair(BRIDGE_TRANSPORT_SUCCESSORS), Ok(true));
        let mut reversed = BRIDGE_TRANSPORT_SUCCESSORS.to_vec(); reversed.reverse();
        assert_eq!(bridge_transport_pair(&reversed), Ok(true));
    }
    #[test]
    fn retired_unconditional_render_read_image_is_not_admitted() {
        let mut retired=BRIDGE_TRANSPORT_SUCCESSORS.to_vec();
        retired[0].1="6efa601f56f8b8948bd99e723318d8a222fa4ec4311fbfc3b21a24298210c06b";
        assert!(bridge_transport_pair(&retired).is_err());
    }
    #[test]
    fn unchanged_parent_is_not_promoted_to_a_transport_successor() {
        let old = BRIDGE_TRANSPORT_SUCCESSORS.iter().map(|(path,_)|(*path,"parent-bytes")).collect::<Vec<_>>();
        assert_eq!(bridge_transport_pair(&old), Ok(false));
    }
    #[test]
    fn one_sided_and_drifted_transport_are_rejected() {
        for omitted in 0..BRIDGE_TRANSPORT_SUCCESSORS.len() {
            let partial = BRIDGE_TRANSPORT_SUCCESSORS.iter().enumerate()
                .filter(|(index,_)|*index!=omitted).map(|(_,row)|*row).collect::<Vec<_>>();
            assert!(bridge_transport_pair(&partial).is_err());
            let mut drifted = BRIDGE_TRANSPORT_SUCCESSORS.to_vec(); drifted[omitted].1="changed-bytes";
            assert!(bridge_transport_pair(&drifted).is_err());
        }
    }
    #[test]
    fn copied_digest_at_a_foreign_path_cannot_complete_the_pair() {
        let mut foreign = BRIDGE_TRANSPORT_SUCCESSORS.to_vec(); foreign[0].0="src/foreign.rs";
        assert!(bridge_transport_pair(&foreign).is_err());
        foreign[1].0="src/another.rs";
        assert_eq!(bridge_transport_pair(&foreign), Ok(false));
    }
    #[test]
    fn extra_or_duplicate_rows_do_not_expand_the_two_path_admission() {
        let mut extra = BRIDGE_TRANSPORT_SUCCESSORS.to_vec(); extra.push(("src/foreign.rs","foreign"));
        assert!(bridge_transport_pair(&extra).is_err());
        let duplicate = [BRIDGE_TRANSPORT_SUCCESSORS[0],BRIDGE_TRANSPORT_SUCCESSORS[0]];
        assert!(bridge_transport_pair(&duplicate).is_err());
    }
    #[test]
    fn other_checkpoint_bindings_and_original_event_pins_remain_distinct() {
        assert!(BRIDGE_TRANSPORT_SUCCESSORS.iter().all(|(path,_)|
            !path.contains("render_adopted_state") && !path.contains("initial_render")));
        assert!(!render_successor(BRIDGE_TRANSPORT_SUCCESSORS[0].1.as_bytes()));
        assert!(!stage_successor(BRIDGE_TRANSPORT_SUCCESSORS[1].1.as_bytes()));
        assert!(BRIDGE_TRANSPORT_SUCCESSORS.iter().all(|(path,digest)| !phrase_transport_successor(path,digest)));
    }
    #[test]
    fn real_parent_tree_passes_and_every_existing_checkpoint_pin_stays_closed() {
        let parent = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = std::env::temp_dir().join(format!("bridge-checkpoint-pins-{}",std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (path,_) in SUCCESSORS {
            let file = root.join(path); std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file,read(parent,path).unwrap()).unwrap();
        }
        copy_interior_role_fixture(parent, &root);
        if writer_retirement_state(parent).unwrap() {
            for (path,_,after) in WRITER_RETIREMENT_IMAGES {
                if after.is_some() {
                    let file=root.join(path);std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                    std::fs::write(file,read(parent,path).unwrap()).unwrap();
                }
            }
        }
        if required_product_state(parent).unwrap() {
            for (path,_) in REQUIRED_PRODUCT_IMAGES {
                let file=root.join(path);std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                std::fs::write(file,read(parent,path).unwrap()).unwrap();
            }
        }
        assert!(validate_tree(&root).is_ok());
        for (path,_) in SUCCESSORS {
            let file = root.join(path); let original = std::fs::read(&file).unwrap();
            let mut altered = original.clone(); altered.push(b' ');
            std::fs::write(&file,altered).unwrap();
            assert!(validate_tree(&root).is_err(),"{path}");
            std::fs::write(&file,original).unwrap();
        }
        assert!(validate_tree(&root).is_ok());
        std::fs::remove_dir_all(root).unwrap();
    }
}

// r1486: one parent-reviewed retirement of four beam writers. This extends the
// existing Checkpoint58 exact successor set, not a configurable admission registry.

#[cfg(test)]
mod writer_retirement_tests {
    use super::*;
    fn observed(successor: bool) -> Vec<(&'static str,Option<&'static str>)> {
        WRITER_RETIREMENT_IMAGES.iter().filter(|(p,_,_)|*p!="ZIP_KIND.txt")
            .map(|(p,b,a)|(*p,if successor {*a} else {*b})).collect()
    }
    #[test]
    fn complete_old_and_new_tuples_are_distinct_and_order_independent() {
        for retired in [false,true] {
            let mut rows=observed(retired);
            assert!(writer_tuple_matches(&rows,retired));
            assert!(!writer_tuple_matches(&rows,!retired));
            rows.reverse();assert!(writer_tuple_matches(&rows,retired));
        }
    }
    #[test]
    fn every_partial_mixed_and_drifted_successor_is_rejected() {
        let target=observed(true);
        let parent=observed(false);
        for index in 0..target.len() {
            let mut rows=target.clone();rows.remove(index);assert!(!writer_tuple_matches(&rows,true));
            let mut rows=target.clone();rows[index]=parent[index];assert!(!writer_tuple_matches(&rows,true));
            let mut rows=target.clone();rows[index].1=Some("drifted");assert!(!writer_tuple_matches(&rows,true));
        }
    }
    #[test]
    fn foreign_duplicate_extra_paths_and_restored_deleted_files_are_rejected() {
        let target=observed(true);
        for index in 0..target.len() {
            let mut rows=target.clone();rows[index].0="src/foreign.rs";assert!(!writer_tuple_matches(&rows,true));
            let mut rows=target.clone();rows.push(target[index]);assert!(!writer_tuple_matches(&rows,true));
            let mut rows=target.clone();rows[index]=target[(index+1)%target.len()];assert!(!writer_tuple_matches(&rows,true));
        }
        assert_eq!(target.iter().filter(|(_,sha)|sha.is_none()).count(),6);
    }
    fn anchor_pair() -> (String,String) {
        let before=format!("// preserved checker pin 0x123456789abcdef0\n{}\n",WRITER_RETIREMENT_ANCHOR_LINES.iter().map(|(a,_)|*a).collect::<Vec<_>>().join("\n"));
        let after=format!("// preserved checker pin 0x123456789abcdef0\n{}\n",WRITER_RETIREMENT_ANCHOR_LINES.iter().map(|(_,b)|*b).collect::<Vec<_>>().join("\n"));
        (before,after)
    }
    #[test]
    fn anchor_allows_only_the_complete_named_parent_derived_rebinding() {
        let (before,after)=anchor_pair();assert!(writer_anchor_successor(&before,&after));
        assert!(!writer_anchor_successor(&before,&before));
        assert!(!writer_anchor_successor(&after,&before));
        assert!(!writer_anchor_successor(&before,&after.replace("123456789abcdef0","0000000000000000")));
        assert!(!writer_anchor_successor(&before,&(after.clone()+"// extra\n")));
        assert!(!writer_anchor_successor(&(before.clone()+WRITER_RETIREMENT_ANCHOR_LINES[0].0+"\n"),&after));
        for (old,new) in WRITER_RETIREMENT_ANCHOR_LINES {
            assert!(!writer_anchor_successor(&before,&after.replace(new,old)));
        }
    }
}


// r1488: the installed retirement keeps the retired authority closed without freezing
// the surviving living runtime files to their r1487 bytes.
#[cfg(test)]
mod writer_retirement_installed_tests {
    use super::*;
    const LIVING: &[&str] = &[
        "src/pipeline_shards/pipeline_orchestrator_metric_final_notation_stage.rs",
        "src/pipeline_shards/composer_beam_candidate_materialization_core.rs",
        "src/audit_only/writer_trace.rs",
        "tests/support/bridge_frozen_voice_compatibility.rs",
    ];
    fn installed_tree(tag: &str) -> std::path::PathBuf {
        let parent = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = std::env::temp_dir().join(format!("writer-retirement-installed-{tag}-{}",std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        copy_interior_role_fixture(parent, &root);
        // Copy the complete current contract into the synthetic installed tree;
        // the product successor adds bound owner files outside the old tables.
        let product_paths = if required_product_state(parent).unwrap() { REQUIRED_PRODUCT_IMAGES } else { &[] };
        let paths = WRITER_RETIREMENT_IMAGES.iter().filter(|(_,_,after)|after.is_some()).map(|(p,_,_)|*p)
            .chain(SUCCESSORS.iter().map(|(p,_)|*p))
            .chain(product_paths.iter().map(|(p,_)|*p));
        for path in paths {
            let file=root.join(path);std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file,read(parent,path).unwrap()).unwrap();
        }
        root
    }
    fn append(root: &Path, path: &str, text: &str) {
        let mut bytes=std::fs::read(root.join(path)).unwrap(); bytes.extend_from_slice(text.as_bytes());
        std::fs::write(root.join(path),bytes).unwrap();
    }
    #[test]
    fn installed_tree_is_retired_and_valid() {
        let root=installed_tree("valid");
        assert_eq!(writer_retirement_state(&root), Ok(true));
        assert!(validate_tree(&root).is_ok());
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn living_runtime_files_may_change_after_installation() {
        for (index, path) in LIVING.iter().enumerate() {
            let root=installed_tree(&format!("living{index}"));
            append(&root,path,"\n// later reviewed change of a surviving owner\nconst _LATER_LIVING_CHANGE: u8 = 0;\n");
            assert_eq!(writer_retirement_state(&root), Ok(true), "{path}");
            assert!(validate_tree(&root).is_ok(), "{path}");
            // The historical first transition still requires the complete r1487 tuple.
            assert_eq!(writer_images_match(&root,true), Ok(false), "{path}");
            std::fs::remove_dir_all(root).unwrap();
        }
    }
    #[test]
    fn reintroduced_retired_authority_is_rejected_but_comments_are_not_authority() {
        for (index, token) in WRITER_RETIREMENT_ABSENT.iter().enumerate() {
            let root=installed_tree(&format!("token{index}"));
            append(&root,LIVING[0],&format!("\n// historical note: {token}\n"));
            assert_eq!(writer_retirement_state(&root), Ok(true), "{token}");
            append(&root,LIVING[0],&format!("\n#[allow(dead_code)]\nfn reintroduced() {{ let _ = stringify!(x); let {token} = 0; let _ = {token}; }}\n"));
            assert!(writer_retirement_state(&root).is_err(), "{token}");
            assert!(validate_tree(&root).is_err(), "{token}");
            std::fs::remove_dir_all(root).unwrap();
        }
    }
    #[test]
    fn restored_files_drifted_kodex_data_and_checkpoint_successors_are_rejected() {
        let bound = WRITER_RETIREMENT_IMAGES.iter()
            .filter(|(p,_,_)|*p!="ZIP_KIND.txt" && !p.starts_with("docs/"))
            .filter(|(p,_,after)|after.is_none() || writer_retirement_exact_after_installation(p))
            .collect::<Vec<_>>();
        assert_eq!(bound.iter().filter(|(_,_,after)|after.is_none()).count(), 6);
        assert_eq!(bound.iter().filter(|(p,_,_)|p.starts_with("src/build_gate/")).count(), 6);
        assert_eq!(bound.iter().filter(|(p,_,after)|after.is_some() && SUCCESSORS.iter().any(|(s,_)|s==p)).count(), 5);
        for (index,(path,_,after)) in bound.iter().enumerate() {
            let root=installed_tree(&format!("bound{index}"));
            if after.is_none() {
                let file=root.join(path);std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                std::fs::write(file,"// restored\n").unwrap();
            } else {
                append(&root,path,"\n");
            }
            assert!(writer_retirement_state(&root).is_err() || validate_tree(&root).is_err(), "{path}");
            std::fs::remove_dir_all(root).unwrap();
        }
    }
}

#[cfg(test)]
mod required_product_contract_tests {
    use super::*;
    #[test]
    fn required_product_accepts_only_complete_exact_tuple_in_any_order() {
        let mut tuple=REQUIRED_PRODUCT_IMAGES.iter().map(|(p,d)|(*p,Some(*d))).collect::<Vec<_>>();
        assert!(required_product_tuple_matches(&tuple));tuple.reverse();
        assert!(required_product_tuple_matches(&tuple));
    }
    #[test]
    fn required_product_rejects_partial_mixed_foreign_duplicate_or_extra_images() {
        let tuple=REQUIRED_PRODUCT_IMAGES.iter().map(|(p,d)|(*p,Some(*d))).collect::<Vec<_>>();
        for i in 0..tuple.len() {
            let mut partial=tuple.clone();partial.remove(i);assert!(!required_product_tuple_matches(&partial));
            let mut drift=tuple.clone();drift[i].1=Some("drift");assert!(!required_product_tuple_matches(&drift));
            drift[i].1=None;assert!(!required_product_tuple_matches(&drift));
            let mut wrong_path=tuple.clone();wrong_path[i].0="foreign.rs";assert!(!required_product_tuple_matches(&wrong_path));
            let mut duplicate=tuple.clone();duplicate[i]=tuple[(i+1)%tuple.len()];assert!(!required_product_tuple_matches(&duplicate));
        }
        let mut extra=tuple.clone();extra.push(tuple[0]);assert!(!required_product_tuple_matches(&extra));
        assert!(!required_product_tuple_matches(&[]));
    }
}

// First transition scope; later changes to living files retain their ordinary gates.
const SISTER_FEEDBACK_RETIREMENT_TRANSITION: &[(&str, &str, &str)] = &[
    ("src/audit_only/notation_voice_pre_serialization_constraint_closure_audit.rs", "8412d3b0ffef283f446d67f22a5449a73d61da66c5b8284d5f2b7c2f00140710", "a73f896a852ca0006f7862029f12167461b5df4476ea792acdb7682d7ea187cc"),
    ("src/pipeline_shards/composer_metric_beam_planning_core.rs", "149b65184d88f0512847fc31a9e72b5e2fdce3886f3adb1fd71c12585a87ecd0", "b40e4b8bb47bb60193543d9d481e868be47363fdb95471c0ab85395b0fb1e515"),
    ("src/pipeline_shards/composer_recovery_hand_cause_core.rs", "c7b58cd9278354f125c86e247bf92214424f33a03cd2558f583f53dc6fd202a5", "f3fba7b4b708ba1ec4d2284b26bb8042edf38db28c74a7ccd09134e526c358de"),
    ("src/pipeline_shards/composer_recovery_octave_beam_export_tail.rs", "669808732f3c46e87ae29aefd681594f1fdadcf96e8b5bbd83af0c9c1ff4bab3", "2d0002a37020ab950c26dfb9b55eab8250c65f1f430fc8ab4918d836dbc4e0ee"),
    ("src/pipeline_shards/pipeline_orchestrator_metric_final_notation_stage.rs", "38c6dffe95893ce47913799daed4cc7cecebe79a39d25a8ce1513d68b2a5852a", "0a07d65cdabbdffde5ca32906005ee34cc352164be4bc754666ec4b3a217fc8b"),
    ("src/pipeline_shards/pipeline_orchestrator_rest_articulation_render_stage.rs", "4241b44bac7afc0e48024c445ee98d5747b2bd296fcf265cae1070d8d74c655a", "81801cc092cf7ea5be29aa06a8f01fdc071414edb0e6f02f1bb651a313d640bc"),
    ("src/rhythmic_representation_transport.rs", "bddcaf804ba5daececc2a017a2e8cd54f7aa3e17cd5a5ef33820d487f6c01eee", "e6fbf94b9a7c2b848c067f24fc545388214132ea6e85590f5a41d45151e209b5"),
    ("src/structural_write_authority/authored_rest_bridge_course.rs", "ab945895fed7e0ba57a2e8797dcb8bb63f1f99f585dfbc92f8ca4818b2dda3bb", "5205a3089ae0f329af84ac05c090d9a5e044eec9f36527f6d269358d5411c46b"),
    ("src/structural_write_authority/master_adoption/render_adopted_state.rs", "5c5906371898fbe88a380546345e3f1967ba37c9beaca2defc8485f5220a9b09", "b5500a96005251c266d89484e2aaacac1895cb8e7e0c6d0eaf39f64350e09747"),
    ("src/structural_write_authority/mod.rs", "bd63d4abfc4821c026d075e5f3b35647a7ffb566f7c4a1650235bdd37631cb1d", "70d2b9588d16d56d21aefca321cba7609e8e1d56c8096033652e62e639429571"),
    ("src/structural_write_authority/orchestrator_artifact_sink_authority.rs", "6465337b6aa6f832f6f410ed6028550497c5837a06b874cb0ba2d468e5bca40b", "0b88aaaef7740312c1617797b80fc172b34adf5a20ce2eeec61599a2e9d2fc54"),
    ("src/structural_write_authority/original_beam_voice_alignment.rs", "29a992ce0b6ec8c171e4d55872e5e5910e74e804ac2f821b50ea1a199c83d34e", "77396d9ac65982afb9bf3504ce8aea4a4364ecc796094b20dee4681277d211fa"),
    ("src/structural_write_authority/rest_bridge_extension_course.rs", "b7be4ac1d1f09fc1622e500388ced9a4e258d31261972c4443dd89ae3332d30d", "4e70d9eb2dd6e5363940add12ac74e75e813232cf6d582ac419d9e2aad7c5216"),
    ("src/structural_write_authority/serialization_plan.rs", "b4ba844a9cffc658d1a56738f1b891c8fc8b4e59b81a1a6f5c1e982a16437d63", "42a15f70fdef5b8b63d1022fac59d576ede5baa895d9b8169124144bdd9fd375"),
];

fn validate_sister_feedback_retirement_transition(
    parent: &Path, child: &Path, class: &str,
) -> Result<(), String> {
    if class != "GovernedChange"
        || !writer_identity(parent, "r1629", "r1626", "SscK2GovernanceRevisionKodex", "KodexOnly")?
        || !writer_identity(child, "r1630", "r1629", "SisterFeedbackBeamRetirement", "GovernedChange")?
    {
        return Err("Checkpoint58 SisterFeedbackBeam retirement requires its reviewed parent and successor".into());
    }
    for (path, before, after) in SISTER_FEEDBACK_RETIREMENT_TRANSITION {
        if writer_image(parent, path)?.as_deref() != Some(*before)
            || writer_image(child, path)?.as_deref() != Some(*after)
        {
            return Err(format!("Checkpoint58 SisterFeedbackBeam retirement image differs: {path}"));
        }
    }
    let manifest = String::from_utf8(read(child, "src/build_gate/take_change_class.txt")?)
        .map_err(|error| error.to_string())?;
    let expected: std::collections::BTreeSet<&str> = SISTER_FEEDBACK_RETIREMENT_TRANSITION
        .iter().map(|(path, _, _)| *path)
        .chain(["ZIP_KIND.txt", "docs/sister_feedback_beam_retirement_r1630.md"]).collect();
    let declared: std::collections::BTreeSet<&str> = manifest.lines()
        .filter_map(|line| line.strip_prefix("change="))
        .filter_map(|row| row.split('|').nth(1)).collect();
    if declared != expected {
        return Err("Checkpoint58 SisterFeedbackBeam retirement changed-path set differs".into());
    }
    Ok(())
}

fn validate_metric_continuation_checkpoint_transition(
    parent: &Path,
    child: &Path,
    class: &str,
) -> Result<(), String> {
    if class != "GovernedChange"
        || !writer_identity(parent, "r1641", "r1640", "SscK2GovernanceRevisionKodex", "KodexOnly")?
        || !writer_identity(child, "r1642", "r1641", "MetricRestContinuationCutover", "GovernedChange")?
        || !metric_continuation_checkpoint_images_match(parent, false)?
    {
        return Err("Checkpoint58 metric continuation cutover requires its exact prerequisite parent and successor identity".into());
    }
    Ok(())
}

fn validate_metric_continuation_retired_authorities(root: &Path) -> Result<(), String> {
    super::absent(&super::runtime_sources(root)?, &[
        "SisterFeedbackBeam",
        "SisterFeedbackBeamVariantATinyRenderWriteAudit",
        "write_sister_feedback_beam_checkpoint_authorized",
        "apply_structural_rest_bridge_beam_variant_a_render_write",
        "StructuralRestBridgeVariantAPreservingMint",
        "STRUCTURAL_REST_BRIDGE_VARIANT_A_PRESERVING",
    ])
}

#[cfg(test)]
#[test]
fn retirement_images_cannot_borrow_a_pin_from_the_other_tuple() {
    let historical = Some(SisterFeedbackRetirementImages::Historical);
    let metric = Some(SisterFeedbackRetirementImages::MetricContinuation);
    for (path, digest) in SISTER_FEEDBACK_RETIREMENT_IMAGES {
        assert!(sister_feedback_retirement_bound_image(path, digest, historical));
        assert!(!sister_feedback_retirement_bound_image(path, digest, metric));
    }
    for (path, _, digest) in METRIC_CONTINUATION_CHECKPOINT_IMAGES {
        assert!(sister_feedback_retirement_bound_image(path, digest, metric));
        assert!(!sister_feedback_retirement_bound_image(path, digest, historical));
        assert!(!sister_feedback_retirement_bound_image(path, digest, None));
    }
}


#[cfg(test)]
#[test]
fn final_layout_role_reader_requires_its_complete_received_partner() {
    use std::collections::BTreeMap;
    let original: BTreeMap<_, _> = INNER_ROLE_IMAGES.iter().copied().collect();
    let mut successor = original.clone();
    assert_eq!(FINAL_LAYOUT_ROLE_READERS.len(), 2);
    for &(path, sha) in FINAL_LAYOUT_ROLE_READERS {
        assert_eq!(sha.len(), 64);
        let previous = successor.insert(path, sha).expect("existing IR16 dependency");
        assert_ne!(previous, sha);
    }
    let accepts = |images: &BTreeMap<&str, &str>| {
        match_interior_role_images(images.get(INNER_ROLE_IMAGES[0].0).copied(),
            |path| Ok(images.get(path).map(|value| (*value).to_owned()))).unwrap()
    };
    assert!(accepts(&original));
    assert!(accepts(&successor));
    for &(path, _) in FINAL_LAYOUT_ROLE_READERS {
        let mut mixed = successor.clone();
        mixed.insert(path, original[path]);
        assert!(!accepts(&mixed));
    }
    for &(path, _) in INNER_ROLE_IMAGES {
        let mut missing = successor.clone();
        missing.remove(path);
        assert!(!accepts(&missing));
        missing.insert(path, "foreign");
        assert!(!accepts(&missing));
    }
}

#[cfg(test)]
#[test]
fn role_readback_tuple_rejects_each_missing_and_drifted_image() {
    let pinned = INNER_ROLE_IMAGES.iter().copied().collect::<std::collections::BTreeMap<_, _>>();
    assert_eq!(pinned.len(), INNER_ROLE_IMAGES.len());
    for &(path, _) in INNER_ROLE_IMAGES {
        for bad in [None, Some("different".to_owned())] {
            let actual = |requested: &str| {
                if requested == path { bad.clone() }
                else { pinned.get(requested).map(|digest| (*digest).to_owned()) }
            };
            let root = actual(INNER_ROLE_IMAGES[0].0);
            assert!(!match_interior_role_images(root.as_deref(), |p| Ok(actual(p))).unwrap());
        }
    }
    assert!(match_interior_role_images(Some(INNER_ROLE_IMAGES[0].1),
        |p| Ok(pinned.get(p).map(|digest| (*digest).to_owned()))).unwrap());
}

#[cfg(test)]
#[test]
fn role_readback_requires_its_exact_complete_companions() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = std::fs::read(root.join(INNER_ROLE_IMAGES[0].0)).unwrap();
    let digest = crate::sha256::hex(&source);
    // The standalone definition can precede the implementation in its own
    // parent. Only the implemented tuple can supply the successor signal.
    assert!(!interior_role_images(root, Some("unrelated")).unwrap());
    if digest != INNER_ROLE_IMAGES[0].1 { return; }
    assert!(interior_role_images(root,Some(&digest)).unwrap());
    let dir=std::env::temp_dir().join(format!("interior-role-tuple-{}-{:?}",std::process::id(),std::thread::current().id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (path,_) in &INNER_ROLE_IMAGES[1..] {
        let dest=dir.join(path);
        std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
        std::fs::copy(root.join(path), &dest).unwrap();
    }
    for (path,_) in &INNER_ROLE_IMAGES[1..] {
        let dest=dir.join(path);
        let bytes=std::fs::read(&dest).unwrap();
        std::fs::remove_file(&dest).unwrap();
        assert!(!interior_role_images(&dir,Some(&digest)).unwrap());
        let mut drift=bytes.clone(); drift.push(b' ');
        std::fs::write(&dest,drift).unwrap();
        assert!(!interior_role_images(&dir,Some(&digest)).unwrap());
        std::fs::write(dest,bytes).unwrap();
    }
    assert!(interior_role_images(&dir,Some(&digest)).unwrap());
    std::fs::remove_dir_all(dir).unwrap();
}

#[cfg(test)]
fn copy_interior_role_fixture(parent: &Path, root: &Path) {
    let render = writer_image(parent, INNER_ROLE_IMAGES[0].0).unwrap();
    let accepted = interior_role_images(parent, render.as_deref()).unwrap();
    if !accepted {
        return;
    }
    let with_writer = rest_writer_images_match(render.as_deref(), |p| writer_image(parent, p)).unwrap();
    let writers = REST_WRITER_IMAGES.iter().filter(|_| with_writer);
    let stage = writer_image(parent, REST_WRITER_STAGE.0).unwrap();
    let boundary_companions = edge_rest_custody::release_exit_image(stage.as_deref()).into_iter()
        .map(|(path, _)| path)
        .flat_map(|path| std::iter::once(path).chain(rest_retirement::IR14_COMPANION_PATHS))
        .filter(|path| with_writer && parent.join(path).is_file());
    for path in INNER_ROLE_IMAGES.iter().chain(writers).map(|&(path, _)| path).chain(boundary_companions) {
        let destination = root.join(path);
        std::fs::create_dir_all(destination.parent().unwrap()).unwrap();
        std::fs::copy(parent.join(path), destination).unwrap();
    }
}

#[cfg(test)]
#[test]
fn ir16_read_handoff_adds_only_the_two_bound_arguments() {
    const BEFORE: &str = concat!(
        "            let root = render_state.require_state_root(\"IR16 visible rest role\");\n",
        "            let (candidate, audit, receipts) = apply_final_visible_rest_role_purge_and_vertical_placement_write_with_receipts(\n",
        "                root.document(), \"Render-XML nach Oberhand-Schattenpausen-Fix und StrictStaff\",\n",
    );
    const AFTER: &str = concat!(
        "            let root = render_state.require_state_root(\"IR16 visible rest role\");\n",
        "            let interior = render_state.interior_reads_for_root(&root)?;\n",
        "            let (candidate, audit, receipts) = apply_final_visible_rest_role_purge_and_vertical_placement_write_with_receipts(\n",
        "                root.document(), \"Render-XML nach Oberhand-Schattenpausen-Fix und StrictStaff\", &interior,\n",
    );
    const PARENT: &str = "cafaaa1b2cfecb9d428cd93623ed8627ee3aa2ee37d46bb8072be5b673d15e6d";
    // Rebuild the historical beam-custody predecessor from its accepted C3
    // fixture. Later legal stage successors do not change this regression proof.
    let mut parent = include_str!("ssc_c3_initial_stage_successor_r1564.txt").to_owned();
    for (before, after) in [
        ("    pre_preview_render_xml_for_gap: String,\n",
         "    pre_preview_render_xml_for_gap: String,\n    render_beam_custody: JointReadingRenderCustody,\n"),
        ("    apply_joint_reading_course(&mut best, &mut render_state, joint_reading_custody)?;",
         "    apply_joint_reading_course(&mut best, &mut render_state, joint_reading_custody.clone())?;"),
        ("            pre_preview_render_xml_for_gap,\n",
         "            pre_preview_render_xml_for_gap,\n            render_beam_custody: joint_reading_custody,\n"),
    ] {
        assert_eq!(parent.matches(before).count(), 1);
        parent = parent.replacen(before, after, 1);
    }
    assert_eq!(crate::sha256::hex(parent.as_bytes()), PARENT);
    assert_eq!(parent.matches(BEFORE).count(), 1);
    let child = parent.replacen(BEFORE, AFTER, 1);
    assert_eq!(crate::sha256::hex(child.as_bytes()), INNER_ROLE_STAGE.1);
    assert!(stage_successor(parent.as_bytes()));
    assert!(stage_successor(child.as_bytes()));
    for (from, to) in [
        ("let interior = render_state.interior_reads_for_root(&root)?;", ""),
        (" &interior,", " &Default::default(),"),
        ("IR16 visible rest role", "IR17 final rest closure"),
        ("check_master_cursor_boundary(best.layout_xml())?", "check_master_cursor_boundary(best.layout_xml()).unwrap()"),
    ] {
        assert!(child.contains(from));
        assert!(!stage_successor(child.replacen(from, to, 1).as_bytes()));
    }
    assert!(!stage_successor(format!("{child}\n{AFTER}").as_bytes()));
}

#[cfg(test)]
#[test]
fn rest_writer_readers_and_owners_form_one_closed_tuple() {
    use std::collections::BTreeMap;
    let historical: BTreeMap<_, _> = INNER_ROLE_IMAGES.iter().copied().collect();
    let final_layout: BTreeMap<_, _> = historical.iter().map(|(&p, &h)| (p, h))
        .chain(FINAL_LAYOUT_ROLE_READERS.iter().copied()).collect();
    let successor: BTreeMap<_, _> = final_layout.iter().map(|(&p, &h)| (p, h))
        .chain(REST_WRITER_IMAGES.iter().copied()).collect();
    let accepts = |rows: &BTreeMap<&str, &str>| {
        let render = rows.get(INNER_ROLE_IMAGES[0].0).copied();
        rest_writer_images_match(render, |p| Ok(rows.get(p).map(|h| (*h).to_owned()))).unwrap()
    };
    assert!(accepts(&successor));
    assert!(!accepts(&final_layout));
    assert!(!accepts(&historical));
    assert!(!accepts(&BTreeMap::new()));
    for path in successor.keys() {
        let mut missing = successor.clone();
        missing.remove(path);
        assert!(!accepts(&missing), "missing {path}");
        missing.insert(path, "foreign");
        assert!(!accepts(&missing), "drifted {path}");
        if let Some(digest) = final_layout.get(path) {
            if digest != &successor[path] {
                missing.insert(path, digest);
                assert!(!accepts(&missing), "mixed {path}");
            }
        }
    }
}
