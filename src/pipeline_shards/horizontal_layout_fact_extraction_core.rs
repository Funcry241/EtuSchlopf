#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct MeasureHorizontalLayoutFacts {
    is_initial_measure_in_sequence: bool,
    note_element_count: usize,
    beam_element_count: usize,
    alter_element_count: usize,
    octave_shift_element_count: usize,
    clef_element_count: usize,
    direction_element_count: usize,
    eighth_type_count: usize,
    sixteenth_type_count: usize,
    thirty_second_type_count: usize,
    extreme_register_note_count: usize,
    distinct_voice_count: usize,
    distinct_staff_count: usize,
    lower_clef_element_count: usize,
    lower_visible_pitched_note_count: usize,
    lower_visible_non_rest_note_count: usize,
    lower_visible_rest_count: usize,
    octave_shift_start_count: usize,
    following_accidental_clearance_edges: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LegacyHorizontalLayoutStateObservation {
    has_new_system_print: bool,
    double_quoted_lower_clef_count: usize,
}

fn extract_measure_horizontal_layout_facts(
    measure: &str,
    is_initial_measure_in_sequence: bool,
) -> MeasureHorizontalLayoutFacts {
    MeasureHorizontalLayoutFacts {
        is_initial_measure_in_sequence,
        note_element_count: measure.matches("<note").count(),
        beam_element_count: measure.matches("<beam").count(),
        alter_element_count: measure.matches("<alter>").count(),
        octave_shift_element_count: measure.matches("<octave-shift").count(),
        clef_element_count: measure.matches("<clef").count(),
        direction_element_count: measure.matches("<direction").count(),
        eighth_type_count: measure.matches("<type>eighth</type>").count(),
        sixteenth_type_count: measure.matches("<type>16th</type>").count(),
        thirty_second_type_count: measure.matches("<type>32nd</type>").count(),
        extreme_register_note_count: count_extreme_register_notes(measure),
        distinct_voice_count: collect_simple_tag_values(measure, "voice").len(),
        distinct_staff_count: collect_simple_tag_values(measure, "staff").len(),
        lower_clef_element_count: measure.matches("<clef number=\"2\"").count()
            + measure.matches("<clef number='2'").count(),
        lower_visible_pitched_note_count: count_visible_staff_notes(measure, "2"),
        lower_visible_non_rest_note_count: count_visible_staff_notes_in_measure(measure, "2"),
        lower_visible_rest_count: count_visible_staff_rests(measure, "2"),
        octave_shift_start_count: count_octave_shift_starts_in_fragment(measure),
        following_accidental_clearance_edges: 0,
    }
}

fn observe_legacy_horizontal_layout_state_from_planned_system_state(
    measure: &str,
    planned_starts_new_system: bool,
) -> LegacyHorizontalLayoutStateObservation {
    LegacyHorizontalLayoutStateObservation {
        has_new_system_print: planned_starts_new_system,
        double_quoted_lower_clef_count: measure.matches("<clef number=\"2\">").count(),
    }
}


#[derive(Debug, Clone, PartialEq, Eq)]
struct HorizontalLayoutFactSnapshot {
    slots: Vec<MeasureHorizontalLayoutFacts>,
}

impl HorizontalLayoutFactSnapshot {
    fn capture(xml: &str) -> anyhow::Result<Self> {
        let mut slots = Vec::new();
        let mut scan = 0usize;

        while let Some(rel) = xml[scan..].find("<measure") {
            let start = scan + rel;
            let Some(open_end_rel) = xml[start..].find('>') else {
                anyhow::bail!("HorizontalLayoutFactSnapshot: unvollstaendiges measure-Starttag");
            };
            let open_end = start + open_end_rel + 1;
            let Some(close_rel) = xml[open_end..].find("</measure>") else {
                anyhow::bail!("HorizontalLayoutFactSnapshot: unvollstaendiger measure-Block");
            };
            let close_end = open_end + close_rel + "</measure>".len();
            let measure = &xml[start..close_end];
            let is_initial_measure_in_sequence = slots.is_empty();
            slots.push(extract_measure_horizontal_layout_facts(
                measure,
                is_initial_measure_in_sequence,
            ));
            scan = close_end;
        }

        if slots.is_empty() {
            anyhow::bail!("HorizontalLayoutFactSnapshot: keine strukturellen measure-Slots gefunden");
        }
        Ok(Self { slots })
    }

    fn capture_final_notation(xml: &str) -> anyhow::Result<Self> {
        let mut snapshot = Self::capture(xml)?;
        let timeline_facts =
            crate::final_notation_timeline_facts::observe_final_notation_timeline_measure_facts(
                xml,
            )?;
        if snapshot.slots.len() != timeline_facts.len() {
            anyhow::bail!(
                "HorizontalLayoutFinalNotationFacts: strukturelle Slots {} und Timeline-Facts {} besitzen keine exakte Bindung",
                snapshot.slots.len(),
                timeline_facts.len()
            );
        }
        for (slot, timeline) in snapshot.slots.iter_mut().zip(timeline_facts.iter()) {
            slot.following_accidental_clearance_edges =
                timeline.following_accidental_clearance_edges;
        }
        Ok(snapshot)
    }


}

