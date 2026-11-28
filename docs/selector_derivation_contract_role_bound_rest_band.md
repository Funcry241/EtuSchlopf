# Spurgeführte sichtbare Pausen außerhalb des Zeilenbands

SelectorDerivationContract: causal_class_first_v1
SelectorChange: no
SelectorRole: error_class_definition
KnownWitnessUsedForFeatureDerivation: no
TargetConditionedFeatureNarrowing: no
ClassDefinitionPrecedesCorpusDistribution: yes
UniquenessIsOutcomeNotGoal: yes
RepairSelectorSeparatedFromErrorClass: yes
CausalFeatureNecessityReview: complete
CorpusDistributionPurpose: not_yet_measured
CorpusDistributionMayRefineClassToKnownWitness: no
ParentErrorClassContract: none
ErrorClassDefinitionIndependentOfKnownWitness: yes
BandMarginStaffSpaces: 1
CausalFeature: Eine sichtbare metrische Pause einer unabhängig gebundenen Linie trägt eine eindeutige Notenzeile und Darstellungsrolle. Zeitlage und Sichtbarkeit sind bereits in der Ausgangsfassung gebunden.
CausalFeature: Eine quellengebundene Pause ragt mit ihrer tatsächlich gezeichneten Kontur über das festgelegte Band ihrer Notenzeile hinaus. Die Position ist im ausgegebenen PDF nachgewiesen.
CausalFeature: Der Abgleich mit dem Renderer bindet die Pause eindeutig an seine verwendete Spur. Die Bindung zwischen musikalischer Linie und Rolle steht vor der Beobachtung dieser Spur fest.
NonCausalContextExcluded: Werk, Aufnahme, Dateiname, Taktzahl, absolute Tonhöhe, konkrete numerische Stimmbezeichnungen und Anzahl beobachteter Fälle.

## Geometrischer Befund und Spurbindung

Seien a und b die vertikalen Positionen der äußeren Linien und s ihr eindeutig
bestimmbarer lokaler Notenzeilenabstand. Für die Prüfung reicht Band A von
min(a,b) − s bis max(a,b) + s. Der Überstand ist der größere positive Abstand
eines Endes der sichtbaren Pausenkontur über dieses Intervall hinaus. Derselbe
Maßstab gilt für beide Fassungen. Die Höhe in importierter MusicXML oder im
nativen Zwischenformat ist für sich eine Beobachtung und ersetzt das PDF nicht.

Die Klasse beschreibt überstehende sichtbare Pausen auf belegten
Darstellungsspuren. Der Befund liefert noch keinen Beweis, dass ein Spurtausch
die Ursache behebt. Ist die eigene Notenzeile an einem Umbruch, bei einer
systemübergreifenden Darstellung oder in einem anderen Mehrdeutigkeitsfall
offen, bleibt die Entscheidung offen.

## Bindung des Vergleichs

Eine eindeutig nachgewiesene Halte- oder Fortsetzungsverbindung bleibt über die
Grenze des betroffenen Abschnitts erhalten. Die unabhängige Tonhöhenordnung
erfordert eine Überlappung von positiver Dauer und getrennt belegte Linien.
Ein Einsatz am Ende der anderen Note liefert keine Überlappung. Gleichwertige
Ränge und offene Linienbindungen erhalten die bisherige Darstellung.

Eine folgende Spurprobe fixiert Quellereignisse, Dauer, Position und
Sichtbarkeit von Pausen, Halsrichtungen sowie die Reihenfolge der
serialisierten Ereignisse. Sie führt eine vollständige Quittung über Notes,
Pausen, Forwards und gebundene Fortsetzungen derselben Konfliktgruppe. Das
gebundene Referenz- und Vorschau-PDF zeigen die tatsächliche Änderung der
Zielpause. Jeder weitere betroffene Befund wird am zugehörigen Vorkommen
einzeln gemessen. Die Quelle für den gemeinsamen MusicXML/PDF-Ausgang muss
zur Prüfung derselben Fassung gehören.

Eine bessere Summe über alle Pausen, ein angenommener Importversatz ohne
sichtbare Änderung und ein besserer Zielbefund bei neuer fremder Überdeckung
reichen für eine Übernahme nicht aus. Für Abschnittsgrenzen gilt der gleiche
Nachweis wie für die Ereignisse im Inneren.
