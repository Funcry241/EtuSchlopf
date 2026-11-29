use super::*;

#[test]
fn final_chord_emits_the_original_rest_in_its_sealed_successor_voice() {
    for (bar_label, original_voice, successor_voice, foreign) in
        [(37, 3, 4, false), (54, 4, 8, false), (73, 3, 4, true)]
    {
        let sounding = format!(
            "<note><pitch><step>F</step><octave>4</octave></pitch><duration>96</duration><voice>{original_voice}</voice><type>quarter</type><staff>1</staff></note>"
        );
        let rest = format!(
            "<note><rest/><duration>96</duration><voice>{original_voice}</voice><type>quarter</type><staff>1</staff></note>"
        );
        let conflicting_cursor = if foreign {
            format!("<backup><duration>96</duration></backup><note><pitch><step>G</step><octave>5</octave></pitch><duration>96</duration><voice>{successor_voice}</voice><type>quarter</type><staff>1</staff></note>")
        } else {
            String::new()
        };
        let source = format!(
            "<score-partwise><part id=\"P1\"><measure number=\"{bar_label}\"><attributes><divisions>96</divisions><time><beats>2</beats><beat-type>4</beat-type></time></attributes>{sounding}{rest}{conflicting_cursor}</measure></part></score-partwise>"
        );
        let parsed = FinalChordBindingSource::parse(&source).unwrap();
        let notes = note_index(&parsed.measures);
        let pitch_start = source.find(&sounding).unwrap();
        let rest_start = source.find(&rest).unwrap();
        let pitch_range = pitch_start..pitch_start + sounding.len();
        let rest_range = rest_start..rest_start + rest.len();
        let bound_source = 17;
        let canonical = BTreeMap::from([((pitch_range.start, pitch_range.end), bound_source)]);
        let mut voices = frozen_serialized_voice_plan_for_rest_role_replay_test("1", &successor_voice.to_string());
        voices.source_to_label.insert(bound_source, successor_voice.to_string());

        let mut edits = Vec::new();
        let pitch_in_successor = final_chord_set_child_text(&sounding, "voice", &successor_voice.to_string()).unwrap();
        final_chord_push_edit(&mut edits, pitch_range.start, pitch_range.end, pitch_in_successor.clone());
        let mut plan = final_chord_finalize_bound_plan(&source, edits, Vec::new(), true).unwrap();
        let proposed = bind_group(&source, &[(pitch_range.clone(), Some(bound_source)), (rest_range.clone(), None)],
            &notes, &canonical, &voices, &plan.edits).unwrap();
        plan.local_voice_rest_proposals.push(proposed);

        let mut receipts = crate::master_state_identity::RenderTransitionReceipts::new();
        let rendered = project_final_chord_encoding_plan_with_provenance_with_receipts(&source, &plan, &mut receipts).unwrap();
        receipts.discard_unadopted(crate::master_state_identity::RenderDiscardReason::ReadOnlyProbe);
        let carried = rendered.non_pitched_continuations.iter().find(|carrier| {
            (carrier.source_note_start..carrier.source_note_end) == rest_range
        }).unwrap();
        assert_eq!(carried.carrier, FinalChordNonPitchedCarrier::Note);
        assert!(rendered.xml.contains(&pitch_in_successor));
        let expected_rest = if foreign { rest } else {
            final_chord_set_child_text(&rest, "voice", &successor_voice.to_string()).unwrap()
        };
        assert_eq!(&rendered.xml[carried.projected_start..carried.projected_end], expected_rest);
    }
}

#[test]
fn an_unproved_independent_lane_keeps_its_relabel_out_of_the_other_measures() {
    for (first, second) in [(8, 9), (63, 64)] {
        check_local_proofs_are_independent(first, second);
    }
}

