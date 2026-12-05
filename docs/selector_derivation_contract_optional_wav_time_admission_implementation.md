# MIDI-Projekte mit optionaler WAV

SelectorDerivationContract: causal_class_first_v1
SelectorChange: yes
SelectorRole: repair_scope
ParentErrorClassContract: docs/selector_derivation_contract_source_time_notation_projection.md
KnownWitnessUsedForFeatureDerivation: no
TargetConditionedFeatureNarrowing: no
ClassDefinitionPrecedesCorpusDistribution: yes
UniquenessIsOutcomeNotGoal: yes
RepairSelectorSeparatedFromErrorClass: yes
CausalFeatureNecessityReview: complete
CorpusDistributionPurpose: measurement_only
CorpusDistributionMayRefineClassToKnownWitness: no
ScopeNarrowingBasis: authority_or_safety_only
DiscriminativeContextOnlyNarrowing: forbidden
MultiplicityInvarianceContract: candidate_duplication_v1
IndependentCandidateDuplicationInvariant: yes
ScorewideMultiplicityAsWriteAuthority: forbidden
GlobalRankingOfIndependentCandidates: forbidden
MultiplicityDecisionScope: local_candidate_or_explicit_conflict_group
CandidateDuplicationProbe: required_before_productive_write
CausalFeature: Der bestehende direkte MIDI-Zeitplan entscheidet anhand der MIDI-Quellereignisse, ob eine belegte Notationszeit vorliegt. Für diesen Zeitpfad ist eine WAV im Einzel- und Stapellauf entbehrlich.
CausalFeature: Die Projektzulassung führt den vorhandenen Audioabgleich aus, wenn der direkte Import scheitert und der bestehende Auffangpfad anwendbar ist. Ohne Audio endet dieser Pfad vor Ausgabeschreibzugriffen.
CausalFeature: Der Projektvorlauf bindet die Eingaben. Diagnose, Temporeferenz und Ausgabeschutz verwenden ausschließlich diese Eingaben. Eine gewählte unlesbare Audiodatei ist ein Eingabefehler.
NonCausalContextExcluded: Werk, Titel, absoluter Dateiname, Taktetikett, Tonhöhe, Korpuszugehörigkeit, Wiederholungshäufigkeit, Solverrang und Renderergebnis als Kriterien für MIDI-Zeitzulassung oder Notenerhalt.

Der gepaarte Korpus belegt die bestehenden Zeitpfade und die Gleichheit der
Notationsausgabe. Der Vergleich eines direkt zugelassenen MIDI-Einzellaufs mit
und ohne WAV umfasst die Notationszeit, Noten, Stimmen, Pausen und Bindungen.
Eine gebundene Anfangstempovorgabe gilt in beiden Läufen. Die Schätzung aus der
WAV-Dauer entfällt bei fehlender WAV. Der Stapellauf verwendet dieselbe
Eingabezulassung und prüft alle Projekte, bevor er Ausgaben öffnet. Der
Projektbericht dokumentiert die Eingabeform für den gebundenen Export.
