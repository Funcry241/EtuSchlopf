//! Corpus-independent functional tests; compiled only by the cfg(test) module.
use crate::reference::{OpeningTempoDecision, TempoMark};

fn quarter_mark(per_minute: u32) -> TempoMark {
    TempoMark {
        beat_unit: "quarter",
        dotted: false,
        per_minute,
        quarter_bpm: f64::from(per_minute),
        approximate: false,
    }
}

fn insert_tempo(xml: &mut String, mark: &TempoMark) -> usize {
    let locator = crate::structural_write_authority::first_structural_measure_locator(xml).unwrap();
    super::insert_tempo_words_direction_into_measure(xml, &locator, mark).0
}

fn synthetic_opening_xml(direction: &str) -> String {
    let opening = 17;
    format!("<score-partwise><part id=\"Synthetic\"><measure number=\"{opening}\"><attributes/>{direction}</measure></part></score-partwise>")
}

fn dotted_mark() -> TempoMark {
    TempoMark {
        beat_unit: "quarter",
        dotted: true,
        per_minute: 42,
        quarter_bpm: 62.4,
        approximate: true,
    }
}

fn assert_coherent_initial_tempo(xml: &str, mark: &TempoMark) {
    let doc = roxmltree::Document::parse(xml).unwrap();
    let first = doc.descendants().find(|node| node.has_tag_name("measure")).unwrap();
    let mut sounds = doc.descendants().filter(|n| n.has_tag_name("sound")).filter_map(|n| {
        n.attribute("tempo").and_then(|value| value.parse::<f64>().ok()).map(|value| (n, value))
    });
    let (sound, tempo) = sounds.next().unwrap();
    assert_eq!(tempo, mark.quarter_bpm);
    assert!(sounds.next().is_none());
    let direction = sound.parent().unwrap();
    assert!(direction.has_tag_name("direction"));
    assert_eq!(direction.parent(), Some(first));
    let metronome = direction.descendants().find(|n| n.has_tag_name("metronome")).unwrap();
    let field = |name| metronome.children().find(|n| n.has_tag_name(name)).and_then(|n| n.text());
    assert_eq!(field("beat-unit"), Some(mark.beat_unit));
    assert_eq!(metronome.children().any(|n| n.has_tag_name("beat-unit-dot")), mark.dotted);
    let per_minute = if mark.approximate {
        format!("ca. {}", mark.per_minute)
    } else {
        mark.per_minute.to_string()
    };
    assert_eq!(field("per-minute"), Some(per_minute.as_str()));
}

#[test]
fn coherent_tempo_preserves_notes_and_unrelated_measure_under_renaming_and_relocation() {
    let mark = quarter_mark(105);
    for (part, number) in [("SyntheticAlpha", 17), ("SyntheticBeta", 43)] {
        for unrelated in [
            "",
            "<direction><direction-type><words>synthetic annotation</words></direction-type></direction>",
        ] {
            let note = "<note><pitch><step>D</step><octave>4</octave></pitch><duration>12</duration><voice>1</voice><staff>1</staff></note>";
            let next = number + 1;
            let other = format!("<measure number=\"{next}\">{unrelated}{note}{note}</measure>");
            let mut xml = format!(
                "<score-partwise><part id=\"{part}\"><measure number=\"{number}\"><attributes><divisions>12</divisions></attributes>{note}</measure>{other}</part></score-partwise>"
            );
            assert_eq!(insert_tempo(&mut xml, &mark), 1);
            assert_coherent_initial_tempo(&xml, &mark);
            assert!(xml.contains(&other));
            assert_eq!(xml.matches(note).count(), 3);
            let once = xml.clone();
            assert_eq!(insert_tempo(&mut xml, &mark), 0);
            assert_eq!(xml, once);
        }
    }
}

