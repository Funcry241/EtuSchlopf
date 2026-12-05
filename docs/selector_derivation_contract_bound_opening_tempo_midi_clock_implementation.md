# Beleg der gedruckten Anfangstempomarke aus MIDI-Spielzeit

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
ParentErrorClassContract: docs/selector_derivation_contract_bound_opening_tempo_midi_clock.md
ErrorClassDefinitionIndependentOfKnownWitness: yes
MultiplicityInvarianceContract: candidate_duplication_v1
IndependentCandidateDuplicationInvariant: yes
ScorewideMultiplicityAsWriteAuthority: forbidden
GlobalRankingOfIndependentCandidates: forbidden
MultiplicityDecisionScope: local_candidate_or_explicit_conflict_group
CandidateDuplicationProbe: required_before_productive_write
NonCausalContextExcluded: Werk, Titel, Datei- und Profilname, Etüden- oder Taktkennzeichen, Tonhöhe, Stimme als Ersatz für Zeitbindung, Reihenfolge gleichzeitiger Töne, WAV-Dauer, Audiostille, Solverrang, Korpuszugehörigkeit, Häufigkeit, Korpuswerte, Rendererbild und feste Geschwindigkeitsschwellen.
ScopeNarrowingBasis: authority_or_safety_only
DiscriminativeContextOnlyNarrowing: forbidden
CausalFeature: Der bestehende Schreiber erhält die einmalig aus gebundenen MIDI- und Notationszeiten entschiedene Eröffnungsmarke. Die Partiturvorgabe behält Vorrang.
CausalFeature: Die ergänzte Direction koppelt die bereits berechnete sichtbare Zählzeit mit dem Viertelwert der Wiedergabe. Die E036-Belegkette bleibt zuständig.

Der musikalische Owner verwendet die ursprünglichen Note-on-Ticks derselben
regulären Quellanschläge, die im zugelassenen Notationszeitplan gebunden sind.
Die Abnahme prüft den fehlenden und widersprüchlichen Beleg, gleichzeitige Töne,
Tempoänderungen, exakte MIDI-Bindung und zusammengesetzte Takte. Das
Ergebnis bleibt bei einer unabhängigen Wiederholung desselben Quellzeitpaars
gleich. Die vollständige und die teilweise vorhandene Darstellung werden vor
dem bestehenden E036-Eingriff gelesen.

Die synthetischen UDP-Proben für den Beobachtungstransport halten dieselbe
Testsperre. Der Test eines unbesetzten Zielports wartet auf das Ende seines
Wiederholungs-Threads, bevor er die Sperre freigibt. Die Sperre und das Warten
auf das Threadende gehören zum Testbuild.

Der Korpusvergleich belegt die Anwendung der allgemeinen Regel. Korpuswerte
werden ausschließlich in der Abnahme verwendet.
