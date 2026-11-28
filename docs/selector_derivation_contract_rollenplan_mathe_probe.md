# Synthetische Modellproben zu Dauer und Halsgruppen

SelectorDerivationContract: causal_class_first_v1
SelectorChange: yes
SelectorRole: repair_scope
KnownWitnessUsedForFeatureDerivation: no
TargetConditionedFeatureNarrowing: no
ClassDefinitionPrecedesCorpusDistribution: yes
UniquenessIsOutcomeNotGoal: yes
RepairSelectorSeparatedFromErrorClass: yes
CausalFeatureNecessityReview: complete
CorpusDistributionPurpose: measurement_only
CorpusDistributionMayRefineClassToKnownWitness: no
MultiplicityInvarianceContract: candidate_duplication_v1
IndependentCandidateDuplicationInvariant: yes
ScorewideMultiplicityAsWriteAuthority: forbidden
GlobalRankingOfIndependentCandidates: forbidden
MultiplicityDecisionScope: local_candidate_or_explicit_conflict_group
CandidateDuplicationProbe: required_before_productive_write
ParentErrorClassContract: docs/selector_derivation_contract_written_duration_from_performance.md
ScopeNarrowingBasis: authority_or_safety_only
DiscriminativeContextOnlyNarrowing: forbidden
CausalFeature: Eine Hauptnote aus einer freien Einspielung erhält nur bei unabhängig belegter rhythmischer Fortsetzung und einem Abstand oberhalb der Toleranz über den gesamten geprüften Kostenbereich ein früheres geschriebenes Ende.
CausalFeature: Die vollständig vorgegebenen Pläne bilden eine lokale Konfliktgruppe. Eine geänderte Halsgruppe braucht einen aktuell gebundenen Plan, einen beseitigten Satzbefund, erhaltene übrige Befunde und einen strikten Vorteil gegenüber den Gegenplänen.
NonCausalContextExcluded: Werk, Aufnahme, Taktzahl, konkrete Tonhöhe, Stimmnummer, Verteilung im Korpus und Zahl unabhängiger Konfliktgruppen.

`tests/rollenplan_mathe.rs` führt die Modellproben für [Abschnitt 3.2a](MATHEMATIK.md#kapitel-3-2a) und [Abschnitt 6.19](MATHEMATIK.md#kapitel-6-19) aus. Für den Dauerbeleg gibt jede Probe die Anschläge, Tastenenden und vollständigen Planmengen unabhängig von der Halsgruppe vor. Das Eckenzertifikat verwendet einen festen Plan mit der geprüften Kante. Die Modellproben für die Gruppenbildung ergänzen die Negativfälle zur [Unverträglichkeit geschriebener Stimmbelegungen](selector_derivation_contract_written_voice_channel_incompatibility.md). Ein eindeutiger Mitlauf bei fehlendem Renderzeugen erhält dabei die Ausgangsfassung. Eine Gleichwertigkeit oder veraltete Plantabelle lässt die Entscheidung offen.

Die zwei harten Befunde und die Planmengen stammen aus synthetischen Vorgaben. Jede Probe entscheidet innerhalb ihrer vorgegebenen Konfliktgruppe. Unabhängige Gruppen verändern ihre Eingaben nicht. Die Testdatei besitzt keinen produktiven Aufrufer und erteilt keine Schreibfreigabe für einen konkreten Renderbefund. Produktive Schreibbefugnis setzt weiterhin den Nachweis für Quelle und PDF voraus.
