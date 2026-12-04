# Lokal belegte Durterz im Render-Tonplan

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
CausalFeature: Der sichtbare Zielanschlag hat positive Dauer und eine von der Vorzeichnung chromatisch verschiedene Tonklasse. Der halboffene Klang am Anschlag bildet genau einen vollständigen Durdreiklang.
CausalFeature: Der sichtbare, gebunden und vorzeichnungsgerecht geschriebene Grundton bestimmt den Buchstaben seiner großen Terz. Eine sichtbare und widerspruchsfrei geschriebene Quinte belegt den Klang. Die Zielschreibung erhält dieselbe klingende Tonhöhe mit einem einfachen Vorzeichen.
CausalFeature: Jede zu ändernde Terz trägt einen eigenen Klangbeleg und freie Schreibhoheit. Vorschläge, Halteketten, ausdrücklich geschützte Vorzeichen und bestehende stärkere Pläne begrenzen die Übernahme.
CausalFeature: Alle sichtbaren Köpfe einer betroffenen Tonklasse in demselben geschriebenen Taktcontainer und Notensystem sind im regulären Tonplan zielgerecht oder tragen denselben eigenen Durterzbeleg. Bei einem Konflikt entfällt das gekoppelte Vorhaben vor der Ausgabe.
NonCausalContextExcluded: Werk, Titel, Datei, Taktetikett, absolute Tonhöhe, Register, Zahlenwert einer Stimm- oder Quellenidentität, Zahl der Wiederholungen und Zahl der Korpustreffer.

Der vorhandene Render-Tonplan bringt die regulären Ton- und Haltekettenschreibungen
vorab zur Kohärenz. Der lokale Durterzbeleg liest deren Sollschreibungen und die
vorhandene Klanggeometrie. Alle lokalen Gruppen sehen denselben Belegstand. Der
bestehende Schreiber übernimmt die vollständige Editliste mit der vorhandenen
Quittung. Takt und Notensystem bestimmen den Geltungsbereich des Konflikts. Jede
neue Durterzschreibung setzt einen eigenen positiven Klangbeleg voraus.

Die C3-Vorschau verwendet denselben Planer. Die Schlussprüfung berechnet die
Durterzauswahl aus dem gebundenen Belegstand vor der lokalen Umschreibung und
prüft die tatsächlich geschriebenen Köpfe anhand der weitergetragenen
Vorkommensidentitäten. So kann eine neu geschriebene Terz keinen weiteren
Durterzbeleg erzeugen. Die bestehenden Prüfungen zur Tonart und regulären
Schreibung gelten weiter.

Der Analyse-Master behält seinen bisherigen Plan. Eine spätere Übernahme der
lokalen Render-Schreibung setzt einen gebundenen Nachweis desselben
Quellvorkommens voraus. Die Abnahme dieses Umfangs prüft die Render-Kopflagen
und Vorzeichen, die klingenden Ereignisse, Umbrüche, Pausenbezug und Kollisionen.

## Lesender Nachweis im Projektbericht

Die U0-Projektion misst den bereits ausgeführten Tonplan. Ihre Fallunterscheidungen
betreffen die Verfügbarkeit gebundener Belege für den Bericht. Der vorhandene
Auswahl- und Schreibvertrag oben gilt unverändert. Die Projektion übernimmt
die regulären Pläne und die lokale Auswahl auf dem originalen Belegstand und
prüft ausgeführte Änderungen anhand der vom Schreiber ausgestellten Quittung.
Der Schreibentscheid erhält aus dieser Projektion keine Daten.

Der Bericht bindet jede beobachtete Notenspanne an ihre Dokumentfassung. Für
Quellen- und Anschlagsidentitäten verwendet er die durch die bestehenden
Owner erhaltenen Beziehungen. Fehlender Herkunftsnachweis bleibt als solcher
sichtbar. Die vorhandene Master-Schreibung wird an ihren eigenen Quittungen
gemessen. Der vollständige Korpuslauf vergleicht Master und Render bytegenau
und die PDF-Seiten bei gleicher Rasterung pixelgenau mit dem Elternstand.

## Lesender Vergleich der diatonischen Schreibung vor C3 und bei #66

U1a beobachtet bei einer profilgebundenen Tonartwahl beide bestehenden
Planungen. Jede Planung behält ihren vollständigen Kontext. Dadurch bleiben
die bestehenden Prüfungen bei gleich klingenden Akkordköpfen, gebundenen
Halteketten und geschützten Vorzeichen im Vergleich wirksam. Die Auswertung
weist die diatonische Schreibung aus und bindet Vorzeichnung, Auswahl, Veto
und von C3 gelesene diatonische Position an die jeweilige Dokumentfassung.

Die Herkunft eines späteren Notenfragments folgt allein der vorhandenen
Weitergabe durch den jeweiligen Schreiber. Ein einseitiger oder nicht
gebundener Befund erscheint mit der fehlenden Seite oder dem fehlenden
Nachweis im Bericht. Die Auswertung entscheidet weder über die Schreibung
noch über die Freigabe. Die Abnahme verwendet alle Master- und Render-Dateien
bytegenau sowie alle PDF-Seiten pixelgenau gegen den angenommenen Elternstand.
