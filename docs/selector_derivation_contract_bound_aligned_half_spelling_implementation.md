# Quellgebundene Halbe in der sichtbaren Dauernormalisierung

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
ScopeNarrowingBasis: authority_or_safety_only
DiscriminativeContextOnlyNarrowing: forbidden
MultiplicityInvarianceContract: candidate_duplication_v1
IndependentCandidateDuplicationInvariant: yes
ScorewideMultiplicityAsWriteAuthority: forbidden
GlobalRankingOfIndependentCandidates: forbidden
MultiplicityDecisionScope: local_candidate_or_explicit_conflict_group
CandidateDuplicationProbe: required_before_productive_write
ParentErrorClassContract: docs/selector_derivation_contract_redundant_metric_note_fragmentation.md
CausalFeature: Die bestehende Dauernormalisierung erhält für jedes beteiligte Tonereignis einen sichtbaren und exakt gebundenen physischen Ursprung samt Anschlag und notiertem Intervall. Bei einem Akkord stimmen die Intervalle sowie Notensystem und Stimme aller vollständigen Mitglieder überein. Jede Tonhöhe behält ihre eigene Quelle.
CausalFeature: Die Halbe passt ab Taktbeginn in die erste Zweiviertelspanne eines vollständigen 3/4-Takts oder bildet die zweite Zweiviertelgruppe eines vollständigen 4/4-Takts. Im zweiten Fall reicht der erhaltene Ursprung von vor der Taktmitte bis zum Taktende. Seine vorhandene Zerlegung vor der Taktmitte bleibt erhalten.
CausalFeature: Die betreffenden zwei Viertel stammen ausschließlich aus der Teilungsplanung für den bereits empfangenen Ursprung. Die gemeinsame Halbe realisiert genau denselben Teil seines Zeitintervalls. Die erforderliche Bindung zwischen dem vorderen Fragment und der Halben bleibt erhalten.
CausalFeature: Die bestehende Rhythmuskontrolle bindet die vollständige Taktzeit, die Akkordmitglieder und die Quellherkunft. Die neue Erhaltung setzt schlichte, tatsächlich gebundene Tonereignisse voraus. Bereits am Eingang vorhandene Haltebindungen, angehängte Markierungen und unvollständige oder verdeckte Akkordmitglieder bleiben außerhalb dieses zusätzlichen Erhaltungsfalls.
NonCausalContextExcluded: Werk, Einspielung, Dateiname, gedruckte Taktnummer, absolute Tonhöhe, Werte der Stimm- und Notensystemkennzeichen, Quell-ID-Wert, Korpustrefferzahl, Seltenheit und Rendererausgabe.

Die Entscheidung fällt in `normalize_visible_note_values` vor der bestehenden
Fragmenterzeugung. Die Zuordnung zum selben physischen Ursprung und die
metrische Tragefähigkeit begründen die Schreibweise. Die Bestandteile der
Quell- und Anschlagsbindung, der Kontext der Vorschläge, nachfolgende
Einsätze, Akkordbeziehungen, Cursor und Taktzeit werden unverändert mitgeführt.
Der bisherige Schreiber erzeugt den bereits erlaubten Notenwert und bindet
ihn mit seinen normalen Ursprungsbelegen.

Die erneute sichtbare Dauernormalisierung übernimmt bereits korrekt
geschriebene Halbe in diesen Taktgruppen. An der Mitte eines 4/4-Takts
müssen das klingende und das gezeichnete Halteende für jedes vollständige
Akkordmitglied mit einem unmittelbar vorausgehenden Halteanfang derselben
Tonhöhe, Stimme und desselben Notensystems übereinstimmen. Die vorhandenen
Ereignisse und Haltebindungen werden übernommen. Quellherkunft und
Schreibbefugnis stammen weiterhin aus ihren bestehenden Belegen.

Die Gegenproben prüfen zwei getrennte Anschläge gleicher Tonhöhe, eine
Teilung über die Mitte eines 4/4-Takts, die Grenze der ersten Dreiergruppe in
6/8, unvollständig gebundene Akkorde, Tonereignisse mit gebundenen Markierungen
und einen Normalisierungsaufruf ohne gebundenen Ursprung. Bei einer
unabhängigen Verdopplung in anderen vollständigen Takten muss jede Kopie
nach Abbildung ihrer lokalen Zeitkoordinaten dieselbe Entscheidung und
dieselbe Quellenbindung behalten.
