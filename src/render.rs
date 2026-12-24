//! Layout and publication of an independently authorized native sheet.
use std::{env,fs,path::{Path,PathBuf}};
pub(super) mod rest_placement {
    // Typed, XML-free rest-placement decision authority.
    //
    // v0.10.1580 remains the sole rest-placement policy authority.
    // MusicXML strings are parsed once at this boundary; consumers receive only
    // typed decisions or typed fixed-placement plans.

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum RestClef {
        Treble,
        Bass,
        C,
        Other,
    }

    impl RestClef {
        pub fn from_musicxml(value: &str) -> Self {
            match value.trim() {
                "G" => Self::Treble,
                "F" => Self::Bass,
                "C" => Self::C,
                _ => Self::Other,
            }
        }

        fn placement_label(self) -> &'static str {
            match self {
                Self::Treble => "gclef",
                Self::Bass => "fclef",
                Self::C | Self::Other => "cclef",
            }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum RestGlyph {
        Whole,
        Breve,
        Long,
        Maxima,
        Half,
        Quarter,
        Eighth,
        Sixteenth,
        ThirtySecond,
        SixtyFourthOrShorter,
        Other,
    }

    impl RestGlyph {
        pub fn from_musicxml(value: &str) -> Self {
            match value.trim() {
                "whole" => Self::Whole,
                "breve" => Self::Breve,
                "long" => Self::Long,
                "maxima" => Self::Maxima,
                "half" => Self::Half,
                "quarter" => Self::Quarter,
                "eighth" => Self::Eighth,
                "16th" => Self::Sixteenth,
                "32nd" => Self::ThirtySecond,
                "64th" | "128th" | "256th" | "512th" | "1024th" => {
                    Self::SixtyFourthOrShorter
                }
                _ => Self::Other,
            }
        }

        fn is_extended_whole(self) -> bool {
            matches!(self, Self::Breve | Self::Long | Self::Maxima)
        }

        fn is_short_high(self) -> bool {
            matches!(self, Self::ThirtySecond | Self::SixtyFourthOrShorter)
        }

