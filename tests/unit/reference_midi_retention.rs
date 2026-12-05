use super::{
    ArrangementStats, FidelityVerdict, ReferenceReport, Score, WavReference,
    build_reference_signature, check_reference_fidelity,
};

fn reference_with_wav() -> ReferenceReport {
    let mut reference = ReferenceReport::default();
    reference.wav = Some(WavReference { path: "Test.wav".into(), seconds: Some(5.0) });
    reference
}

#[test]
fn admitted_midi_has_the_same_fidelity_with_and_without_wav() {
    let score = Score { title: None, parts: Vec::new() };
    let references = [ReferenceReport::default(), reference_with_wav()];
    for (has_wav, reference) in [false, true].into_iter().zip(references) {
        let reference = reference.with_admitted_midi_timing();
        let signature = build_reference_signature(&reference, &score);
        assert!(reference.guard_active() && signature.active);
        assert_eq!(signature.wav_authoritative, has_wav);

        for (hidden, verdict) in [
            (46, FidelityVerdict::Critical),
            (45, FidelityVerdict::Check),
            (33, FidelityVerdict::Check),
            (32, FidelityVerdict::Plausible),
        ] {
            let arrangement = ArrangementStats {
                notes_seen: 100, notes_hidden: hidden, ..Default::default()
            };
            let fidelity = check_reference_fidelity(&reference, &signature, &arrangement);
            assert_eq!(fidelity.retained_note_percent, Some((100 - hidden) as f64));
            assert_eq!(fidelity.verdict, verdict);
        }
        let early = check_reference_fidelity(&reference, &signature, &ArrangementStats::default());
        assert_eq!(early.retained_note_percent, None);
        assert_eq!(early.verdict, FidelityVerdict::Check);
    }
}

#[test]
fn wav_alone_does_not_activate_midi_protection() {
    let reference = reference_with_wav();
    let score = Score { title: None, parts: Vec::new() };
    let signature = build_reference_signature(&reference, &score);
    assert!(!reference.guard_active() && !signature.active);
    assert!(signature.wav_authoritative);
    let fidelity = check_reference_fidelity(&reference, &signature, &ArrangementStats::default());
    assert_eq!(fidelity.retained_note_percent, None);
    assert_eq!(fidelity.verdict, FidelityVerdict::Inactive);
}
