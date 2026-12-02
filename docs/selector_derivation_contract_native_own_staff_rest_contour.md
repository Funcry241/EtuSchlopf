# Kontur sichtbarer Klavierpausen auf der eigenen Notenzeile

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
ErrorClassName: native_visible_rest_outline_outside_own_staff_band
CausalFeature: Eine originale sichtbare Klavierpause bindet eindeutig an dieselbe Notenzeile, Stimme, notierte Dauer und physische Zeitposition in der notierten Quelle und im beobachteten Satz.
CausalFeature: Ein belegter Druckpunkt des vollständigen Pausenumrisses einschließlich Punktierung überschreitet das im selben Layoutzustand unabhängig bestimmte Band der eigenen Notenzeile.
CausalFeature: Ein örtliches Einsatzfeld begrenzt die waagerechte Lage aus der gebundenen Zeitposition und den nachgewiesenen Nachbarpositionen.
NonCausalContextExcluded: Werk, Komponist, Dateiname, Projekt, Einspielung, Taktnummer, absolute Tonhöhe, technische Spurnummer, feste Anzahl unabhängiger Fälle und die Erreichbarkeit einer bestimmten Ziellage.

## Fehlerbefund

Der Befund betrifft sichtbare Viertel-, Achtel- und Sechzehntelpausen im
Klaviersatz, einschließlich ihrer regulären sichtbaren Punkte. Die Bindung
verfolgt das notierte Vorkommen zur tatsächlich gezeichneten Pause auf ihrer
eigenen Notenzeile. Die physische Zeitposition im System, die notierte Dauer,
die Stimme sowie der Beleg der Vollständigkeit des Druckbilds gehören zur
Bindung. Können zwei gedruckte Zeichen demselben Vorkommen entsprechen, bleibt
die Zuordnung offen.

Die fünf tatsächlich gezeichneten Linien, ihr lokaler Abstand und das
gebundene Satzprofil bestimmen das Prüfband vor der Auswertung einer
möglichen Verschiebung. Ausgang und Probe verwenden für dasselbe Vorkommen im
selben Layoutzustand dasselbe Band. Die vollständige Kontur umfasst Hauptglyphe,
Häkchen, Schweif und alle sichtbaren Punkte mit ihrer tatsächlichen
Transformation. Gleichheit am Bandrand besteht die Prüfung. Erst ein belegter
Druckpunkt jenseits eines Bandrands weist den Überstand nach. Eine überstehende
äußere Hülle mit unbekannten tatsächlichen Extremwerten lässt den Befund
offen.

Das örtliche Einsatzfeld folgt aus der horizontalen Lage der gebundenen
Zeitposition und ihren nachgewiesenen Grenzen zu anderen Zeitpositionen im
betreffenden System. Eine Satzposition für das eindeutig gebundene Vorkommen
muss den vollständigen Umriss in diesem Feld halten. Für die spätere Freigabe
sind ebenfalls die nötige Freiheit gegenüber fremden Konturen und die stabile
Geometrie der übrigen Zeichen im selben Layoutzustand nachzuweisen. Das
Vorliegen des Überstands hängt allein an Bindung und Kontur und gilt auch ohne
eine belegte Ausweichlage.

## Neutrale Prüffälle

| Ausgang | Befund |
| --- | --- |
| Die Hauptglyphe liegt im Band, ein tatsächlich gezeichneter Punkt liegt außerhalb. | Überstand der punktierten Pause. |
| Der vollständige Druckumriss erreicht den Bandrand. | Bandprüfung bestanden. |
| Nur eine konservative äußere Hülle ragt über den Rand, die Extremwerte der Druckkontur bleiben offen. | Konturbefund offen. |
| Eine Lage mit vollständiger Banddeckung läge außerhalb des belegten Einsatzfelds oder verletzte einen fremden Abstand. | Der Konturfehler ist belegt, diese Lage scheidet aus. |
| Eine zweite, geometrisch unabhängige Kopie entsteht in einem anderen System. | Jede Kopie behält ihren eigenen Kontur- und Lagebefund. |
