# Fehlerklasse für die Halsrichtung einer einstimmigen Druckeinheit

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
ErrorClassName: isolated_printed_rhythmic_unit_stem_conflicts_with_head_geometry
CausalFeature: Ein sichtbarer Einzelkopf, ein vollständiger Akkord oder eine vollständige Primärbalkengruppe bilden mit ihren gebundenen Vorkommen eine gemeinsame rhythmische Druckeinheit.
CausalFeature: Im endgültigen Notensystem der ganzen Einheit ist eine einzige geschriebene Stimme nachgewiesen. Die gedruckten Kopfpositionen ergeben sich aus dem gültigen Schlüssel und der gültigen Oktavlage.
CausalFeature: Der stärker von der Mittellinie entfernte äußerste Kopf bestimmt die Halsrichtung der Einheit. Bei gleichen Extremabständen entscheidet die Mehrheit der einzeln gebundenen sichtbaren Köpfe oberhalb oder unterhalb der Mittellinie.
CausalFeature: Der Kopfbeleg und die tatsächlich gedruckte Richtung sind im selben Ausgabeweg an die vollständige Einheit gebunden. Dort weicht die vorhandene Richtung von der eindeutig bestimmten Zielrichtung ab.
NonCausalContextExcluded: Werk, Titel, Datei, Aufnahme, Taktetikett, Seiten- und Systemnummer, konkrete Tonhöhe, Zahlenwert einer Stimm- oder Quellenidentität, Reihenfolge der Entdeckung und Korpustreffer.

## Einheit und Einstimmigkeit

Die Einheit gehört vollständig zu derselben gedruckten Notenzeile und demselben
System. Ihr Primärbalken umfasst alle gebundenen Mitgliedsanschläge und
zugehörigen Akkordköpfe. Jeder für ihre Entscheidung benötigte Kopf ist an das
tatsächliche Quellvorkommen gebunden. Die Betrachtung der geschriebenen
Stimmbelegung umfasst die ganze Einheit. Eine weitere geschriebene Stimme,
auch mit eigenen Pausenträgern, ein ungelöster Haltebogenanschluss oder eine
offene Vorkommensbindung lassen den Befund offen. Das gilt auch bei
unvollständiger Balkenbindung oder einem Balken über Notenzeilen- oder
Systemgrenzen. Bestehende Entscheidungen aus H1, H2b und geschützte
E053-Einheiten haben Vorrang.

## Richtung und Druckbeleg

Für jeden eindeutigen sichtbaren Kopf ist sein Abstand zur Mittellinie
vorzeichenbehaftet. Oberhalb ist er positiv, unterhalb negativ. Die Summe
aus kleinstem und größtem Abstand ist positiv, wenn der stärkere Ausschlag
nach oben liegt, und bestimmt dann einen Hals nach unten. Eine negative
Summe bestimmt einen Hals nach oben. Bei Summe null entscheidet die Mehrheit
oberhalb beziehungsweise unterhalb entsprechend. Köpfe auf der Mittellinie
zählen für keine Seite. Jeder eindeutige sichtbare Kopf zählt einmal.
Sind beide Anzahlen gleich oder ist eine benötigte Lage offen, bleibt die
bisherige Richtung bestehen.

Ein Befund erfordert die effektiv gedruckte Halsrichtung am gebundenen
Vorkommen. Der Vergleich am tatsächlich gewählten Ausgabeweg bindet den
verwendeten Notentext, den erneut geöffneten nativen Stand, soweit vorhanden,
und die sichtbare Stelle. Ein direkter Master erhält seinen eigenen
Druckbeleg. Gewählte Richtung und tatsächlicher Druck müssen für die gesamte
Einheit übereinstimmen, bevor ein späterer Take eine behobene Abweichung
beansprucht.

Diese Definition enthält die Fehlerklasse und die Nachweisgrenze. Synthetische
Prüfungen einer späteren Umsetzung erzeugen getrennte Einheiten, benennen sie
um und duplizieren sie unabhängig. Jede Entscheidung folgt ihrer eigenen
gebundenen Drucklage.
