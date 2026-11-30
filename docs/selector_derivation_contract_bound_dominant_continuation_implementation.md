# Gebundene Durterz in einer Doppeldominantkadenz

SelectorDerivationContract: causal_class_first_v1
SelectorChange: yes
SelectorRole: repair_scope
ParentErrorClassContract: docs/selector_derivation_contract_bound_chromatic_chord_third.md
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
CausalFeature: Ein vollständiger, tatsächlich gleichzeitig klingender Durakkord begründet die große Terz am ersten Träger. Der lokale harmonische Schluss belegt seine Funktion als Doppeldominante unabhängig von der vorhandenen Schreibung.
CausalFeature: Die wiederholte Terz bleibt bis zur belegten Auflösung vom Akkord getragen. Ein fremder Bass beendet die Bindung. Ein Oktavton muss am nachweislich gebundenen Träger als gleichzeitig klingendes Akkordglied stehen.
CausalFeature: Die vorhandenen Schreiber übernehmen die enharmonische Entscheidung für die vollständige Gruppe. Ein Vorschlag, eine mehrdeutige Bindung oder ein Konflikt mit einem anderen Vorkommen sperrt die Änderung der ganzen Gruppe.
NonCausalContextExcluded: Werk, Taktnummer, absolute Tonhöhe, Quellkennzeichen, Notenzeilennummer, Anzahl der Wiederholungen und Anzahl der Korpustreffer.

Die Umsetzung verwendet den bestehenden tonalen Rahmen für die Vorzeichnung
und prüft die lokale Folge Doppeldominante, Dominante, Tonika. Der Buchstabe
der Terz ergibt sich aus dem vollständig belegten ersten Durakkord. Der
Quintfall bestimmt die Funktion aus den tatsächlich klingenden Ereignissen.

Der vorhandene Render-Schreiber übernimmt die Wahl für die gebundenen
Vorkommen. Der vorhandene Master-Spiegel verwendet für dieselbe Entscheidung
die Originalzuordnung. Beide erhalten die klingenden Tonhöhen, Einsätze,
Dauern, Stimmen, Haltebögen, Pausen und die bereits entschiedene Vorzeichnung.
Die Renderabnahme prüft auch das Auflösungszeichen für das folgende
unveränderte Vorkommen desselben Tonbuchstabens und derselben Oktave.
Die Freigabe verlangt ein normalgroßes Vorzeichen. Für einen Vorschlag
mit Schrägstrich kann MuseScore die gegebene Halsrichtung beim Import
übergehen. Solange der freie Platz für das Vorzeichen eines Vorschlags
nicht belegt ist, bleibt die gesamte betroffene Gruppe bei ihrer
Ausgangsschreibung. Alle übrigen belegten Gruppen werden einzeln geprüft.