fn check_local_proofs_are_independent(first: usize, second: usize) {
    let sounded = "<note><pitch><step>F</step><octave>4</octave></pitch><duration>96</duration><voice>3</voice><type>quarter</type><staff>1</staff></note>";
    let rest = "<note><rest/><duration>96</duration><voice>3</voice><type>quarter</type><staff>1</staff></note>";
    let extra = "<backup><duration>96</duration></backup><note><pitch><step>G</step><octave>5</octave></pitch><duration>96</duration><voice>4</voice><type>quarter</type><staff>1</staff></note>";
    let xml = format!(
        "<score-partwise><part id=\"P1\"><measure number=\"{first}\"><attributes><divisions>96</divisions><time><beats>2</beats><beat-type>4</beat-type></time></attributes>{sounded}{rest}</measure><measure number=\"{second}\">{sounded}{rest}{extra}</measure></part></score-partwise>"
    );
    let source = FinalChordBindingSource::parse(&xml).unwrap();
    let notes = note_index(&source.measures);
    let mut voices = frozen_serialized_voice_plan_for_rest_role_replay_test("1", "4");
    let mut edits = Vec::new();
    let mut origins = BTreeMap::new();
    let mut proposals = Vec::new();
    for (bar, measure) in source.measures.iter().enumerate() {
        let [note, pause, ..] = measure.notes.as_slice() else { panic!("expected a local lane") };
        let input = note.range.clone();
        let sounding_identity = 17 + bar;
        origins.insert((input.start, input.end), sounding_identity);
        voices.source_to_label.insert(sounding_identity, "4".to_string());
        final_chord_push_edit(&mut edits, input.start, input.end,
            final_chord_set_child_text(sounded, "voice", "4").unwrap());
        proposals.push(vec![(input, Some(sounding_identity)), (pause.range.clone(), None)]);
    }
    let mut plan = final_chord_finalize_bound_plan(&xml, edits, Vec::new(), true).unwrap();
    let transfers = proposals.iter().map(|group| {
        bind_group(&xml, group, &notes, &origins, &voices, &plan.edits).unwrap()
    }).collect::<Vec<_>>();
    let mut independent = plan.clone();
    independent.local_voice_rest_proposals = transfers[..1].to_vec();
    plan.local_voice_rest_proposals = transfers;
    let isolated = project_final_chord_encoding_plan_with_provenance(&xml, &independent).unwrap();
    let joint = project_final_chord_encoding_plan_with_provenance(&xml, &plan).unwrap();
    assert_eq!(joint.xml, isolated.xml);
    for (index, proposal) in proposals.iter().enumerate() {
        let rest_span = &proposal[1].0;
        let receipt = joint.non_pitched_continuations.iter().find(|receipt| {
            (receipt.source_note_start..receipt.source_note_end) == *rest_span
        }).unwrap();
        let voice = if index == 0 { "4" } else { "3" };
        let expected = final_chord_set_child_text(rest, "voice", voice).unwrap();
        assert_eq!(&joint.xml[receipt.projected_start..receipt.projected_end], expected);
    }
}

#[test]
fn reciprocal_written_lanes_need_both_original_source_sets_and_exact_support() {
    for (bar_label, known_return, return_ticks) in [(49, true, 96), (57, false, 96), (71, true, 48)] {
        let note = |pitch, duration, voice| format!("<note><pitch><step>{pitch}</step><octave>4</octave></pitch><duration>{duration}</duration><voice>{voice}</voice><staff>1</staff></note>");
        let side = note("E", 96, 3);
        let returns = note("G", return_ticks, 4);
        let stays = note("A", 192 - return_ticks, 4);
        let rest = "<note><rest/><duration>96</duration><voice>3</voice><staff>1</staff></note>";
        let xml = format!("<score-partwise><part id=\"reciprocal\"><measure number=\"{bar_label}\"><attributes><divisions>96</divisions><time><beats>2</beats><beat-type>4</beat-type></time></attributes>{side}{rest}<backup><duration>192</duration></backup>{returns}{stays}</measure></part></score-partwise>");
        let proof = FinalChordBindingSource::parse(&xml).unwrap();
        let notes = note_index(&proof.measures);
        let span = |text: &str| { let start = xml.find(text).unwrap(); start..start + text.len() };
        let side_span = span(&side);
        let return_span = span(&returns);
        let stay_span = span(&stays);
        let rest_span = span(rest);
        let original_sources = [(side_span.clone(), 34), (return_span.clone(), 39), (stay_span, 58)]
            .into_iter().filter(|(_, source)| *source != 39 || known_return)
            .map(|(range, source)| ((range.start, range.end), source)).collect();
        let mut voices = frozen_serialized_voice_plan_for_rest_role_replay_test("1", "4");
        voices.source_to_label.extend([(34, "4".into()), (39, "3".into()), (58, "4".into())]);
        let mut edits = Vec::new();
        for (range, input, voice) in [(&side_span, &side, "4"), (&return_span, &returns, "3")] {
            final_chord_push_edit(&mut edits, range.start, range.end,
                final_chord_set_child_text(input, "voice", voice).unwrap());
        }
        let mut plan = final_chord_finalize_bound_plan(&xml, edits, Vec::new(), true).unwrap();
        let group = [(side_span.clone(), Some(34)), (rest_span.clone(), None)];
        plan.local_voice_rest_proposals.push(bind_group(&xml, &group, &notes, &original_sources,
            &voices, &plan.edits).unwrap());
        let mut rest_edits = Vec::new();
        let (rendered, _, used) = execute_final_chord_encoding_plan(&xml, &plan, &mut rest_edits);
        assert!(rendered.unwrap().contains(rest));
        let exchange = used.written_lane_exchanges.get(&(rest_span.start, rest_span.end));
        if known_return && return_ticks == 96 {
            let exchange = exchange.expect("reciprocal original source partition");
            assert_eq!(exchange.anchors(), &[(return_span.clone(), 39)]);
            assert_eq!((exchange.original_voice(), exchange.other_voice()), (3, 4));
            assert_eq!(used.local_voice_transfers[&(return_span.start, return_span.end)], (4, 3));
            assert_eq!(used.local_voice_transfers[&(side_span.start, side_span.end)], (3, 4));
        } else {
            assert!(exchange.is_none());
        }
    }
}
