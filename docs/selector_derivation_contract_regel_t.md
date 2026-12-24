# Regel T für gemeinsame Hälse gleich langer Töne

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

CausalFeature: Zwei Akkorde verschiedener Stimmen beginnen in derselben Zeile gleichzeitig, enden gleichzeitig, tragen denselben Notenwert und dieselbe Halsrichtung und besetzen verschiedene Tonstufen.
CausalFeature: Der Gast trägt keinen Balken, und seine Stimme setzt in dieser Zeile nicht unmittelbar nach seinem Ende fort. An beiden Akkorden hängen nur Tonhöhe, Wert, Bindung und Balken.
CausalFeature: Es gibt genau einen möglichen Wirt. Bei mehreren bleibt alles getrennt.
NonCausalContextExcluded: Werk, Takt, Dateiname, absolute Tonhöhe, Lage, Tempo, Stückzahl und Häufigkeit.

Regel T ändert nur den Druckplan. Der Gast wird Mitglied des Wirtsakkords und druckt in dessen Stimme. Tonhöhe, Einsatz, Ende, Zeile, Bindung und Quelle bleiben. Der Master bleibt unverändert. An der alten Stelle rückt ein gleich langes forward den Zeitzeiger weiter.

Die Regel läuft einmal, nach den Halsrichtungen. Gast und Wirt werden je höchstens einmal verwendet.

Gleiche Länge allein ist Satzkonvention und kein Beweis für gemeinsame Stimmführung. Deshalb bleibt eine unmittelbar weiterlaufende Stimme bei ihrem eigenen Hals.

## Nachweis und Gegenproben

Der Druckplan speichert für jeden versetzten Gast die ID des Wirts sowie die ursprüngliche und die gedruckte Stimme. Bei einem Haltebogen müssen die ursprünglichen Stimmen übereinstimmen. Fehlt bei verschiedenen Druckstimmen der Nachweis oder passt die Zuordnung nicht, scheitert die Endprüfung.

Die Tests prüfen eine unabhängige Verdopplung der Kandidaten, konkurrierende Wirte, eine unmittelbar weiterlaufende Stimme sowie abweichende Werte, Halsrichtungen und Tonstufen. Ein gewöhnlicher Akkord, ein fremder Wirt und eine nachträglich veränderte Druckstimme genügen der Haltebogenprüfung nicht.
