# Native Höhe gebundener kurzer Innenpausen · Fehlerklassendefinition 1.6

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
CausalFeature: Zwei örtlich belegte Bahnen mit gebundener Rolle, eigenen Pausenflanken und vollständiger klingender Gegenabdeckung bestimmen dieselbe Pause vor der ersten Serialisierung und in der Ausgabe.
CausalFeature: Die sichtbare Kontur der kurzen Pause auf der gebundenen Notenzeile überschreitet ihr unabhängig aus der regulären Standardlage bestimmtes Konturband. Band und Kontur gehören zu demselben Layoutzustand.
CausalFeature: Für die erste native Klasse bestimmt die reguläre Pausenglyphe ohne eigene Hilfslinie außerhalb einer Balkengruppe mit einem Gegenakkord im selben Segment die Geometrie. Die native Höhe der betreffenden Pause ist über ihr eigenes Vorkommen nachweisbar.
NonCausalContextExcluded: Werk, Aufnahme, Dateiname, Taktzahl, absolute Tonhöhe, konkrete Ton- und Rhythmusfolge, technische Spur- oder Stimmnummer, Quell-ID als Auswahlbedingung und Zahl beobachteter Fälle.

## Gegenstand und Rollenbeleg

Fassung 1.6 konkretisiert das geometrische Ziel des [Rollenvertrags r2036](selector_derivation_contract_owned_inner_rest_role.md) für die erste native Pausenklasse. Dessen Rollenbeweis, Gruppenbildung, Bindung und Schutz der Ausgangsfassung gelten auch hier. Diese Fassung verwendet Band B für diese Klasse. Das [feste Band A](selector_derivation_contract_role_bound_rest_band.md) bleibt Bezug für den bisherigen Messwert und für die übrigen Klassen.

Die Klasse betrifft eine kurze sichtbare Innenpause mit regulärer Glyphe ohne eigene Hilfslinie auf einer fünfzeiligen Notenzeile. Sie liegt außerhalb jeder Balkengruppe. Im selben Segment klingt auf derselben Notenzeile ein Gegenakkord. Dazu zählt ein einzelner Kopf als Akkord mit einem Ton. Die eigene Pause liegt zwischen zwei belegten Flanken. Beide Flanken haben positive klingende Überlappung mit derselben Gegenbahn, die das Pausenintervall lückenlos deckt. Die Rolle folgt aus dem gebundenen Stimmplan. Dazu gehören die notierten halboffenen Intervalle, belegte Haltefortsetzungen, Quellvorkommen, Notenzeile und Cursor. Es gibt genau zwei belegte Bahnen in der gekoppelten Gruppe einschließlich ihrer Flanken. Eine unabhängige dritte Bahn außerhalb der Gruppe lässt diesen Beleg bestehen. Eine gekoppelte dritte Bahn, Kreuzung, Unisono oder eine offene Quell-, Flanken- oder Cursorbindung lässt die Gruppe offen.

Ganze und halbe Pausen, eigene Balkenpausen und Sonderprofile erfordern eine eigene Herleitung. Ein Balken eines Nachbarzeichens gehört weiterhin zur Paarprüfung.

## Festes Referenzband und Konturbefund

Die lokale Einheit ist der Linienabstand. Die Mittellinie hat Höhe null. Positive Werte weisen nach oben. Anker der Pause ist der Ursprung ihrer Hauptglyphe. Bei nach unten zunehmendem Seitenwert gilt `h = (y_Mitte − y_Ursprung) / s`. Die reguläre Standardhöhe folgt aus der belegten Rolle und dem vorab gebundenen Satzprofil. Sie liegt bei ±1, im Profil mit `multiVoiceRestTwoSpaceOffset` bei ±2. Individuelle Versätze und Kollisionen gehen in den Ausgangs- oder Kandidatenzustand ein.

Für das betrachtete Quellvorkommen bestimmt der vollständige sichtbare Referenzumriss an dieser Standardhöhe die belegten Extremwerte `r_min` und `r_max`. Pausenwert, Glyphenvariante, tatsächliche Schrift, Sichtbarkeit, Maßstab, Notenzeile und reguläre Punktlagen gehören zur Bindung. Häkchen, Schweif und alle sichtbaren Punkte zählen mit. Das kleinste geschlossene Intervall, das A und die Referenzkontur umfasst, ist

```text
A = [−3, +3]
B = [min(−3, r_min), max(+3, r_max)]
```

Jeder erreichbare Layoutzustand bindet seine eigene Referenz, Transformation und tatsächliche Kontur. Innerhalb desselben Zustands und Quellvorkommens gilt dasselbe B für den Ausgang, das Ziel, alle Gegenpläne und alle vier Anker. Eine zusätzliche Breite braucht belegte Referenzextrema. Eine äußere Hülle mit unsicheren Extremwerten oder ein Rand aus einem anderen Layoutzustand kann sie nicht begründen.

