# Stimmwahl für eine Balkengruppe mit übergebundenem Einsatz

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
ParentErrorClassContract: docs/selector_derivation_contract_beam_connection_voice_separation.md
ScopeNarrowingBasis: authority_or_safety_only
DiscriminativeContextOnlyNarrowing: forbidden
MultiplicityInvarianceContract: candidate_duplication_v1
IndependentCandidateDuplicationInvariant: yes
ScorewideMultiplicityAsWriteAuthority: forbidden
GlobalRankingOfIndependentCandidates: forbidden
MultiplicityDecisionScope: local_candidate_or_explicit_conflict_group
CandidateDuplicationProbe: required_before_productive_write
WriterTopologyContract: existing_writer_root_only_v1

CausalFeature: Eine zusammengehörige Balkengruppe liegt auf mehreren technischen Stimmen. Für die Gruppe liegen mehrere bereits belegte und vollständig zulässige Zielstimmen vor.
CausalFeature: Der gebundene Anfang einer über die Taktgrenze eintretenden Note trägt die Stimmzuordnung im vorigen Takt. Ein Wechsel dieses Trägers kann dort den Beleg einer lokalen Pause auflösen.
NonCausalContextExcluded: Werk, Dateiname, Taktbezeichnung, Tonhöhe, Dauer, Stimmenkennung und Häufigkeit.

Die ursprüngliche Gruppenzugehörigkeit bleibt bestehen. Zuerst wird unter den zugelassenen Zielen die Zahl der umzuordnenden vorangehenden Bindungsanfänge minimiert, anschließend die Zahl der Änderungen. Bei Gleichstand bleibt die vorhandene Reihenfolge erhalten. Die Entscheidung verwendet ausschließlich die belegten Mitglieder der betroffenen Gruppe. Unabhängige Kopien einer Gruppe beeinflussen diese Wahl nicht. Die vorhandenen Nachweise für Belegung, Import, Stimmen und Pausen bleiben erforderlich.