#[test]
fn writer_preserves_the_owner_rate_and_adds_no_mark_without_decision() {
    for mark in [
        TempoMark { quarter_bpm: 30.25, approximate: true, ..quarter_mark(30) },
        TempoMark { quarter_bpm: 220.5, approximate: true, ..quarter_mark(221) },
        TempoMark {
            beat_unit: "quarter",
            dotted: true,
            per_minute: 42,
            quarter_bpm: 62.4,
            approximate: true,
        },
        TempoMark {
            beat_unit: "eighth",
            dotted: true,
            per_minute: 80,
            quarter_bpm: 60.0,
            approximate: false,
        },
    ] {
        let mut xml = synthetic_opening_xml("");
        assert_eq!(insert_tempo(&mut xml, &mark), 1);
        assert_coherent_initial_tempo(&xml, &mark);
    }

    for candidate in [None, Some(OpeningTempoDecision::Missing("insufficient_anchors"))] {
        let mut xml = synthetic_opening_xml("");
        let before = xml.clone();
        let receipts = super::apply_expression_polish(&mut xml, candidate.as_ref(), None).unwrap();
        assert_eq!(receipts.len(), 0);
        assert_eq!(xml, before);
    }
}

#[test]
fn equivalent_dotted_mark_and_raw_sound_are_preserved_on_replay() {
    let mut xml = synthetic_opening_xml("<direction><direction-type><metronome><beat-unit>quarter</beat-unit><beat-unit-dot/><per-minute>ca. 42</per-minute></metronome></direction-type><staff>1</staff><sound tempo=\"62.4\"/></direction>");
    let before = xml.clone();
    assert_eq!(insert_tempo(&mut xml, &dotted_mark()), 0);
    assert_eq!(insert_tempo(&mut xml, &dotted_mark()), 0);
    assert_eq!(xml, before);
}

#[test]
fn equal_numeric_visible_native_mark_already_owns_implicit_playback() {
    let mut xml = synthetic_opening_xml("<direction><direction-type><metronome><beat-unit>quarter</beat-unit><beat-unit-dot/><per-minute>42.0</per-minute></metronome></direction-type></direction>");
    let before = xml.clone();
    let mark = TempoMark { quarter_bpm: 63.0, approximate: false, ..dotted_mark() };
    assert_eq!(insert_tempo(&mut xml, &mark), 0);
    assert_eq!(xml, before);
}

#[test]
fn equivalent_dotted_visible_words_gain_only_raw_sound() {
    let existing = "<direction><direction-type><words>&#x2669;. = ca. 42</words></direction-type><staff>2</staff></direction>";
    let mut xml = synthetic_opening_xml(existing);
    assert_eq!(insert_tempo(&mut xml, &dotted_mark()), 1);
    assert_eq!(xml.matches("<sound tempo=\"62.4\"/>").count(), 1);
    assert!(!xml.contains("<metronome"));
    assert!(xml.contains(existing));
    let once = xml.clone();
    assert_eq!(insert_tempo(&mut xml, &dotted_mark()), 0);
    assert_eq!(xml, once);
}

#[test]
fn equivalent_raw_sound_gains_only_dotted_visible_mark() {
    let mut xml = synthetic_opening_xml("<direction><direction-type><words></words></direction-type><sound tempo=\"62.4\"/></direction>");
    assert_eq!(insert_tempo(&mut xml, &dotted_mark()), 1);
    assert_eq!(xml.matches("<sound tempo=\"62.4\"/>").count(), 1);
    assert_eq!(xml.matches("<beat-unit-dot/>").count(), 1);
    assert_eq!(xml.matches("<per-minute>ca. 42</per-minute>").count(), 1);
    let once = xml.clone();
    assert_eq!(insert_tempo(&mut xml, &dotted_mark()), 0);
    assert_eq!(xml, once);
}

#[test]
fn conflicting_visible_or_playback_marks_are_preserved() {
    for direction in [
        "<direction><direction-type><metronome><beat-unit>quarter</beat-unit><per-minute>42</per-minute></metronome></direction-type></direction>",
        "<direction><direction-type><words>&#x2669;. = ca. 42</words></direction-type><sound tempo=\"63\"/></direction>",
        "<sound tempo=\"96\"/>",
    ] {
        let mut xml = synthetic_opening_xml(direction);
        let before = xml.clone();
        assert_eq!(insert_tempo(&mut xml, &dotted_mark()), 0);
        assert_eq!(xml, before);
    }
}