Liegt die vollständig belegte Kontur oder ihre garantierte äußere Hülle in B, besteht die Bandprüfung einschließlich Gleichheit. Ein belegter Konturpunkt außerhalb von B beweist den Überstand. Eine äußere Hülle, die allein über B hinausragt, lässt die Prüfung offen. Für eine Kontur mit belegten Extrema `c_min` und `c_max` beträgt der Überstand über ein Intervall `[l, u]` genau `max(0, l − c_min, c_max − u)`. Der Bericht weist die Überstände über A und B aus. Für eine bewegte Pause muss der Konturbefund gegen B strikt besser werden. Zwei Überstände von null ergeben keinen Bandgewinn.

## Nachweisgrenzen für einen späteren Höhenentscheid

Der Owner entscheidet vor der ersten MusicXML-Ausgabe. Der Suchraum besteht auf der eigenen Seite aus den vier Ankerhöhen mit Betrag 0,5, 1, 1,5 und 2. Maßgeblich ist zuerst der Abstand zur Standardhöhe. Bei gleicher Entfernung hat die weiter außen liegende Höhe Vorrang.

| Standardhöhe | Prüfungsfolge auf derselben Seite |
| --- | --- |
| +1 oder −1 | +1, +1,5, +0,5, +2 beziehungsweise −1, −1,5, −0,5, −2 |
| +2 oder −2 | +2, +1,5, +1, +0,5 beziehungsweise −2, −1,5, −1, −0,5 |

