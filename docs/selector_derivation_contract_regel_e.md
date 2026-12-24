# Regel E für kurze Töne auf Achtelplätzen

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
ParentErrorClassContract: docs/selector_derivation_contract_visible_rest_elision_rhythmic_obligation.md
ScopeNarrowingBasis: authority_or_safety_only
DiscriminativeContextOnlyNarrowing: forbidden
MultiplicityInvarianceContract: candidate_duplication_v1
IndependentCandidateDuplicationInvariant: yes
ScorewideMultiplicityAsWriteAuthority: forbidden
GlobalRankingOfIndependentCandidates: forbidden
MultiplicityDecisionScope: local_candidate_or_explicit_conflict_group
CandidateDuplicationProbe: required_before_productive_write

CausalFeature: Ein einfacher Sechzehntelanschlag beginnt auf einem Achtelplatz im Takt. Direkt danach steht in derselben Stimme und Zeile eine sichtbare Sechzehntelpause. Beide füllen zusammen genau eine Achtel.
CausalFeature: Vor dem Ende dieser Achtel klingt dieselbe Taste in keiner anderen Stimme. In derselben Zeile liegt keine Schlüssel- oder Oktavgrenze innerhalb der Achtel.
CausalFeature: Innerhalb dieser Achtel schlägt in derselben Zeile keine andere Stimme an, außer mit einem gleichzeitigen Ton, der selbst umgewandelt wird. Sonst bezeugt die Pause den fremden Einsatz, oder der Punkt lässt sich der falschen Stimme zuordnen.
NonCausalContextExcluded: Werk, Takt, Dateiname, absolute Tonhöhe, Lage, Tempo, Stückzahl und Häufigkeit.

Regel E ändert nur den Druckplan. Sie druckt eine Achtel mit Staccato-Punkt und lässt die Pause weg. Der Master, die Einsätze, die Tonhöhen, die Stimmen und die Zeilen bleiben unverändert.

Das gedruckte Ende darf nur mit Beleg vom Quellende abweichen. Der Beleg besteht aus der Sechzehntel mit gleich langer Folgepause im Master und dem Staccato-Punkt im Druck. Er wird aus beiden Dateien neu gelesen und nicht vom Schreiber übernommen. Ein Punkt ohne Beleg ist ein Fehler, ein fehlender Punkt ebenso. Alle anderen Zeitprüfungen gelten unverändert.

Die Regel läuft einmal, nach Regel Z und Regel M und vor den Randpausen und Halsrichtungen. Regel M legt die Schlüssel fest, die Regel E liest. Jede Fundstelle belegt ihre eigene Achtel, deshalb überschneiden sich keine zwei Fundstellen. Gleichzeitige Fundstellen einer Zeile sehen dieselben Anschläge und werden daher gemeinsam umgewandelt oder gemeinsam belassen.

Die Beschränkung auf Sechzehntel ist eine Satzkonvention und kein Beweis. Achtel mit Achtelpause sind übliche Schreibweise und bleiben stehen.

Die rhythmische Verpflichtung der Pause wird nur im Druck durch den gleich langen zweiten Teil des Achtelwerts mit Staccato übernommen. Der Master belegt beide Hälften im selben Zeitintervall. Fremde Einsätze und mehrdeutige Zuordnungen sperren diese Darstellung. Die Reihenfolge nach Regel Z bezeichnet die Verarbeitung, die zugrunde liegende Fehlerklasse ist das Auslassen einer sichtbaren Pause ohne rhythmischen Beleg.
