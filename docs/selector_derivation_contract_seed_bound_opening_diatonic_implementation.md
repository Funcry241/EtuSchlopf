# Diatonische Schreibung aus dem gebundenen Seed

SelectorDerivationContract: causal_class_first_v1
SelectorChange: yes
SelectorRole: repair_scope
ParentErrorClassContract: docs/selector_derivation_contract_bound_key_diatonic_spelling.md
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
CausalFeature: Eine dokumentierte Eingabetonart hat Vorrang. Nur bei tatsächlich offener Tonart kann das bestehende musikalische Profil eine Vorzeichnung vorschlagen.
CausalFeature: Der Vorschlag verwendet den tiefsten sichtbaren Ton unmittelbar vor der letzten positiven notierten Endzeit als Schlussbass. Vorzeichenkosten und Profilschwellen gelten weiterhin.
CausalFeature: Eine gebundene Tonart bestimmt die diatonische Schreibung einer Tonhöhe. Der erste Schreiber bindet die Schreibung an den Originalanschlag und an alle seine gebundenen Fortsetzungen.
CausalFeature: Ein erwarteter gebundener Tonkopf muss seine am Seed entschiedene Zielschreibung im Render tatsächlich tragen. Lokale Regeln erhalten ihren ursprünglichen Leseeingang durch die vom jeweiligen Schreiber quittierte Herkunft.
NonCausalContextExcluded: Werk, Titel, Datei, Taktetikett, konkrete Tonart, absolute Tonhöhe, Zahlenwert einer Stimm- oder Quellenidentität sowie Anzahl der Korpustreffer.

Der Seed-Schreiber prüft seine geplante Ausgabe vor der Versiegelung und
bindet Wahl, Herkunft und Notenschreibung an dieselbe Genesis. Seine Ausgabe
unterscheidet eine erklärte Tonart mit Modus von einer abgeleiteten Tonart mit
reiner Vorzeichenangabe.

Die weitere Planung trägt die Wahl lesend mit. Eine diatonische Zielschreibung
behält bei der lokalen harmonischen Planung ihren Platz im Plan. Begleitkurs,
Schlüsselplanung und Registervorschau lesen ihre ursprüngliche Hilfslinienposition
über die gebundene Seed-Note, sofern sie ihr bezeugtes Schreibziel trägt. Die Ausgabe
von #66 prüft den bereits geschriebenen Kopf und zählt nur die tatsächlich von
#66 ausgeführten lokalen Operationen. Kann die Übergabe eine benötigte Spanne
oder Schreibung nicht belegen, bleibt der Lauf an dieser Grenze offen.

Die Abnahme vergleicht Originalanschlag, Fragment und gebundenes Schreibziel
der lokalen Familien und prüft die tatsächliche Ausgabe. Vollständige
Halteketten, gleich klingende Akkordköpfe, Pausen und die Herkunft der
Vorzeichnung bleiben Gegenstand dieser Prüfung. Bei MusicXML umfasst die
zugelassene Formatabweichung Leerraum vor und innerhalb der Schlüsselangabe
und innerhalb des Tonhöhenblocks.

## Übergabe des Schreibplans

#66 übergibt die bereits bestimmten Schreibziele in ihrer bestehenden Reihenfolge
an den Ausführer. Die Tonartvorschau ermittelt ihren Plan mit dem bestehenden
Planer für ihren Abschnitt und übergibt ihn ausdrücklich. Auch ein leerer Plan
ist vollständig. Der Ausführer protokolliert nur die übergebenen Änderungen.
Die Kriterien für Tonartwahl, Schreibziele und Herkunft gelten weiter wie oben.
