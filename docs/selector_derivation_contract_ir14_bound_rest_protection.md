# Gebundene Pausen an der IR14-Schreibgrenze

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
ParentErrorClassContract: docs/selector_derivation_contract_owned_inner_rest_role.md
ScopeNarrowingBasis: authority_or_safety_only
DiscriminativeContextOnlyNarrowing: forbidden
CausalFeature: Der Lesebeleg bindet geschriebene Innenpausen und gehaltene Randpausen an ihre exakten Vorkommen im aktuellen Render-Zustand.
CausalFeature: IR14 überspringt jede vorgeschlagene Umwandlung, die unmittelbar ein gebundenes Vorkommen betrifft. Eine gebundene Pause beansprucht kein Schreibkontingent.
NonCausalContextExcluded: Werk, Titel, Datei, Taktnummer, feste Stimmetiketten, absolute Tonhöhe und Zahl unabhängiger Gruppen.

IR14 bezieht den Lesebeleg aus demselben übernommenen Render-Zustand wie IR16. Für Randpausen gilt die bereits angenommene [Definition zum Erhalt gebundener Randpausen](selector_derivation_contract_cross_barline_visible_rest_retention.md). Der vorhandene Duplikatplan liefert die vorgeschlagenen Zielspannen. Eine Spanne, die dem gebundenen Original entspricht, ist von der Umwandlung in einen Forward ausgeschlossen. Der bestehende Plan und die Invariantenprüfung gelten für die übrigen Zielspannen. Ein unvollständiger Rollenbeleg mit geschützter Vorgeschichte wird über denselben Fehlerpfad wie bei IR16 gemeldet.

Die synthetischen Fälle führen eine gebundene Innenpause und eine gebundene Randpause durch die bestehende Rollenfortsetzung. Eine davor eingefügte Pause samt Cursor-Rücksprung erreicht dieselbe Zeile, Stimme und Zeitspanne. Die gebundene zweite Pause bleibt erhalten. Bei einem leeren Lesebeleg liefert derselbe Duplikatplan eine wirksame Umwandlung samt Quittung. Die Zählung der vorbereiteten Umwandlungen im Diagnosebericht bleibt an die vorhandene Quittung gekoppelt.