        fn fixed_visual_class(self) -> &'static str {
            match self {
                Self::Whole | Self::Breve | Self::Long | Self::Maxima => "whole_like",
                Self::Half => "half",
                Self::Quarter => "quarter",
                Self::Eighth => "eighth",
                Self::Sixteenth => "16th",
                Self::ThirtySecond => "32nd",
                Self::SixtyFourthOrShorter => "64th_or_shorter",
                Self::Other => "other_visible",
            }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum RestPlacementMode {
        Canonical,
        PolyphonicWholeRest,
        UpperVoiceShortRest,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct RestPlacementContext {
        pub clef: RestClef,
        pub glyph: RestGlyph,
        pub mode: RestPlacementMode,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct RestDisplayAnchor {
        pub step: &'static str,
        pub octave: i32,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum RestStaffSlot {
        Middle,
        Upper,
        Top,
        Above,
    }

    impl RestStaffSlot {
        fn display_anchor(self, clef: RestClef) -> Option<RestDisplayAnchor> {
            match (self, clef) {
                (Self::Middle, RestClef::Treble) => Some(RestDisplayAnchor {
                    step: "B",
                    octave: 4,
                }),
                (Self::Upper, RestClef::Treble) => Some(RestDisplayAnchor {
                    step: "D",
                    octave: 5,
                }),
                (Self::Top, RestClef::Treble) => Some(RestDisplayAnchor {
                    step: "F",
                    octave: 5,
                }),
                (Self::Middle, RestClef::Bass) => Some(RestDisplayAnchor {
                    step: "D",
                    octave: 3,
                }),
                (Self::Upper, RestClef::Bass) => Some(RestDisplayAnchor {
                    step: "F",
                    octave: 3,
                }),
                (Self::Top, RestClef::Bass) => Some(RestDisplayAnchor {
                    step: "A",
                    octave: 3,
                }),
                (Self::Above, RestClef::Bass) => Some(RestDisplayAnchor {
                    step: "C",
                    octave: 4,
                }),
                (Self::Above, RestClef::Treble) => Some(RestDisplayAnchor {
                    step: "C",
                    octave: 6,
                }),
                (_, RestClef::C | RestClef::Other) => None,
            }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum RestPlacementDecision {
        Preserve,
        Anchor(RestDisplayAnchor),
    }

    impl RestPlacementDecision {
        pub fn anchor(self) -> Option<RestDisplayAnchor> {
            match self {
                Self::Preserve => None,
                Self::Anchor(anchor) => Some(anchor),
            }
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct FixedRestPlacementPlan {
        pub anchor: RestDisplayAnchor,
        pub placement_class: String,
    }

    pub fn decide_rest_placement(
        context: RestPlacementContext,
    ) -> RestPlacementDecision {
        let slot = match context.mode {
            RestPlacementMode::PolyphonicWholeRest => RestStaffSlot::Top,
            RestPlacementMode::UpperVoiceShortRest => RestStaffSlot::Above,
            RestPlacementMode::Canonical if context.glyph.is_extended_whole() => {
                RestStaffSlot::Upper
            }
            RestPlacementMode::Canonical
                if context.clef == RestClef::Treble && context.glyph.is_short_high() =>
            {
                RestStaffSlot::Upper
            }
            RestPlacementMode::Canonical => RestStaffSlot::Middle,
        };
        slot.display_anchor(context.clef)
            .map_or(RestPlacementDecision::Preserve, RestPlacementDecision::Anchor)
    }

    pub fn anchor_from_musicxml(
        clef_sign: &str,
        rest_type: &str,
        mode: RestPlacementMode,
    ) -> Option<RestDisplayAnchor> {
        decide_rest_placement(RestPlacementContext {
            clef: RestClef::from_musicxml(clef_sign),
            glyph: RestGlyph::from_musicxml(rest_type),
            mode,
        })
        .anchor()
    }

    pub fn fixed_staff_rest_placement_plan(
        staff: &str,
        clef_sign: &str,
        rest_type: &str,
    ) -> FixedRestPlacementPlan {
        let staff_label = if staff.trim() == "2" { "staff2" } else { "staff1" };
        let clef = RestClef::from_musicxml(clef_sign);
        let glyph = RestGlyph::from_musicxml(rest_type);
        let decision = decide_rest_placement(RestPlacementContext {
            clef,
            glyph,
            mode: RestPlacementMode::Canonical,
        });
        let anchor = decision.anchor().unwrap_or(match glyph {
            RestGlyph::Whole | RestGlyph::Breve | RestGlyph::Long | RestGlyph::Maxima => {
                RestDisplayAnchor {
                    step: "G",
                    octave: 4,
                }
            }
            RestGlyph::Half => RestDisplayAnchor {
                step: "C",
                octave: 4,
            },
            RestGlyph::Quarter
            | RestGlyph::Eighth
            | RestGlyph::Sixteenth
            | RestGlyph::Other => RestDisplayAnchor {
                step: "E",
                octave: 4,
            },
            RestGlyph::ThirtySecond | RestGlyph::SixtyFourthOrShorter => RestDisplayAnchor {
                step: "G",
                octave: 4,
            },
        });
        FixedRestPlacementPlan {
            anchor,
            placement_class: format!(
                "fixed_visual_table_{}_{}_{}_rest",
                staff_label,
                clef.placement_label(),
                glyph.fixed_visual_class()
            ),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn anchor(clef: &str, glyph: &str, mode: RestPlacementMode) -> Option<(&'static str, i32)> {
            anchor_from_musicxml(clef, glyph, mode)
                .map(|value| (value.step, value.octave))
        }

        #[test]
        fn canonical_whole_uses_renderer_auto_equivalent_middle_line_in_both_piano_clefs() {
            assert_eq!(
                anchor("F", "whole", RestPlacementMode::Canonical),
                Some(("D", 3))
            );
            assert_eq!(
                anchor("G", "whole", RestPlacementMode::Canonical),
                Some(("B", 4))
            );
        }

        #[test]
        fn polyphonic_whole_rest_separation_remains_distinct() {
            assert_eq!(
                anchor("F", "whole", RestPlacementMode::PolyphonicWholeRest),
                Some(("A", 3))
            );
            assert_eq!(
                anchor("G", "whole", RestPlacementMode::PolyphonicWholeRest),
                Some(("F", 5))
            );
        }

        #[test]
        fn canonical_extended_whole_and_short_rest_slots_preserve_fixed_contract() {
            assert_eq!(
                anchor("F", "breve", RestPlacementMode::Canonical),
                Some(("F", 3))
            );
            assert_eq!(
                anchor("G", "breve", RestPlacementMode::Canonical),
                Some(("D", 5))
            );
            assert_eq!(
                anchor("G", "quarter", RestPlacementMode::Canonical),
                Some(("B", 4))
            );
            assert_eq!(
                anchor("F", "32nd", RestPlacementMode::Canonical),
                Some(("D", 3))
            );
            assert_eq!(
                anchor("G", "32nd", RestPlacementMode::Canonical),
                Some(("D", 5))
            );
            let c_clef_half = fixed_staff_rest_placement_plan("1", "C", "half");
            assert_eq!(c_clef_half.anchor.step, "C");
            assert_eq!(c_clef_half.anchor.octave, 4);
            assert_eq!(
                c_clef_half.placement_class,
                "fixed_visual_table_staff1_cclef_half_rest"
            );
        }
    }
}
#[path = "render/final_notation_readback_observation_core.rs"]
mod final_notation_readback_observation_core;
#[path = "render/silent_voice_coverage_planning_core.rs"]
mod silent_voice_coverage_planning_core;
#[path = "render/final_beam_observation_planning_core.rs"]
mod final_beam_observation_planning_core;
#[path = "render/silent_voice_visible_measure_coverage_render_writer.rs"]
mod silent_voice_visible_measure_coverage_render_writer;
pub(in crate::pipeline) use silent_voice_visible_measure_coverage_render_writer::projected_rest_display;
pub(crate) use silent_voice_visible_measure_coverage_render_writer::SameLaneRawSpliceExactMint;
#[path = "structural_write_authority/final_pdf_source_commit.rs"]
pub(super) mod final_pdf_source_commit;

#[path = "structural_write_authority/h3_print_proof.rs"]
mod h3_print_proof;
pub(super) use h3_print_proof::{H3ScorePlan, capture_h3_score_plan};
#[derive(Debug, Clone)]
pub(super) struct RenderResult {
    pub pages: usize,
    pub message: String,
}
fn count_pdf_pages(bytes: &[u8]) -> Option<usize> {
    let needle = b"/Type /Page";
    let mut count = 0usize;
    let mut pos = 0usize;
    while pos + needle.len() <= bytes.len() {
        let Some(rel) = bytes[pos..].windows(needle.len()).position(|win| win == needle) else {
            break;
        };
        let idx = pos + rel;
        let next = bytes.get(idx + needle.len()).copied();
        // Nur den vollständigen PDF-Namen /Page zählen, keine längeren Namen.
        if next.is_none_or(|byte| b"\0\t\n\x0c\r ()<>[]{}/%".contains(&byte)) {
            count += 1;
        }
        pos = idx + needle.len();
    }
    (count > 0).then_some(count)
}
fn load_musicxml_bytes_for_renderer_guard(path: &Path) -> Option<Vec<u8>> {
    fs::read(path).ok()
}

#[path = "render/sheet.rs"]
mod sheet;
// Keep the master writer as the sole owner of its file. Rebind the
// existing direct route only after the release owner verified its snapshot.
pub(super) fn direct_sheet_after_layout(
    path: &Path,
    prior: &final_pdf_source_commit::FinalPdfSourceCommit,
    before: &str,
    adopted: &str,
    persisted: &str,
) -> anyhow::Result<final_pdf_source_commit::FinalPdfSourceCommit> {
    check_sheet_source(prior, Some(before.as_bytes()))?;
    anyhow::ensure!(adopted == persisted, "Masterlayout: gespeicherte Quelle weicht ab");
    etuschlopf::satz_druck::zulassung::verify_master_layout(before, adopted)?;
    let next = final_pdf_source_commit::bind_committed_master_source_before_renderer_authorized(path);
    check_sheet_source(&next, Some(adopted.as_bytes()))?;
    Ok(next)
}

// The final byte witness is separate from semantic scene approval.
fn check_sheet_source(
    commit: &final_pdf_source_commit::FinalPdfSourceCommit,
    persisted: Option<&[u8]>,
) -> anyhow::Result<()> {
    anyhow::ensure!(commit.closed(), "Satzdruck: Schlussnotation offen");
    let expected = commit.committed_xml().ok_or_else(|| anyhow::anyhow!("Satzdruck: Quellbindung fehlt"))?;
    let actual = persisted.ok_or_else(|| anyhow::anyhow!("Satzdruck: Quelldatei nicht lesbar"))?;
    anyhow::ensure!(actual == expected.as_bytes(),
        "Satzdruck: Datei weicht von gebundener Schlussnotation ab (erwartet {}, gelesen {})",
        crate::sha256::hex(expected.as_bytes()), crate::sha256::hex(actual));
    Ok(())
}

pub(super) fn publish_verified_sheet(
    input_musicxml: &Path,
    output_pdf: &Path,
    final_commit: &final_pdf_source_commit::FinalPdfSourceCommit,
    sheet: etuschlopf::satz_druck::zulassung::Sheet,
) -> anyhow::Result<RenderResult> {
    use anyhow::Context;
    anyhow::ensure!(!final_commit.permits_shadow_renderer(input_musicxml), "Satzdruck: Probe ist keine Druckfreigabe");
    anyhow::ensure!(final_commit.closed(),"Satzdruck: Schlussnotation offen");
    anyhow::ensure!(super::persisted_schema_validation::is_registered_final_renderer_boundary(
        input_musicxml,output_pdf), "Satzdruck: unbekannte Druckgrenze");
    let schema = super::persisted_schema_validation::validate_registered_renderer_source(input_musicxml,output_pdf)
        .map_err(anyhow::Error::msg).context("Satzdruck: Validierung der gespeicherten Quelle")?
        .context("Satzdruck: Schemafreigabe fehlt")?;
    let before=load_musicxml_bytes_for_renderer_guard(input_musicxml);
    check_sheet_source(final_commit,before.as_deref())?;
    let mut rendered=sheet::publish(sheet,input_musicxml,before.as_deref().context("Quelle fehlt")?,output_pdf)?;
    anyhow::ensure!(before==load_musicxml_bytes_for_renderer_guard(input_musicxml),"Druckquelle nach Veröffentlichung verändert");
    println!("ETUSCHLOPF: [XSD-GATE   ] {schema}");
    rendered.message=format!("{schema}\n{}\nFinalRenderCommittedStateClosure v{}: PreRenderFinalization GESCHLOSSEN; RendererMusicXmlWrites 0.\n{}", final_commit.pipeline_line(),env!("CARGO_PKG_VERSION"),rendered.message);
    Ok(rendered)
}
pub(super) fn render_performance_trace_enabled() -> bool {
    env::var_os("ETUSCHLOPF_PERFORMANCE_TRACE").as_deref() == Some(std::ffi::OsStr::new("1"))
}
fn absolute_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .map_or_else(|_| path.to_path_buf(), |dir| dir.join(path))
    }
}

