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
CausalFeature: Der Vorschlag verwendet den tiefsten sichtbaren Ton unmittelbar vor der letzten positiven notierten Endzeit als Schlussbass. Ist er nicht der Grundton des besten Profils, genügt es, wenn die in diesem Augenblick klingenden Töne den Grundton enthalten und alle zu seinem Dreiklang gehören. Ein gespielter Bass wird oft früher losgelassen als der Schlussakkord. Vorzeichenkosten und Profilschwellen gelten weiterhin.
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

## Gemeinsamer Nachweis für r2275

Die Tonartwahl oben, die Zeitdeutung und die Druckprüfung verwenden getrennte Eingaben. Keine dieser Regeln liefert allein eine Freigabe für eine andere.

### Zeitdeutung

AdditionalAcceptedErrorClassContract: docs/selector_derivation_contract_source_time_notation_projection.md
Ergänzung zu docs/selector_derivation_contract_inferred_performance_timing.md

CausalFeature: when more than six percent of the gaps leave the common pulse
band, each gap is compared with the median of its nine nearest gaps. The count
is accepted only if the lowest mean bass keeps the same quarter phase in all
three thirds of the performance. A lost or doubled subdivision moves that phase.

CausalFeature: an attack accompanied by another attack, at least 0.52 pulse
after the group began, opens a new place together with its own short approach.
A single main note can still end a longer ornament and stays in the group.

CausalFeature: a note released together with the other notes of its chord is
no grace note, even if one chord member is held longer.

Convention: a single opening note without an audibly longer gap is written as
an upbeat of one subdivision. The console names every such assumption.

### Zweiter Hals am gehaltenen Bass

AdditionalAcceptedErrorClassContract: docs/selector_derivation_contract_final_stem_error_class.md
CausalFeature: Die Schlagdauer des tiefsten Tons und die lückenlose Figur der zweiten Stimme belegen zwei grafische Rollen. Die genauen Voraussetzungen stehen in docs/Regel_D_r2275.md.
Der Satzkern prüft die Rolle erneut am Plan und kontrolliert beide Halsfüße, die Richtung, den Anschluss an die Balkengruppe und die Ebenen in der fertigen Geometrie. Ein weiterer Anschlag wird nicht erzeugt. Stückname, absolute Taktzahl und Häufigkeit im Korpus sind keine Kriterien.
