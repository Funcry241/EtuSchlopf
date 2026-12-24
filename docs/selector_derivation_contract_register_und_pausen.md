# Register und Nebenstimmen im gebundenen Eigendruck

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
ParentErrorClassContract: docs/selector_derivation_contract_joint_register_reading_context.md
ScopeNarrowingBasis: authority_or_safety_only
DiscriminativeContextOnlyNarrowing: forbidden
MultiplicityInvarianceContract: candidate_duplication_v1
IndependentCandidateDuplicationInvariant: yes
ScorewideMultiplicityAsWriteAuthority: forbidden
GlobalRankingOfIndependentCandidates: forbidden
MultiplicityDecisionScope: local_candidate_or_explicit_conflict_group
CandidateDuplicationProbe: required_before_productive_write
WriterTopologyContract: existing_writer_root_only_v1

CausalFeature: Die Zahl der Hilfslinien folgt aus der diatonischen Schreibweise und dem zeitlich gültigen Schlüssel. Eine zu frühe Umschaltung auf Violinlage kann eine noch laufende Bassfigur unlesbar machen. Der alternative Einsatzpunkt folgt dem Ende der tiefen Fragmente und dem nächsten freien Anschlag. Die hohe Gegenfigur muss in der anderen Zeile lesbar bleiben.
CausalFeature: Ein Oktavbereich mit nur einem Neuanschlagszeitpunkt oder gegenläufiger Richtung wird mit derselben klingenden Schreibweise in beiden Zeilen geprüft. Akkordmitglieder zählen zusammen, gebundene Fortsetzungen erzeugen keinen Anschlag. Ein Wechsel darf keine bestehende Balkengruppe und keine Bindekette zerlegen. Bei mehrteiligen Gruppen ist ein abgegrenzter Schlüsselabschnitt möglich.
CausalFeature: Ein vollständiger Füllschlag am Rand einer Nebenstimme darf nur bei zeitlich durchgängiger Deckung in der Hauptstimme und ohne eigene Verknüpfung durch einen Vorschub ersetzt werden. Die Prüfung verwendet zusätzlich die unveränderte Pausengrundlage aus docs/selector_derivation_contract_visible_rest_elision_rhythmic_obligation.md. Ein Eintrag für die grafische Höhe ist keine Artikulation. Ein ganzer Pausentakt bleibt erhalten.
NonCausalContextExcluded: Werk, Dateiname, Takt- oder Seitenzahl, Identität der Hand, Zahl der Fundstellen, MIDI-Sonderwerte und konkrete Prüfstücke.

Die Auswahl benutzt ausschließlich die bereits zugelassene Lesart. Das Verfahren ändert nur den terminalen Druckplan nach der Erkennung von Regel Z. Es entsteht kein weiterer Schreiber. Die Master- und Renderdateien bleiben unverändert. Die Richtungseinträge des Masters werden am Original und die des Drucks am neuen Plan geprüft. Eine unabhängige Wiederholung in einem weiteren Takt ändert keine Entscheidung im ersten Takt. Abhängige Kandidaten teilen einen Zeitbereich, Stimmen, Bindungen oder eine Balkengruppe und werden nur mit vollständigem Beleg übernommen.
