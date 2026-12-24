# Begrenzte Vorschau für den gebundenen Registerkurs

SelectorDerivationContract: causal_class_first_v1
SelectorChange: yes
SelectorRole: repair_scope
ParentErrorClassContract: docs/selector_derivation_contract_joint_register_reading_context.md
ScopeNarrowingBasis: authority_or_safety_only
DiscriminativeContextOnlyNarrowing: forbidden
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
CausalFeature: Der bestehende Vergleich übernimmt einen vollständigen Registerkurs nur bei strikt kleineren Gesamtkosten desselben Parts.
CausalFeature: Die originale vollständige Schlussablesung liefert einen Messwert nur bei exakter Übereinstimmung mit den Kosten der Lösung des bestehenden Clef-Owners.
CausalFeature: Die Schranke gilt für den vollständig gleichen Vorschlag im selben gebundenen Eingabe- und Geometriekontext und für einen eindeutigen Part-Eintrag.
NonCausalContextExcluded: Stücknamen, Takt- und Seitenadressen, Tonhöhen als Selektor, Zeugenausgabe, Seltenheit, Aufrufreihenfolge und Zahl unabhängiger Vorschläge.

## Prüfregel

Der unverändert aus r2125 übernommene Ursachenvertrag bestimmt den vollständigen gemeinsamen Vergleich von Schlüssel- und Oktavkursen. Die begrenzte Vorschau setzt erst nach der vollständigen Lösung des bestehenden Clef-Owners an. Der bisherige Rückleseweg akzeptiert die projizierte Lösung nur, wenn er exakt dieselben Kosten ermittelt. Hat die Lösung mindestens die aktuellen Gesamtkosten desselben Parts, kann die Schlussablesung entweder keinen Messwert oder nur einen Wert ergeben, der den bestehenden strikten Vergleich verliert. Der Part muss einmalig im Eingang vorkommen. Für doppelte Part-IDs gilt die bisherige vollständige Messung mit ihrer unveränderten Überschreibungsreihenfolge.

`CannotImprove` bindet diesen Befund an den betroffenen Part und seine ermittelten Gesamtkosten. Vollständig gemessene Kosten und fehlgeschlagene Messungen behalten eigene Zustände. Der Memo-Eintrag erfordert vollständige Vorschlagsgleichheit im selben unveränderten Eingang und in derselben Schreibgeometrie. Derselbe Part kann den Befund erneut verwenden, solange seine aktuelle Schranke den gespeicherten Kostenwert höchstens erreicht. Die Grundmessung, mögliche Gewinner, Anfragen für einen anderen Part und gelockerte Schranken erhalten bei Bedarf die vollständige Rücklesung. Das Überspringen betrifft ausschließlich die XML-Projektion und Rücklesung der Vorschau. Die produktive Materialisierung und Übernahme folgen ihren bestehenden Prüfungen.

Die Schranke beruht ausschließlich auf dem lokalen Part-Vergleich. Die Aufzählung und Reihenfolge der Vorschläge bleiben gleich. Unabhängige Duplikate können die Zahl der Aufrufe ändern. Die Kosten eines Vorschlags und die bestehende Behandlung von Gleichständen bleiben gleich. Ein volles Memo setzt die Messung mit derselben Vergleichsregel fort.

## Prüfungen

- `actual_original_owner_selects_identical_complete_proposal_with_memo` vergleicht den vollständigen gewählten Vorschlag und die Reihenfolge der geprüften Vorschläge für exakte, gespeicherte und begrenzte Messung.
- `losing_bound_applies_to_the_same_part_and_keeps_equal_cost_out` prüft Gleichstand und eine strengere Schranke sowie die exakte Messung bei einem anderen Part, einer gelockerten Schranke und unbeschränkter Anfrage.
- `duplicate_part_ids_use_the_original_cost_overwrite_order` prüft die vollständige Messung und ihre Überschreibungsreihenfolge bei mehrfacher Part-ID.
- `exact_memo_preserves_complete_results_collisions_unknown_and_epochs` und `memo_limits_only_disable_storage_and_preserve_full_evaluation` sichern Eingangsgleichheit, vollständige Vorschlagsgleichheit, Wiederholung und den Weiterlauf bei erreichtem Speicherlimit.
- Die synthetische Duplikationsprobe vergleicht zwölf Takte einmal als Einzelpart und einmal mit einem unabhängigen, inhaltlich gleichen Part mit eigener ID. Jeder Part behält nach Zuordnung seiner ID dieselben sechs vollständigen Pläne, Gesamtkosten 384 und dieselben sechs weiteren Kostenmerkmale. Die Zahl der Anfragen steigt von 22 auf 44.
