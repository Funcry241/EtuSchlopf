# Chromatische Durterz am gebundenen Seed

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
CausalFeature: Die erklärte oder am Seed gebundene Vorzeichnung belegt die leiterfremde Terz und die leitereigene Schreibung des Grundtons.
CausalFeature: Am Originalanschlag der Terz enthalten die tatsächlich überlappenden gebundenen Klangintervalle genau die Tonklassen von Grundton, großer Terz und Quinte. Grundton und Quinte tragen die funktionsgerechte Schreibung.
CausalFeature: Der Terzbuchstabe folgt dem geschriebenen Grundton. Einzelvorzeichen, geschriebene Oktave und erhaltene MIDI-Tonhöhe belegen die äquivalente Zielschreibung.
CausalFeature: Die zusammenhängende Schreibgruppe und die am Seed geprüfte Stimm- und Pausengeometrie erlauben die vollständige Entscheidung für alle gebundenen Fragmente.
NonCausalContextExcluded: Werk, Titel, Aufnahme, Datei, Taktetikett, konkrete Tonart oder Tonhöhe, Register, Zahlenwert einer Stimm- oder Quellenidentität, Wiederholungszahl und Korpustreffer.

## Entscheidung am Seed

Der Seed verbindet die geplanten Fragmente mit den validierten
Originalanschlägen und wertet sie nach der bisherigen diatonischen
Grundschreibung aus. Eine Haltekette liefert das halboffene Klangintervall
von ihrem Anschlag bis zum Ende ihrer lückenlos gebundenen Fragmente.
Lücken, fehlende Bindungen und uneindeutige Grundtöne lassen die
Grundschreibung gelten. Ein vollständiger gleichzeitig klingender
Durdreiklang eröffnet den geprüften Schreibbereich. Septakkorde und
gebrochene Figuren behalten ihre bisherige Behandlung.

Die Gruppenprüfung berücksichtigt alle betroffenen und unveränderten
Köpfe derselben Tonklasse pro Takt und Notensystem. Gemeinsame
Halteketten verbinden Gruppen über Taktgrenzen. Widersprüchliche
Schreibungen, ein Wechsel der Schreiboktave oder eine offene Bindung
lassen die gesamte betroffene Gruppe in ihrer Grundschreibung. Die
lokalen Zeitintervalle, die Stimmrollen und die Schriftgeometrie werden
vor der Materialisierung geprüft. Der bestehende Owner materialisiert
den konsistenten Schreibplan und versiegelt den Seed. Die Bindung der
bisherigen diatonischen Schreibungen behält ihre Bedeutung für die
Folgeleser.

## Prüfung

Transposition und unabhängige Verdoppelung müssen dieselbe lokale
Entscheidung ergeben. Die Gegenproben umfassen einen unvollständigen
Klang, einen Septakkord, einen gebrochenen Klang, Klangende am
Prüfanschlag, eine lückenlose Haltekette, fehlende Herkunft, eine
abweichende Gruppenschreibung und eine nicht belegte Schriftgeometrie.
Die Projektionen vergleichen jeden übernommenen Originalanschlag samt
vollständigen Fragmenten, klingender Tonhöhe, Einsatz, Dauer, Bindung und
den bestehenden Stimmen und Pausen. #66 dient zur unabhängigen Kontrolle
seiner tatsächlich ausgeführten Schreiboperationen. Sichtbare
Druckänderungen werden nur mit gebundenem Vorher- und Nachher-Kopf und
passender PDF-Stelle belegt.
