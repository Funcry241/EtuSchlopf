# Regel L für eine fortlaufende Oberstimme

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
ParentErrorClassContract: docs/selector_derivation_contract_held_upper_voice_continuation.md
ScopeNarrowingBasis: authority_or_safety_only
DiscriminativeContextOnlyNarrowing: forbidden
MultiplicityInvarianceContract: candidate_duplication_v1
IndependentCandidateDuplicationInvariant: yes
ScorewideMultiplicityAsWriteAuthority: forbidden
GlobalRankingOfIndependentCandidates: forbidden
MultiplicityDecisionScope: local_candidate_or_explicit_conflict_group
CandidateDuplicationProbe: required_before_productive_write
WriterTopologyContract: existing_writer_root_only_v1

CausalFeature: Zwei zeitlich belegte Ränder trennen die gehaltene Oberstimme von den weiterlaufenden Anschlägen. Das Ende links und der Einsatz rechts begrenzen die zusammenhängende Fortsetzung auf derselben Zeile.
CausalFeature: Im lückenlosen Raster ist die Belegung beider Rollen unter der Konvention einer durchgehend oberen Linie eindeutig. Die Anzahl gehaltener Töne an beiden Rändern stimmt überein. Kein Stapel darf an der Grenze zwischen beiden Rollen einen Einklang aufteilen.
NonCausalContextExcluded: Werk, Takt, Dateiname, absolute Tonhöhe, feste Intervallweiten, absolute Dauer, Stückzahl und Häufigkeit.

Die Dauerbelege stammen aus dem Zeitplan vor der Kürzung durch den Hauptcursor. Die zeitliche Überlappung erzwingt die Trennung an den Rändern. Im Inneren ist die Fortsetzung der Oberstimme eine Satzkonvention. Ohne die Randbelege, bei fehlender Figur oder uneindeutiger Trennung bleibt die bisherige Planung bestehen. Die Regel ordnet keine Tonhöhe und keine Hand zu. Eine Dauer ändert sie nur in einem Fall: Ist an beiden Rändern genau ein Linienton belegt und schlägt dazwischen an jedem Platz ein neuer Linienton über der Figur an, dann ist die Linie einstimmig. Klingt ein Linienton dabei in einen höheren Nachfolger hinein, endet er schriftlich an dessen Einsatz. Klingt er über einem tieferen Nachfolger weiter oder ist seine Dauer unabhängig belegt, wird nichts gekürzt. Sie schränkt die Akkordbildung im bestehenden Planer ein.

Ein Figurton darf über mehrere Plätze der Linie klingen, wenn die Figur ganz in der Kette liegt: Jeder Figurton füllt seinen Platz, liegt unter der Linie, und an beiden Rändern klingt kein Ton hinüber. Ein solcher Ton wird an den Einsätzen der Linie geteilt und mit Haltebögen verbunden. Seine Gesamtdauer bleibt gleich. Damit genügt je Platz ein Akkord der Figur, und es entsteht keine dritte Stimme.

Die Entwicklung der Sicherheitsbedingungen wurde mit Gegenbeispielen geprüft. Die synthetischen Tests variieren Lage, Tempo, Gleichstand, Systemwechsel, Lücken und unabhängige Wiederholung. Die getrennte Druckprüfung erfolgt erst nach der Zeilenwahl. Randpausen brauchen einen Beleg an der endgültigen Position. Halsrichtungen binden an fertige Balkengruppen. Hilfslinien teilen sich das System bei gleichzeitigen verschiedenen Stimmen. Pausenstützen und Fähnchen bleiben geschützt.
