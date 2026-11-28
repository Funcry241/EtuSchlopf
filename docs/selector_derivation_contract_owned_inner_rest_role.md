# Geschriebene Rolle einer gebundenen Innenpause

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
CausalFeature: Der Notationszeit-Owner hat Quellvorkommen, geschriebene Intervalle, Kurs und Cursor vor der ersten Serialisierung gebunden. Damit sind Fortsetzung und Pausenpflicht prüfbar.
CausalFeature: Eine vom Pausenerzeuger geschriebene sichtbare Innenpause besitzt zwei eigene klingende Flanken. Eine Gegenbahn deckt die Pause vollständig. Beide Flanken überlappen eine Gegenstimme jeweils über positive Dauer.
CausalFeature: Genau zwei lokal einstimmige, vollständig belegte Bahnen mit strikt gleichbleibender Rangfolge tragen die gemeinsame Rollenzuordnung in der verbundenen Gruppe samt Pausenflanken.
NonCausalContextExcluded: Werk, Titel, Datei, Aufführung, absolute Takt-, Kurs-, Quell- oder Stimmnummer, absolute Tonhöhe, konkrete Ton- und Rhythmusfolge, Gesamtzahl der Bahnen oder Treffer.

## Fachlicher Befund und Gruppenbildung

Die Klasse umfasst die widersprüchliche Darstellung einer am Stimmplan bereits belegbaren Rolle. Der Stimmplan kann die Rolle vor dem ersten `build_musicxml` bestimmen. Der [Vertrag zur sichtbaren Pausenkontur](selector_derivation_contract_role_bound_rest_band.md) bestimmt das geometrische Ziel. Drucklage und technische Spur dienen der Prüfung der Ausgabe. Der gesonderte Pfad für explizite MIDI-Quellstimmen verwendet seine eigenen Bindungen.

1. Erfasse auf der jeweiligen Notenzeile alle vom Owner gebundenen Bahnen und ihre halboffenen klingenden Intervalle. Ein positiver zeitlicher Schnitt verbindet klingende Träger. Ein gleicher Rand allein erzeugt keine Kante. Eine belegte Fortsetzung verbindet die getragenen Fragmente auch über eine Taktgrenze. Eine Haltekette verlangt dieselbe Quellwurzel und Tonhöhe sowie passende Start-/Stoppmarken und eine lückenlose notierte Folge.
2. Der vorhandene Pausenerzeuger bindet eine Innenpause an das Ende der linken und den Beginn der rechten klingenden Flanke derselben Bahn. Beide Flanken brauchen einen positiven klingenden Schnitt mit der Gegenbahn. Eine einzige Gegenbahn muss das gesamte Pausenintervall lückenlos klingend decken. Nimm beide Flanken, ihre Pause und alle im Pausenintervall oder an den Flanken positiv überlappenden klingenden Träger in dieselbe Komponente auf. Gemeinsame Stille und reine Cursorauffüllung trennen unabhängige Gruppen. Ein zeitgleich beginnender und endender Klangblock zählt für die Vorinventur einmal. Akkordmehrdeutigkeit bleibt im Gruppenbeleg sichtbar.
3. Prüfe die vollständige Belegung beider Bahnen und die lokale Einstimmigkeit erst in dieser Komponente einschließlich ihrer Flanken. Jeder positive klingende Vergleich muss dieselbe strikte Ordnung der beiden Bahnen ergeben. Eine Rangumkehr, Unisono, eine dritte gekoppelte Bahn, eine unklare Quell- oder Haltebindung, ein mehrdeutiger Block oder ein abweichender Rasterträger lassen die Gruppe offen. Eine Anfangs- oder Endlücke ohne beide eigene Flanken trägt keine Innenpausenbindung.
4. Für die obere Rolle gelten die im Ausgabeprofil belegte obere Darstellungsspur, Hälse nach oben und die obere Pausenseite auf der gebundenen Notenzeile. Für die untere Rolle gelten entsprechend untere Darstellungsspur, Hälse nach unten und untere Pausenseite. Ein gebundener Balken oder Hals führt die bereits belegte Rolle mit. Eine neue Balken- oder Halsgruppe erfordert eigenen Fachbeleg. Der Rollenentscheid umfasst Quelle, Fragmente, Kurs, Zeile, Intervalle, Cursor, Sichtbarkeit und beide Flanken. Der vorhandene Stimmplan materialisiert seine Spurprojektion beim ersten Schreiben. Der geprüfte Renderer muss diese Spur tatsächlich konsumieren.

