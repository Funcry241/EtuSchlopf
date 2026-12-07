use super::super::super::persisted_schema_validation::shadow_renderer_paths_outside_products;
use super::{Scratch, StockRenderer, materialize, run_renderer_command};
use crate::corpus_run_manifest::json_escape;
use anyhow::{Context, Result, ensure};
use std::fs;
use std::path::{Path, PathBuf};

pub(super) fn direct_layout(
    renderer: &StockRenderer,
    parent: &Path,
    input: &Path,
) -> Result<Option<(Vec<String>, String)>> {
    try_pair(
        renderer,
        parent,
        input,
        ["direct.svg", "direct-layout.musicxml"],
        |folder, [_, layout]| {
            let pages = StockRenderer::read_svg_pages(folder, "direct")?;
            for page in &pages {
                let document = roxmltree::Document::parse(page)?;
                ensure!(
                    document
                        .root_element()
                        .has_tag_name(("http://www.w3.org/2000/svg", "svg")),
                    "Stapelbeleg hat keine SVG-Wurzel"
                );
            }
            let xml = fs::read_to_string(layout)?;
            let document = materialize::parse_xml(&xml).map_err(anyhow::Error::msg)?;
            ensure!(
                document.root_element().has_tag_name("score-partwise"),
                "Stapelbeleg hat keine MusicXML-Partitur"
            );
            Ok((pages, xml))
        },
    )
}

pub(super) fn positions<T>(
    renderer: &StockRenderer,
    parent: &Path,
    input: &Path,
    read: impl FnOnce(&str, &str) -> Result<T>,
) -> Result<Option<T>> {
    try_pair(
        renderer,
        parent,
        input,
        ["neutral.spos", "neutral.mpos"],
        |_, [spos, mpos]| read(&fs::read_to_string(spos)?, &fs::read_to_string(mpos)?),
    )
}

fn try_pair<T>(
    renderer: &StockRenderer,
    parent: &Path,
    input: &Path,
    names: [&str; 2],
    read: impl FnOnce(&Path, &[PathBuf; 2]) -> Result<T>,
) -> Result<Option<T>> {
    let [first, second] = names;
    if renderer.label != "-o <pdf> <input>" {
        eprintln!(
            "NativeProofJob: pair={first}+{second} status=fallback saved_starts=0 reason=unsupported_command_variant"
        );
        return Ok(None);
    }

    let before = fs::read(input)?;
    let attempt = (|| {
        let scratch = Scratch::create(parent)?;
        let outputs = names.map(|name| scratch.0.join(name));
        for output in &outputs {
            ensure!(
                shadow_renderer_paths_outside_products(input, output) && !output.try_exists()?,
                "nativer Stapelbeleg hat kein exklusives Vorschauziel"
            );
        }
        let path_value = |path: &Path| {
            path.to_str()
                .map(json_escape)
                .context("Pfad zum nativen Stapelbeleg ist kein Unicode")
        };
        let source = path_value(input)?;
        let first = path_value(&outputs[0])?;
        let second = path_value(&outputs[1])?;
        let job = scratch.0.join("proof-job.json");
        fs::write(
            &job,
            format!(r#"[{{"in":"{source}","out":["{first}","{second}"]}}]"#),
        )?;
        let job = job
            .to_str()
            .context("Pfad zum MuseScore-Stapelauftrag ist kein Unicode")?;

        // MuseScore 4.7.5 reopens the score for each export in out[]. A single
        // process saves startup work while the original proofs still read
        // and validate each export independently.
        let args = ["-j".to_owned(), job.to_owned()];
        let run = run_renderer_command(&renderer.executable, &args, input.parent())?;
        ensure!(
            run.code == Some(0),
            "Stock-Renderer-Stapelstatus {:?}",
            run.code
        );
        read(&scratch.0, &outputs)
    })();

    ensure!(
        fs::read(input)? == before,
        "Stock-Renderer hat seine Eingabe verändert"
    );
    // Both routes remain subject to the enclosing native proof's executable binding.
    match attempt {
        Ok(proof) => {
            println!("NativeProofJob: pair={first}+{second} status=rendered saved_starts=1");
            Ok(Some(proof))
        }
        Err(error) => {
            eprintln!(
                "NativeProofJob: pair={first}+{second} status=fallback saved_starts=0 reason={error:#}"
            );
            Ok(None)
        }
    }
}
