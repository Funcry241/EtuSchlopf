// Writer-free visible-pitch observation and duplicate-suppression planning.

#[derive(Debug, Clone)]
struct StrictStaffVisiblePitchObservation {
    span: RenderXmlTimelineFragmentSpan,
    midi: i32,
}

#[derive(Debug, Clone)]
struct StrictStaffVisiblePitchMeasureObservation {
    scope: usize,
    notes: Vec<StrictStaffVisiblePitchObservation>,
}

#[derive(Debug, Clone, Copy)]
enum StrictStaffSamePitchGrouping {
    StaffAcrossVoices,
#[cfg(test)]
    ExactVoice,
}

#[derive(Debug, Default)]
struct StrictStaffSamePitchSuppressionPlan {
    candidates_seen: usize,
    replacements: Vec<(usize, usize, String)>,
    actions: Vec<BehindBarsRuleCheckRestAndTieAction>,
}

fn collect_strict_staff_visible_pitch_observations(
    xml: &str,
) -> Vec<StrictStaffVisiblePitchMeasureObservation> {
    let mut measures = Vec::new();
    let mut scan = 0_usize;
    while let Some((measure_start, measure_end, scope_number)) =
        find_next_measure_bounds(xml, scan)
    {
        let measure = &xml[measure_start..measure_end];
        let mut notes = Vec::new();
        for span in collect_render_timeline_fragments_in_segment(
            measure,
            measure_start,
            scope_number,
        )
        .into_iter()
        .filter(|span| span.is_visible_pitched && span.duration > 0 && !span.is_hidden)
        {
            let Some(midi) = midi_from_note_fragment(&span.fragment) else {
                continue;
            };
            notes.push(StrictStaffVisiblePitchObservation { span, midi });
        }
        measures.push(StrictStaffVisiblePitchMeasureObservation {
            scope: scope_number,
            notes,
        });
        scan = measure_end;
    }
    measures
}

fn plan_strict_staff_duplicate_same_pitch_suppression(
    xml: &str,
    _max_actions: usize,
    grouping: StrictStaffSamePitchGrouping,
    _action_kind: &'static str,
) -> StrictStaffSamePitchSuppressionPlan {
    let mut candidates_seen = 0;
    for measure in collect_strict_staff_visible_pitch_observations(xml) {
        let mut by_note: BTreeMap<
            (String, String, i32, i32, i32),
            Vec<RenderXmlTimelineFragmentSpan>,
        > = BTreeMap::new();
        for observation in measure.notes {
            let span = observation.span;
            let grouping_voice = match grouping {
                StrictStaffSamePitchGrouping::StaffAcrossVoices => String::new(),
#[cfg(test)]
                StrictStaffSamePitchGrouping::ExactVoice => span.voice.clone(),
            };
            by_note
                .entry((
                    span.staff.clone(),
                    grouping_voice,
                    span.onset,
                    span.duration,
                    observation.midi,
                ))
                .or_default()
                .push(span);
        }
        for group in by_note.into_values() {
            if group.len() < 2 {
                continue;
            }
            let has_distinct_opposed_stems = group.iter().any(|up| {
                !up.is_chord && up.fragment.contains("<stem>up</stem>")
                    && group.iter().any(|down| {
                        !down.is_chord && up.voice != down.voice
                            && down.fragment.contains("<stem>down</stem>")
                    })
            });
            if has_distinct_opposed_stems {
                continue;
            }
            candidates_seen += 1;
        }
    }

    // These fragments carry no evidence of a shared source identity. Count
    // coincidences for both observers but never suppress a head by geometry.
    StrictStaffSamePitchSuppressionPlan {
        candidates_seen,
        ..StrictStaffSamePitchSuppressionPlan::default()
    }
}

#[cfg(test)]
mod preserved_pitch_multiplicity_tests {
    use super::*;

    #[test]
    fn same_pitch_and_duration_do_not_identify_a_source() {
        for partner in ["<chord/>", ""] {
            let back = if partner.is_empty() { "<backup><duration>24</duration></backup>" } else { "" };
            let pitch = "<pitch><step>D</step><octave>4</octave></pitch><duration>24</duration><voice>1</voice><type>16th</type><stem>up</stem><staff>1</staff>";
            for ordinal in [2, 17, 103] {
                let xml = format!(r#"<score-partwise><part id="P1"><measure number="{ordinal}"><attributes><divisions>96</divisions></attributes><note>{pitch}</note>{back}<note>{partner}{pitch}</note></measure></part></score-partwise>"#);
                for grouping in [StrictStaffSamePitchGrouping::ExactVoice, StrictStaffSamePitchGrouping::StaffAcrossVoices] {
                    let plan = plan_strict_staff_duplicate_same_pitch_suppression(&xml, 8, grouping, "probe");
                    assert_eq!(plan.candidates_seen, 1);
                    assert!(plan.replacements.is_empty() && plan.actions.is_empty());
                }
            }
        }
    }
}