Die vollständige Ausgangsfassung bildet den festen Vergleichsplan. Die Entscheidung lautet belegt, widerlegt oder offen. Nur ein vollständig zulässiger und nach [6.19](MATHEMATIK.md#kapitel-6-19) strikt besser belegter Plan kann die Ausgangsfassung ablösen. Bei Gleichstand, Unvergleichbarkeit, fehlendem Beleg oder Widerspruch gilt die Ausgangsfassung für die gesamte gekoppelte Gruppe mit ihren Cursorabschnitten. Eine zweite Anwendung muss zum selben fachlichen Plan führen.

## Unabhängige synthetische Prüfungen

Der Generator erzeugt zwei eigenständige monophone Bahnen, einen durchklingenden Gegenpart und eine vom Owner geschriebene Pause zwischen zwei getrennten Quellanschlägen. Intervalle, Position, Einsatzreihenfolge und Quellbezeichnungen sind frei wählbar, soweit die oben genannten Bindungen bestehen. Jede Probe vergleicht Rolle, Pause, Flanken und Cursor anhand der jeweiligen Vorkommensabbildung.

| Änderung am Grundfall | Erwartete Entscheidung |
| --- | --- |
| Einheitliche Transposition innerhalb derselben Zeile, metrisch äquivalente Verschiebung oder positive ganzzahlige Skalierung aller Zeiten samt Raster | Gleiche Rolle und dieselbe transformierte Belegung. |
| Quell- und Spuretiketten konsistent umbenennen oder die Speicherreihenfolge unabhängiger Bahnen wechseln, semantische Cursorordnung erhalten | Entsprechende Bindungen bleiben gleich. |
| Unabhängiges Motiv einfügen oder verdoppeln, auch jenseits einer in mehrere Füllstücke geteilten gemeinsamen Stille | Jede Gruppe erhält dieselbe lokale Entscheidung wie allein. |
| Dritte Stimme im selben geschriebenen Abschnitt, zeitlich getrennt und ohne Fortsetzung zur ersten Gruppe, auch mit vorlaufender Cursorauffüllung | Die erste Gruppe behält Rolle, Flanken, Pause und Cursor. |
| Dritte Stimme mit positivem Schnitt an einer Flanke oder nur im gedeckten Pausenintervall | Die gekoppelte Gruppe bleibt offen. |
| Gültige Fortsetzung über die Abschnittsgrenze, alternativ falsche Wurzel, Tonhöhe, Richtung oder zeitlicher Anschluss | Gültige Fragmente tragen die Identität weiter. Der fehlende Nachweis hält die betroffene Gruppe offen. |
| Gekoppelte Rangumkehr, Unisono, mehrdeutiger Akkord, reine Grenzberührung, Lücke in der klingenden Deckung, fehlende eigene Flanke oder abweichender Rasterträger | Kein neuer Rollenplan für den betroffenen Fall. Eine unabhängige Gruppe entscheidet weiter für sich. |

## Transport, Schreibrecht und sichtbare Abnahme

Die Emission quittiert die tatsächlichen Erzeugungsidentitäten. Der gewählte Master, der erste Render vor IR1, IR14 bis IR18, der Master am tatsächlichen Freeze, die späte Closure und E007 lesen jeweils den vorliegenden Träger. Jede Fortsetzung bindet Stufe, Vorgänger, Träger und Cursor. Der kanonische Hash der ausgelesenen Rollenprojektion stimmt über die Grenzen überein. Der Typ des Übergangs und sein ausgeführter Schreibdelta belegen die Kontinuität. Zwei unabhängige, bytegleiche Erzeugungen bilden verschiedene Wurzeln. Eine synthetische Gegenprobe muss das Löschen und identische Neuaufbauen sowie das identische Überschreiben der gebundenen Pause erkennen. Ein unbekannter Übergang hält die Gruppe offen.

IR16, die Konsolidierung und Ergänzung in IR17 sowie die späte Sichtbarkeits-Closure nehmen die gebundene Pause samt Cursorbereich bereits vor der Schreibplanung aus. Die Writer quittieren Plan und tatsächlichen Eingriff. Löschen, Ersetzen, Teilen, Zusammenführen, Wechsel zu Forward und erneutes Schreiben dieser Pause verletzen die Bindung. Wenn IR17 wegen der schon sichtbaren Innenpause seine bisher allein durch deren Fehlen ausgelöste Ergänzung einer ungebundenen Anfangspause auslässt, darf ausschließlich dieser Zwischenunterschied auftreten. Er muss am gelieferten Ende verschwunden sein. Anfangs- und Endlücken erhalten eine eigene fachliche Entscheidung.

Der erste Einfaktorvergleich ändert ausschließlich die genehmigten Stimmwerte der gebundenen Segmente. Die inverse Projektion stellt seine Ausgangsbytes vollständig her. Reihenfolge, Cursor, Notenwerte, Halteketten, Balken und Bogenverläufe bleiben einzeln überprüfbar. Eine zusätzliche materielle Hals- oder Pausenkorrektur verlangt vor der Ausführung ihren eigenen gebundenen Delta im selben Rollenvertrag.

Band A reicht auf beiden Seiten einen lokalen Linienabstand über die äußeren Notenlinien hinaus. Jede bewegte Pausenkontur muss dem Band strikt näher kommen und mindestens 0,50 Linienabstände Freiheit haben. Alle betroffenen Zeichenpaare einschließlich der Nachbarn erfüllen [2.1a](MATHEMATIK.md#kapitel-2-1a) mit Messreserve in tatsächlicher Systemlage. Zugehörige Bogensegmente, Umbrüche und andere geschützte Zeichen gehen in dieselbe Abnahme ein. Bei gleichen Konturen muss eine synthetisch und im A/A-Render nachweisbar neutrale Markierung die Zuordnung auflösen. Ausgabe und Kontrolle umfassen alle tatsächlichen Klassentreffer. Die Zahl der Treffer liefert keine Auswahlbedingung.
