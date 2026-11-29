# Sichtbare Randpause einer fortgesetzten Linie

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
ErrorClassName: elision_of_visible_rest_at_bound_cross_barline_course_gap
CausalFeature: individually bound adjacent sounding occurrences of the same musical line enclose positive silence in absolute written time, with one occurrence in the neighboring physical measure
CausalFeature: the authorized rhythmic coverage includes the whole gap and the exact visibility and staff duty for the affected proper measure-edge interval
CausalFeature: the complete lineage-bound account includes all sounding occurrences of the line throughout the gap, including hidden occurrences and occurrences on other staves
CausalFeature: the current visible rest carriers represent the affected measure-edge interval and an elision would leave a positive part of the same duty without equivalent visible representation
NonCausalContextExcluded: work, performance, file, printed measure number, numeric voice, track ID, register, exact pitches and durations, occurrence counts and corpus frequency

## Linienbeleg und Intervall

Die Zeitkoordinaten sind exakte rationale Werte auf der geschriebenen Zeitachse des Parts. Für einen physischen Takt $M=[m_0,m_1)$ stammen die Grenzen aus dem metrischen Plan einschließlich eines gegebenenfalls belegten Auftakts. Die klingenden Vorkommen $l$ und $r$ derselben Linie $\lambda$ sind direkt aufeinanderfolgende, individuell gebundene Träger der Stille dazwischen. Die Grenzen $e(l)$ und $s(r)$ sind das geschriebene Ende links und der geschriebene Einsatz rechts.

```math
e(l)<s(r),\qquad G=[e(l),s(r)),\qquad J=G\cap M.
```