#[test]
fn authored_direction_retains_words_and_owns_both_representations() {
    let mut xml = synthetic_opening_xml("");
    let authored = super::AuthoredOpeningTempo {
        unit: "half",
        dotted: true,
        rate: 52,
        words: "Tempo & Ausdruck".into(),
    };
    let no_measured_tempo = OpeningTempoDecision::Missing("insufficient_anchors");
    let receipts =
        super::apply_expression_polish(&mut xml, Some(&no_measured_tempo), Some(&authored)).unwrap();
    assert_eq!(receipts.len(), 1);
    let doc = roxmltree::Document::parse(&xml).unwrap();
    assert!(doc.descendants().any(|node| {
        node.has_tag_name("words") && node.text() == Some("Tempo & Ausdruck")
    }));
    assert_coherent_initial_tempo(&xml, &TempoMark {
        beat_unit: "half", dotted: true, per_minute: 52, quarter_bpm: 156.0, approximate: false
    });
}

#[test]
fn combined_direction_has_one_receipt_and_survives_real_master_adoption() {
    use crate::master_state_identity::MasterLineage;
    use crate::master_state_identity::tests::synthetic_genesis_for_tests;
    use crate::structural_write_authority::MasterAdoptedState;
    let xml = synthetic_opening_xml("");
    let lineage = MasterLineage::lineage_from_genesis(synthetic_genesis_for_tests(&xml));
    let mut adopted = MasterAdoptedState::adopt_genesis_state(xml, lineage);
    let mark = dotted_mark();
    for expected in [1, 0] {
        let count = adopted.adopt_in_place_transformation("SyntheticTempoConstruction", |xml| {
            let locator =
                crate::structural_write_authority::first_structural_measure_locator(xml).unwrap();
            let (count, receipts) =
                super::insert_tempo_words_direction_into_measure(xml, &locator, &mark);
            assert_eq!(receipts.len(), expected);
            (count, receipts)
        });
        assert_eq!(count, expected);
        assert_coherent_initial_tempo(adopted.document(), &mark);
        assert!(adopted.lineage().lineage_continuity_holds(adopted.document()));
    }
}

mod batch_input_admission_tests {
    use super::super::{
        BatchWavPreflightFailure, ProjectWavFinding, WavMonoReadError, decode_wav_mono_samples,
        scan_batch_projects, validate_batch_projects, validate_project_input_files,
    };
    use std::path::{Path, PathBuf};

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            let nonce = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
            let dir = std::env::temp_dir().join(format!("wav-admission-{}-{nonce}", std::process::id()));
            std::fs::create_dir(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }

    type SyntheticNote = (u64, u64, u8, u8);

    fn write_synthetic_midi(path: &Path, notes: &[SyntheticNote], time_signature: bool) {
        fn append_delta(track: &mut Vec<u8>, mut delta: u64) {
            let mut bytes = vec![(delta & 127) as u8];
            delta >>= 7;
            while delta != 0 {
                bytes.push(128 | (delta & 127) as u8);
                delta >>= 7;
            }
            track.extend(bytes.into_iter().rev());
        }

        let mut track = vec![0, 0xff, 0x51, 3, 0x0b, 0x98, 0xc0];
        if time_signature {
            track.extend([0, 0xff, 0x58, 4, 4, 2, 24, 8]);
        }
        let mut events = Vec::new();
        for &(onset, duration, key, velocity) in notes {
            events.push((onset, true, key, velocity));
            events.push((onset + duration, false, key, 0));
        }
        events.sort_unstable();
        let mut previous = 0;
        for (tick, pressed, key, velocity) in events {
            append_delta(&mut track, tick - previous);
            let event = [if pressed { 0x90 } else { 0x80 }, key, velocity];
            track.extend(event);
            previous = tick;
        }
        track.extend([0, 0xff, 0x2f, 0]);

        let mut midi = b"MThd\0\0\0\x06\0\x01\0\x01".to_vec();
        midi.extend(384u16.to_be_bytes());
        midi.extend(b"MTrk");
        midi.extend(u32::try_from(track.len()).unwrap().to_be_bytes());
        midi.extend(track);
        std::fs::write(path, midi).unwrap();
    }

