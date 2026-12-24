// v0.10.726 real crate-root module split from the old score grouping.
// No behavior change: original module body, visibility and call paths are preserved.
    use std::collections::{BTreeMap, BTreeSet};
    #[path = "rhythmic_representation_transport.rs"]
    pub(crate) mod representation_transport;
    #[path = "arrangement_rhythmic_courses.rs"]
    mod rhythmic_courses;
    use rhythmic_courses::{ArrangementRhythmicCourses, CourseMeasure, CourseOccurrence, CreationEdge};
    use crate::midi_seed::{MidiSeedRhythmicCourses, RhythmicCreationIdentity};
    pub(crate) use rhythmic_courses::continuation::{OwnedRhythmicContinuation, InteriorRestReadSet, InteriorRoleEpoch};
    #[path = "physical_rhythmic_births.rs"]
    pub(crate) mod physical_births;
    use physical_births::{BirthDrafts, PhysicalBirthKind, PhysicalRhythmicBirths};
    pub(crate) struct ArrangementRhythmicMint { _sealed: () }
    use crate::master_state_identity::{GenesisInputBinding, BlockTransformationReceipt, MasterGenesisIdentity};
    /// Sealed mint capability of the arrangement generator (GENESIS #62).
    pub(crate) struct ArrangementGenesisMint {
        _sealed: (),
    }
    /// Sealed mint capability of the visible-rhythm normalizer (BLOCK #52).
    pub(crate) struct VisibleRhythmBlockMint {
        _sealed: (),
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct HumanPotentialStructuralTarget {
        measure_ordinal: usize,
        candidate_rank: usize,
        score: i64,
    }
    impl HumanPotentialStructuralTarget {
        pub fn measure_ordinal(self) -> usize {
            self.measure_ordinal
        }
        pub fn candidate_rank(self) -> usize {
            self.candidate_rank
        }
        pub fn score(self) -> i64 {
            self.score
        }
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ArrangementMaterialDispositionKind {
        VisiblePitched,
        HiddenPitched,
        RestifiedPitched,
        RestOrOther,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct ArrangementMaterialDispositionRow {
        pub measure_ordinal: usize,
        pub raw_note_index: usize,
        pub disposition: ArrangementMaterialDispositionKind,
        pub projected_staff: u8,
        pub human_potential_moved: bool,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct ArrangementRepresentationLineageRow {
        pub measure_ordinal: usize,
        pub pre_ledger_raw_note_index: usize,
        pub post_ledger_raw_note_index: usize,
        pub fragment_ordinal: usize,
    }

    #[derive(Debug, Clone, Default)]
    pub struct ArrangementStats {
        
        pub(crate) rhythmic_courses: Option<std::sync::Arc<ArrangementRhythmicCourses>>,
        pub(crate) owned_rhythm: Option<std::sync::Arc<OwnedRhythmicContinuation>>,
        pub(crate) owned_rhythm_unknown: Option<String>,
        pub(crate) physical_births: Vec<PhysicalRhythmicBirths>,
        pub(crate) physical_birth_capture_unknown: usize,
        pub measures_seen: usize,
        pub notes_seen: usize,
        pub staff_added: usize,
        pub voice_added: usize,
        pub stems_added: usize,
        pub measures_simplified: usize,
        pub notes_hidden: usize,
        pub chord_tones_hidden: usize,
        pub notes_restified_as_rests: usize,
        pub visible_notes_normalized: usize,
        pub visible_rhythm_rests_inserted: usize,
        pub visible_rhythm_values_split: usize,
        pub chord_cohorts_source_bound_split: usize,
        pub visible_rhythm_measures_completed: usize,
        pub bass_anchors_restored: usize,
        pub accompaniment_notes_restored: usize,
        pub left_sparse_measures: usize,
        pub left_gap_notes_restored: usize,
        pub section_rule_measures: usize,
        pub section_rule_notes_restored: usize,
        pub human_potential_measures: usize,
        pub human_potential_notes_moved: usize,
        pub human_potential_budget: usize,
        pub human_potential_candidates_generated: usize,
        pub human_potential_candidates_checked: usize,
        pub human_potential_candidates_rejected: usize,
        pub human_potential_eligible_measures: usize,
        pub human_potential_local_safe_candidates: usize,
        pub human_potential_no_pitch_band: usize,
        pub human_potential_no_candidates: usize,
        pub human_potential_reject_duplicate_onset: usize,
        pub human_potential_reject_right_substance: usize,
        pub human_potential_reject_range: usize,
        pub human_potential_reject_jump: usize,
        pub human_potential_global_guard_rejected: usize,
        pub human_potential_global_guard_blockers: usize,
        pub human_potential_global_guard_warnings: usize,
        pub human_potential_global_guard_hints: usize,
        pub human_potential_global_guard_critical: usize,
        pub human_potential_global_guard_fidelity: usize,
        pub human_potential_global_guard_retention: usize,
        pub human_potential_global_candidates_checked: usize,
        pub human_potential_global_fallback_rank: usize,
        /// Strukturelle MaterialDisposition des bestehenden Arrangement-Owners.
        /// Die Zeilen tragen bewusst keine SourceIdentity. Sie beschreiben nur
        /// die bereits getroffene lokale Entscheidung je MusicXML-Note vor dem
        /// sichtbaren RhythmLedger: pitched sichtbar, pitched verborgen,
        /// pitch-entfernt/restifiziert oder Rest/sonstiger Traeger.
        pub material_disposition_rows: Vec<ArrangementMaterialDispositionRow>,
        /// Rein struktureller Forward-Carrier des bestehenden VisibleRhythmLedger:
        /// ursprünglicher RawNote-Index vor dem Ledger -> resultierende Fragment-Indizes danach.
        /// Diese Zeilen tragen absichtlich keine SourceIdentity und keine musikalische Entscheidung.
        pub representation_lineage_rows: Vec<ArrangementRepresentationLineageRow>,
        /// Exakte Anzahl der RawNote-Fragmente je Takt direkt hinter dem VisibleRhythmLedger.
        /// Dient nur dazu, die Gueltigkeit der strukturellen Forward-Indizes spaeter fail-closed zu pruefen.
        pub representation_post_raw_note_counts: Vec<usize>,
        /// Strukturell aus dem aktuell analysierten MusicXML gebundene HumanPotential-Ziele.
        /// Die privaten Felder verhindern, dass externe Caller eine rohe Taktnummer als Ziel konstruieren.
        pub human_potential_structural_targets: Vec<HumanPotentialStructuralTarget>,
        /// v0.1.111: kurze, maschinenlesbare Top-Kandidaten plus CrossStaff-Mutationsaudit fuer Diagnose/Weiterarbeit.
        /// Diese Strings sind reine Reportprojektion und werden nicht mehr in Produktselektoren zurueckgeparst.
        pub human_potential_candidate_details: Vec<String>,
        /// v0.1.111: konkrete globale Blocker-Beispiele aus der Guard-Pruefung.
        pub human_potential_global_blocker_details: Vec<String>,
        /// v0.1.113: explizit angenommene HumanPotential-Kandidaten fuer Analyse/Status.
        pub human_potential_accepted_candidate_details: Vec<String>,
        /// v0.1.113: hoch bewertete, aber global abgelehnte Kandidaten mit Grund.
        pub human_potential_rejected_high_potential_details: Vec<String>,
        /// v0.1.115: lokale HintRepair-/Audit-Zwischenstufe fuer starke HumanPotential-Kandidaten.
        pub human_potential_hint_repair_details: Vec<String>,
    }
    #[derive(Debug)]
    pub struct ArrangementResult {
        pub xml: String,
        pub stats: ArrangementStats,
        pub(crate) arrangement_source_genesis: Option<MasterGenesisIdentity>,
        pub(crate) visible_rhythm_block_identity: Option<BlockTransformationReceipt>,
    }
    /// Reuse is local to one seed and one series of single-target trials.
    pub(crate) struct HumanPotentialMeasureReuse<'a> {
        xml: &'a str,
        seed: &'a MidiSeedRhythmicCourses,
        received: std::cell::OnceCell<ArrangementRhythmicCourses>,
        measure_inputs: std::cell::OnceCell<Vec<ArrangementMeasureInput>>,
        measures: std::cell::RefCell<BTreeMap<usize, ArrangedMeasure>>,
        hits: std::cell::Cell<usize>,
    }

    impl<'a> HumanPotentialMeasureReuse<'a> {
        pub(crate) fn new(xml: &'a str, seed: &'a MidiSeedRhythmicCourses) -> Self {
            Self { xml, seed, received: Default::default(), measure_inputs: Default::default(),
                measures: Default::default(), hits: Default::default() }
        }

        pub(crate) fn hits(&self) -> usize { self.hits.get() }
    }

    #[derive(Clone)]
    struct ArrangedMeasure {
        xml: String,
        stats: ArrangementStats,
        occurrences: Vec<CourseOccurrence>,
        history: BTreeMap<RhythmicCreationIdentity, CreationEdge>,
    }

    #[derive(Clone, Copy, Default)]
    pub struct ArrangementProfile<'a> {
        pub(crate) rhythmic_courses: Option<&'a crate::midi_seed::MidiSeedRhythmicCourses>,
        pub(crate) human_potential_measure_reuse: Option<&'a HumanPotentialMeasureReuse<'a>>,
        /// Wenn MIDI-Quellmaterial bzw. WAV-Referenzevidenz vorhanden ist, wird konservativer
        /// ausgedünnt: Die Fassung soll spielbar bleiben, aber den Klangcharakter
        /// der Quelle nicht unnötig verlieren.
        pub preserve_reference: bool,
        /// Eigenständige HumanPotential-Prüfung: vorhandene rechte-Hand-Stütztöne
        /// dürfen ins untere System gelegt werden, aber nur als separat geprüfte
        /// Variante und ohne neue Noten.
        pub human_potential_enabled: bool,
        /// Lokales Kandidatenbudget fuer die HumanPotential-Kombinatorik.
        /// 0 bedeutet: interner Standardwert.
        pub human_potential_candidate_budget: usize,
        /// Maximalzahl gleichzeitig verschobener Stuetztöne pro Takt.
        /// 0 bedeutet: interner Standardwert.
        pub human_potential_max_moves: usize,
        /// Generische TargetMeasureIsolation als nicht faelschbarer struktureller Locator.
        /// None bedeutet: alle im aktuellen Dokument strukturell erkannten Ziele diagnostisch betrachten.
        /// Some(...) kann nur aus einem zuvor von diesem Arrangement-Owner erzeugten Target stammen.
        pub human_potential_structural_target: Option<HumanPotentialStructuralTarget>,
    }
    impl std::fmt::Debug for ArrangementProfile<'_> {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("ArrangementProfile")
                .field("preserve_reference", &self.preserve_reference)
                .field("human_potential_enabled", &self.human_potential_enabled)
                .field("human_potential_candidate_budget", &self.human_potential_candidate_budget)
                .field("human_potential_max_moves", &self.human_potential_max_moves)
                .field("human_potential_structural_target", &self.human_potential_structural_target)
                .finish()
        }
    }
    #[derive(Debug, Clone)]
    struct MeasureSpan {
        start: usize,
        end: usize,
    }
    struct ArrangementMeasureInput {
        span: MeasureSpan,
        context: RhythmContext,
        interval: std::ops::Range<i64>,
        occurrences: Vec<usize>,
    }

    fn arrangement_measure_inputs(xml: &str, seed: Option<&MidiSeedRhythmicCourses>,
        received: Option<&ArrangementRhythmicCourses>) -> Vec<ArrangementMeasureInput> {
        let mut context = RhythmContext::default();
        let mut offset = 0;
        let mut measures = Vec::new();
        for (ordinal, span) in find_measure_spans(xml).into_iter().enumerate() {
            context = context.update_from_measure(&xml[span.start..span.end]);
            context.physical_duration = seed.and_then(|seed| seed.physical_measure_duration(ordinal))
                .or(context.physical_duration);
            let interval = offset..offset + context.expected_duration();
            offset = interval.end;
            measures.push(ArrangementMeasureInput { span, context, interval, occurrences: Vec::new() });
        }
        if let Some(received) = received {
            received.index_measure_occurrences(&mut measures);
        }
        measures
    }
    #[derive(Debug, Clone)]
    struct RawNote {
        start: usize,
        end: usize,
        text: String,
    }
    #[derive(Debug, Clone)]
    struct NoteMeta {
        raw_idx: usize,
        metric: RhythmContext,
        start: i64,
        duration: i64,
        staff: PianoStaff,
        voice: String,
        is_rest: bool,
        is_chord: bool,
        midi: Option<i32>,
    }
    #[derive(Debug, Clone, Copy, Default)]
    struct LeftHandSupportStats {
        sparse_measure: bool,
        notes_restored: usize,
        section_rule_measure: bool,
        section_notes_restored: usize,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    enum PianoStaff {
        Right,
        Left,
    }
    impl PianoStaff {
        fn number(self) -> &'static str {
            match self {
                PianoStaff::Right => "1",
                PianoStaff::Left => "2",
            }
        }
        fn default_voice(self) -> &'static str {
            match self {
                PianoStaff::Right => "1",
                PianoStaff::Left => "2",
            }
        }
        fn stem(self) -> &'static str {
            match self {
                PianoStaff::Right => "up",
                PianoStaff::Left => "down",
            }
        }
    }
    #[derive(Debug, Clone, Copy)]
    struct RhythmContext {
        divisions: i64,
        beats: i64,
        beat_type: i64,
        physical_duration: Option<i64>,
    }
    impl Default for RhythmContext {
        fn default() -> Self {
            Self { divisions: 96, beats: 4, beat_type: 4, physical_duration: None }
        }
    }
    impl RhythmContext {
        fn update_from_measure(self, measure_text: &str) -> Self {
            Self {
                divisions: extract_first_i64(measure_text, "divisions").unwrap_or(self.divisions).max(1),
                beats: extract_first_i64(measure_text, "beats").unwrap_or(self.beats).max(1),
                beat_type: extract_first_i64(measure_text, "beat-type").unwrap_or(self.beat_type).max(1),
                physical_duration: crate::musicxml::implicit_measure_extent(
                    measure_text, self.divisions, self.beats, self.beat_type,
                ),
            }
        }
        fn metric_rank(self, onset: i64) -> i32 {
            if onset == 0 || (self.beats == 4 && self.beat_type == 4
                && onset.rem_euclid(self.beat_duration() * 2) == 0) { 0 }
            else if onset.rem_euclid(self.beat_duration()) == 0 { 1 } else { 2 }
        }
        fn metric_segments(self) -> Vec<std::ops::Range<i64>> {
            if self.beats == 4 && self.beat_type == 4 && self.expected_duration() == self.divisions * 4 {
                let half = self.expected_duration() / 2;
                vec![0..half, half..self.expected_duration()]
            } else { std::iter::once(0..self.expected_duration()).collect() }
        }

        fn expected_duration(self) -> i64 {
            self.physical_duration.unwrap_or(self.divisions * self.beats * 4 / self.beat_type)
        }
        fn beat_duration(self) -> i64 {
            (self.divisions * 4 / self.beat_type).max(1)
        }
    }
    /// PianoArrangementModel: erzeugt aus einer formal korrekten MusicXML-Datei
    /// eine bewusst lesbarere Pianistenfassung.
    ///
    /// Wichtig: Die Zeitachsen werden nicht zerstört. Überzählige Innenstimmen,
    /// dichte Akkordtöne und störende Hilfspausen werden nicht gelöscht, sondern
    /// per `print-object="no" print-spacing="no"` aus dem Notenbild genommen.
    /// Dadurch bleibt die Datei technisch stabil, während das MuseScore-PDF deutlich
    /// näher an eine spielbare Klavierfassung rückt.
    pub fn arrange_piano_musicxml_with_profile(xml: &str, profile: ArrangementProfile) -> ArrangementResult {
        let profile_contract = format!("{profile:?}");
        let reuse = profile.human_potential_measure_reuse.filter(|reuse| {
            std::ptr::eq(reuse.xml, xml)
                && profile.rhythmic_courses.is_some_and(|seed| std::ptr::eq(reuse.seed, seed))
                && profile.preserve_reference
                && profile.human_potential_enabled
                && profile.human_potential_structural_target.is_some()
        });
        // Receive the same immutable Seed custody once. Each output still
        // builds and validates its own continuation and creation history.
        let receive = |seed| ArrangementRhythmicCourses::receive(seed, xml)
            .expect("Exact seed course custody at arrangement entry");
        let received_for_call;
        let received_courses = if let Some(reuse) = reuse {
            Some(reuse.received.get_or_init(|| receive(reuse.seed)))
        } else {
            received_for_call = profile.rhythmic_courses.map(receive);
            received_for_call.as_ref()
        };
        let mut continued_occurrences = Vec::new();
        let mut creation_history = BTreeMap::new();
        let prepare = || arrangement_measure_inputs(xml, profile.rhythmic_courses, received_courses);
        let inputs_for_call;
        let inputs = if let Some(reuse) = reuse {
            reuse.measure_inputs.get_or_init(prepare)
        } else {
            inputs_for_call = prepare();
            &inputs_for_call
        };
        if inputs.is_empty() {
            let arrangement_source_genesis = MasterGenesisIdentity::mint_genesis(
                ArrangementGenesisMint { _sealed: () },
                &profile_contract,
                GenesisInputBinding::input_document(xml),
                xml,
            );
            return ArrangementResult {
                xml: xml.to_string(),
                stats: ArrangementStats::default(),
                arrangement_source_genesis: Some(arrangement_source_genesis),
                visible_rhythm_block_identity: None,
            };
        }
        let mut out = String::with_capacity(xml.len() + 1024);
        let mut last = 0_usize;
        let mut stats = ArrangementStats::default();
        for input in inputs {
            let span = &input.span;
            let rhythm_context = input.context;
            out.push_str(&xml[last..span.start]);
            let measure_text = &xml[span.start..span.end];
            let ordinal = stats.measures_seen + 1;
            let reuse = reuse.filter(|_| profile.human_potential_structural_target
                .is_some_and(|target| target.measure_ordinal != ordinal));
            let cached = reuse.and_then(|reuse| {
                let cached = reuse.measures.borrow().get(&ordinal).cloned();
                if cached.is_some() {
                    reuse.hits.set(reuse.hits.get() + 1);
                }
                cached
            });
            let arranged = cached.unwrap_or_else(|| {
                let mut course_measure = received_courses.map(|courses| {
                    let mut received = courses.indexed_measure(measure_text, input)
                        .expect("Complete received measure custody");
                    received.written_values = profile.rhythmic_courses.is_some_and(|s| s.has_written_note_values());
                    received
                });
                let (xml, stats) = arrange_measure(measure_text, profile, rhythm_context,
                    ordinal, course_measure.as_mut());
                let (occurrences, history) = course_measure.map(CourseMeasure::take).unwrap_or_default();
                let arranged = ArrangedMeasure { xml, stats, occurrences, history };
                // A measure with births needs a fresh execution for each candidate.
                if let Some(reuse) = reuse
                    && arranged.history.values().all(CreationEdge::is_received_root) {
                    reuse.measures.borrow_mut().insert(ordinal, arranged.clone());
                }
                arranged
            });
            let ArrangedMeasure { xml: arranged, stats: local, occurrences, history } = arranged;
            continued_occurrences.extend(occurrences);
            creation_history.extend(history);
            stats.measures_seen += 1;
            stats.notes_seen += local.notes_seen;
            stats.staff_added += local.staff_added;
            stats.voice_added += local.voice_added;
            stats.stems_added += local.stems_added;
            stats.measures_simplified += local.measures_simplified;
            stats.notes_hidden += local.notes_hidden;
            stats.chord_tones_hidden += local.chord_tones_hidden;
            stats.visible_notes_normalized += local.visible_notes_normalized;
            stats.visible_rhythm_rests_inserted += local.visible_rhythm_rests_inserted;
            stats.visible_rhythm_values_split += local.visible_rhythm_values_split;
            stats.chord_cohorts_source_bound_split += local.chord_cohorts_source_bound_split;
            stats.visible_rhythm_measures_completed += local.visible_rhythm_measures_completed;
            stats.bass_anchors_restored += local.bass_anchors_restored;
            stats.accompaniment_notes_restored += local.accompaniment_notes_restored;
            stats.left_sparse_measures += local.left_sparse_measures;
            stats.left_gap_notes_restored += local.left_gap_notes_restored;
            stats.section_rule_measures += local.section_rule_measures;
            stats.section_rule_notes_restored += local.section_rule_notes_restored;
            stats.human_potential_measures += local.human_potential_measures;
            stats.human_potential_notes_moved += local.human_potential_notes_moved;
            stats.human_potential_budget = stats.human_potential_budget.max(local.human_potential_budget);
            stats.human_potential_candidates_generated += local.human_potential_candidates_generated;
            stats.human_potential_candidates_checked += local.human_potential_candidates_checked;
            stats.human_potential_candidates_rejected += local.human_potential_candidates_rejected;
            stats.human_potential_eligible_measures += local.human_potential_eligible_measures;
            stats.human_potential_local_safe_candidates += local.human_potential_local_safe_candidates;
            stats.human_potential_no_pitch_band += local.human_potential_no_pitch_band;
            stats.human_potential_no_candidates += local.human_potential_no_candidates;
            stats.human_potential_reject_duplicate_onset += local.human_potential_reject_duplicate_onset;
            stats.human_potential_reject_right_substance += local.human_potential_reject_right_substance;
            stats.human_potential_reject_range += local.human_potential_reject_range;
            stats.human_potential_reject_jump += local.human_potential_reject_jump;
            stats.human_potential_global_guard_rejected += local.human_potential_global_guard_rejected;
            stats.human_potential_global_guard_blockers += local.human_potential_global_guard_blockers;
            stats.human_potential_global_guard_warnings += local.human_potential_global_guard_warnings;
            stats.human_potential_global_guard_hints += local.human_potential_global_guard_hints;
            stats.human_potential_global_guard_critical += local.human_potential_global_guard_critical;
            stats.human_potential_global_guard_fidelity += local.human_potential_global_guard_fidelity;
            stats.human_potential_global_guard_retention += local.human_potential_global_guard_retention;
            stats.human_potential_global_candidates_checked += local.human_potential_global_candidates_checked;
            stats.human_potential_global_fallback_rank = stats.human_potential_global_fallback_rank.max(local.human_potential_global_fallback_rank);
            stats
                .material_disposition_rows
                .extend(local.material_disposition_rows.iter().copied());
            stats
                .representation_lineage_rows
                .extend(local.representation_lineage_rows.iter().copied());
            stats
                .representation_post_raw_note_counts
                .extend(local.representation_post_raw_note_counts.iter().copied());
            extend_structural_targets_limited(
                &mut stats.human_potential_structural_targets,
                &local.human_potential_structural_targets,
                18,
            );
            extend_limited(&mut stats.human_potential_candidate_details, &local.human_potential_candidate_details, 18);
            extend_limited(&mut stats.human_potential_global_blocker_details, &local.human_potential_global_blocker_details, 18);
            extend_limited(&mut stats.human_potential_accepted_candidate_details, &local.human_potential_accepted_candidate_details, 18);
            extend_limited(&mut stats.human_potential_rejected_high_potential_details, &local.human_potential_rejected_high_potential_details, 18);
            out.push_str(&arranged);
            last = span.end;
        }
        out.push_str(&xml[last..]);
        stats.rhythmic_courses = received_courses.map(|courses| {
            std::sync::Arc::new(courses.finish(continued_occurrences, creation_history, &out)
                .expect("Complete initial arrangement course continuation"))
        });
        let arrangement_source_genesis = MasterGenesisIdentity::mint_genesis(
            ArrangementGenesisMint { _sealed: () },
            &profile_contract,
            GenesisInputBinding::input_document(xml),
            &out,
        );
        ArrangementResult {
            xml: out,
            stats,
            arrangement_source_genesis: Some(arrangement_source_genesis),
            visible_rhythm_block_identity: None,
        }
    }
    fn extend_structural_targets_limited(
        target: &mut Vec<HumanPotentialStructuralTarget>,
        source: &[HumanPotentialStructuralTarget],
        limit: usize,
    ) {
        for item in source {
            if target.len() >= limit {
                break;
            }
            if !target.contains(item) {
                target.push(*item);
            }
        }
    }
    fn extend_limited(target: &mut Vec<String>, source: &[String], limit: usize) {
        for item in source {
            if target.len() >= limit {
                break;
            }
            if !target.iter().any(|existing| existing == item) {
                target.push(item.clone());
            }
        }
    }
    thread_local! {
        static ATOMIC_CHORD_ONSET_REQUIRED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    pub(crate) struct AtomicChordOnsetScope {
        previous: bool,
        same_thread: std::marker::PhantomData<std::rc::Rc<()>>,
    }

    impl Drop for AtomicChordOnsetScope {
        fn drop(&mut self) {
            ATOMIC_CHORD_ONSET_REQUIRED.with(|required| required.set(self.previous));
        }
    }

    pub(crate) fn require_atomic_chord_onset(required: bool) -> AtomicChordOnsetScope {
        AtomicChordOnsetScope {
            previous: ATOMIC_CHORD_ONSET_REQUIRED.with(|current| current.replace(required)),
            same_thread: std::marker::PhantomData,
        }
    }

    /// VisibleRhythmLedger v0.1.68: normalisiert eine bereits arrangierte oder
    /// atomar gepatchte MusicXML-Datei erneut auf sichtbare rhythmische Lesbarkeit.
    /// Das ist absichtlich separat von der Pianistik: erst wird repariert/normalisiert,
    /// danach darf der harte Validator blockieren.
    pub fn normalize_visible_rhythm_musicxml(xml: &str) -> ArrangementResult {
        let preserve_chord_onsets = ATOMIC_CHORD_ONSET_REQUIRED.with(std::cell::Cell::get);
        let spans = find_measure_spans(xml);
        if spans.is_empty() {
            let visible_rhythm_block_identity = BlockTransformationReceipt::mint_block_receipt(
                VisibleRhythmBlockMint { _sealed: () },
                xml,
                xml,
                None,
            );
            return ArrangementResult {
                xml: xml.to_string(),
                stats: ArrangementStats::default(),
                arrangement_source_genesis: None,
                visible_rhythm_block_identity,
            };
        }
        let mut out = String::with_capacity(xml.len() + 2048);
        let mut last = 0_usize;
        let mut stats = ArrangementStats::default();
        let mut rhythm_context = RhythmContext::default();
        let mut births = BirthDrafts::default();
        for span in spans {
            out.push_str(&xml[last..span.start]);
            let measure_text = &xml[span.start..span.end];
            rhythm_context = rhythm_context.update_from_measure(measure_text);
            let (rebuilt, ledger_stats) = apply_visible_rhythm_ledger(measure_text, rhythm_context, None, true, preserve_chord_onsets);
            births.append_measure(ledger_stats.births.clone(), span.start, out.len());
            stats.measures_seen += 1;
            stats.representation_lineage_rows.extend(
                ledger_stats
                    .fragment_lineage_rows
                    .iter()
                    .map(|row| ArrangementRepresentationLineageRow {
                        measure_ordinal: stats.measures_seen,
                        pre_ledger_raw_note_index: row.pre_raw_idx,
                        post_ledger_raw_note_index: row.post_raw_idx,
                        fragment_ordinal: row.fragment_ordinal,
                    }),
            );
            stats
                .representation_post_raw_note_counts
                .push(ledger_stats.post_raw_note_count);
            stats.visible_notes_normalized += ledger_stats.notes_normalized;
            stats.visible_rhythm_rests_inserted += ledger_stats.rests_inserted;
            stats.visible_rhythm_values_split += ledger_stats.values_split;
        stats.chord_cohorts_source_bound_split += ledger_stats.chord_cohorts_source_bound_split;
            stats.visible_rhythm_measures_completed += ledger_stats.measures_completed;
            if ledger_stats.rests_inserted > 0 || ledger_stats.values_split > 0 || ledger_stats.notes_normalized > 0 {
                stats.measures_simplified += 1;
            }
            out.push_str(&rebuilt);
            last = span.end;
        }
        out.push_str(&xml[last..]);
        stats.physical_births.extend(births.seal(xml, &out).expect("Actual normalizer births must bind their execution"));
        let visible_rhythm_block_identity = BlockTransformationReceipt::mint_block_receipt(
            VisibleRhythmBlockMint { _sealed: () },
            xml,
            &out,
            None,
        );
        if let Some(receipt) = &visible_rhythm_block_identity {
            for capture in &mut stats.physical_births {
                if capture.bind_original_visible_execution(&VisibleRhythmBlockMint { _sealed: () }, receipt).is_err() {
                    stats.physical_birth_capture_unknown = stats.physical_birth_capture_unknown.saturating_add(1);
                }
            }
        }
        ArrangementResult {
            xml: out,
            stats,
            arrangement_source_genesis: None,
            visible_rhythm_block_identity,
        }
    }
    fn find_measure_spans(xml: &str) -> Vec<MeasureSpan> {
        let mut spans = Vec::new();
        let mut search_from = 0_usize;
        while let Some(rel_start) = xml[search_from..].find("<measure") {
            let start = search_from + rel_start;
            let Some(open_end_rel) = xml[start..].find('>') else {
                break;
            };
            let content_start = start + open_end_rel + 1;
            let Some(close_rel) = xml[content_start..].find("</measure>") else {
                break;
            };
            let end = content_start + close_rel + "</measure>".len();
            spans.push(MeasureSpan { start, end });
            search_from = end;
        }
        spans
    }
    fn arrange_measure(text: &str, profile: ArrangementProfile, rhythm_context: RhythmContext, measure_number: usize, mut course_measure: Option<&mut CourseMeasure>) -> (String, ArrangementStats) {
        let raw_notes = collect_raw_notes(text);
        if raw_notes.is_empty() {
            return (text.to_string(), ArrangementStats::default());
        }
        let mut metas = collect_note_metas(text, &raw_notes);
        for meta in &mut metas { meta.metric = rhythm_context; }
        let independent = profile.rhythmic_courses.map_or_else(BTreeSet::new, |seed| {
            seed.independent_note_indices(measure_number - 1)
        });
        let mut compact_chord_members = BTreeSet::new();
        if profile.preserve_reference && let Some(courses) = course_measure.as_deref() {
            compact_chord_members.extend(bound_compact_chord_members(&metas, |notes| {
                courses.binds_distinct_sources(notes)
            }));
        }
        let bound_source_voices = profile.rhythmic_courses
            .is_some_and(crate::midi_seed::MidiSeedRhythmicCourses::has_fixed_voices);
        let preserve_attacks = profile.rhythmic_courses
            .is_some_and(crate::midi_seed::MidiSeedRhythmicCourses::preserves_attacks);
        let (hidden, support_stats) = if profile.rhythmic_courses
            .is_some_and(crate::midi_seed::MidiSeedRhythmicCourses::requires_visible_attacks)
        {
            (BTreeSet::new(), LeftHandSupportStats::default())
        } else {
            select_hidden_notes_for_pianist_profile(&metas, &independent, &compact_chord_members, profile)
        };
        let mut stats = ArrangementStats {
            ..ArrangementStats::default()
        };
        if profile.preserve_reference {
            stats.bass_anchors_restored = count_visible_bass_anchors(&metas, &hidden);
            stats.accompaniment_notes_restored = count_visible_left_accompaniment_notes(&metas, &hidden);
            stats.left_sparse_measures = if support_stats.sparse_measure { 1 } else { 0 };
            stats.left_gap_notes_restored = support_stats.notes_restored;
            stats.section_rule_measures = if support_stats.section_rule_measure { 1 } else { 0 };
            stats.section_rule_notes_restored = support_stats.section_notes_restored;
        }
        let human_potential_target_matches = profile
            .human_potential_structural_target
            .is_none_or(|target| target.measure_ordinal == measure_number);
        let human_potential = if profile.preserve_reference
            && !bound_source_voices
            && profile.human_potential_enabled
            && human_potential_target_matches
        {
            select_human_potential_left_hand_moves_v2(
                &metas,
                &hidden,
                profile.human_potential_candidate_budget,
                profile.human_potential_max_moves,
                profile
                    .human_potential_structural_target
                    .map_or(0, |target| target.candidate_rank),
                measure_number,
            )
        } else {
            HumanPotentialSelection::default()
        };
        let lower_presentation = if preserve_attacks && !bound_source_voices {
            lower_opening_accompaniment(
                &metas, &raw_notes, &independent, rhythm_context.beat_duration(),
                profile.rhythmic_courses.zip(course_measure.as_deref()),
            )
        } else {
            BTreeSet::new()
        };
        let human_potential_moves = human_potential.moves.clone();
        let human_potential_active = !human_potential_moves.is_empty();
        stats.human_potential_budget = human_potential.budget;
        stats.human_potential_candidates_generated = human_potential.candidates_generated;
        stats.human_potential_candidates_checked = human_potential.candidates_checked;
        stats.human_potential_candidates_rejected = human_potential.candidates_rejected;
        stats.human_potential_eligible_measures = human_potential.eligible_measures;
        stats.human_potential_local_safe_candidates = human_potential.local_safe_candidates;
        stats.human_potential_no_pitch_band = human_potential.no_pitch_band;
        stats.human_potential_no_candidates = human_potential.no_candidates;
        stats.human_potential_reject_duplicate_onset = human_potential.reject_duplicate_onset;
        stats.human_potential_reject_right_substance = human_potential.reject_right_substance;
        stats.human_potential_reject_range = human_potential.reject_range;
        stats.human_potential_reject_jump = human_potential.reject_jump;
        stats.human_potential_global_fallback_rank = human_potential.selected_rank;
        stats.human_potential_structural_targets = human_potential.structural_targets.clone();
        stats.human_potential_candidate_details = human_potential.candidate_details.clone();
        if human_potential_active {
            stats.human_potential_measures = 1;
            stats.human_potential_notes_moved = human_potential_moves.len();
        }
        let mut rebuilt = String::with_capacity(text.len() + raw_notes.len() * 80);
        let mut last = 0_usize;
        for (idx, note) in raw_notes.iter().enumerate() {
            rebuilt.push_str(&text[last..note.start]);
            // collect_note_metas appends once per raw note, in input order.
            let meta = metas.get(idx);
            let (arranged, changed) = arrange_note(&note.text);
            let moved_by_human_potential = human_potential_moves.contains(&idx);
            let moved_for_presentation = lower_presentation.contains(&idx);
            let arranged = if moved_for_presentation || moved_by_human_potential {
                // v0.1.111: RestaffExistingOnly-Fix. Der vorhandene
                // Stützton bleibt exakt an derselben MusicXML-Timeline-Position
                // und wird nur auf das untere System geschrieben. Keine Duplikatnote,
                // kein zusätzlicher backup/voice-Block, keine zusätzliche Dauer.
                move_note_to_left_system_for_human_potential(&arranged, moved_for_presentation)
            } else if hidden.contains(&idx) {
                match meta {
                    Some(meta) if meta.is_chord => mark_note_hidden(&arranged),
                    Some(_) => restify_note_for_rhythm_ledger(&arranged),
                    None => mark_note_hidden(&arranged),
                }
            } else {
                // v0.1.28: Die alte Import-Stimmenachse bleibt formal erhalten.
                // v0.1.65: Wenn Material ausgedünnt wird, darf die Zeit nicht aus
                // dem lesbaren Notenbild verschwinden. Hauptnoten werden deshalb
                // als sichtbare Pausen weitergeführt; nur Akkord-Innentöne dürfen
                // weiterhin unsichtbar bleiben.
                arranged
            };
            stats.notes_seen += 1;
            if changed.staff_added { stats.staff_added += 1; }
            if changed.voice_added { stats.voice_added += 1; }
            if changed.stem_added { stats.stems_added += 1; }
            if hidden.contains(&idx)
                && let Some(meta) = meta {
                    stats.notes_hidden += 1;
                    if meta.is_chord {
                        stats.chord_tones_hidden += 1;
                    } else {
                        stats.notes_restified_as_rests += 1;
                    }
                }
            if let Some(meta) = meta {
                let disposition = if meta.is_rest {
                    ArrangementMaterialDispositionKind::RestOrOther
                } else if moved_by_human_potential {
                    ArrangementMaterialDispositionKind::VisiblePitched
                } else if hidden.contains(&idx) && meta.is_chord {
                    ArrangementMaterialDispositionKind::HiddenPitched
                } else if hidden.contains(&idx) {
                    ArrangementMaterialDispositionKind::RestifiedPitched
                } else {
                    ArrangementMaterialDispositionKind::VisiblePitched
                };
                let projected_staff = if moved_by_human_potential || moved_for_presentation {
                    2
                } else {
                    match meta.staff {
                        PianoStaff::Right => 1,
                        PianoStaff::Left => 2,
                    }
                };
                if let Some(courses) = course_measure.as_deref_mut() {
                    courses.disposition(idx, &arranged, disposition, projected_staff, moved_by_human_potential || moved_for_presentation, moved_for_presentation)
                        .expect("Source-bound arrangement disposition");
                }
                stats
                    .material_disposition_rows
                    .push(ArrangementMaterialDispositionRow {
                        measure_ordinal: measure_number,
                        raw_note_index: idx,
                        disposition,
                        projected_staff,
                        human_potential_moved: moved_by_human_potential,
                    });
            }
            rebuilt.push_str(&arranged);
            last = note.end;
        }
        rebuilt.push_str(&text[last..]);
        let (ledger_rebuilt, ledger_stats) = apply_visible_rhythm_ledger(&rebuilt, rhythm_context, course_measure, false, false);
        rebuilt = ledger_rebuilt;
        stats.representation_lineage_rows.extend(
            ledger_stats
                .fragment_lineage_rows
                .iter()
                .map(|row| ArrangementRepresentationLineageRow {
                    measure_ordinal: measure_number,
                    pre_ledger_raw_note_index: row.pre_raw_idx,
                    post_ledger_raw_note_index: row.post_raw_idx,
                    fragment_ordinal: row.fragment_ordinal,
                }),
        );
        stats
            .representation_post_raw_note_counts
            .push(ledger_stats.post_raw_note_count);
        stats.visible_notes_normalized += ledger_stats.notes_normalized;
        stats.visible_rhythm_rests_inserted += ledger_stats.rests_inserted;
        stats.visible_rhythm_values_split += ledger_stats.values_split;
        stats.chord_cohorts_source_bound_split += ledger_stats.chord_cohorts_source_bound_split;
        stats.visible_rhythm_measures_completed += ledger_stats.measures_completed;
        if stats.notes_hidden > 0
            || stats.chord_tones_hidden > 0
            || ledger_stats.rests_inserted > 0
            || ledger_stats.values_split > 0
        {
            stats.measures_simplified = 1;
        }
        (rebuilt, stats)
    }
    // The tied melody keeps its own cursor. Present a complete lower chord
    // course above the bass when its written pitches lie closer to that staff.
    fn lower_opening_accompaniment(
        notes: &[NoteMeta],
        raw: &[RawNote],
        independent: &BTreeSet<usize>,
        beat: i64,
        received_seed: Option<(&MidiSeedRhythmicCourses, &CourseMeasure)>,
    ) -> BTreeSet<usize> {
        let rows = notes.iter().map(|note| {
            let xml = &raw[note.raw_idx].text;
            let pitch = received_seed.and_then(|(seed, measure)| {
                original_opening_pitch(seed, measure, note.raw_idx, xml)
            }).or_else(|| crate::clef_readability_observation::observe_pitch(xml));
            OpeningCourseNote {
                slot: note.raw_idx, staff: if note.staff == PianoStaff::Right { 1 } else { 2 },
                voice: &note.voice, start: note.start, duration: note.duration, midi: note.midi,
                pitch,
                independent: independent.contains(&note.raw_idx), chord: note.is_chord,
                tied: xml.contains("<tie"), tie_stop: xml.contains("<tie type=\"stop\""),
            }
        }).collect::<Vec<_>>();
        opening_accompaniment_staff_moves(&rows, beat)
    }

    fn original_opening_pitch(
        seed: &MidiSeedRhythmicCourses,
        measure: &CourseMeasure,
        raw_index: usize,
        note_text: &str,
    ) -> Option<crate::clef_readability_observation::ClefPitchObservation> {
        let source = measure.received_source(raw_index, note_text)?;
        seed.early_diatonic_spelling(source)?;
        let pitch = extract_first_text(note_text, "pitch")?;
        let step = extract_first_text(&pitch, "step")?;
        let alter = extract_first_text(&pitch, "alter").as_deref().unwrap_or("0").parse::<i32>().ok()?;
        let octave = extract_first_text(&pitch, "octave")?.parse::<i32>().ok()?;
        let original = seed.original_diatonic_pitch_for_written(source, (step.as_str(), alter, octave))?;
        // This is the arrangement owner's input geometry only. The note's
        // current spelling continues unchanged through the actual writer.
        crate::clef_readability_observation::observe_written_pitch(original.0, i64::from(original.2))
    }

    pub(crate) struct OpeningCourseNote<'a> {
        pub(crate) slot: usize,
        pub(crate) staff: u8,
        pub(crate) voice: &'a str,
        pub(crate) start: i64,
        pub(crate) duration: i64,
        pub(crate) midi: Option<i32>,
        pub(crate) pitch: Option<crate::clef_readability_observation::ClefPitchObservation>,
        pub(crate) independent: bool,
        pub(crate) chord: bool,
        pub(crate) tied: bool,
        pub(crate) tie_stop: bool,
    }

    pub(crate) fn opening_accompaniment_staff_moves(notes: &[OpeningCourseNote<'_>], beat: i64) -> BTreeSet<usize> {
        use crate::clef_readability_observation::PianoClef;
        let upper = |note: &&OpeningCourseNote<'_>| note.staff == 1 && note.start < beat;
        if !notes.iter().filter(upper).any(|note| note.start == 0 && !note.independent && note.tie_stop) {
            return BTreeSet::new();
        }
        let accompaniment = notes.iter().filter(upper).filter(|note| note.independent);
        let mut end = 0;
        let mut ledger_saving = 0;
        let mut chord_head = None;
        let mut moved = BTreeSet::new();
        for note in accompaniment {
            let (Some(midi), Some(pitch)) = (note.midi, note.pitch) else { return BTreeSet::new(); };
            if note.duration == 0 || note.tied || notes.iter().any(|other| {
                other.staff == 2 && other.start < note.start + note.duration
                    && note.start < other.start + other.duration
                    && (other.voice == note.voice || other.midi.is_some_and(|bass| bass >= midi))
            }) { return BTreeSet::new(); }
            let saved = PianoClef::TrebleG2.ledger_lines(pitch) - PianoClef::BassF4.ledger_lines(pitch);
            // A tone that reads worse on the lower staff belongs to the upper one.
            // Lines saved on other tones cannot pay for it.
            if saved < 0 { return BTreeSet::new(); }
            ledger_saving += saved;
            if note.chord {
                if chord_head != Some((note.start, note.duration)) { return BTreeSet::new(); }
            } else {
                if note.start != end { return BTreeSet::new(); }
                end += note.duration;
                chord_head = Some((note.start,note.duration));
            }
            moved.insert(note.slot);
        }
        if end == beat && ledger_saving > 0 { moved } else { BTreeSet::new() }
    }

    fn collect_note_metas(measure_text: &str, raw_notes: &[RawNote]) -> Vec<NoteMeta> {
        let mut infos = Vec::new();
        let metric = std::cell::OnceCell::new();
        let mut cursor = 0_i64;
        let mut last_non_chord_start = 0_i64;
        let mut note_pos = 0_usize;
        let mut scan = 0_usize;
        loop {
            let next_note = measure_text[scan..].find("<note").map(|p| scan + p);
            let next_backup = measure_text[scan..].find("<backup").map(|p| scan + p);
            let next_forward = measure_text[scan..].find("<forward").map(|p| scan + p);
            let mut candidates = Vec::new();
            if let Some(p) = next_note { candidates.push((p, "note")); }
            if let Some(p) = next_backup { candidates.push((p, "backup")); }
            if let Some(p) = next_forward { candidates.push((p, "forward")); }
            candidates.sort_by_key(|(p, _)| *p);
            let Some((pos, kind)) = candidates.first().copied() else { break; };
            match kind {
                "backup" => {
                    if let Some(end) = measure_text[pos..].find("</backup>").map(|e| pos + e + "</backup>".len()) {
                        let segment = &measure_text[pos..end];
                        cursor -= extract_first_i64(segment, "duration").unwrap_or(0).max(0);
                        scan = end;
                    } else {
                        break;
                    }
                }
                "forward" => {
                    if let Some(end) = measure_text[pos..].find("</forward>").map(|e| pos + e + "</forward>".len()) {
                        let segment = &measure_text[pos..end];
                        cursor += extract_first_i64(segment, "duration").unwrap_or(0).max(0);
                        scan = end;
                    } else {
                        break;
                    }
                }
                "note" => {
                    let Some(raw) = raw_notes.get(note_pos) else { break; };
                    let raw_idx = note_pos;
                    note_pos += 1;
                    let duration = extract_first_i64(&raw.text, "duration").unwrap_or(0).max(0);
                    let is_chord = raw.text.contains("<chord");
                    let is_rest = raw.text.contains("<rest");
                    let start = if is_chord { last_non_chord_start } else { cursor };
                    let staff = extract_first_text(&raw.text, "staff")
                        .and_then(|s| match s.trim() {
                            "1" => Some(PianoStaff::Right),
                            "2" => Some(PianoStaff::Left),
                            _ => None,
                        })
                        .or_else(|| staff_from_pitch(&raw.text))
                        .unwrap_or(PianoStaff::Right);
                    let voice = extract_first_text(&raw.text, "voice").unwrap_or_else(|| staff.default_voice().to_string());
                    let midi = midi_from_note_text(&raw.text);
                    infos.push(NoteMeta {
                        metric: *metric.get_or_init(|| RhythmContext::default().update_from_measure(measure_text)),
                        raw_idx,
                        start,
                        duration,
                        staff,
                        voice,
                        is_rest,
                        is_chord,
                        midi,
                    });
                    if !is_chord {
                        last_non_chord_start = start;
                        cursor += duration;
                    }
                    scan = raw.end;
                }
                _ => break,
            }
        }
        infos
    }
    fn bound_compact_chord_members(
        metas: &[NoteMeta],
        binds_distinct_sources: impl Fn(std::ops::Range<usize>) -> bool,
    ) -> impl Iterator<Item = usize> {
        let mut onsets = BTreeMap::<_, Vec<_>>::new();
        for note in metas.iter().filter(|note| note.midi.is_some() && !note.is_rest) {
            onsets.entry((note.staff, note.start)).or_default().push(note);
        }

        onsets.into_values().filter_map(move |notes| {
            let head = notes.first()?;
            // Use the same count and span bounds as the simultaneous-hand checks.
            if !(2..=5).contains(&notes.len())
                || head.is_chord
                || notes.iter().enumerate().any(|(offset, note)| {
                    head.raw_idx.checked_add(offset) != Some(note.raw_idx)
                        || note.voice != head.voice || note.duration <= 0
                        || (offset > 0 && !note.is_chord)
                })
            {
                return None;
            }
            let pitches = notes.iter().filter_map(|note| note.midi).collect::<BTreeSet<_>>();
            let span = pitches.first()?.abs_diff(*pitches.last()?);
            let end = head.raw_idx.checked_add(notes.len())?;
            (pitches.len() == notes.len()
                && span <= 12
                && binds_distinct_sources(head.raw_idx..end))
                .then_some(head.raw_idx + 1..end)
        }).flatten()
    }
    #[cfg(test)]
    mod compact_chord_visibility_tests {
        use super::*;

        fn note(raw_idx: usize, start: i64, midi: i32, is_chord: bool) -> NoteMeta {
            NoteMeta {
                raw_idx, start, midi: Some(midi), is_chord, is_rest: false,
                metric: RhythmContext::default(), duration: 24, staff: PianoStaff::Right,
                voice: "lead".into(),
            }
        }

        #[test]
        fn density_counts_a_bound_dyad_as_one_onset() {
            for (offset, root) in [(24, 54), (60, 61)] {
                let metas = [
                    note(0, offset, root + 7, false),
                    note(1, offset, root, true),
                    note(2, offset + 24, root + 8, false),
                ];
                let mut before = BTreeSet::new();
                hide_excess_measure_density(&metas, &BTreeSet::new(), &mut before, PianoStaff::Right, 2);
                assert_eq!(before, BTreeSet::from([1]));

                let bound = bound_compact_chord_members(&metas, |notes| notes.len() == 2).collect();
                assert_eq!(bound, BTreeSet::from([1]));
                let mut after = BTreeSet::new();
                hide_excess_measure_density(&metas, &bound, &mut after, PianoStaff::Right, 2);
                assert!(after.is_empty());
                assert_eq!(bound_compact_chord_members(&metas, |_| false).count(), 0);
            }
        }

        #[test]
        fn density_exemption_requires_a_single_compact_distinct_chord() {
            let head = note(0, 0, 62, false);
            for other in [note(1, 0, 62, true), note(1, 0, 75, true), note(1, 0, 67, false)] {
                assert_eq!(bound_compact_chord_members(&[head.clone(), other], |_| true).count(), 0);
            }
            let six = [
                head, note(1, 0, 63, true), note(2, 0, 64, true),
                note(3, 0, 65, true), note(4, 0, 66, true), note(5, 0, 67, true),
            ];
            assert_eq!(bound_compact_chord_members(&six, |_| true).count(), 0);
        }

        #[test]
        fn compact_chord_keeps_all_members_through_existing_visibility_passes() {
            let profile = ArrangementProfile { preserve_reference: true, ..ArrangementProfile::default() };
            for (offset, root) in [(24, 49), (60, 57)] {
                let notes = [
                    note(0, offset, root + 9, false), note(1, offset, root + 6, true),
                    note(2, offset, root + 3, true), note(3, offset, root, true),
                ];
                let (old, _) = select_hidden_notes_for_pianist_profile(
                    &notes, &BTreeSet::new(), &BTreeSet::new(), profile,
                );
                assert_eq!(old, BTreeSet::from([2, 3]));
                let compact = bound_compact_chord_members(&notes, |indices| indices == (0..4)).collect();
                assert_eq!(compact, BTreeSet::from([1, 2, 3]));
                let (new, _) = select_hidden_notes_for_pianist_profile(
                    &notes, &BTreeSet::new(), &compact, profile,
                );
                assert!(new.is_empty());
            }
        }
    }

    fn select_hidden_notes_for_pianist_profile(
        metas: &[NoteMeta],
        independent: &BTreeSet<usize>,
        compact_chord_members: &BTreeSet<usize>,
        profile: ArrangementProfile,
    ) -> (BTreeSet<usize>, LeftHandSupportStats) {
        let mut hidden = BTreeSet::new();
        let mut support_stats = LeftHandSupportStats::default();
        // v0.1.30: pianistische Rekonstruktion mit zwei moeglichen Stimmen pro Hand.
        // Ziel: weg vom DAW-Import, aber nicht mehr auf eine duenne Einlinienfassung
        // zusammenschneiden. Jede Hand darf eine Haupt- und eine Nebenstimme behalten.
        hide_dense_chord_tones(metas, compact_chord_members, &mut hidden, profile);
        hide_parallel_import_notes(metas, compact_chord_members, &mut hidden, profile);
        hide_secondary_voice_notes(metas, &mut hidden, profile);
        let (right_limit, left_limit) = if profile.preserve_reference {
            // WAV bleibt Primärreferenz. Ab v0.1.29 darf jede Hand bis zu zwei
            // lesbare Stimmen tragen; dadurch soll der Notenerhalt wieder Richtung
            // 65-70% steigen, ohne die alte Import-Voice-Unordnung freizugeben.
            (16, 12)
        } else {
            (12, 8)
        };
        let outside_density_budget = independent.union(compact_chord_members).copied().collect();
        hide_excess_measure_density(metas, &outside_density_budget, &mut hidden, PianoStaff::Right, right_limit);
        hide_excess_measure_density(metas, &outside_density_budget, &mut hidden, PianoStaff::Left, left_limit);
        if profile.preserve_reference {
            let before = hidden.len();
            restore_left_hand_bass_continuity(metas, &mut hidden);
            support_stats.notes_restored += before.saturating_sub(hidden.len());
            support_stats.notes_restored += restore_left_hand_sparse_sections(metas, &mut hidden);
            let before_section = hidden.len();
            let material_group = material_group_for_measure(metas, &hidden);
            support_stats.section_notes_restored += restore_section_group_material(metas, &mut hidden, material_group);
            support_stats.section_rule_measure = material_group.is_some() && hidden.len() < before_section;
            support_stats.sparse_measure = is_left_hand_sparse_after_support(metas, &hidden);
        }
        enforce_chord_anchor_visibility(metas, &mut hidden);
        (hidden, support_stats)
    }
    #[derive(Debug, Clone, Default)]
    struct HumanPotentialSelection {
        moves: BTreeSet<usize>,
        budget: usize,
        candidates_generated: usize,
        candidates_checked: usize,
        candidates_rejected: usize,
        eligible_measures: usize,
        local_safe_candidates: usize,
        no_pitch_band: usize,
        no_candidates: usize,
        reject_duplicate_onset: usize,
        reject_right_substance: usize,
        reject_range: usize,
        reject_jump: usize,
        selected_rank: usize,
        structural_targets: Vec<HumanPotentialStructuralTarget>,
        candidate_details: Vec<String>,
    }
    const HUMAN_POTENTIAL_DEFAULT_CANDIDATE_BUDGET: usize = 96;
    const HUMAN_POTENTIAL_DEFAULT_MAX_MOVES_PER_MEASURE: usize = 4;
    const HUMAN_POTENTIAL_MAX_CANDIDATES_PER_MEASURE: usize = 16;
    fn select_human_potential_left_hand_moves_v2(
        metas: &[NoteMeta],
        hidden: &BTreeSet<usize>,
        requested_budget: usize,
        requested_max_moves: usize,
        requested_rank: usize,
        measure_number: usize,
    ) -> HumanPotentialSelection {
        // v0.1.107: HumanPotentialPass v6 GlobalFallback. Die Diagnose v0.1.106
        // zeigte: viele Kandidaten sind lokal sicher, aber der eine Bestkandidat
        // kann global blockieren. Deshalb kann der Caller jetzt einen Rang anfordern,
        // um lokal sichere Fallback-Kandidaten durch den GlobalGuard zu schicken.
        // v0.1.106: HumanPotentialPass v5 Diagnose. Der Fehler in v0.1.103 war, dass
        // Kandidaten praktisch nur bei simultanen Innenstimmen gefunden wurden.
        // Viele reale rechte-Hand-Läufe sind aber einstimmig/arpeggiert: dort ist
        // ein tieferer Stützton trotzdem vorhandenes Material und darf bei leerer
        // linker Hand in das untere System gelegt werden. Keine neuen Noten, keine
        // festen Takte, keine Etüde-6-Sonderlogik.
        let budget = if requested_budget == 0 {
            HUMAN_POTENTIAL_DEFAULT_CANDIDATE_BUDGET
        } else {
            requested_budget.max(1)
        };
        let max_moves = if requested_max_moves == 0 {
            HUMAN_POTENTIAL_DEFAULT_MAX_MOVES_PER_MEASURE
        } else {
            requested_max_moves.clamp(1, 6)
        };
        let visible_right_notes = metas
            .iter()
            .filter(|m| m.staff == PianoStaff::Right && !m.is_rest && m.midi.is_some() && !hidden.contains(&m.raw_idx))
            .collect::<Vec<_>>();
        let visible_left_notes = metas
            .iter()
            .filter(|m| m.staff == PianoStaff::Left && !m.is_rest && m.midi.is_some() && !hidden.contains(&m.raw_idx))
            .collect::<Vec<_>>();
        // v0.1.106: Zunächst nur wirklich leere linke Hände automatisch füllen.
        // "Fast leer" bleibt diagnostisch interessant, ist aber wegen vorhandener
        // linker Stimmen/Pausen deutlich kollisionsanfälliger.
        if visible_right_notes.len() < 8 || !visible_left_notes.is_empty() {
            return HumanPotentialSelection { budget, ..HumanPotentialSelection::default() };
        }
        let right_midis = visible_right_notes.iter().filter_map(|m| m.midi).collect::<Vec<_>>();
        let Some(pitch_band) = human_potential_pitch_band(&right_midis) else {
            return HumanPotentialSelection {
                budget,
                eligible_measures: 1,
                no_pitch_band: 1,
                ..HumanPotentialSelection::default()
            };
        };
        let occupied_left_starts = visible_left_notes
            .iter()
            .map(|m| m.start)
            .collect::<BTreeSet<_>>();
        let mut max_right_by_start: BTreeMap<i64, i32> = BTreeMap::new();
        for meta in &visible_right_notes {
            let midi = meta.midi.unwrap_or(0);
            max_right_by_start
                .entry(meta.start)
                .and_modify(|v| *v = (*v).max(midi))
                .or_insert(midi);
        }
        let mut candidates = visible_right_notes
            .iter()
            .copied()
            .filter(|m| human_potential_note_is_candidate(m, &occupied_left_starts, &max_right_by_start, pitch_band))
            .collect::<Vec<_>>();
        candidates.sort_by_key(|m| {
            (
                std::cmp::Reverse(human_potential_note_score(m, pitch_band)),
                m.start,
                m.raw_idx,
            )
        });
        candidates.truncate(HUMAN_POTENTIAL_MAX_CANDIDATES_PER_MEASURE);
        let generated = candidates.len();
        if generated < 1 {
            return HumanPotentialSelection {
                budget,
                candidates_generated: generated,
                candidates_checked: generated,
                candidates_rejected: generated,
                eligible_measures: 1,
                no_candidates: 1,
                ..HumanPotentialSelection::default()
            };
        }
        let mut checked = 0usize;
        let mut rejected = 0usize;
        let mut local_safe_candidates = 0usize;
        let mut reject_duplicate_onset = 0usize;
        let mut reject_right_substance = 0usize;
        let mut reject_range = 0usize;
        let mut reject_jump = 0usize;
        let mut best: Vec<&NoteMeta> = Vec::new();
        let mut best_score = i64::MIN;
        let mut safe_sets: Vec<(i64, Vec<usize>)> = Vec::new();
        let max_size = max_moves
            .min(candidates.len())
            .min((visible_right_notes.len() / 3).max(1));
        // Erst Einzelstützen zulassen. v0.1.103 verlangte mindestens 2 Kandidaten;
        // dadurch blieben viele sichere, musikalisch sinnvolle Einzelanker liegen.
        for size in 1..=max_size {
            let mut current = Vec::new();
            evaluate_human_potential_combinations(
                &candidates,
                size,
                0,
                budget,
                &mut current,
                &mut checked,
                &mut rejected,
                &mut best,
                &mut best_score,
                &mut safe_sets,
                &mut local_safe_candidates,
                &mut reject_duplicate_onset,
                &mut reject_right_substance,
                &mut reject_range,
                &mut reject_jump,
                pitch_band,
                visible_right_notes.len(),
            );
            if checked >= budget {
                break;
            }
        }
        safe_sets.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        safe_sets.dedup_by(|a, b| a.1.as_slice() == b.1.as_slice());
        let structural_targets = safe_sets
            .iter()
            .take(8)
            .enumerate()
            .map(|(rank, (score, _))| HumanPotentialStructuralTarget {
                measure_ordinal: measure_number,
                candidate_rank: rank,
                score: *score,
            })
            .collect::<Vec<_>>();
        let candidate_details = safe_sets
            .iter()
            .take(8)
            .enumerate()
            .map(|(rank, (score, moves))| human_potential_candidate_detail(measure_number, rank, *score, moves, metas, pitch_band, visible_right_notes.len()))
            .collect::<Vec<_>>();
        let selected_rank = requested_rank.min(safe_sets.len().saturating_sub(1));
        let selected_moves = if let Some((_, moves)) = safe_sets.get(selected_rank) {
            moves.iter().copied().collect()
        } else {
            best.into_iter().map(|m| m.raw_idx).collect()
        };
        HumanPotentialSelection {
            moves: selected_moves,
            budget,
            candidates_generated: generated,
            candidates_checked: checked,
            candidates_rejected: rejected,
            eligible_measures: 1,
            local_safe_candidates,
            reject_duplicate_onset,
            reject_right_substance,
            reject_range,
            reject_jump,
            selected_rank,
            structural_targets,
            candidate_details,
            ..HumanPotentialSelection::default()
        }
    }
    fn human_potential_candidate_detail(
        measure_number: usize,
        rank: usize,
        score: i64,
        moves: &[usize],
        metas: &[NoteMeta],
        band: HumanPotentialPitchBand,
        visible_right_count: usize,
    ) -> String {
        let mut selected = moves
            .iter()
            .filter_map(|idx| metas.iter().find(|m| m.raw_idx == *idx))
            .collect::<Vec<_>>();
        selected.sort_by_key(|m| (m.start, m.raw_idx));
        let mut max_jump = 0;
        for pair in selected.windows(2) {
            let jump = (pair[0].midi.unwrap_or(0) - pair[1].midi.unwrap_or(0)).abs();
            max_jump = max_jump.max(jump);
        }
        let span = selected
            .iter()
            .filter_map(|m| m.midi)
            .fold(None::<(i32, i32)>, |acc, midi| match acc {
                Some((lo, hi)) => Some((lo.min(midi), hi.max(midi))),
                None => Some((midi, midi)),
            })
            .map_or(0, |(lo, hi)| hi - lo);
        let notes = selected
            .iter()
            .map(|m| format!(
                "idx{} midi{} start{} dur{} voice{}",
                m.raw_idx,
                m.midi.unwrap_or(-1),
                m.start,
                m.duration,
                m.voice
            ))
            .collect::<Vec<_>>()
            .join(" | " );
        format!(
            "target_measure={} rank={} score={} moves={} rh={} band_med={} cutoff={} span={} max_jump={} mutation_mode=restaff_existing_note_only inserted_notes=0 inserted_backup=0 inserted_forward=0 [{}]",
            measure_number,
            rank,
            score,
            selected.len(),
            visible_right_count,
            band.median,
            band.lower_cutoff,
            span,
            max_jump,
            notes
        )
    }
    #[derive(Debug, Clone, Copy)]
    struct HumanPotentialPitchBand {
        median: i32,
        max: i32,
        lower_cutoff: i32,
    }
    fn human_potential_pitch_band(midis: &[i32]) -> Option<HumanPotentialPitchBand> {
        if midis.is_empty() {
            return None;
        }
        let mut sorted = midis.to_vec();
        sorted.sort();
        let min = *sorted.first()?;
        let max = *sorted.last()?;
        let median = sorted[sorted.len() / 2];
        if max - min < 7 {
            return None;
        }
        // Untere Linie/Innenstütze, aber nicht nur absolut tiefe Töne. Dadurch
        // funktionieren auch hohe virtuose Stellen, ohne die Oberstimme anzufassen.
        let lower_cutoff = (median + 1).min(max - 5).max(min + 2);
        Some(HumanPotentialPitchBand { median, max, lower_cutoff })
    }
    fn human_potential_note_is_candidate(
        meta: &NoteMeta,
        occupied_left_starts: &BTreeSet<i64>,
        max_right_by_start: &BTreeMap<i64, i32>,
        band: HumanPotentialPitchBand,
    ) -> bool {
        let Some(midi) = meta.midi else { return false; };
        if meta.is_chord || occupied_left_starts.contains(&meta.start) {
            return false;
        }
        // Natürlicher Stützbereich: In normaler Lage A3..A4. In sehr hohen
        // virtuosen Läufen darf die linke Hand als Kreuz-/Stützhand auch relative
        // Untertöne übernehmen; die generische LowerStaffClefReadabilityPolicy setzt
        // dafür später den nötigen temporären Violinschlüssel im unteren System.
        let upper_support_limit = if band.max >= 84 { 88 } else { 69 };
        if midi < 45 || midi > upper_support_limit {
            return false;
        }
        if midi > band.lower_cutoff {
            return false;
        }
        if band.max - midi < 5 {
            return false;
        }
        // Simultane Oberstimme bleibt unangetastet. Bei einstimmigen Läufen ist der
        // gleiche Onset naturgemäß nicht beweiskräftig; dann entscheidet die Linie.
        if let Some(top_same_start) = max_right_by_start.get(&meta.start)
            && *top_same_start > midi && *top_same_start - midi < 3 {
                return false;
            }
        meta.start.rem_euclid(192) == 0
            || meta.start.rem_euclid(96) == 0
            || meta.start.rem_euclid(48) == 0
            || meta.start.rem_euclid(24) == 0
            || meta.duration >= 48
    }
    #[allow(clippy::too_many_arguments)]
    fn evaluate_human_potential_combinations<'a>(
        candidates: &[&'a NoteMeta],
        target_size: usize,
        start_idx: usize,
        budget: usize,
        current: &mut Vec<&'a NoteMeta>,
        checked: &mut usize,
        rejected: &mut usize,
        best: &mut Vec<&'a NoteMeta>,
        best_score: &mut i64,
        safe_sets: &mut Vec<(i64, Vec<usize>)>,
        local_safe_candidates: &mut usize,
        reject_duplicate_onset: &mut usize,
        reject_right_substance: &mut usize,
        reject_range: &mut usize,
        reject_jump: &mut usize,
        band: HumanPotentialPitchBand,
        visible_right_count: usize,
    ) {
        if *checked >= budget {
            return;
        }
        if current.len() == target_size {
            *checked += 1;
            match human_potential_selection_safety_issue(current, visible_right_count) {
                None => {
                    *local_safe_candidates += 1;
                    let score = human_potential_selection_score(current, band);
                    safe_sets.push((score, current.iter().map(|m| m.raw_idx).collect()));
                    if score > *best_score {
                        *best_score = score;
                        *best = current.clone();
                    }
                }
                Some(HumanPotentialSafetyIssue::DuplicateOnset) => {
                    *rejected += 1;
                    *reject_duplicate_onset += 1;
                }
                Some(HumanPotentialSafetyIssue::RightHandSubstance) => {
                    *rejected += 1;
                    *reject_right_substance += 1;
                }
                Some(HumanPotentialSafetyIssue::Range) => {
                    *rejected += 1;
                    *reject_range += 1;
                }
                Some(HumanPotentialSafetyIssue::Jump) => {
                    *rejected += 1;
                    *reject_jump += 1;
                }
            }
            return;
        }
        let remaining_needed = target_size.saturating_sub(current.len());
        if candidates.len().saturating_sub(start_idx) < remaining_needed {
            return;
        }
        for idx in start_idx..candidates.len() {
            if *checked >= budget {
                return;
            }
            current.push(candidates[idx]);
            evaluate_human_potential_combinations(
                candidates,
                target_size,
                idx + 1,
                budget,
                current,
                checked,
                rejected,
                best,
                best_score,
                safe_sets,
                local_safe_candidates,
                reject_duplicate_onset,
                reject_right_substance,
                reject_range,
                reject_jump,
                band,
                visible_right_count,
            );
            current.pop();
        }
    }
    fn human_potential_note_score(meta: &NoteMeta, band: HumanPotentialPitchBand) -> i64 {
        let midi = meta.midi.unwrap_or(band.median);
        let beat_score = if meta.metric.metric_rank(meta.start) == 0 {
            90
        } else if meta.start.rem_euclid(96) == 0 {
            60
        } else if meta.start.rem_euclid(48) == 0 {
            35
        } else if meta.start.rem_euclid(24) == 0 {
            18
        } else {
            10
        };
        let duration_score = meta.duration.clamp(0, 192) / 3;
        let support_score = 90 - ((midi - band.lower_cutoff).abs() as i64 * 5);
        let bassiness_score = (band.max - midi).max(0) as i64 * 3;
        beat_score + duration_score + support_score + bassiness_score
    }
    fn human_potential_selection_score(selected: &[&NoteMeta], band: HumanPotentialPitchBand) -> i64 {
        selected.iter().map(|m| human_potential_note_score(m, band)).sum::<i64>()
            + selected.len() as i64 * 35
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum HumanPotentialSafetyIssue {
        DuplicateOnset,
        RightHandSubstance,
        Range,
        Jump,
    }
    fn human_potential_selection_safety_issue(selected: &[&NoteMeta], visible_right_count: usize) -> Option<HumanPotentialSafetyIssue> {
        let mut by_time = selected.to_vec();
        by_time.sort_by_key(|m| (m.start, m.raw_idx));
        let mut starts = BTreeSet::new();
        if by_time.iter().any(|m| !starts.insert(m.start)) {
            return Some(HumanPotentialSafetyIssue::DuplicateOnset);
        }
        // Rechte Hand muss nach der Abgabe weiterhin substantiell bleiben.
        if selected.len().saturating_mul(2) >= visible_right_count {
            return Some(HumanPotentialSafetyIssue::RightHandSubstance);
        }
        let min_midi = by_time.iter().filter_map(|m| m.midi).min().unwrap_or(0);
        let max_midi = by_time.iter().filter_map(|m| m.midi).max().unwrap_or(0);
        if max_midi - min_midi > 16 {
            return Some(HumanPotentialSafetyIssue::Range);
        }
        for pair in by_time.windows(2) {
            let a = pair[0];
            let b = pair[1];
            let jump = (a.midi.unwrap_or(0) - b.midi.unwrap_or(0)).abs();
            let dt = (b.start - a.start).abs();
            if dt <= 48 && jump > 9 {
                return Some(HumanPotentialSafetyIssue::Jump);
            }
            if dt <= 96 && jump > 14 {
                return Some(HumanPotentialSafetyIssue::Jump);
            }
            if dt <= 192 && jump > 18 {
                return Some(HumanPotentialSafetyIssue::Jump);
            }
        }
        None
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum SectionGroup {
        DenseRightHand,
        LowBassAnchors,
        CadentialSupport,
    }
    fn material_group_for_measure(metas: &[NoteMeta], hidden: &BTreeSet<usize>) -> Option<SectionGroup> {
        // Keine fest verdrahteten Taktbereiche: Die zusätzliche Materialstütze wird
        // ausschließlich aus der tatsächlich vorhandenen Dichte, linken-Hand-Lücke,
        // Basslage und metrischen Ankerpositionen des aktuellen Takts abgeleitet.
        let visible_right = visible_note_count(metas, hidden, PianoStaff::Right);
        let visible_left = visible_note_count(metas, hidden, PianoStaff::Left);
        let hidden_left = hidden_note_count(metas, hidden, PianoStaff::Left);
        if hidden_left == 0 {
            return None;
        }
        let low_hidden_left = metas
            .iter()
            .filter(|m| {
                m.staff == PianoStaff::Left
                    && hidden.contains(&m.raw_idx)
                    && !m.is_rest
                    && m.midi.is_some_and(|midi| midi < 52)
            })
            .count();
        let beat_anchor_hidden_left = metas
            .iter()
            .filter(|m| {
                m.staff == PianoStaff::Left
                    && hidden.contains(&m.raw_idx)
                    && !m.is_rest
                    && m.midi.is_some()
                    && (m.start.rem_euclid(192) == 0 || m.start.rem_euclid(96) == 0)
            })
            .count();
        let sustained_hidden_left = metas
            .iter()
            .filter(|m| {
                m.staff == PianoStaff::Left
                    && hidden.contains(&m.raw_idx)
                    && !m.is_rest
                    && m.midi.is_some()
                    && m.duration >= 96
            })
            .count();
        if low_hidden_left >= 3 && visible_left < 12 {
            Some(SectionGroup::LowBassAnchors)
        } else if visible_right >= 16 && visible_left < 10 && beat_anchor_hidden_left >= 2 {
            Some(SectionGroup::DenseRightHand)
        } else if visible_right >= 6 && visible_left < 10 && sustained_hidden_left >= 2 {
            Some(SectionGroup::CadentialSupport)
        } else {
            None
        }
    }
    fn visible_note_count(metas: &[NoteMeta], hidden: &BTreeSet<usize>, staff: PianoStaff) -> usize {
        metas
            .iter()
            .filter(|m| m.staff == staff && !m.is_rest && m.midi.is_some() && !hidden.contains(&m.raw_idx))
            .count()
    }
    fn hidden_note_count(metas: &[NoteMeta], hidden: &BTreeSet<usize>, staff: PianoStaff) -> usize {
        metas
            .iter()
            .filter(|m| m.staff == staff && !m.is_rest && m.midi.is_some() && hidden.contains(&m.raw_idx))
            .count()
    }
    fn restore_section_group_material(
        metas: &[NoteMeta],
        hidden: &mut BTreeSet<usize>,
        section_group: Option<SectionGroup>,
    ) -> usize {
        let Some(group) = section_group else {
            return 0;
        };
        // Materialregeln duerfen vorhandene Bass-/Begleitnoten pro automatisch
        // erkannter musikalischer Textur deutlicher zurueckholen, bleiben aber
        // gedeckelt: keine neuen Noten,
        // keine Voice-/Staff-Umschreibung und keine globale Notenflut.
        let visible_right = metas
            .iter()
            .filter(|m| m.staff == PianoStaff::Right && !m.is_rest && m.midi.is_some() && !hidden.contains(&m.raw_idx))
            .count();
        let visible_left = metas
            .iter()
            .filter(|m| m.staff == PianoStaff::Left && !m.is_rest && m.midi.is_some() && !hidden.contains(&m.raw_idx))
            .count();
        let target_left: usize = match group {
            SectionGroup::DenseRightHand => {
                if visible_right < 10 { return 0; }
                10
            }
            SectionGroup::LowBassAnchors => 12,
            SectionGroup::CadentialSupport => {
                if visible_right < 6 { return 0; }
                10
            }
        };
        let per_measure_cap: usize = match group {
            SectionGroup::DenseRightHand => 2,
            SectionGroup::LowBassAnchors => 3,
            SectionGroup::CadentialSupport => 2,
        };
        let needed = target_left.saturating_sub(visible_left).min(per_measure_cap);
        if needed == 0 {
            return 0;
        }
        let mut candidates = metas
            .iter()
            .filter(|m| {
                m.staff == PianoStaff::Left
                    && !m.is_rest
                    && m.midi.is_some()
                    && hidden.contains(&m.raw_idx)
            })
            .collect::<Vec<_>>();
        candidates.sort_by_key(|m| {
            (
                section_candidate_priority(m, group),
                m.metric.metric_rank(m.start),
                std::cmp::Reverse(m.duration),
                m.midi.unwrap_or(127),
                if m.is_chord { 1 } else { 0 },
                m.start,
            )
        });
        let mut restored = 0usize;
        for meta in candidates.into_iter().take(needed) {
            if hidden.remove(&meta.raw_idx) {
                restored += 1;
            }
        }
        restored
    }
    fn section_candidate_priority(meta: &NoteMeta, group: SectionGroup) -> i32 {
        match group {
            SectionGroup::DenseRightHand => {
                if meta.start.rem_euclid(96) == 0 { 0 } else { 1 }
            }
            SectionGroup::LowBassAnchors => {
                if meta.midi.unwrap_or(127) < 52 { 0 } else if meta.start.rem_euclid(96) == 0 { 1 } else { 2 }
            }
            SectionGroup::CadentialSupport => {
                if meta.duration >= 96 { 0 } else if meta.start.rem_euclid(96) == 0 { 1 } else { 2 }
            }
        }
    }
    fn restore_left_hand_sparse_sections(metas: &[NoteMeta], hidden: &mut BTreeSet<usize>) -> usize {
        // v0.1.32: Leere-Hand-Erkennung ohne globale Aufblähung.
        // Wenn die rechte Hand dicht bleibt, die linke Hand aber nach der
        // Reduktion zu dünn wirkt, werden nur wenige vorhandene Bass-/Begleitanker
        // zurückgeholt. Es werden keine neuen Noten erfunden und keine Voices
        // umgeschrieben; die stabile Stimmenachse aus v0.1.28 bleibt erhalten.
        let visible_right = metas
            .iter()
            .filter(|m| m.staff == PianoStaff::Right && !m.is_rest && !hidden.contains(&m.raw_idx))
            .count();
        let visible_left = metas
            .iter()
            .filter(|m| m.staff == PianoStaff::Left && !m.is_rest && m.midi.is_some() && !hidden.contains(&m.raw_idx))
            .count();
        if visible_right < 10 || visible_left >= 6 {
            return 0;
        }
        let target_left: usize = if visible_right >= 18 { 7 } else { 6 };
        let needed = target_left.saturating_sub(visible_left);
        if needed == 0 {
            return 0;
        }
        let mut candidates = metas
            .iter()
            .filter(|m| {
                m.staff == PianoStaff::Left
                    && !m.is_rest
                    && m.midi.is_some()
                    && hidden.contains(&m.raw_idx)
            })
            .collect::<Vec<_>>();
        candidates.sort_by_key(|m| {
            (
                // zuerst starke Zählzeiten / Halbtakt-Anker
                m.metric.metric_rank(m.start),
                // längere Werte stabilisieren die linke Hand besser als Splitter
                std::cmp::Reverse(m.duration),
                // Bass vor Innenfüllung
                m.midi.unwrap_or(127),
                if m.is_chord { 1 } else { 0 },
                m.start,
            )
        });
        let mut restored = 0usize;
        for meta in candidates.into_iter().take(needed) {
            if hidden.remove(&meta.raw_idx) {
                restored += 1;
            }
        }
        restored
    }
    fn is_left_hand_sparse_after_support(metas: &[NoteMeta], hidden: &BTreeSet<usize>) -> bool {
        let left_source = metas
            .iter()
            .any(|m| m.staff == PianoStaff::Left && !m.is_rest && m.midi.is_some());
        if !left_source {
            return true;
        }
        let visible_left = metas
            .iter()
            .filter(|m| m.staff == PianoStaff::Left && !m.is_rest && m.midi.is_some() && !hidden.contains(&m.raw_idx))
            .count();
        visible_left < 3
    }
    fn restore_left_hand_bass_continuity(metas: &[NoteMeta], hidden: &mut BTreeSet<usize>) {
        // v0.1.30: Die linke Hand darf nicht nur formales Staff-Beigemüse sein.
        // Wenn die Ausdünnung Bassmaterial zu stark versteckt hat, werden pro
        // Halbtakt und bei sehr dünner linker Hand gezielt Bassanker und wenige
        // Begleitnoten zurückgeholt. Das ist kein globales "alles wieder zeigen",
        // sondern ein Schutz gegen leere Bassstrecken.
        let left_notes: Vec<&NoteMeta> = metas
            .iter()
            .filter(|m| m.staff == PianoStaff::Left && !m.is_rest && m.midi.is_some())
            .collect();
        if left_notes.is_empty() {
            return;
        }
        let mut anchors = BTreeSet::new();
        let metric = metas.first().map_or_else(RhythmContext::default, |m| m.metric);
        for segment in metric.metric_segments() {
            let half_start = segment.start;
            let half_end = segment.end;
            if let Some(anchor) = left_notes
                .iter()
                .copied()
                .filter(|m| m.start >= half_start && m.start < half_end)
                .min_by_key(|m| {
                    (
                        // starke Zählzeiten zuerst
                        if m.start.rem_euclid(96) == 0 { 0 } else { 1 },
                        // Bassanker: tiefste Note
                        m.midi.unwrap_or(127),
                        // echte Notenanker vor <chord/>-Tönen
                        if m.is_chord { 1 } else { 0 },
                        m.start,
                    )
                })
            {
                anchors.insert(anchor.raw_idx);
            }
        }
        for beat in 0..4_i64 {
            let beat_start = beat * 96;
            if let Some(anchor) = left_notes
                .iter()
                .copied()
                .filter(|m| m.start == beat_start)
                .min_by_key(|m| (m.midi.unwrap_or(127), if m.is_chord { 1 } else { 0 }))
            {
                anchors.insert(anchor.raw_idx);
            }
        }
        for raw_idx in anchors {
            hidden.remove(&raw_idx);
        }
        let visible_left = left_notes
            .iter()
            .filter(|m| !hidden.contains(&m.raw_idx))
            .count();
        if visible_left >= 5 {
            return;
        }
        let mut candidates = left_notes
            .iter()
            .copied()
            .filter(|m| hidden.contains(&m.raw_idx))
            .collect::<Vec<_>>();
        candidates.sort_by_key(|m| {
            (
                // starke Zählzeiten und längere Noten sind eher musikalisch gemeint
                if m.start.rem_euclid(96) == 0 { 0 } else { 1 },
                std::cmp::Reverse(m.duration),
                m.start,
                m.midi.unwrap_or(127),
                if m.is_chord { 1 } else { 0 },
            )
        });
        let needed = 5usize.saturating_sub(visible_left);
        for meta in candidates.into_iter().take(needed) {
            hidden.remove(&meta.raw_idx);
        }
    }
    fn count_visible_bass_anchors(metas: &[NoteMeta], hidden: &BTreeSet<usize>) -> usize {
        let mut count = 0usize;
        let metric = metas.first().map_or_else(RhythmContext::default, |m| m.metric);
        for segment in metric.metric_segments() {
            let half_start = segment.start;
            let half_end = segment.end;
            let has_visible_anchor = metas.iter().any(|m| {
                m.staff == PianoStaff::Left
                    && !m.is_rest
                    && m.midi.is_some()
                    && m.start >= half_start
                    && m.start < half_end
                    && !hidden.contains(&m.raw_idx)
            });
            if has_visible_anchor {
                count += 1;
            }
        }
        count
    }
    fn count_visible_left_accompaniment_notes(metas: &[NoteMeta], hidden: &BTreeSet<usize>) -> usize {
        metas.iter()
            .filter(|m| {
                m.staff == PianoStaff::Left
                    && !m.is_rest
                    && m.midi.is_some()
                    && !hidden.contains(&m.raw_idx)
            })
            .count()
    }
    fn hide_dense_chord_tones(metas: &[NoteMeta], compact_chord_members: &BTreeSet<usize>, hidden: &mut BTreeSet<usize>, profile: ArrangementProfile) {
        let mut by_slot: BTreeMap<(PianoStaff, i64), Vec<&NoteMeta>> = BTreeMap::new();
        for meta in metas.iter().filter(|m| !m.is_rest && m.midi.is_some() && !compact_chord_members.contains(&m.raw_idx)) {
            by_slot.entry((meta.staff, meta.start)).or_default().push(meta);
        }
        for ((staff, _start), group) in by_slot {
            let max_chord_tones = match (staff, profile.preserve_reference) {
                (PianoStaff::Right, true) => 3,
                (PianoStaff::Left, true) => 2,
                (PianoStaff::Right, false) => 1,
                (PianoStaff::Left, false) => 1,
            };
            if group.len() <= max_chord_tones {
                continue;
            }
            // MusicXML-Chords benötigen ihren nicht-<chord/>-Anker. Darum wird der
            // Anker nie zugunsten eines späteren Chord-Tons versteckt.
            let mut keep = BTreeSet::new();
            if let Some(anchor) = group.iter().copied().find(|m| !m.is_chord) {
                keep.insert(anchor.raw_idx);
            }
            let mut chord_tones: Vec<&NoteMeta> = group.iter().copied().filter(|m| m.is_chord).collect();
            match staff {
                PianoStaff::Right => chord_tones.sort_by_key(|m| std::cmp::Reverse(m.midi.unwrap_or(0))),
                PianoStaff::Left => chord_tones.sort_by_key(|m| m.midi.unwrap_or(127)),
            }
            let remaining = max_chord_tones.saturating_sub(keep.len());
            for meta in chord_tones.into_iter().take(remaining) {
                keep.insert(meta.raw_idx);
            }
            for meta in group {
                if !keep.contains(&meta.raw_idx) {
                    hidden.insert(meta.raw_idx);
                }
            }
        }
    }
    fn hide_parallel_import_notes(metas: &[NoteMeta], compact_chord_members: &BTreeSet<usize>, hidden: &mut BTreeSet<usize>, profile: ArrangementProfile) {
        let mut by_slot: BTreeMap<(PianoStaff, i64), Vec<&NoteMeta>> = BTreeMap::new();
        for meta in metas
            .iter()
            .filter(|m| !m.is_rest && m.midi.is_some() && !compact_chord_members.contains(&m.raw_idx) && !hidden.contains(&m.raw_idx))
        {
            by_slot.entry((meta.staff, meta.start)).or_default().push(meta);
        }
        for ((staff, _start), mut group) in by_slot {
            if group.len() <= 1 {
                continue;
            }
            let keep_count = match (staff, profile.preserve_reference) {
                (PianoStaff::Right, true) => 2,
                (PianoStaff::Left, true) => 2,
                (PianoStaff::Right, false) => 1,
                (PianoStaff::Left, false) => 1,
            };
            // Reserve slots for onset carriers first. Chord members may fill
            // the remaining slots at this onset.
            group.sort_by_key(|note| {
                let pitch = note.midi.unwrap_or_default();
                let pitch_priority = match staff {
                    PianoStaff::Right => -pitch,
                    PianoStaff::Left => pitch,
                };
                (note.is_chord, pitch_priority)
            });
            let keep = group
                .iter()
                .take(keep_count)
                .map(|m| m.raw_idx)
                .collect::<BTreeSet<_>>();
            for meta in group {
                if !keep.contains(&meta.raw_idx) {
                    hidden.insert(meta.raw_idx);
                }
            }
        }
    }
    fn hide_secondary_voice_notes(metas: &[NoteMeta], hidden: &mut BTreeSet<usize>, profile: ArrangementProfile) {
        let mut total_by_staff: BTreeMap<PianoStaff, usize> = BTreeMap::new();
        let mut score_by_staff_voice: BTreeMap<(PianoStaff, String), i32> = BTreeMap::new();
        for meta in metas
            .iter()
            .filter(|m| !m.is_rest && m.midi.is_some() && !hidden.contains(&m.raw_idx))
        {
            *total_by_staff.entry(meta.staff).or_insert(0) += 1;
            let key = (meta.staff, meta.voice.trim().to_string());
            let mut score = 4;
            if meta.voice.trim() == meta.staff.default_voice() {
                score += 12;
            }
            if meta.duration > 96 {
                score += 3;
            }
            if !meta.is_chord {
                score += 2;
            }
            if meta.metric.metric_rank(meta.start) == 0 {
                score += 2;
            }
            *score_by_staff_voice.entry(key).or_insert(0) += score;
        }
        let mut kept_voices: BTreeMap<PianoStaff, BTreeSet<String>> = BTreeMap::new();
        for staff in [PianoStaff::Right, PianoStaff::Left] {
            let staff_total = total_by_staff.get(&staff).copied().unwrap_or(0);
            let dense_limit = match (staff, profile.preserve_reference) {
                (PianoStaff::Right, true) => 18,
                (PianoStaff::Left, true) => 14,
                (PianoStaff::Right, false) => 12,
                (PianoStaff::Left, false) => 8,
            };
            if staff_total <= dense_limit {
                continue;
            }
            let max_voice_lanes = if profile.preserve_reference { 2 } else { 1 };
            let mut ranked = score_by_staff_voice
                .iter()
                .filter(|((candidate_staff, _voice), _score)| *candidate_staff == staff)
                .map(|((_, voice), score)| (voice.clone(), *score))
                .collect::<Vec<_>>();
            ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            let mut keep = BTreeSet::new();
            keep.insert(staff.default_voice().to_string());
            for (voice, _score) in ranked {
                if keep.len() >= max_voice_lanes {
                    break;
                }
                keep.insert(voice);
            }
            kept_voices.insert(staff, keep);
        }
        let mut to_hide = Vec::new();
        for meta in metas.iter() {
            if meta.is_rest || hidden.contains(&meta.raw_idx) {
                continue;
            }
            let Some(keep) = kept_voices.get(&meta.staff) else {
                continue;
            };
            if keep.contains(meta.voice.trim()) {
                continue;
            }
            // Lange Toene koennen musikalische Gegenstimmen sein; kurze Splitter aus
            // dichten Import-Voices sind dagegen meistens Notensatz-Artefakte.
            if meta.duration <= 192 {
                to_hide.push(meta.raw_idx);
            }
        }
        for raw_idx in to_hide {
            hidden.insert(raw_idx);
        }
    }
    fn hide_excess_measure_density(
        metas: &[NoteMeta],
        outside_density_budget: &BTreeSet<usize>,
        hidden: &mut BTreeSet<usize>,
        staff: PianoStaff,
        max_visible: usize,
    ) {
        let mut visible: Vec<&NoteMeta> = metas
            .iter()
            // Bound independent sustains and compact dyad members have separate admission.
            .filter(|m| m.staff == staff && !m.is_rest
                && !outside_density_budget.contains(&m.raw_idx) && !hidden.contains(&m.raw_idx))
            .collect();
        if visible.len() <= max_visible {
            return;
        }
        match staff {
            PianoStaff::Right => visible.sort_by_key(|m| {
                (
                    keep_priority_for_voice(m, staff),
                    m.midi.unwrap_or(0),
                    std::cmp::Reverse(m.start),
                )
            }),
            PianoStaff::Left => visible.sort_by_key(|m| {
                (
                    keep_priority_for_voice(m, staff),
                    std::cmp::Reverse(m.midi.unwrap_or(127)),
                    std::cmp::Reverse(m.start),
                )
            }),
        }
        let remove_count = visible.len().saturating_sub(max_visible);
        // A density limit can thin chord members, but hiding an onset carrier
        // would replace the pitched note with a rest in the arrangement.
        for meta in visible.into_iter().take(remove_count).filter(|meta| meta.is_chord) {
            hidden.insert(meta.raw_idx);
        }
    }
    fn enforce_chord_anchor_visibility(metas: &[NoteMeta], hidden: &mut BTreeSet<usize>) {
        let mut current_anchor: Option<usize> = None;
        for meta in metas {
            if meta.is_rest {
                continue;
            }
            if !meta.is_chord {
                current_anchor = Some(meta.raw_idx);
                continue;
            }
            if current_anchor.is_none_or(|idx| hidden.contains(&idx)) {
                hidden.insert(meta.raw_idx);
            }
        }
    }
    fn keep_priority_for_voice(meta: &NoteMeta, staff: PianoStaff) -> i32 {
        // Niedriger Wert heißt: eher entbehrlich.
        let mut score = 0;
        if meta.voice.trim() == staff.default_voice() {
            score += 4;
        }
        if meta.duration > 96 {
            score += 2;
        }
        if !meta.is_chord {
            score += 1;
        }
        if meta.metric.metric_rank(meta.start) == 0 {
            score += 2;
        }
        score
    }
    #[derive(Debug, Clone, Copy, Default)]
    struct NoteChange {
        staff_added: bool,
        voice_added: bool,
        stem_added: bool,
    }
    fn arrange_note(note_text: &str) -> (String, NoteChange) {
        if note_text.contains("<rest") {
            return (note_text.to_string(), NoteChange::default());
        }
        let staff = extract_first_text(note_text, "staff")
            .and_then(|s| match s.trim() {
                "1" => Some(PianoStaff::Right),
                "2" => Some(PianoStaff::Left),
                _ => None,
            })
            .or_else(|| staff_from_pitch(note_text))
            .unwrap_or(PianoStaff::Right);
        let mut out = note_text.to_string();
        let mut changed = NoteChange::default();
        if !contains_simple_tag(&out, "staff") {
            out = insert_before_note_end(&out, &format!("    <staff>{}</staff>\n", staff.number()));
            changed.staff_added = true;
        }
        if !contains_simple_tag(&out, "voice") {
            out = insert_after_duration_or_before_end(
                &out,
                &format!("    <voice>{}</voice>\n", staff.default_voice()),
            );
            changed.voice_added = true;
        }
        if !contains_simple_tag(&out, "stem") && contains_simple_tag(&out, "type") {
            out = insert_after_type_or_before_end(&out, &format!("    <stem>{}</stem>\n", staff.stem()));
            changed.stem_added = true;
        }
        out = sync_note_type_and_dots(&out, 96);
        (out, changed)
    }
    fn move_note_to_left_system_for_human_potential(note_text: &str, separate_voice: bool) -> String {
        if note_text.contains("<rest") {
            return note_text.to_string();
        }
        // v0.1.109: Nur das System wechseln, die ursprüngliche Voice aber erhalten.
        // Dadurch bleibt die MusicXML-Zeitachse exakt dieselbe; Voice 2 wird nicht
        // zusätzlich gefüllt und kann nicht überlaufen.
        let mut out = ensure_child_text_value_local(note_text, "staff", PianoStaff::Left.number());
        let stem = if separate_voice { "up" } else { PianoStaff::Left.stem() };
        if contains_simple_tag(&out, "stem") {
            out = ensure_child_text_value_local(&out, "stem", stem);
        } else if contains_simple_tag(&out, "type") {
            out = insert_after_type_or_before_end(&out, &format!("    <stem>{stem}</stem>\n"));
        }
        out
    }
    fn staff_from_pitch(note_text: &str) -> Option<PianoStaff> {
        let midi = midi_from_note_text(note_text)?;
        if midi < 60 {
            Some(PianoStaff::Left)
        } else {
            Some(PianoStaff::Right)
        }
    }
    fn midi_from_note_text(note_text: &str) -> Option<i32> {
        let step = extract_first_text(note_text, "step")?;
        let octave = extract_first_text(note_text, "octave")?.trim().parse::<i32>().ok()?;
        let alter = extract_first_text(note_text, "alter")
            .and_then(|v| v.trim().parse::<i32>().ok())
            .unwrap_or(0);
        midi_for(&step, alter, octave)
    }
    fn midi_for(step: &str, alter: i32, octave: i32) -> Option<i32> {
        let base = match step.trim() {
            "C" => 0,
            "D" => 2,
            "E" => 4,
            "F" => 5,
            "G" => 7,
            "A" => 9,
            "B" => 11,
            _ => return None,
        };
        Some((octave + 1) * 12 + base + alter)
    }
    fn collect_raw_notes(text: &str) -> Vec<RawNote> {
        let mut notes = Vec::new();
        let mut search_from = 0_usize;
        while let Some(rel_start) = text[search_from..].find("<note") {
            let start = search_from + rel_start;
            let Some(open_end_rel) = text[start..].find('>') else {
                break;
            };
            let start_tag = &text[start..start + open_end_rel + 1];
            if start_tag.ends_with("/>") {
                let end = start + open_end_rel + 1;
                notes.push(RawNote { start, end, text: text[start..end].to_string() });
                search_from = end;
                continue;
            }
            let content_start = start + open_end_rel + 1;
            let Some(close_rel) = text[content_start..].find("</note>") else {
                break;
            };
            let end = content_start + close_rel + "</note>".len();
            notes.push(RawNote { start, end, text: text[start..end].to_string() });
            search_from = end;
        }
        notes
    }
    fn mark_note_hidden(note_text: &str) -> String {
        if note_text.starts_with("<note ") && note_text.contains("print-object=\"no\"") {
            return note_text.to_string();
        }
        if let Some(open_end) = note_text.find('>') {
            let start_tag = &note_text[..open_end];
            if start_tag.contains("print-object=") {
                return note_text.to_string();
            }
            let mut out = String::with_capacity(note_text.len() + 38);
            out.push_str(start_tag);
            out.push_str(" print-object=\"no\" print-spacing=\"no\"");
            out.push_str(&note_text[open_end..]);
            out
        } else {
            note_text.to_string()
        }
    }
    fn restify_note_for_rhythm_ledger(note_text: &str) -> String {
        crate::structural_write_authority::restify_rhythm_ledger_note_authorized(note_text)
    }
    #[derive(Debug, Clone, Copy)]
    struct VisibleLedgerNormalizedOrigin {
        pre_raw_idx: usize,
        fragment_ordinal: usize,
    }

    #[derive(Debug, Clone, Copy)]
    struct VisibleLedgerFragmentLineageRow {
        pre_raw_idx: usize,
        post_raw_idx: usize,
        fragment_ordinal: usize,
    }

    #[derive(Debug, Clone, Default)]
    struct VisibleLedgerStats {
        births: BirthDrafts,
        capture_births: bool,
        rests_inserted: usize,
        values_split: usize,
        chord_cohorts_source_bound_split: usize,
        notes_normalized: usize,
        measures_completed: usize,
        post_raw_note_count: usize,
        fragment_lineage_rows: Vec<VisibleLedgerFragmentLineageRow>,
    }
    #[derive(Debug, Clone)]
    struct VisibleLedgerEvent {
        raw_idx: usize,
        start: i64,
        duration: i64,
        staff: PianoStaff,
        voice: String,
        visible: bool,
        is_chord: bool,
    }
    fn cross_staff_voice_names_for_ledger(events: &[VisibleLedgerEvent]) -> BTreeSet<String> {
        let mut staffs_by_voice: BTreeMap<String, BTreeSet<PianoStaff>> = BTreeMap::new();
        for event in events {
            staffs_by_voice
                .entry(event.voice.clone())
                .or_default()
                .insert(event.staff);
        }
        staffs_by_voice
            .into_iter()
            .filter_map(|(voice, staffs)| if staffs.len() > 1 { Some(voice) } else { None })
            .collect()
    }
    fn apply_visible_rhythm_ledger(measure_text: &str, rhythm_context: RhythmContext, mut course_measure: Option<&mut CourseMeasure>, capture_births: bool, preserve_chord_onsets: bool) -> (String, VisibleLedgerStats) {
        let expected = rhythm_context.expected_duration();
        let mut stats = VisibleLedgerStats { capture_births, ..VisibleLedgerStats::default() };
        let (normalized, normalized_origins) =
            normalize_visible_note_values(measure_text, rhythm_context, &mut stats, course_measure.as_deref_mut(), preserve_chord_onsets);
        let raw_notes = collect_raw_notes(&normalized);
        if raw_notes.len() != normalized_origins.len() {
            stats.post_raw_note_count = raw_notes.len();
            return (normalized, stats);
        }
        if raw_notes.is_empty() {
            stats.post_raw_note_count = 0;
            return (normalized, stats);
        }
        if let Some(courses) = course_measure {
            courses.complete(&normalized).expect("Full course coverage after actual normalization");
            stats.fragment_lineage_rows = normalized_origins.iter().enumerate()
                .map(|(post_raw_idx, origin)| VisibleLedgerFragmentLineageRow {
                    pre_raw_idx: origin.pre_raw_idx, post_raw_idx, fragment_ordinal: origin.fragment_ordinal,
                }).collect();
            stats.post_raw_note_count = raw_notes.len();
            return (normalized, stats);
        }
        let metas = collect_note_metas(&normalized, &raw_notes);
        let mut events = Vec::new();
        for meta in metas {
            let Some(raw) = raw_notes.get(meta.raw_idx) else { continue; };
            events.push(VisibleLedgerEvent {
                raw_idx: meta.raw_idx,
                start: meta.start,
                duration: meta.duration,
                staff: meta.staff,
                voice: meta.voice.trim().to_string(),
                visible: is_note_block_visible(&raw.text),
                is_chord: meta.is_chord,
            });
        }
        // v0.1.111: Cross-staff-Stimmen als gemeinsame Voice-Timeline behandeln.
        // HumanPotential verschiebt vorhandene Noten nur per <staff> in das untere
        // System. Die Stimme bleibt gleich; der VisibleRhythmLedger darf daraus
        // keine zweite Staff-Timeline mit zusätzlichen Pausen bauen.
        let visible_events = events
            .into_iter()
            .filter(|e| e.visible && !e.is_chord && e.duration > 0)
            .collect::<Vec<_>>();
        let cross_staff_voices = cross_staff_voice_names_for_ledger(&visible_events);
        let mut by_voice: BTreeMap<(Option<PianoStaff>, String), Vec<VisibleLedgerEvent>> = BTreeMap::new();
        for event in visible_events {
            let key = if cross_staff_voices.contains(&event.voice) {
                (None, event.voice.clone())
            } else {
                (Some(event.staff), event.voice.clone())
            };
            by_voice.entry(key).or_default().push(event);
        }
        let mut before: BTreeMap<usize, String> = BTreeMap::new();
        let mut after: BTreeMap<usize, String> = BTreeMap::new();
        let mut completed_any = false;
        for ((staff_key, voice), mut voice_events) in by_voice {
            voice_events.sort_by_key(|e| (e.start, e.raw_idx));
            let mut cursor = 0_i64;
            let mut last_idx: Option<usize> = None;
            let mut last_staff = staff_key.or_else(|| voice_events.first().map(|e| e.staff)).unwrap_or(PianoStaff::Right);
            for event in &voice_events {
                if event.start > cursor {
                    let rest_staff = staff_key.unwrap_or(last_staff);
                    let rest = make_visible_rest_sequence_at(
                        cursor,
                        event.start - cursor,
                        rest_staff,
                        &voice,
                        rhythm_context,
                    );
                    if !rest.is_empty() {
                        before.entry(event.raw_idx).or_default().push_str(&rest);
                        stats.rests_inserted += count_note_blocks(&rest);
                        completed_any = true;
                    }
                }
                cursor = cursor.max(event.start + event.duration);
                last_idx = Some(event.raw_idx);
                last_staff = event.staff;
            }
            if cursor < expected
                && let Some(idx) = last_idx {
                    let rest_staff = staff_key.unwrap_or(last_staff);
                    let rest = make_visible_rest_sequence_at(
                        cursor,
                        expected - cursor,
                        rest_staff,
                        &voice,
                        rhythm_context,
                    );
                    if !rest.is_empty() {
                        after.entry(idx).or_default().push_str(&rest);
                        stats.rests_inserted += count_note_blocks(&rest);
                        completed_any = true;
                    }
                }
        }
        if before.is_empty() && after.is_empty() {
            stats.fragment_lineage_rows = normalized_origins
                .iter()
                .enumerate()
                .map(|(post_raw_idx, origin)| VisibleLedgerFragmentLineageRow {
                    pre_raw_idx: origin.pre_raw_idx,
                    post_raw_idx,
                    fragment_ordinal: origin.fragment_ordinal,
                })
                .collect();
            stats.post_raw_note_count = raw_notes.len();
            return (normalized, stats);
        }
        let raw_notes = collect_raw_notes(&normalized);
        let mut out = String::with_capacity(normalized.len() + 128 * (before.len() + after.len()));
        let mut last = 0_usize;
        let mut post_raw_idx = 0usize;
        let mut rest_insertion_survivors = Vec::<(usize, usize)>::with_capacity(raw_notes.len());
        let mut output_births = BirthDrafts::default();
        for (idx, note) in raw_notes.iter().enumerate() {
            out.push_str(&normalized[last..note.start]);
            if let Some(ins) = before.get(&idx) {
                if capture_births { output_births.capture_visible_sequence(&VisibleRhythmBlockMint { _sealed: () },
                    None, PhysicalBirthKind::GapRest, out.len(), ins); }
                out.push_str(ins);
                post_raw_idx = post_raw_idx.saturating_add(count_note_blocks(ins));
            }
            let origin = normalized_origins[idx];
            stats.fragment_lineage_rows.push(VisibleLedgerFragmentLineageRow {
                pre_raw_idx: origin.pre_raw_idx,
                post_raw_idx,
                fragment_ordinal: origin.fragment_ordinal,
            });
            rest_insertion_survivors.push((idx, post_raw_idx));
            output_births.carry_emission(&stats.births, note.start..note.end, out.len());
            out.push_str(&normalized[note.start..note.end]);
            post_raw_idx = post_raw_idx.saturating_add(1);
            if let Some(ins) = after.get(&idx) {
                if capture_births { output_births.capture_visible_sequence(&VisibleRhythmBlockMint { _sealed: () },
                    None, PhysicalBirthKind::GapRest, out.len(), ins); }
                out.push_str(ins);
                post_raw_idx = post_raw_idx.saturating_add(count_note_blocks(ins));
            }
            last = note.end;
        }
        out.push_str(&normalized[last..]);

        // r690: VisibleRhythm rest insertion is representation-only. A rest that is
        // textually inserted into MusicXML can advance the shared MusicXML cursor even
        // when the intended gap belongs only to one voice lane. Never accept such a
        // completion if it moves any already existing pitched fragment in musical time
        // or changes its pitch/staff/voice/chord identity. Roll back only the inserted
        // rests for this measure; the preceding note-value/type normalization remains.
        // A trailing forward can consume the gap without moving any pitch.
        // Validate only the proposed completion, using the original bar length.
        if !crate::musicxml::measure_fits_input_extent(
            &out,
            rhythm_context.divisions,
            rhythm_context.beats,
            rhythm_context.beat_type,
            expected,
        ) || !visible_rhythm_rest_insertion_preserves_pitched_timeline(
            &normalized,
            &out,
            &rest_insertion_survivors,
        ) {
            stats.rests_inserted = 0;
            stats.measures_completed = 0;
            stats.fragment_lineage_rows = normalized_origins
                .iter()
                .enumerate()
                .map(|(post_raw_idx, origin)| VisibleLedgerFragmentLineageRow {
                    pre_raw_idx: origin.pre_raw_idx,
                    post_raw_idx,
                    fragment_ordinal: origin.fragment_ordinal,
                })
                .collect();
            stats.post_raw_note_count = raw_notes.len();
            return (normalized, stats);
        }

        if completed_any {
            stats.measures_completed = 1;
        }
        stats.births = output_births;
        stats.post_raw_note_count = post_raw_idx;
        (out, stats)
    }

    fn visible_rhythm_rest_insertion_preserves_pitched_timeline(
        before_rest_insertion: &str,
        after_rest_insertion: &str,
        survivors: &[(usize, usize)],
    ) -> bool {
        let before_raw = collect_raw_notes(before_rest_insertion);
        let after_raw = collect_raw_notes(after_rest_insertion);
        if before_raw.len() != survivors.len() {
            return false;
        }
        let before_metas = collect_note_metas(before_rest_insertion, &before_raw);
        let after_metas = collect_note_metas(after_rest_insertion, &after_raw);
        if before_metas.len() != before_raw.len() || after_metas.len() != after_raw.len() {
            return false;
        }
        survivors.iter().all(|(before_raw_idx, after_raw_idx)| {
            let Some(before) = before_metas.get(*before_raw_idx) else {
                return false;
            };
            if before.midi.is_none() {
                return true;
            }
            let Some(after) = after_metas.get(*after_raw_idx) else {
                return false;
            };
            before.start == after.start
                && before.duration == after.duration
                && before.staff == after.staff
                && before.voice.trim() == after.voice.trim()
                && before.is_chord == after.is_chord
                && before.midi == after.midi
        })
    }
    fn normalize_visible_note_values(
        measure_text: &str, rhythm_context: RhythmContext, stats: &mut VisibleLedgerStats,
        mut course_measure: Option<&mut CourseMeasure>, preserve_chord_onsets: bool,
    ) -> (String, Vec<VisibleLedgerNormalizedOrigin>) {
        let beat_duration = rhythm_context.beat_duration();
        let raw_notes = collect_raw_notes(measure_text);
        if raw_notes.is_empty() {
            return (measure_text.to_string(), Vec::new());
        }
        let metas = collect_note_metas(measure_text, &raw_notes);
        let mut meta_by_raw: BTreeMap<usize, NoteMeta> = BTreeMap::new();
        for meta in metas {
            meta_by_raw.insert(meta.raw_idx, meta);
        }
        let mut out = String::with_capacity(measure_text.len() + 256);
        let mut origins = Vec::<VisibleLedgerNormalizedOrigin>::new();
        let mut last = 0_usize;
        let mut cohort_end = 0;
        for (idx, note) in raw_notes.iter().enumerate() {
            if idx < cohort_end { continue; }
            out.push_str(&measure_text[last..note.start]);
            let visible = is_note_block_visible(&note.text);
            let is_chord = note.text.contains("<chord");
            let is_rest = note.text.contains("<rest");
            let duration = extract_first_i64(&note.text, "duration").unwrap_or(0).max(0);
            let start = meta_by_raw.get(&idx).map_or(0, |m| m.start);
            if visible && !is_chord && duration > 0 {
                let staff = extract_first_text(&note.text, "staff")
                    .and_then(|s| match s.trim() {
                        "1" => Some(PianoStaff::Right),
                        "2" => Some(PianoStaff::Left),
                        _ => None,
                    })
                    .or_else(|| staff_from_pitch(&note.text))
                    .unwrap_or(PianoStaff::Right);
                let voice = extract_first_text(&note.text, "voice")
                    .unwrap_or_else(|| staff.default_voice().to_string());
                let parts = if is_rest {
                    crate::model::metric_rest_notation::plan_partial_visible_rest_durations(
                        start,
                        duration,
                        rhythm_context.expected_duration(),
                        beat_duration,
                    )
                } else if course_measure.as_deref().is_some_and(|courses|courses.written_values) {
                    // The decoded seed already spelled and verified the complete
                    // source interval. Receive it without another note writer.
                    Vec::new()
                } else if let Some(parts) = source_bound_metric_note_parts(
                    measure_text, rhythm_context, &raw_notes, &meta_by_raw, idx, course_measure.as_deref(),
                ) {
                    parts
                } else if whole_bar_single_note_is_eligible(
                    measure_text, rhythm_context, &raw_notes, &meta_by_raw, idx,
                ) || aligned_half_bar_note_is_eligible(
                    measure_text, rhythm_context, &raw_notes, &meta_by_raw, idx,
                ) || retains_written_aligned_half(
                    measure_text, rhythm_context, &raw_notes, &meta_by_raw, idx,
                ) {
                    vec![duration]
                } else {
                    let pulse = crate::midi::source_time::notation_pulse_duration(
                        rhythm_context.divisions, rhythm_context.beats, rhythm_context.beat_type,
                    );
                    split_duration_for_metric_notation(start, duration, pulse, rhythm_context.divisions)
                };
                if parts.is_empty() {
                    if let Some(courses) = course_measure.as_deref_mut() {
                        courses.push_normalized(idx, &note.text).expect("Unsplit metric occurrence custody");
                    }
                    if stats.capture_births { stats.births.capture_continuation(note.start..note.end, out.len(), &note.text); }
                    out.push_str(&note.text);
                    origins.push(VisibleLedgerNormalizedOrigin {
                        pre_raw_idx: idx,
                        fragment_ordinal: 0,
                    });
                    last = note.end;
                    continue;
                }
                let must_split = parts.len() > 1 || !is_exact_notation_duration(duration, rhythm_context.divisions);
                // Sequential head fragments would re-anchor any unsplit chord member.
                let needs_cohort = parts.len() > 1
                    && meta_by_raw.get(&(idx + 1)).is_some_and(|next| next.is_chord);
                if must_split && (!preserve_chord_onsets || !needs_cohort || course_measure.is_some()) {
                    if let Some(courses) = course_measure.as_deref_mut() {
                        let mut end = idx + 1;
                        while end < raw_notes.len() && meta_by_raw.get(&end).is_some_and(|m| m.is_chord) {
                            end += 1;
                        }
                        if end > idx + 1 && parts.len() > 1 {
                            // This is one physical host transaction, not a scorewide
                            // winner. Origin support is checked before realization.
                            courses.cohort_support(idx, end, &parts)
                                .expect("Complete source-bound chord cohort before split");
                            for member in idx + 1..end {
                                assert!(measure_text[raw_notes[member - 1].end..raw_notes[member].start].trim().is_empty(),
                                    "Chord cohort crosses a cursor operation or independent XML object");
                            }
                            let replacements = raw_notes[idx..end].iter().enumerate().map(|(member, raw)| {
                                if member == 0 && is_rest {
                                    make_visible_rest_sequence_from_parts(&parts, staff, voice.trim())
                                } else {
                                    split_visible_pitched_note_with_parts(&raw.text, &parts, rhythm_context.divisions)
                                }
                            }).collect::<Vec<_>>();
                            let blocks = replacements.iter().map(|text| collect_raw_notes(text)).collect::<Vec<_>>();
                            assert!(blocks.iter().all(|notes| notes.len() == parts.len()), "Incomplete physical cohort split");
                            courses.cohort_normalized(idx, &replacements).expect("Actual cohort split origins");
                            for fragment_ordinal in 0..parts.len() {
                                for (member, notes) in blocks.iter().enumerate() {
                                    out.push_str(&notes[fragment_ordinal].text);
                                    out.push('\n');
                                    origins.push(VisibleLedgerNormalizedOrigin {
                                        pre_raw_idx: idx + member, fragment_ordinal,
                                    });
                                }
                            }
                            stats.values_split += end - idx;
                            stats.chord_cohorts_source_bound_split += 1;
                            last = raw_notes[end - 1].end;
                            cohort_end = end;
                            continue;
                        }
                    }
                    let replacement = if is_rest {
                        make_visible_rest_sequence_from_parts(&parts, staff, voice.trim())
                    } else {
                        split_visible_pitched_note_with_parts(&note.text, &parts, rhythm_context.divisions)
                    };
                    if let Some(courses) = course_measure.as_deref_mut() {
                        courses.push_normalized(idx, &replacement).expect("Actual split course ancestry");
                    }
                    if stats.capture_births && course_measure.is_none() && parts.len() > 1 {
                        stats.births.capture_visible_sequence(&VisibleRhythmBlockMint { _sealed: () },
                            Some(note.start..note.end), PhysicalBirthKind::MetricFragment, out.len(), &replacement);
                    }
                    if stats.capture_births && parts.len() <= 1 {
                        stats.births.capture_continuation(note.start..note.end, out.len(), &replacement);
                    }
                    out.push_str(&replacement);
                    for fragment_ordinal in 0..parts.len() {
                        origins.push(VisibleLedgerNormalizedOrigin {
                            pre_raw_idx: idx,
                            fragment_ordinal,
                        });
                    }
                    stats.values_split += 1;
                    last = note.end;
                    continue;
                }
            }
            let replacement = if visible && duration > 0 {
                let synced = sync_note_type_and_dots(&note.text, rhythm_context.divisions);
                if synced != note.text { stats.notes_normalized += 1; }
                synced
            } else { note.text.clone() };
            if let Some(courses) = course_measure.as_deref_mut() {
                courses.push_normalized(idx, &replacement).expect("Unsplit occurrence custody");
            }
            if stats.capture_births { stats.births.capture_continuation(note.start..note.end, out.len(), &replacement); }
            out.push_str(&replacement);
            origins.push(VisibleLedgerNormalizedOrigin {
                pre_raw_idx: idx,
                fragment_ordinal: 0,
            });
            last = note.end;
        }
        out.push_str(&measure_text[last..]);
        (out, origins)
    }
    fn split_visible_pitched_note_with_parts(note_text: &str, parts: &[i64], divisions: i64) -> String {
        if parts.len() <= 1 {
            return sync_note_type_and_dots(note_text, divisions);
        }
        let Ok(note) = roxmltree::Document::parse(note_text) else {
            return note_text.to_string();
        };
        let has_tie = |kind| note.root_element().children()
            .any(|node| node.has_tag_name("tie") && node.attribute("type") == Some(kind));
        let incoming_tie = has_tie("stop");
        let outgoing_tie = has_tie("start");
        let untied = remove_child_blocks(note_text, "tie");
        let mut out = String::new();
        for (idx, part_duration) in parts.iter().copied().enumerate() {
            let mut block = ensure_child_text_value_local(&untied, "duration", &part_duration.to_string());
            block = remove_child_blocks(&block, "beam");
            block = remove_child_blocks(&block, "notations");
            block = sync_note_type_and_dots(&block, divisions);
            block = add_tie_markup(&block, idx + 1 < parts.len() || outgoing_tie, idx > 0 || incoming_tie);
            out.push_str(&block);
            if !out.ends_with('\n') {
                out.push('\n');
            }
        }
        out
    }
    fn add_tie_markup(note_text: &str, start: bool, stop: bool) -> String {
        crate::structural_write_authority::add_tie_markup_authorized(note_text, start, stop).0
    }
    fn make_visible_rest_sequence_at(
        start: i64,
        duration: i64,
        staff: PianoStaff,
        voice: &str,
        rhythm_context: RhythmContext,
    ) -> String {
        let parts = crate::model::metric_rest_notation::plan_partial_visible_rest_durations(
            start,
            duration,
            rhythm_context.expected_duration(),
            rhythm_context.beat_duration(),
        );
        make_visible_rest_sequence_from_parts(&parts, staff, voice)
    }
    fn make_visible_rest_sequence_from_parts(parts: &[i64], staff: PianoStaff, voice: &str) -> String {
        let mut out = String::new();
        for part in parts.iter().copied() {
            out.push_str(&make_visible_rest_block(part, staff, voice));
        }
        out
    }
    fn make_visible_rest_block(duration: i64, staff: PianoStaff, voice: &str) -> String {
        let (typ, dots) = type_and_dots_for_duration_local(duration);
        let mut out = String::new();
        out.push_str("      <note>\n");
        out.push_str("        <rest/>\n");
        out.push_str(&format!("        <duration>{duration}</duration>\n"));
        out.push_str(&format!("        <voice>{}</voice>\n", voice.trim()));
        out.push_str(&format!("        <type>{typ}</type>\n"));
        for _ in 0..dots {
            out.push_str("        <dot/>\n");
        }
        out.push_str(&format!("        <staff>{}</staff>\n", staff.number()));
        out.push_str("      </note>\n");
        out
    }
    fn is_note_block_visible(note_text: &str) -> bool {
        !crate::musicxml::explicitly_hidden_note(note_text)
    }
    fn is_exact_notation_duration(duration: i64, divisions: i64) -> bool {
        matches!(crate::model::metric_rest_notation::scale_notation_duration(duration, divisions, 96),
            Some(384 | 288 | 192 | 144 | 96 | 72 | 48 | 36 | 24 | 18 | 12 | 9 | 6))
    }
    fn split_duration_for_metric_notation(start: i64, duration: i64, beat_duration: i64, divisions: i64) -> Vec<i64> {
        let beat_duration = beat_duration.max(1);
        if duration <= 0 {
            return Vec::new();
        }
        let mut remaining = duration;
        let mut cursor = start;
        let mut parts = Vec::new();
        while remaining > 0 {
            let offset = cursor.rem_euclid(beat_duration);
            let to_next_beat = if offset == 0 { beat_duration } else { beat_duration - offset };
            let take = remaining.min(to_next_beat);
            let Some(canonical) = crate::model::metric_rest_notation::scale_notation_duration(take, divisions, 96) else {
                return Vec::new();
            };
            let local = split_duration_for_visible_notation(canonical);
            if divisions != 96 && local.iter().sum::<i64>() != canonical {
                return Vec::new();
            }
            for part in local {
                let Some(scaled) = crate::model::metric_rest_notation::scale_notation_duration(part, 96, divisions) else {
                    return Vec::new();
                };
                parts.push(scaled);
            }
            remaining -= take;
            cursor += take;
            if parts.len() > 64 {
                break;
            }
        }
        parts
    }
    fn split_duration_for_visible_notation(mut duration: i64) -> Vec<i64> {
        let units = [384, 288, 192, 144, 96, 72, 48, 36, 24, 18, 12, 9, 6];
        let mut parts = Vec::new();
        while duration > 0 {
            let mut chosen = None;
            for unit in units {
                if unit <= duration {
                    chosen = Some(unit);
                    break;
                }
            }
            let part = chosen.unwrap_or(6);
            parts.push(part);
            duration = duration.saturating_sub(part);
            if parts.len() > 32 {
                break;
            }
        }
        parts
    }
    fn type_and_dots_for_duration_local(duration: i64) -> (&'static str, usize) {
        match duration {
            384 => ("whole", 0),
            288 => ("half", 1),
            192 => ("half", 0),
            144 => ("quarter", 1),
            96 => ("quarter", 0),
            72 => ("eighth", 1),
            48 => ("eighth", 0),
            36 => ("16th", 1),
            24 => ("16th", 0),
            18 => ("32nd", 1),
            12 => ("32nd", 0),
            9 => ("64th", 1),
            6 => ("64th", 0),
            _ => ("64th", 0),
        }
    }
    fn sync_note_type_and_dots(note_text: &str, divisions: i64) -> String {
        crate::structural_write_authority::sync_arrangement_note_type_and_dots_authorized(note_text, divisions)
    }
    fn ensure_child_text_value_local(text: &str, tag: &str, value: &str) -> String {
        crate::structural_write_authority::ensure_arrangement_child_text_value_authorized(text, tag, value)
    }
    fn count_note_blocks(text: &str) -> usize {
        text.matches("<note").count()
    }
    fn child_block_range(text: &str, tag: &str) -> Option<(usize, usize)> {
        if tag == "tie" {
            let note = roxmltree::Document::parse(text).ok()?;
            let range = note.root_element().children()
                .find(|node| node.has_tag_name("tie"))?.range();
            return Some((range.start, range.end));
        }
        let open_plain = format!("<{tag}>");
        let open_attr = format!("<{tag} ");
        let open_start = text.find(&open_plain).or_else(|| text.find(&open_attr))?;
        let open_end = text[open_start..].find('>')? + open_start + 1;
        let close = format!("</{tag}>");
        let close_end = text[open_end..].find(&close)? + open_end + close.len();
        Some((open_start, close_end))
    }
    fn remove_child_blocks(text: &str, tag: &str) -> String {
        let mut out = text.to_string();
        while let Some((start, end)) = child_block_range(&out, tag) {
            out.replace_range(start..end, "");
        }
        let empty = format!("<{tag} />");
        out = out.replace(&empty, "");
        let empty = format!("<{tag}/>");
        out.replace(&empty, "")
    }
    fn contains_simple_tag(text: &str, tag: &str) -> bool {
        text.contains(&format!("<{tag}>")) || text.contains(&format!("<{tag} "))
    }
    fn extract_first_i64(text: &str, tag: &str) -> Option<i64> {
        extract_first_text(text, tag).and_then(|value| value.trim().parse::<i64>().ok())
    }
    fn extract_first_text(text: &str, tag: &str) -> Option<String> {
        let open = format!("<{tag}>");
        let close = format!("</{tag}>");
        let start = text.find(&open)? + open.len();
        let end = text[start..].find(&close)? + start;
        Some(text[start..end].trim().to_string())
    }
    fn insert_after_duration_or_before_end(note_text: &str, insertion: &str) -> String {
        if let Some(pos) = note_text.find("</duration>") {
            let at = pos + "</duration>".len();
            return insert_at_line_boundary(note_text, at, insertion);
        }
        insert_before_note_end(note_text, insertion)
    }
    fn insert_after_type_or_before_end(note_text: &str, insertion: &str) -> String {
        if let Some(pos) = note_text.find("</type>") {
            let at = pos + "</type>".len();
            return insert_at_line_boundary(note_text, at, insertion);
        }
        insert_before_note_end(note_text, insertion)
    }
    fn insert_at_line_boundary(note_text: &str, at: usize, insertion: &str) -> String {
        let mut out = String::with_capacity(note_text.len() + insertion.len() + 1);
        out.push_str(&note_text[..at]);
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(insertion);
        out.push_str(&note_text[at..]);
        out
    }
    fn insert_before_note_end(note_text: &str, insertion: &str) -> String {
        if let Some(close_pos) = note_text.rfind("</note>") {
            let mut out = String::with_capacity(note_text.len() + insertion.len() + 1);
            out.push_str(&note_text[..close_pos]);
            if !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(insertion);
            out.push_str(&note_text[close_pos..]);
            out
        } else {
            note_text.to_string()
        }
    }

fn source_bound_metric_note_parts(
    measure_text: &str,
    context: RhythmContext,
    raw: &[RawNote],
    metas: &BTreeMap<usize, NoteMeta>,
    idx: usize,
    courses: Option<&CourseMeasure>,
) -> Option<Vec<i64>> {
    let (Some(courses), Some(host)) = (courses, metas.get(&idx)) else { return None; };
    if context.beat_type != 4 {
        return None;
    }
    let initial_dotted_tie = host.start == 0 && crate::midi_seed::initial_dotted_quarter_tie_value(
        host.duration, context.expected_duration(), context.beat_duration(),
    );
    let aligned_long_value = context.beats == 4 && crate::midi_seed::aligned_long_tie_value(
        host.start, host.duration, context.expected_duration(), context.beat_duration(),
    );
    // A quarter on the second eighth of a half-bar may span its weak beat.
    // Keep the subdivision visible at the stronger boundary between halves.
    let half_bar = context.expected_duration() / 2;
    let syncopated_quarter = context.beats == 4 && host.duration == context.beat_duration()
        && (0..context.expected_duration()).contains(&host.start)
        && host.start % half_bar == context.beat_duration() / 2;
    // A held note starting with a complete half-bar can show that group
    // as a half note and tie only its short remainder across the midpoint.
    let tail = host.duration - half_bar;
    let crosses_midpoint = context.beats == 4 && host.start == 0
        && (1..context.beat_duration()).contains(&tail)
        && is_exact_notation_duration(tail, context.divisions);
    let keeps_existing_partition = initial_dotted_tie || aligned_long_value
        || syncopated_quarter || crosses_midpoint;
    let aligned_half_candidate_parts = (!measure_text.contains("<senza-misura"))
        .then(|| source_bound_aligned_half_parts(context, host))
        .flatten();
    if !keeps_existing_partition && aligned_half_candidate_parts.is_none() {
        return None;
    }

    let mut end = idx + 1;
    while metas.get(&end).is_some_and(|member| member.is_chord) {
        end += 1;
    }
    if !courses.binds_distinct_sources(idx..end) {
        return None;
    }

    let bound_cohort = (idx..end).all(|member| {
        let Some((note, meta)) = raw.get(member).zip(metas.get(&member)) else { return false; };
        meta.midi.is_some() && meta.start == host.start && meta.duration == host.duration
            && meta.staff == host.staff && meta.voice == host.voice
            && is_note_block_visible(&note.text)
    });
    if !bound_cohort {
        return None;
    }
    if let Some(parts) = aligned_half_candidate_parts
        && courses.binds_received_pitched_roots(idx..end)
        && raw[idx..end].iter().all(|note| has_plain_pitched_payload(&note.text))
    {
        return Some(parts);
    }

    let is_plain = |note: &str| {
        ["<tie", "<notations", "<grace", "<time-modification", "<lyric", "<beam"]
            .iter().all(|tag| !note.contains(tag))
    };
    let keeps_long_tie = (idx..end).all(|member| {
        raw.get(member).is_some_and(|note| {
            ((initial_dotted_tie || aligned_long_value) && note.text.contains("<tie type=\"stop\"/>"))
                || (aligned_long_value && note.text.contains("<tie type=\"start\"/>"))
        })
    });
    let keeps_plain_value = context.beats == 4
        && (host.duration == half_bar || syncopated_quarter || crosses_midpoint)
        && raw[idx..end].iter().all(|note| is_plain(&note.text));
    if !(keeps_long_tie || keeps_plain_value) {
        return None;
    }
    if crosses_midpoint {
        Some(vec![half_bar, tail])
    } else {
        Some(vec![host.duration])
    }
}

fn source_bound_aligned_half_parts(context: RhythmContext, host: &NoteMeta) -> Option<Vec<i64>> {
    let beat = context.beat_duration();
    if context.expected_duration() != context.beats.checked_mul(beat)? {
        return None;
    }
    let half = 2 * beat;
    match context.beats {
        3 if host.start == 0 && host.duration == half => Some(vec![half]),
        4 if (1..half).contains(&host.start)
            && host.start.checked_add(host.duration) == Some(2 * half) =>
        {
            // Retain every part before the midpoint of the measure.
            let mut parts = split_duration_for_metric_notation(
                host.start, host.duration, beat, context.divisions,
            );
            if !parts.ends_with(&[beat, beat]) || parts.iter().sum::<i64>() != host.duration {
                return None;
            }
            parts.truncate(parts.len() - 2);
            parts.push(half);
            Some(parts)
        }
        _ => None,
    }
}

fn has_plain_pitched_payload(note: &str) -> bool {
    roxmltree::Document::parse(note).is_ok_and(|doc| {
        let note = doc.root_element();
        note.has_tag_name("note") && note.attributes().len() == 0
            && note.children().filter(|child| child.is_element()).all(|child| matches!(
                child.tag_name().name(), "chord" | "pitch" | "duration" | "voice" | "type"
                    | "dot" | "stem" | "staff"
            ))
    })
}

#[path = "arrangement/held_half.rs"]
mod held_half;

fn retains_written_aligned_half(
    measure_text: &str, context: RhythmContext, raw: &[RawNote],
    metas: &BTreeMap<usize, NoteMeta>, idx: usize,
) -> bool {
    let Some(host) = metas.get(&idx) else { return false; };
    let half = 2 * context.beat_duration();
    let tied = match context.beats {
        3 if host.start == 0 => false,
        4 if host.start == 0 || host.start == half => true,
        _ => return false,
    };
    if context.beat_type != 4 || host.duration != half
        || extract_first_text(&raw[idx].text, "type").as_deref() != Some("half")
    {
        return false;
    }
    let full = context.beats * context.beat_duration();
    if context.expected_duration() != full || measure_text.contains("<senza-misura")
        || metas.values().any(|note| note.start < 0 || note.start + note.duration > full)
        || !metas.values().any(|note| note.start + note.duration == full)
    {
        return false;
    }

    let Some(halves) = visible_pitched_cohort(raw, metas, host) else { return false; };
    if tied && host.start == 0 {
        return held_half::eligible_written_release(measure_text, context, raw, metas, host, &halves);
    }
    if !halves.values().all(|note| written_tie_flags(note, true) == Some((tied, false))) {
        return false;
    }
    if !tied {
        return true;
    }

    // Keep an already-authored continuation only when both sides of the tie
    // are present and all pitches agree across the complete chord.
    let mut predecessors = metas.range(..idx).map(|(_, note)| note).filter(|note| {
        !note.is_chord && note.start < half && note.start + note.duration == half
            && note.staff == host.staff && note.voice == host.voice
    });
    let Some(predecessor) = predecessors.next() else { return false; };
    if predecessors.next().is_some() || !is_exact_notation_duration(predecessor.duration, context.divisions) {
        return false;
    }
    let Some(previous) = visible_pitched_cohort(raw, metas, predecessor) else { return false; };
    previous.len() == halves.len() && previous.into_iter().all(|(pitch, note)| {
        halves.get(&pitch).is_some_and(|half| {
            extract_first_text(note, "pitch") == extract_first_text(half, "pitch")
                && written_tie_flags(note, false).is_some_and(|(_, starts)| starts)
        })
    })
}

fn visible_pitched_cohort<'a>(
    raw: &'a [RawNote], metas: &BTreeMap<usize, NoteMeta>, host: &NoteMeta,
) -> Option<BTreeMap<i32, &'a str>> {
    let mut pitches = BTreeMap::new();
    for (idx, note) in metas.range(host.raw_idx..) {
        if *idx != host.raw_idx && !note.is_chord { break; }
        let text = raw.get(*idx)?.text.as_str();
        if note.start != host.start || note.duration != host.duration || note.staff != host.staff
            || note.voice != host.voice || !is_note_block_visible(text)
            || pitches.insert(note.midi?, text).is_some()
        {
            return None;
        }
    }
    Some(pitches)
}

// Match both sounding and engraved tie flags, with no other notation payload.
fn written_tie_flags(note: &str, require_half: bool) -> Option<(bool, bool)> {
    let doc = roxmltree::Document::parse(note).ok()?;
    let root = doc.root_element();
    if !root.has_tag_name("note") || root.attributes().len() != 0 {
        return None;
    }
    let mut sound = (false, false);
    let mut engraving = (false, false);
    let mut notation = false;
    let mut half = false;
    let set_flag = |flags: &mut (bool, bool), node: roxmltree::Node<'_, '_>| {
        if node.attributes().len() != 1 || node.children().any(|child| child.is_element()) {
            return None;
        }
        let flag = match node.attribute("type")? {
            "stop" => &mut flags.0,
            "start" => &mut flags.1,
            _ => return None,
        };
        (!std::mem::replace(flag, true)).then_some(())
    };
    for child in root.children().filter(|child| child.is_element()) {
        match child.tag_name().name() {
            "tie" => set_flag(&mut sound, child)?,
            "notations" if !notation && child.attributes().len() == 0 => {
                notation = true;
                for tied in child.children().filter(|child| child.is_element()) {
                    if !tied.has_tag_name("tied") { return None; }
                    set_flag(&mut engraving, tied)?;
                }
            }
            "type" if require_half && !half && child.attributes().len() == 0
                && child.text() == Some("half") => half = true,
            "type" | "dot" | "beam" if !require_half => {},
            "chord" | "pitch" | "duration" | "voice" | "stem" | "staff" | "accidental" => {},
            _ => return None,
        }
    }
    ((!require_half || half) && sound == engraving && (!notation || engraving != (false, false)))
        .then_some(sound)
}

// Preserve an existing unambiguous whole-bar occurrence before metric splitting.
// The source owner and all continuation paths remain unchanged; no chain merging.
fn whole_bar_single_note_is_eligible(
    measure_text: &str, context: RhythmContext, raw: &[RawNote],
    metas: &BTreeMap<usize, NoteMeta>, idx: usize,
) -> bool {
    let Some(note) = raw.get(idx) else { return false; };
    let Some(meta) = metas.get(&idx) else { return false; };
    let measure_duration = context.beat_duration().saturating_mul(4);
    if context.beats != 4 || context.beat_type != 4
        || meta.start != 0 || meta.duration != measure_duration || meta.midi.is_none()
        || meta.is_chord || meta.is_rest || !is_note_block_visible(&note.text)
        || ["<tie", "<notations", "<grace", "<time-modification", "<lyric"]
            .iter().any(|tag| note.text.contains(tag))
        || metas.get(&(idx + 1)).is_some_and(|next| next.is_chord)
        || metas.values().any(|other| other.start < 0 || other.start + other.duration > measure_duration
            || (other.raw_idx != idx && other.staff == meta.staff && other.midi.is_some()
                && raw.get(other.raw_idx).is_some_and(|n| is_note_block_visible(&n.text))))
        || measure_text.contains("<senza-misura")
    { return false; }
    roxmltree::Document::parse(measure_text).is_ok_and(|doc| {
        if doc.root_element().attribute("implicit") == Some("yes") { return false; }
        let mut cursor = 0_i64;
        for node in doc.root_element().children().filter(|node| node.is_element()) {
            let advance = node.has_tag_name("forward") || (node.has_tag_name("note")
                && !node.children().any(|child| child.has_tag_name("chord")));
            if advance || node.has_tag_name("backup") {
                let duration = node.children().find(|child| child.has_tag_name("duration"))
                    .and_then(|child| child.text()).and_then(|text| text.trim().parse::<i64>().ok());
                let Some(duration) = duration else {
                    if node.has_tag_name("note") && node.children().any(|child| child.has_tag_name("grace")) { continue; }
                    return false;
                };
                if duration < 0 { return false; }
                let Some(next) = cursor.checked_add(if advance { duration } else { -duration }) else { return false; };
                if !(0..=measure_duration).contains(&next) { return false; }
                cursor = next;
            }
        }
        true
    })
}
#[cfg(test)]
#[path = "../tests/unit/whole_bar_single_note.rs"]
mod whole_bar_single_note;
#[cfg(test)]
#[path = "../tests/unit/held_half.rs"]
mod held_half_tests;

// Preserve an existing plain value at a half-bar onset; keep the received source custody.
fn aligned_half_bar_note_is_eligible(
    measure_text: &str, context: RhythmContext, raw: &[RawNote],
    metas: &BTreeMap<usize, NoteMeta>, idx: usize,
) -> bool {
    let Some(note) = raw.get(idx) else { return false; };
    let Some(meta) = metas.get(&idx) else { return false; };
    let beat = context.beat_duration();
    let half = beat.saturating_mul(2);
    let measure_duration = half.saturating_mul(2);
    if context.beats != 4 || context.beat_type != 4
        || (meta.start != 0 && meta.start != half)
        || (meta.duration != half && !crate::midi_seed::initial_dotted_quarter_tie_value(
            meta.duration, measure_duration, beat,
        ))
        || meta.midi.is_none() || meta.is_rest || meta.is_chord
        || !is_note_block_visible(&note.text)
        || ["<tie", "<notations", "<grace", "<time-modification", "<lyric"]
            .iter().any(|tag| note.text.contains(tag))
        || metas.get(&(idx + 1)).is_some_and(|next| next.is_chord)
        || metas.values().any(|other| other.start < 0 || other.start + other.duration > measure_duration
            || (other.raw_idx != idx && other.staff == meta.staff && other.midi.is_some()
                && other.start < meta.start + meta.duration && other.start + other.duration > meta.start))
        || measure_text.contains("<senza-misura")
    { return false; }
    roxmltree::Document::parse(measure_text).is_ok_and(|doc| {
        if doc.root_element().attribute("implicit") == Some("yes") { return false; }
        let mut cursor = 0_i64;
        for node in doc.root_element().children().filter(|node| node.is_element()) {
            let advance = node.has_tag_name("forward") || (node.has_tag_name("note")
                && !node.children().any(|child| child.has_tag_name("chord")));
            if advance || node.has_tag_name("backup") {
                let duration = node.children().find(|child| child.has_tag_name("duration"))
                    .and_then(|child| child.text()).and_then(|text| text.trim().parse::<i64>().ok());
                let Some(duration) = duration else { return false; };
                if duration < 0 { return false; }
                let Some(next) = cursor.checked_add(if advance { duration } else { -duration }) else { return false; };
                if !(0..=measure_duration).contains(&next) { return false; }
                cursor = next;
            }
        }
        true
    })
}