Zur Randklasse gehört ein positives $J$, das einen echten Teil von $M$ bildet und genau einen seiner beiden Ränder erreicht. Beim Anfang liegt die linke klingende Flanke im unmittelbar vorherigen Takt, beim Ende die rechte im unmittelbar folgenden Takt. Die andere Flanke liegt in $M$. Das Ende der linken oder der Beginn der rechten Flanke darf genau auf dem Taktstrich liegen. Liegt ein positiver Teil von $G$ in beiden Takten, gilt die jeweilige metrische Teilgrenze für jeden Teil. Die Pflicht wird auf der gemeinsamen Zeitachse als zusammenhängender Beleg geprüft. [Zeitgliederung](MATHEMATIK.md#kapitel-3-3)

Die musikalische Zuständigkeit stammt aus einer bereits autorisierten, mit beiden Quellvorkommen verbundenen Linie und umfasst $G$ mit derselben Kursidentität. Eine ausdrücklich gebundene Quellstimme mit exakten aktiven Flankengrenzen liefert einen möglichen Zeugen. Ein erzwungener Anschluss im Modell braucht eine vollständige zulässige Bindung sowie den vollständigen Ausschluss von Kursende, Neueinsatz und anderer Linienzuordnung im selben Modell. Dazu gehören die gebundene rhythmische Deckung für $G$ und die Sichtbarkeits- und Zeilenentscheidung für $J$. Ein zulässiger Gegenplan oder eine unvollständige Suche ergibt „kein Nachweis“. Eine gleiche technische Spur ist erst ein Ausgabemerkmal. [Erzwungene Fortsetzung](MATHEMATIK.md#kapitel-6-4) · [Linie, Rolle und Spur](MATHEMATIK.md#kapitel-6-19) · [Kurslebensdauer](owned_rhythmic_course_lifecycle_contract_v1.md) · [Belegte Ursprungslücke](selector_derivation_contract_source_bound_rest_visibility.md)

Die vollständige Belegung von $\lambda$ über alle Notenzeilen entscheidet über ihre Stille in $G$. Ein verborgenes klingendes Fragment oder eine gebundene Haltekette mit positivem Schnitt belegt dort Klang. Ein neuer Anschlag derselben Höhe trägt seine eigene Quellidentität und braucht eine eigenständige Linienbindung. Klingende Belegung einer anderen Linie ist mit der Stille der betroffenen Linie vereinbar. Ungeklärte Quell- oder Zeitbelegung ergibt „kein Nachweis“. [Quellzeit und Pausen](MATHEMATIK.md#kapitel-7) · [Gebundener Pausenkontext](canonical_rest_context_contract_v1.md)

## Fehlerklasse

Die bereits sichtbaren Pausenträger der Linie auf ihrer belegten Zeile zerlegen $J$ vor dem Eingriff lückenlos und überschneidungsfrei. $V$ sei die zeitliche Vereinigung der sichtbaren, gleichwertig gebundenen Träger für diese Pflicht. Der Fehler liegt vor, wenn der Eingriff einen positiven Teil von $J$ aus $V$ entfernt. Ein Forward kann dieselbe Cursorzeit tragen. Die Fehlerprüfung verwendet dafür die Länge von $J \setminus V_{\mathrm{nach}}$. Eine äquivalente sichtbare Umnotierung deckt weiterhin ganz $J$ ab und unterliegt den eigenen Herkunfts- und Cursorbelegen. [Erhalt sichtbarer Pausen](selector_derivation_contract_visible_rest_elision_rhythmic_obligation.md)

Für neue sichtbare Pausen gilt die bereits festgelegte Begründung über autorisierte Deckung, vollständige Belegung und metrische Realisierung. Eigenständige Stimmeinsätze behalten ihren eigenen Pausenvertrag. Die Randklasse entscheidet über den belegten Erhalt vorhandener sichtbarer Träger. Kursdeckung und Kursgrenzen stammen jeweils aus dem eigenen Owner-Beleg. [Gebundener Pausenkontext](canonical_rest_context_contract_v1.md) · [Metrischer Stimmeinsatz](selector_derivation_contract_written_voice_entry_silence.md)

## Synthetische Gegenproben für die spätere Umsetzung

Einheiten sind Viertel. Die Fälle verwenden die benachbarten Fenster $[0,3)$ und $[3,7)$ und eine vorab autorisierte Linie. Variation von Metrum, Raster, Zeile und Quellbezeichner erhält die Entscheidung, soweit die Belege entsprechend transportiert werden.

| Fall | Erwartung |
| --- | --- |
| Links klingt $[1,2)$, rechts $[3,4)$. Eine sichtbare Pause belegt $[2,3)$. | Ein Forward an ihrer Stelle lässt eine Endpause am Taktrand fehlen. |
| Links klingt $[2,3)$, rechts $[4,5)$. Eine sichtbare Pause belegt $[3,4)$. | Ein Forward an ihrer Stelle lässt eine Anfangspause am Taktrand fehlen. |
| Links klingt $[1,2)$, rechts $[4,5)$. Sichtbare Pausen belegen $[2,3)$ und $[3,4)$. | Beide metrischen Teile zählen zur Pflicht. Die fehlende Hälfte bleibt trotz korrekter Gesamtcursorzeit erkennbar. |
| Ein Eingriff zerlegt $[2,3)$ in zwei weiterhin sichtbare, exakt gebundene Teilintervalle. | Die Sichtbarkeitsprüfung besteht. Herkunft und Cursor unterliegen ihren eigenen Belegen. |
| Gleiche Zeit, Tonhöhe und Spur wie im Positivfall, der rechte Quellanschlag gehört aber nachweislich zu einer anderen Linie. | Die Randklasse ist widerlegt. Eine eventuell bestehende andere Pausenpflicht folgt ihrem eigenen Vertrag. |
| Ein vollständig zulässiger Gegenplan verbindet den rechten Einsatz mit einer anderen Linie oder lässt die linke Linie enden. | Der Linienbeleg bleibt offen. |
| Eine gebundene Haltekette derselben Linie belegt die fragliche Zeit, etwa über einen Zeilenwechsel oder mit verborgenem Fragment. | Der entsprechende Stillebefund ist widerlegt. |
| Ein unabhängiger zweiter Fall kommt hinzu oder technische Spurbezeichner werden vertauscht. | Jeder Fall behält seine lokale Entscheidung bei entsprechend transportierter Bindung. |

Die spätere Umsetzung prüft die Pflicht am Pausen-Owner und liest ihre tatsächliche Fortsetzung bis zur gewählten Ausgabe zurück. Bei einem offenen Befund gilt der bestehende Satzpfad für die betroffene Gruppe. Die Fälle im Korpus dienen anschließend der Messung der eingefrorenen Klasse.
