# Druckbeleg für die Halsrichtung einstimmiger Einheiten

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
ParentErrorClassContract: docs/selector_derivation_contract_isolated_printed_stem_direction.md
ScopeNarrowingBasis: authority_or_safety_only
DiscriminativeContextOnlyNarrowing: forbidden
MultiplicityInvarianceContract: candidate_duplication_v1
IndependentCandidateDuplicationInvariant: yes
ScorewideMultiplicityAsWriteAuthority: forbidden
GlobalRankingOfIndependentCandidates: forbidden
MultiplicityDecisionScope: local_candidate_or_explicit_conflict_group
CandidateDuplicationProbe: required_before_productive_write
CausalFeature: Die vollständige Einheit gehört zu einer eindeutigen geschriebenen Stimme und einer belegten gedruckten Lage. Ihre gewöhnlichen und expliziten Hälse können als Einheit gebunden werden.
CausalFeature: Bindungen, unaufgelöste Lage, eine zweite geschriebene Stimme oder ein Konflikt mit einer bestehenden Halsentscheidung lassen den bisherigen Wert bestehen.
CausalFeature: Die Vorher-Nachher-Druckprobe verbindet den bisherigen sichtbaren Hals, die vom Owner bestimmte Richtung und den vollständig sichtbaren Balken im selben Ausgabeweg.
CausalFeature: Ein Primärbalken mit Köpfen oberhalb und unterhalb der Mittellinie braucht einen weitergehenden Vergleich der sichtbaren Linie und ihrer Abstände als den Richtungs- und Balkennachweis.
NonCausalContextExcluded: Stück, Dateiname, Taktetikett, Seite, Systemnummer, konkrete Tonhöhe, Zahlenwert einer Stimm- oder Quellenidentität, Korpustreffer und Entdeckungsreihenfolge.

Der bestehende Halsplaner baut die bisherige und die vorgeschlagene Fassung
vor dem Quellencommit auf. Er übergibt die vollständigen Gruppen und ihre
gebundenen Vorkommen an die Vorschau. Die identische Richtungsentscheidung
gilt im Render-Weg und beim direkt für den Druck gewählten Master.
Die bisherige Behandlung von Halteketten und konkurrierenden Stimmen gilt
für ihre gebundenen Einheiten. Die vorgeschlagenen gewöhnlichen
Halsrichtungen ändern weder rhythmische Struktur noch Stimmzuordnung.
Bei isolierten Grundakkorden bleibt die Richtung aus den Extremabständen
einschließlich der Kopfmehrheit verwendbar. Für einen Primärbalken, dessen
Köpfe auf beiden Seiten der Mittellinie liegen, bleibt die bisherige
Richtung bis zum Nachweis der Lesbarkeit der ganzen Linie erhalten.

Die Vorschau belegt eine Verbesserung über eine beobachtete Abweichung im
bisherigen PDF und die vollständig richtige sichtbare Richtung im
Kandidaten. Sie prüft beide gelieferten Fassungen mit dem jeweiligen
Ausgabeweg und hält die beobachteten Umbrüche fest. Ohne vollständigen
Nachweis gilt die bisherige Fassung. Der produktive Renderer prüft die
tatsächlich verwendete Fassung vor der PDF-Freigabe. Die Schlussprüfung
liest die Halsgeometrie und bindet Renderer, Quelle, PDF und gegebenenfalls
die native Satzdatei. Prüfsummen und Gruppenanzahl dienen der Kontrolle.
Der Vergleich bindet die wirksamen Oktavereignisse, ihre Lage im Takt und
ihre Zuordnung zum Notensystem. Herkunftskommentare und die vom Layout
verwaltete Wiederholungsangabe an einer fortgesetzten Oktavlinie liegen
außerhalb dieser Bindung.