Eine Höhe kommt erst in Betracht, wenn sie vollständig zulässig ist und alle vorrangigen Höhen nachweislich ausscheiden. Eine vorrangige offene Höhe hält die Wahl offen. Eine nachrangige offene Höhe hindert eine bereits belegte Wahl bei sonst gleichen Befunden nicht. Die Übernahme des Plans setzt den strikten Zielgewinn bei Erhalt der übrigen Befunde gegenüber jedem zulässigen Gegenplan einschließlich des Ausgangs nach [§6.19](MATHEMATIK.md#kapitel-6-19) voraus.

Für die vollständige Pausenkontur einschließlich Punkten gilt gegenüber jeder relevanten fremden Kontur mindestens 0,50 lokale Linienabstände Freiheit. Dazu gehören Köpfe, Hälse, Haupt- und Teilbalken, Bögen, Punkte, Dynamik, Fingersätze und fremde Hilfslinien. Die übrigen betroffenen Paare und jedes begründet ausgeschlossene Paar folgen [§2.1a](MATHEMATIK.md#abstandserhalt). Paare eines mitbewegten Nachbarn mit dritten Zeichen gehören dazu. Für garantierte Außenhüllen mit nichtnegativen Achsenlücken `g_x` und `g_y` und sicherer oberer Schranke `s_plus > 0` genügt `4 (g_x² + g_y²) ≥ s_plus²`. Hüllen erfassen Strichstärke, Rundung, Transformation, Maßstab und Punktierung. Bei unbelegter horizontaler Trennung gilt konservativ `g_x = 0`. Ein unter 0,50 liegender unterer Schätzwert hält die Prüfung offen. Eine belegte tatsächliche Unterschreitung schließt die jeweilige Lage aus.

Der Nachweis deckt alle gemeinsam erreichbaren Profil- und Layoutzustände ab, einschließlich relativer Systemlage und Lage der Nachbarn. MuseScore Studio 4.7.5 ist an Commit `3654226c2e99289916916953a98e585a3d3b315a` zu binden. Der ausführbare Windows-Renderer braucht den Hash der EXE aus dem anhand der offiziellen Prüfliste verifizierten Releasepaket oder aus einem reproduzierbaren Build dieses Commits. Schrift und tatsächliche Glyphe, Stil, lokaler Maßstab, Sichtbarkeit und relative Systemlage gehören zum selben Profil. Zu jedem erreichbaren Codepfad der Grundlage, Kollision, Ausrichtung, Glyphenwahl und Nachbargeometrie gehören eine Eintrittsbedingung und sichere Schranken. Gemeinsame Schranken müssen alle erreichbaren Zustände erfassen.

Fehlt ein erforderlicher Messpfad für einen relevanten Nachbarn oder bleibt die Geometrie offen, meldet der Owner vor dem ersten MusicXML genau einmal „kein Nachweis“ für die Gruppe. Der Bericht nennt die konkrete Lücke einschließlich der relevanten Nachbarklasse. Die Gruppe behält ihre Ausgangsfassung und der Export läuft weiter. Belegte Ausschlüsse einzelner Paare nach §2.1a bleiben verwendbar. Ein geometrischer Gegenbeweis für eine einzelne Höhe reicht für den Ausschluss der Gruppe erst mit einer Entscheidung über die übrigen Höhen.

## Gebundene Ausgabe

Die Entscheidung bindet Sollhöhe und tatsächliche native Grundhöhe einschließlich Stimmenversatz an dieselbe ursprüngliche, ungeteilte Pause. Der MSCX-Schreiber überträgt die Differenz mit belegter Richtung und Einheit und setzt an dieser Pause `autoplace=0` und `alignWithOtherRests=0`. Die Bindung schließt indirekte Mitbewegung durch zusammengeführte Pausen aus und weist genau eine vertikale Endlage nach. Die Herkunft der Pause und ihrer gekoppelten Träger bleibt auf dem Schreibweg bis zum tatsächlichen Renderer nachprüfbar.

Der Schlussrender bestätigt Lage, vollständige Kontur und Abstände im ausgelieferten SVG und PDF derselben gebundenen MSCX mit demselben Profil. Eine SVG-Messung trägt die Aussage zum PDF bei belegter Geometrieentsprechung der konkreten PDF-Ausgabe. Markierte und unmarkierte Ausgaben stimmen geometrisch überein. Eine Abweichung sperrt die Freigabe der betreffenden Änderung. Die Schlussprüfung meldet sie lesend. Die native Lagegarantie setzt die MSCX-Bindung voraus.

## Neutrale Prüfbeispiele

| Fall | Erwartung |
| --- | --- |
| Unpunktierte Leland-Sechzehntelpause im Referenzmaßstab. Ihre Extrema relativ zum Ursprung sind −507/250 und +204/250. Untere Standardhöhe −1. | Referenzkontur [−3,028, −0,184], A-Überstand 0,028 und B = [−3,028, +3]. Die Standardlage besteht am Rand. Die tieferen Anker −1,5 und −2 überschreiten denselben Rand um 0,50 bzw. 1,00. Ursprung und Umrissmitte ergeben verschiedene Höhen. |
| Unpunktierte Leland-Achtelpause unten mit Referenztiefpunkt −2,020. | B bleibt [−3, +3]. Bei Anker −2 überschreitet die belegte Kontur den unteren Rand um 0,020. |
| Eine punktierte Kandidatenpause hält B mit ihrer Hauptglyphe ein. Ein sichtbarer Punkt liegt 0,10 unter dem unteren Rand. | Der belegte Punkt schließt die Lage aus. Überschreitet allein eine äußere Hülle den Rand, bleibt die Lage offen. |
| Zwei mögliche Layoutzustände bestimmen die unteren B-Ränder −3,20 und −3,00. Der Kandidatenrand ist jeweils −3,10. | Der erste Bandvergleich besteht, der zweite scheidet aus. Der breitere Rand des ersten Zustands gilt ausschließlich dort. |
| Ausgang und Ziel liegen innerhalb desselben B. Eine der Konturen ragt über A hinaus. | Beide B-Überstände sind null. Der A-Überstand liefert keinen strikten B-Gewinn. |
| Standardhöhe +1 ist offen, +1,5 zulässig. Im Gegenfall ist +1 ausgeschlossen, +1,5 zulässig und +0,5 offen. | Im ersten Fall bleibt die Wahl offen. Im zweiten Fall gewinnt +1,5, sofern der Gesamtplan den strikten Vergleich besteht. |
| Garantierte Achsenlücken 0,30 und 0,40 bei `s_plus = 1`. | Die Abstandsschranke ist exakt 0,50 und besteht. |
| Garantierte Lücke 0,60 bei `s_plus = 1,25`, alternativ tatsächlich belegter Fremdabstand 0,45. | Die Untergrenze 0,48 lässt den Fall offen. Der tatsächliche Abstand 0,45 schließt die jeweilige Höhe aus. |
| Derselbe neutral konstruierte Rollenfall mit relevantem Fingersatz, dessen Abstand unbelegt ist. | Genau eine Meldung „kein Nachweis“ für die Gruppe. Die Ausgangsfassung erreicht die Ausgabe. |
| Transposition unter demselben Profil, metrische Verschiebung, gleichmäßige positive Zeitstreckung, Umbenennung und unabhängige Verdopplung. | Rollen- und Geometrieentscheidungen bleiben nach Abbildung der Vorkommen gleich, soweit ihre kausalen Profil-, Zeit- und Geometriebedingungen gleich bleiben. |

[Geometrievertrag 1.6 mit Profilherleitung, Schriftbindung und neutralen Rechenbelegen](https://chatgpt.com/library?file_id=libfile_4fbf509c233c8191ad30400cc97d7a8c&account_id=personal) · [MuseScore-Quellstand](https://github.com/musescore/MuseScore/tree/3654226c2e99289916916953a98e585a3d3b315a)
