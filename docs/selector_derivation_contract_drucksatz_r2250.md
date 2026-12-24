# Druck von gleichzeitigen Stimmen und endgültigen Halsrichtungen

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
ParentErrorClassContract: docs/selector_derivation_contract_visible_engraving_collision.md
ScopeNarrowingBasis: authority_or_safety_only
DiscriminativeContextOnlyNarrowing: forbidden
MultiplicityInvarianceContract: candidate_duplication_v1
IndependentCandidateDuplicationInvariant: yes
ScorewideMultiplicityAsWriteAuthority: forbidden
GlobalRankingOfIndependentCandidates: forbidden
MultiplicityDecisionScope: local_candidate_or_explicit_conflict_group
CandidateDuplicationProbe: required_before_productive_write
CausalFeature: Nur Zeichen derselben Zeitspalte und Notenzeile konkurrieren um die gemeinsame Lage. Der vollständige Akkord bewegt sich als Einheit. Die Kontur der Köpfe, die Richtung und Reichweite der Hälse sowie die gebundene Balkenreihenfolge bestimmen die Abstände.
CausalFeature: Eine gemeinsame Pause verlangt gleiche Intervalle und gleiche Zeichen aller aktiven Stimmen ohne klingende Note. Jeder Ursprung muss denselben sichtbaren Pfad am gleichen Anker belegen.
CausalFeature: Über die geprüfte Stimmenpartition und den Pausenübergang bleibt die Folge der Tonköpfe erhalten. Nur die abschließenden Halsvorgaben dürfen für diese Folge neu gebunden werden. Die Regeln des bestehenden Vertrags selector_derivation_contract_final_stem_error_class.md bleiben beim Schreiber.
NonCausalContextExcluded: Werk, Titel, Dateiname, Taktzahl, absolute Tonhöhe, Korpusverteilung, Seitenzahl und Laufzeit.

Anordnung und Nachprüfung

Der Plan behält die gemeinsame Zeitspalte, soweit alle Körper Platz haben. Andernfalls lösen gerichtete Abstandsvorgaben den Konflikt. Die Endpunkte ineinanderliegender Balken behalten ihre Reihenfolge. Die Prüfung kontrolliert die gesetzten Zeichen und verlangt für jede zusammengefasste Pause den Nachweis jeder Stimme. Die Pausenbilanz im MusicXML bleibt unverändert.

Eine zusätzliche unabhängige Kopie in einem anderen Takt erzeugt eine eigene Zeitspalte. Weder ihre Anzahl noch die Platzierung in der Partitur entscheidet über die Berechtigung. Eine neue Stimme in derselben Spalte kann dagegen eine neue Kollision oder einen gehaltenen Ton belegen. Die Gegenproben verwenden zusätzliche Stimmen, unterschiedliche Pausendauern und eine gehaltene Note. Eine geänderte Halsvorgabe macht die alte Freigabe ungültig. Nach der Neuberechnung müssen beide Szenenläufe übereinstimmen.