    fn synthetic_free_performance() -> Vec<SyntheticNote> {
        let mut notes = vec![(3 * 96, 76, 77, 80), (5 * 96, 76, 77, 80)];
        for bar in 0..12 {
            let bass = [43, 45, 48, 50, 47, 41][bar % 6];
            let start = 7 + bar as u64 * 12;
            for (offset, pitches) in [
                (0, vec![bass, bass + 12, bass + 19]),
                (2, vec![bass + 17]),
                (5, vec![bass + 22]),
                (6, vec![bass + 15]),
                (8, vec![bass + 20]),
                (11, vec![bass, bass + 12, bass + 16]),
            ] {
                if bar == 11 && offset > 6 {
                    break;
                }
                let ending = bar == 11 && offset == 6;
                let pitches = if ending { vec![bass, bass + 12, bass + 16] } else { pitches };
                for key in pitches {
                    let duration = if ending { 156 } else if offset == 0 && key == bass { 460 } else { 76 };
                    notes.push(((start + offset) * 96, duration, key, 80));
                }
            }
        }
        notes
    }

    fn write_synthetic_recording(path: &Path, notes: &[SyntheticNote]) {
        const SAMPLE_RATE: u32 = 12_000;
        const FRAMES_PER_SIXTEENTH: usize = 2_280;
        let mut samples = vec![0.0_f32; 160 * FRAMES_PER_SIXTEENTH];
        for &(tick, _, key, _) in notes {
            let angular_frequency = std::f64::consts::TAU * 440.0 * 2.0_f64.powf((f64::from(key) - 69.0) / 12.0);
            let start = (tick / 96) as usize * FRAMES_PER_SIXTEENTH;
            for (frame, sample) in samples[start..start + SAMPLE_RATE as usize / 8].iter_mut().enumerate() {
                let seconds = frame as f64 / f64::from(SAMPLE_RATE);
                let envelope = (seconds / 0.004).min(1.0) * (-seconds / 0.065).exp();
                let phase = angular_frequency * seconds;
                *sample += (0.16 * envelope * (phase.sin() + 0.5 * (2.0 * phase).sin())) as f32;
            }
        }
        let data_size = u32::try_from(samples.len() * 2).unwrap();
        let mut wav = b"RIFF".to_vec();
        wav.extend((36 + data_size).to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16u32.to_le_bytes());
        wav.extend(1u16.to_le_bytes());
        wav.extend(1u16.to_le_bytes());
        wav.extend(SAMPLE_RATE.to_le_bytes());
        wav.extend((SAMPLE_RATE * 2).to_le_bytes());
        wav.extend(2u16.to_le_bytes());
        wav.extend(16u16.to_le_bytes());
        wav.extend(b"data");
        wav.extend(data_size.to_le_bytes());
        for sample in samples {
            wav.extend(((sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16).to_le_bytes());
        }
        std::fs::write(path, wav).unwrap();
    }

    #[test]
    fn wav_preflight_collects_findings_and_reads_the_inputs_again_after_correction() {
        let fixture = Fixture::new();
        let free_midi = fixture.0.join("Freie Aufnahme.mid");
        let free_wav = free_midi.with_extension("wav");
        let unreadable_wav = fixture.0.join("Unlesbarer Eingang.WAV");
        let notes = synthetic_free_performance();
        let exact_notes = [(0, 384, 60, 80), (384, 384, 62, 80), (768, 384, 64, 80), (1152, 384, 65, 80)];
        let insufficient_notes = [(0, 71, 60, 80), (200, 67, 62, 80), (490, 73, 64, 80), (780, 71, 65, 80)];
        write_synthetic_midi(&free_midi, &insufficient_notes, false);
        write_synthetic_midi(&fixture.0.join("Ohne Audio.mid"), &exact_notes, true);
        write_synthetic_midi(&fixture.0.join("Unlesbarer Eingang.mid"), &exact_notes, true);
        std::fs::create_dir(&unreadable_wav).unwrap();

        let previous_outputs = [
            (fixture.0.join("corpus_emergence.result.txt"), b"vorheriger Bericht".as_slice()),
            (fixture.0.join("corpus_run_manifest.json"), b"vorheriges Manifest".as_slice()),
            (fixture.0.join("Ohne Audio.musicxml"), b"vorherige Partitur".as_slice()),
            (fixture.0.join("Ohne Audio.pdf"), b"vorheriges PDF".as_slice()),
        ];
        for (path, contents) in &previous_outputs {
            std::fs::write(path, contents).unwrap();
        }
        let preflight = || validate_batch_projects(
            scan_batch_projects(&fixture.0).unwrap(),
            previous_outputs[..2].iter().map(|(path, _)| path.clone()).collect(),
        );
        let assert_previous_outputs = || {
            for (path, contents) in &previous_outputs {
                assert_eq!(std::fs::read(path).unwrap(), *contents);
            }
            assert!(!fixture.0.join("Freie Aufnahme.musicxml").exists());
            assert!(!fixture.0.join("Unlesbarer Eingang.pdf").exists());
        };

        let first = preflight().expect_err("Fehlende WAV und WAV-Verzeichnis");
        let findings = first.downcast_ref::<BatchWavPreflightFailure>().unwrap();
        assert_eq!(findings.project_count, 3);
        assert_eq!(findings.findings.len(), 2);
        assert!(first.to_string().starts_with("1 von 3 Projekten sind bereit."));
        assert!(matches!(&findings.findings[0].1, ProjectWavFinding::MissingRequired {
            path, no_midi_time_signature: true, ..
        } if *path == free_wav));
        assert!(matches!(&findings.findings[1].1, ProjectWavFinding::Unreadable { path, .. }
            if *path == unreadable_wav));
        assert!(first.to_string().contains("Erwartete WAV-Datei"));
        assert!(first.to_string().contains("keine regulaere Datei"));
        assert_previous_outputs();

        std::fs::remove_dir(&unreadable_wav).unwrap();
        std::fs::write(&unreadable_wav, b"keine Audiodatei").unwrap();
        let bad_format = preflight().expect_err("Vorhandene WAV mit kaputtem Format");
        let findings = bad_format.downcast_ref::<BatchWavPreflightFailure>().unwrap();
        assert_eq!(findings.findings.len(), 2);
        assert!(matches!(&findings.findings[1].1, ProjectWavFinding::Unreadable { path, problem }
            if *path == unreadable_wav && matches!(problem.downcast_ref::<WavMonoReadError>(), Some(WavMonoReadError::Format(_)))));
        assert!(bad_format.to_string().contains("Formatfehler: RIFF/WAVE-Kennung fehlt"));
        assert_previous_outputs();

        let scan = scan_batch_projects(&fixture.0).unwrap();
        let formerly_bound = scan.projects.iter().find(|row| row.project == "Unlesbarer Eingang").unwrap();
        std::fs::remove_file(&unreadable_wav).unwrap();
        assert!(matches!(decode_wav_mono_samples(formerly_bound.source.bound_wav().unwrap()),
            Err(WavMonoReadError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound));
        let still_missing = preflight().expect_err("Freie Aufnahme fehlt weiterhin");
        assert!(still_missing.to_string().starts_with("2 von 3 Projekten sind bereit."));
        assert_previous_outputs();

        write_synthetic_midi(&free_midi, &notes, false);
        write_synthetic_recording(&free_wav, &notes);
        let admitted = preflight().unwrap();
        assert_eq!(admitted.len(), 3);
        let performance = admitted.iter().find(|row| row.source.expected_midi == free_midi).unwrap();
        assert_eq!(performance.source.bound_wav(), Some(free_wav.as_path()));
        let inputs = validate_project_input_files(&performance.source).unwrap();
        assert!(inputs.prepared_timing.source_and_plan().1.uses_wav_alignment());
        assert_previous_outputs();
    }

    #[test]
    fn quiet_cluster_is_not_a_source_omission_permit() {
        use crate::midi::notation_time::NotationEventKind;
        let fixture = Fixture::new();
        let path = fixture.0.join("Leiser Einsatz.mid");
        let mut notes = synthetic_free_performance();
        notes.push((4 * 96, 76, 80, 1));
        write_synthetic_midi(&path, &notes, false);
        let admitted = validate_project_input_files(
            &scan_batch_projects(&fixture.0).unwrap().projects[0].source,
        ).unwrap();
        let (source, mut plan) = admitted.prepared_timing.source_and_plan();
        let &(id, _) = plan.unconfirmed_playback_attacks().first().unwrap();
        assert!(!plan.declared_playback(id));
        plan.include_undocumented_attacks(source).unwrap();
        assert_eq!(source.notes.len(), plan.events.len());
        assert!(plan.events.iter().enumerate().all(|(ordinal,e)|
            e.source_ordinal == ordinal && e.kind != NotationEventKind::PlaybackOnly));
        assert!(plan.unconfirmed_playback_attacks().is_empty());
    }

    #[test]
    fn free_midi_and_matching_wav_bind_the_same_events_with_quiet_playback_only() {
        use crate::midi::notation_time::NotationEventKind;

        let fixture = Fixture::new();
        let midi = fixture.0.join("Freie Einspielung.mid");
        let wav = midi.with_extension("wav");
        let audible_notes = synthetic_free_performance();
        let mut all_notes = audible_notes.clone();
        all_notes.push((4 * 96, 76, 80, 1));
        write_synthetic_midi(&midi, &all_notes, false);
        let admit = || validate_project_input_files(&scan_batch_projects(&fixture.0).unwrap().projects[0].source);

        let midi_only = admit().unwrap();
        let (midi_source, midi_plan) = midi_only.prepared_timing.source_and_plan();
        assert!(midi_plan.uses_unconfirmed_midi_performance());
        assert!(!midi_plan.uses_wav_alignment());
        let &[(quiet_ordinal, velocity)] = midi_plan.unconfirmed_playback_attacks() else {
            panic!("Der leise Quellanschlag muss einzeln als unbestätigt ausgewiesen werden");
        };
        assert_eq!(velocity, 1);
        assert_eq!(midi_plan.events[quiet_ordinal].kind, NotationEventKind::PlaybackOnly);

        write_synthetic_recording(&wav, &[]);
        let mismatch = admit().err().expect("Eine zugeordnete unpassende WAV bleibt ein Fehler");
        assert!(mismatch.to_string().contains("Automatische Notationszeit nach fehlgeschlagenem Direktimport"));

        write_synthetic_recording(&wav, &audible_notes);
        let with_wav = admit().unwrap();
        let (wav_source, wav_plan) = with_wav.prepared_timing.source_and_plan();
        assert!(wav_plan.uses_wav_alignment());
        assert!(!wav_plan.uses_unconfirmed_midi_performance());
        assert!(wav_plan.unconfirmed_playback_attacks().is_empty());
        assert_eq!(midi_plan.events.len(), all_notes.len());
        assert_eq!(midi_plan.events, wav_plan.events);
        assert_eq!(midi_plan.metric, wav_plan.metric);
        let midi_meter = midi_plan.metric.measure(0).unwrap();
        assert_eq!((midi_meter.beats, midi_meter.beat_type), (6, 8));
        let from_midi = crate::reference::opening_tempo(midi_source, &midi_plan);
        let from_wav = crate::reference::opening_tempo(wav_source, &wav_plan);
        let crate::reference::OpeningTempoDecision::Measured { mark, .. } = &from_midi else {
            panic!("Das vollständige Eingangsbeispiel hat reguläre Tempoanker");
        };
        assert_eq!(from_midi.report(), from_wav.report());
        assert_eq!((mark.beat_unit, mark.dotted, mark.approximate), ("quarter", true, true));
    }
}