#[cfg(test)]
fn observe_legacy_horizontal_layout_state(measure: &str) -> LegacyHorizontalLayoutStateObservation {
    observe_legacy_horizontal_layout_state_from_planned_system_state(
        measure,
        measure.contains("<print new-system=\"yes\""),
    )
}

#[cfg(test)]
mod horizontal_layout_fact_extraction_tests {
    use super::{
        dense_register_notation_score_and_width, extract_measure_horizontal_layout_facts,
        legacy_pianistic_readability_projection, observe_legacy_horizontal_layout_state,
        visual_layout_pressure_score,
    };

    #[test]
    fn layout_projections_match_reference_values() {
        // Fixed results from the former legacy projections on these three fragments.
        let cases = [
            (
                true,
                r#"<measure number="1"><attributes><clef number="1"><sign>G</sign></clef><clef number="2"><sign>F</sign></clef></attributes><note><pitch><step>C</step><octave>2</octave></pitch><type>16th</type><voice>1</voice><staff>2</staff><beam number="1">begin</beam></note><note><rest/><type>16th</type><voice>2</voice><staff>2</staff></note></measure>"#,
                (11, 1175),
                (0, vec![]),
                (false, 28),
            ),
            (
                false,
                r#"<measure number="7"><print new-system="yes"/><attributes><clef number="2"><sign>F</sign></clef><clef number="2"><sign>G</sign></clef></attributes><direction><direction-type><octave-shift type="down" size="8"/></direction-type></direction><note><pitch><step>C</step><alter>1</alter><octave>6</octave></pitch><type>32nd</type><voice>1</voice><staff>2</staff><beam number="1">begin</beam></note><note><pitch><step>D</step><octave>6</octave></pitch><type>16th</type><voice>2</voice><staff>2</staff><beam number="1">end</beam></note><note><pitch><step>E</step><octave>6</octave></pitch><type>eighth</type><voice>3</voice><staff>2</staff></note><note><pitch><step>F</step><octave>6</octave></pitch><type>eighth</type><voice>3</voice><staff>2</staff></note></measure>"#,
                (78, 1510),
                (
                    48,
                    vec![
                        "Oktavierungszeichen",
                        "temporäre Schlüsselwechsel",
                        "Richtungs-/Dynamikzeichen",
                        "extreme Registerlage",
                        "mehrere Stimmen/Systeme",
                    ],
                ),
                (true, 64),
            ),
            (
                false,
                r#"<measure number="12"><attributes><clef number='2'><sign>F</sign></clef></attributes><direction><direction-type><words>dolce</words></direction-type></direction><note print-object="no"><pitch><step>C</step><octave>1</octave></pitch><type>16th</type><voice>1</voice><staff>2</staff></note><note><rest/><type>eighth</type><voice>2</voice><staff>2</staff></note></measure>"#,
                (27, 1255),
                (19, vec!["temporäre Schlüsselwechsel", "Richtungs-/Dynamikzeichen"]),
                (false, 8),
            ),
        ];
        for (index, (initial, measure, dense, pressure, readability)) in cases.into_iter().enumerate() {
            let facts = extract_measure_horizontal_layout_facts(measure, initial);
            let state = observe_legacy_horizontal_layout_state(measure);
            assert_eq!(dense_register_notation_score_and_width(&facts), dense, "dense {index}");
            assert_eq!(visual_layout_pressure_score(&facts), pressure, "pressure {index}");
            assert_eq!(
                legacy_pianistic_readability_projection(&facts, &state),
                readability,
                "readability {index}"
            );
        }
    }

    #[test]
    fn horizontal_layout_facts_expose_observation_not_decision() {
        let measure = "<measure number=\"\
9\"><print new-system=\"yes\"/><note><pitch><step>C</step><octave>4</octave></pitch><voice>1</voice><staff>1</staff></note></measure>";
        let facts = extract_measure_horizontal_layout_facts(measure, false);
        let state = observe_legacy_horizontal_layout_state(measure);

        assert_eq!(facts.note_element_count, 1);
        assert!(!facts.is_initial_measure_in_sequence);
        assert!(state.has_new_system_print);
    }
    #[test]
    fn planned_system_state_observation_matches_legacy_materialized_state() {
        let measure = r#"<measure><print new-system="yes"/><clef number="2"><sign>F</sign></clef></measure>"#;
        let legacy = observe_legacy_horizontal_layout_state(measure);
        let planned = super::observe_legacy_horizontal_layout_state_from_planned_system_state(
            measure,
            true,
        );
        assert_eq!(planned, legacy);
    }



}
