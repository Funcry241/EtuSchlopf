    use super::*;

    fn score(fifths: i32, mode: &str, pitches: &[&str]) -> String {
        let label = 6 + pitches.len();
        let notes = pitches.iter().map(|pitch| format!(
            r#"<note><pitch>{pitch}</pitch><duration>24</duration><voice>1</voice><type>quarter</type><staff>1</staff></note>"#
        )).collect::<String>();
        format!(r#"<score-partwise><part id="P"><measure number="{label}"><attributes><divisions>24</divisions><key><fifths>{fifths}</fifths>{mode}</key></attributes>{notes}</measure></part></score-partwise>"#)
    }

    #[test]
    fn render_owner_uses_the_bound_signature_with_no_key_rewrite() {
        let sharp = "<step>G</step><alter>1</alter><octave>4</octave>";
        let chromatic = "<step>C</step><alter>1</alter><octave>4</octave>";
        let xml = score(-3, "<mode>minor</mode>", &[sharp, chromatic, sharp]);
        let ((written, audit), receipt) = apply_key_signature_enharmonic_spelling_render_write(
            &xml, "synthetic", Path::new("synthetic.render.musicxml"));
        assert!(audit.written);
        assert_eq!(audit.diatonic_respellings, 2);
        assert_eq!(functional_explicit_key_signatures(&xml), functional_explicit_key_signatures(&written));
        assert!(written.contains(chromatic));
        assert_eq!(written.matches("<step>A</step><alter>-1</alter>").count(), 2);
        let mut receipts = crate::master_state_identity::RenderTransitionReceipts::new();
        receipts.push_block(receipt, &written);
        receipts.discard_unadopted(crate::master_state_identity::RenderDiscardReason::ReadOnlyProbe);
    }

    #[test]
    fn empty_bound_plan_does_not_trigger_respelling() {
        let flat = "<step>G</step><alter>-1</alter><octave>4</octave>";
        let xml = score(2, "<mode>major</mode>", &[flat]);
        let qualified = functional_respelling_plans_for_tonal_frame_from_measure(&xml, 2, 2, false, None);
        assert_eq!(qualified.len(), 1);
        assert_eq!((qualified[0].step, qualified[0].alter), ("F", 1));

        let mut edits = Vec::new();
        let (output, stats) = functional_enharmonic_candidate_with_edits(
            &xml, Vec::new(), &mut |range, text| edits.push((range, text.to_owned())),
        );
        assert_eq!(output.as_bytes(), xml.as_bytes());
        assert_eq!(stats.total, 0);
        assert!(edits.is_empty());
    }

    #[test]
    fn local_rest_custody_follows_only_the_authenticated_render_respelling() {
        use crate::arrangement::{InteriorRoleEpoch, OwnedRhythmicContinuation};
        use crate::arrangement::representation_transport::RepresentationStep;
        use crate::master_state_identity::{RenderDiscardReason, RenderTransitionReceipts};
        use crate::midi_seed::interior_rest_role::tests::emitted_in_meter;

        let (source, stats) = emitted_in_meter(&[(77, 0, 288), (68, 96, 96)], "3");
        let seed = &stats.rhythmic_courses;
        let received = OwnedRhythmicContinuation::receive_test_seed(seed, &source).unwrap();
        let mut epoch = received.interior_role_epoch(&source).unwrap();
        let bound_pitched = |epoch: &InteriorRoleEpoch, xml: &str| {
            let mut lines = epoch.local_voice_rest_inputs(xml);
            let line = lines.next().expect("one original local voice");
            assert!(lines.next().is_none());
            let mut pitched = line.into_iter().filter_map(|(span, source)| source.map(|_| span));
            let note = pitched.next().expect("one original pitched carrier");
            assert!(pitched.next().is_none());
            note
        };
        let original = bound_pitched(&epoch, &source);
        let (fifths, expected_step) = if source[original].contains("<step>G</step>") {
            (-3, "<step>A</step>")
        } else {
            (4, "<step>G</step>")
        };
        let document = roxmltree::Document::parse(&source).unwrap();
        let original_key = document.descendants().find(|node| node.has_tag_name("key"))
            .unwrap().range();
        let key = format!("<key><fifths>{fifths}</fifths><mode>major</mode></key>");
        let mut keyed = source.clone();
        keyed.replace_range(original_key.clone(), &key);
        epoch.carry_operations(&source, &keyed, &[(original_key, &key)], "key fixture")
            .unwrap();
        let span = bound_pitched(&epoch, &keyed);
        let ((written, audit), receipt) = apply_key_signature_enharmonic_spelling_render_write(
            &keyed, "local voice fixture", Path::new("synthetic.render.musicxml"),
        );
        assert!(audit.written && audit.diatonic_respellings > 0);
        let receipt = receipt.expect("the actual #66 writer issued its receipt");
        let journal = receipt.original_render_notes().unwrap().as_ref().unwrap();
        assert!(journal.interior_role_steps()[1].original_operations().iter().any(|(range, note)| {
            *range == span && note.contains(expected_step)
        }));

        let mut strict_epoch = epoch.clone();
        for step in journal.interior_role_steps() {
            let (before, after) = step.original_documents();
            let edits = step.original_operations().iter().map(|(range, replacement)| {
                (range.clone(), replacement.as_str())
            }).collect::<Vec<_>>();
            strict_epoch.carry_operations(before, after, &edits, "unqualified edit").unwrap();
        }
        assert!(!strict_epoch.has_local_voice_rest_groups());

        let foreign = format!("{written}\n");
        assert!(epoch.clone().carry_local_respelling(&keyed, &foreign, &receipt, "foreign output").is_err());
        let mut receipts = RenderTransitionReceipts::new();
        receipts.push_block(Some(receipt), &written);
        let continued = receipts.interior_role_epoch_after(&epoch, &keyed, &written, "actual #66")
            .unwrap();
        let successor = bound_pitched(&continued, &written);
        assert!(written[successor].contains(expected_step));
        receipts.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);

        let old_note = &keyed[span.clone()];
        let changed = old_note.replace("</note>", "<tie type=\"start\"/></note>");
        assert_ne!(old_note, changed);
        let mut wrong = keyed.clone();
        wrong.replace_range(span.clone(), &changed);
        let forged = BlockTransformationReceipt::mint_block_receipt(
            RenderRow66BlockMint { _private: () }, &keyed, &wrong, Some((0, keyed.len())),
        ).unwrap().with_original_respelling(&RenderRow66BlockMint { _private: () }, vec![
            RepresentationStep::recorded(&keyed, &keyed, Vec::new()),
            RepresentationStep::recorded(&keyed, &wrong, vec![(span, changed)]),
        ]);
        assert!(epoch.carry_local_respelling(&keyed, &wrong, &forged, "malformed #66 journal").is_err());
        let mut receipts = RenderTransitionReceipts::new();
        receipts.push_block(Some(forged), &wrong);
        receipts.discard_unadopted(RenderDiscardReason::ReadOnlyProbe);
    }

    #[test]
    fn recognizes_the_sharp_side_and_leaves_the_neutral_placeholder_unbound() {
        let g_flat = "<step>G</step><alter>-1</alter><octave>4</octave>";
        let xml = score(2, "<mode>major</mode>", &[g_flat]);
        let (plans, fifths) = bound_key_diatonic_plans(&xml, &parse_atomic_notes(&xml), None).unwrap();
        assert_eq!(fifths, 2);
        assert_eq!(plans.len(), 1);
        assert_eq!((plans[0].step, plans[0].alter), ("F", 1));
        let placeholder = score(0, "", &[g_flat]);
        assert!(bound_key_diatonic_plans(&placeholder, &parse_atomic_notes(&placeholder), None).is_none());
    }

    #[test]
    fn an_unbound_tie_or_editorial_accidental_is_preserved() {
        let pitch = "<step>G</step><alter>1</alter><octave>4</octave>";
        let xml = score(-3, "<mode>minor</mode>", &[pitch]);
        for modified in [
            xml.replace("</duration>", "</duration><tie type=\"start\"/>"),
            xml.replace("</type>", "</type><accidental cautionary=\"yes\">sharp</accidental>"),
        ] {
            let (plans, _) = bound_key_diatonic_plans(&modified, &parse_atomic_notes(&modified), None).unwrap();
            assert!(plans.is_empty());
        }
    }

    #[test]
    fn key_edit_carries_original_tie_ranges_before_accepting_spellings() {
        use crate::arrangement::representation_transport::RepresentationStep;

        let pitch = "<step>G</step><alter>-1</alter><octave>4</octave>";
        let before = score(0, "", &[pitch, pitch, pitch, pitch, pitch]);
        let mut xml = before.clone();
        let notes = parse_atomic_notes(&before);
        for (index, note) in notes[..4].iter().enumerate().rev() {
            let tie = if index % 2 == 0 { "start" } else { "stop" };
            let block = before[note.note_start..note.note_end].replace(
                "</duration>", &format!("</duration><tie type=\"{tie}\"/>"),
            );
            xml.replace_range(note.note_start..note.note_end, &block);
        }
        let opening = functional_measure_ordinal(&notes[0]);
        let section = opening + 1;
        let split = parse_atomic_notes(&xml)[0].note_end;
        xml.insert_str(split, &format!("</measure><measure number=\"{section}\">"));
        let original = parse_atomic_notes(&xml);
        let mut material = JointReadingOwnerInput {
            source: std::sync::Arc::from(xml.as_str()),
            heads: original.iter().enumerate().map(|(index, note)| JointReadingOwnerHead {
                grace_host: None,
                source_event_id: MaterialSourceEventId(index / 2),
                attack_id: SoundingAttackId(index / 2),
                measure: 1, onset: note.start, duration: 24, staff: note.staff.clone(),
                visible: true, diatonic: 32, continuation: note.tie_stop,
                source_span: note.note_start..note.note_end,
                early_diatonic: None,
                u1a_c3_span: None,
            }).collect(),
            opening_tonality: SeedOpeningTonality::default(),
            tonal: derive_tonal_spelling_decision(&xml, &original),
            groups: Vec::new(),
            unknown_groups: std::collections::BTreeMap::new(),
        };
        let measure = functional_measure_ordinal(&original[0]);
        let keyed = rewrite_key_signature_for_measure_plain(&xml, measure, 2);
        let mut key_edits = key_signature_for_measure_edits(&xml, measure, 2);
        key_edits.reverse();
        let key_step = RepresentationStep::recorded(&xml, &keyed,
            key_edits.into_iter().map(|(start, end, text)| (start..end, text)).collect());
        let notes = parse_atomic_notes(&keyed);
        let plans = functional_respelling_plans_for_tonal_frame_from_measure(&keyed, 2, 2, false, None);
        assert_eq!(plans.len(), notes.len());
        assert_ne!(notes[0].note_start, original[0].note_start);

        let retained_starts = |material, plans| key_change_render_respelling_plans(&key_step, material, plans)
            .into_iter().map(|plan| plan.note_start).collect::<Vec<_>>();
        let partial = plans.iter().filter(|plan| plan.note_start != notes[0].note_start)
            .cloned().collect();
        assert_eq!(retained_starts(Some(&material), partial),
            vec![notes[4].note_start, notes[3].note_start, notes[2].note_start]);
        assert_eq!(retained_starts(Some(&material), plans.clone()),
            notes.iter().rev().map(|note| note.note_start).collect::<Vec<_>>());
        assert_eq!(retained_starts(None, plans), vec![notes[4].note_start]);

        let profile = TONAL_EVIDENCE_PROFILES[2];
        material.tonal.selected_profile = Some(profile);
        material.tonal.scorewide_attempted = false;
        material.tonal.selected_measure = Some(section);
        material.tonal.target_fifths = Some(profile.fifths);
        material.tonal.final_section = Some(FinalSectionTonalKeyCandidate {
            boundary_measure: section, end_measure: section, profile, tail_notes: 4,
            chromatic_notes: 0, accidental_before: 4, accidental_after: 0, saving_percent: 100,
        });
        material.project_render_tonal_spelling().unwrap();
        assert_eq!(material.heads.iter().map(|head| head.diatonic).collect::<Vec<_>>(),
            vec![32, 32, 31, 31, 31]);

        let keyed = rewrite_key_signature_for_measure_plain(&xml, section, profile.fifths);
        let edits = key_signature_for_measure_edits(&xml, section, profile.fifths);
        let step = RepresentationStep::recorded(&xml, &keyed,
            edits.into_iter().rev().map(|(start, end, text)| (start..end, text)).collect());
        assert!(validate_joint_tonal_closure(&material, &keyed, true).is_err());
        let plans = render_tonal_key_respelling_plans(&step, &material.tonal, Some(&material));
        let (written, stats) = functional_enharmonic_candidate_from_plans(&keyed, plans);
        assert_eq!(stats.total, 3);
        assert!(validate_joint_tonal_closure(&material, &written, true).is_ok());
    }

    #[test]
    fn chromatic_passing_spelling_follows_both_directions() {
        let c = "<step>C</step><octave>4</octave>";
        let c_sharp = "<step>C</step><alter>1</alter><octave>4</octave>";
        let e_flat = "<step>E</step><alter>-1</alter><octave>4</octave>";
        let xml = score(-3, "<mode>minor</mode>", &[c, c_sharp, e_flat, c_sharp, c]);
        let ((written, audit), receipt) = apply_key_signature_enharmonic_spelling_render_write(
            &xml, "synthetic", Path::new("synthetic.render.musicxml"));
        assert!(audit.written);
        assert_eq!(audit.chromatic_passing_respellings, 2);
        assert_eq!(written.matches("<step>D</step><alter>-1</alter>").count(), 2);
        assert_eq!(functional_explicit_key_signatures(&xml), functional_explicit_key_signatures(&written));
        let mut receipts = crate::master_state_identity::RenderTransitionReceipts::new();
        receipts.push_block(receipt, &written);
        receipts.discard_unadopted(crate::master_state_identity::RenderDiscardReason::ReadOnlyProbe);
    }

    #[test]
    fn chromatic_passing_spelling_requires_a_bound_three_note_figure() {
        let c = "<step>C</step><octave>4</octave>";
        let c_sharp = "<step>C</step><alter>1</alter><octave>4</octave>";
        let d = "<step>D</step><octave>4</octave>";
        let e_flat = "<step>E</step><alter>-1</alter><octave>4</octave>";
        let xml = score(-3, "<mode>minor</mode>", &[c, c_sharp, e_flat]);
        for rejected in [
            score(-3, "<mode>minor</mode>", &[c, c_sharp, d]),
            xml.replace("</note><note><pitch><step>E", "</note><forward><duration>24</duration></forward><note><pitch><step>E"),
            xml.replace("</note><note><pitch><step>E", "</note><note print-object=\"no\"><pitch><step>E"),
            xml.replace("</note><note><pitch><step>E", "</note><note><chord/><pitch><step>E"),
            xml.replace("</note><note><pitch><step>E", &format!("</note></measure><measure number=\"{}\"><note><pitch><step>E", xml.len())),
            xml.replace("<alter>1</alter><octave>4</octave></pitch>", "<alter>1</alter><octave>4</octave></pitch><tie type=\"start\"/>"),
        ] {
            let (plans, _) = bound_key_diatonic_plans(&rejected, &parse_atomic_notes(&rejected), None).unwrap();
            assert!(plans.is_empty(), "{rejected}");
        }
        let relocated = xml.replace(&format!("number=\"{}\"", 6 + [c, c_sharp, e_flat].len()),
            &format!("number=\"{}\"", xml.len() + 1))
            .replace("<voice>1</voice>", "<voice>7</voice>");
        let third = score(-3, "<mode>minor</mode>", &[c, c_sharp, e_flat]);
        let second_figure = third.split_once("</attributes>").unwrap().1.split_once("</measure>").unwrap().0;
        let second_measure = format!("<measure number=\"{}\">{second_figure}</measure>", relocated.len());
        let duplicated = relocated.replace("</part>", &format!("{second_measure}</part>"));
        let (both, _) = bound_key_diatonic_plans(&duplicated, &parse_atomic_notes(&duplicated), None).unwrap();
        assert_eq!(both.len(), 2);
        assert!(both.iter().all(|plan| (plan.step, plan.alter, plan.octave) == ("D", -1, 4)));

        let (plans, _) = bound_key_diatonic_plans(&relocated, &parse_atomic_notes(&relocated), None).unwrap();
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].kind, FunctionalRespellingKind::ChromaticPassing);
    }
