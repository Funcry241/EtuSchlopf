# Stem direction opposite an established beam with a shorter chord member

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
ParentErrorClassContract: docs/selector_derivation_contract_final_stem_error_class.md
ScopeNarrowingBasis: authority_or_safety_only
DiscriminativeContextOnlyNarrowing: forbidden
MultiplicityInvarianceContract: candidate_duplication_v1
IndependentCandidateDuplicationInvariant: yes
ScorewideMultiplicityAsWriteAuthority: forbidden
GlobalRankingOfIndependentCandidates: forbidden
MultiplicityDecisionScope: local_candidate_or_explicit_conflict_group
CandidateDuplicationProbe: required_before_productive_write
CausalFeature: the final printed component contains one complete primary beam with a shorter attached chord member and one standalone stem-bearing head of another voice on the same staff
CausalFeature: the attached chord member shares the onset, staff, voice and resolved clef of the leading note, has positive duration within the leading note and has no independent beam or tie authority
CausalFeature: the entire attack with unlike chord durations lies outside the half-open overlaps, and every overlapping head pair supports the same strict printed order
CausalFeature: the complete beam already follows its proved direction, and the standalone opposing head has ordinary stem authority with no competing tie, cross-staff or established stem plan
NonCausalContextExcluded: piece, filename, measure label, page, system number, source identifier value, original voice label value, corpus distribution and discovery order

The final Render stem planner records strict order alongside the existing
overlap evidence. The chord attachment is a witness for eligibility of the
component. The owning beam and its rhythm remain as written. The final plan
retains the established rules for beam clearance, flag clearance and bound tie
chains. The existing preserving projection writes the necessary standalone
stem change and verifies the planned text ranges.

The read-only probe checks onset contact, equality, reversal of relative
order, an overlap with the unequal-duration attack, competing authority and
a beam that would itself require a new direction. Synthetic variations check
label independence and an unchanged result on a second application. Native
render comparison checks the stem and flag, system breaks, rest anchors and
the existing collision audit. A whole-measure rest retains its measure
center as the horizontal reference.
