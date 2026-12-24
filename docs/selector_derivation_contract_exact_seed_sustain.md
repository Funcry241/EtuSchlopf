# Exact MIDI sustain in the metric seed plan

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
ParentErrorClassContract: docs/selector_derivation_contract_cross_bar_source_sustain.md
ScopeNarrowingBasis: authority_or_safety_only
DiscriminativeContextOnlyNarrowing: forbidden
MultiplicityInvarianceContract: candidate_duplication_v1
IndependentCandidateDuplicationInvariant: yes
ScorewideMultiplicityAsWriteAuthority: forbidden
GlobalRankingOfIndependentCandidates: forbidden
MultiplicityDecisionScope: local_candidate_or_explicit_conflict_group
CandidateDuplicationProbe: required_before_productive_write
CausalFeature: a single primary head matches the exact MIDI interval at its attack and stops at the bar line before the verified release
CausalFeature: no overlapping strike on that key in the complete source ledger, including material removed before seed planning
CausalFeature: the same primary course has contiguous explicit silence through the release with exact residual values
CausalFeature: shared silence is partitioned once at each release and continued heads retain their source identity
CausalFeature: the primary course can carry all open releases sharing the affected measures without displacing another sustained key or assigning a second channel
NonCausalContextExcluded: score and etude names, measure numbers, page layout, pitch constants, head order, staff labels, motif frequency and global counts

The metric planner owns this interval before XML emission. Plan all required
bars for each key before marking its first tie. The channel must remain available throughout each affected measure. Group
unresolved source releases transitively by their overlapping measure spans
in that course. If any needs a second voice or lacks an exact continuation,
defer that group intact. Simultaneous notes in another presentation and
disconnected groups neither provide nor consume this reservation.
Recompute the live chord at each release. Each added head is a tie stop
with a new occurrence issued by the existing emitter. The attack ledger
retains a single onset. Existing chains, explicitly assigned source voices,
bound timing and inferred performance timing retain their owners.

Verify by duplication, both chord orders, unequal releases, reattack,
occupied later bars and rereading the emitted chain. Recheck the selected
output separately because later assignment can change the available voice.
