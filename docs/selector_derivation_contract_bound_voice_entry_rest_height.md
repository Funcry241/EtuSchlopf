# Höhe sichtbarer Pausen vor einem lokal gebundenen Stimmeinsatz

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
ErrorClassName: bound_voice_entry_rest_contour_outside_role_band
CausalFeature: Eine bereits sichtbare originale Pausengruppe deckt das exakte Anfangsintervall vor dem ersten klingenden Einsatz einer lokal gebundenen Stimme.
CausalFeature: Die vollständige notierte Belegung belegt die Stille dieser Stimme im Anfangsintervall. Eine auf derselben Zeile klingende Gegenstimme und die gleichgerichtete Tonhöhenordnung auf positiver Überlappung belegen die unabhängige Darstellung und die Seite der Pause.
CausalFeature: Eine tatsächliche sichtbare Pausenkontur überschreitet das aus derselben Rolle und demselben Profil unabhängig gebildete Referenzband. Die gebundene Pause bleibt über das Quellvorkommen und den physischen Cursor identifizierbar.
NonCausalContextExcluded: Werk, Aufnahme, Dateiname, Taktnummer, Auftaktposition, konkrete Tonhöhen und Abstände der Töne, Rhythmusfolge, technische Stimmnummer, feste Anzahl von Pausen pro Gruppe und Zahl der Korpustreffer.

## Eintritt und musikalische Rolle

Sei `[m, n)` der physische Takt und `e` der früheste klingende Einsatz der gebundenen lokalen Stimme im Takt. Es gilt `m < e < n`. Die originalen sichtbaren Pausen decken `[m, e)` lückenlos und ohne Überlappung. Verborgener Klang, klingende Haltefragmente und über eine andere Zeile geführte Fragmente derselben Stimme zählen zur Belegung. Eine passende Stimmnummer oder eine ästhetische Deutung der Schlussausgabe ersetzt keine Bindung an den Quellanschlag.

Im Anfangsintervall klingt auf derselben Notenzeile mindestens ein gebundener Abschnitt der unabhängigen Gegenstimme. Die klingenden Abschnitte nach dem Einsatz belegen die Rangordnung beider Stimmen in der gekoppelten Gruppe durch echte, zeitlich positive Überlappung. Zugehörige Haltefragmente behalten ihre Identität. Grenzberührung, Unisono, eine Rangumkehr, eine gekoppelte dritte Stimme oder eine mehrdeutige Übernahme lassen die Seitenbestimmung offen. Unabhängiges Material außerhalb der Gruppe lässt deren Beleg bestehen. Der Eintritt braucht keinen belegten Anschluss an den vorherigen Takt. Eine behauptete Fortsetzung muss jedoch durch die Quellen gedeckt sein, und ein klingendes Fragment derselben Stimme im Anfangsintervall widerspricht der Stille.

Die Definition übernimmt weder die Erzeugung von Pausen noch die Pausenpflicht. Für diese Aufgaben gelten der [Vertrag zum Stimmeinsatz](selector_derivation_contract_written_voice_entry_silence.md) und die [Erhaltung der taktlokal gebundenen Stimme](selector_derivation_contract_bound_local_side_line_rest_custody.md). Für Pausen zwischen zwei eigenen Flanken gilt die [native Innenpausenklasse](selector_derivation_contract_owned_inner_rest_role_native_v1_6.md).

## Konturfehler und Abnahmekriterien

Für jede betroffene sichtbare Pause bestimmt ihre reguläre Pausenglyphe an der unabhängig belegten Standardlage der oberen oder unteren Stimme die Referenzextrema `r_min` und `r_max`. Bei oben positiven lokalen Linienabständen ist `B = [min(−3, r_min), max(3, r_max)]`. Sichtbare Punkte gehören zur Kontur. Referenz und beobachtete Kontur verwenden im selben Layoutzustand dieselbe Schrift, Glyphenform, Notenzeile und Skalierung. Ein belegter Konturpunkt außerhalb von B weist den Fehler nach. Ein Überstand einer bloßen Außenhülle lässt ihn offen.

Eine spätere Umsetzung muss die Entscheidung vor dem ersten MusicXML an die ursprünglichen Pausen und die gekoppelten Tonträger binden. Jede bewegte Pause muss ihren Überstand gegen B strikt verringern und im ungünstigsten zulässigen Satzstand mindestens 0,50 lokale Linienabstände zu jeder relevanten fremden Kontur halten. Für weitere betroffene Zeichenpaare gilt [§2.1a](MATHEMATIK.md#abstandserhalt). Gehören mehrere Pausen oder bewegte Tonträger zur selben Entscheidung, wird die ganze Gruppe gemeinsam geprüft. Zeiten, Pausenwerte, Sichtbarkeit, Cursor, Notenzeilen und die Identität der Träger bleiben erhalten. Für Gleichwertigkeit, Unvergleichbarkeit oder offene Befunde gilt die Ausgangsfassung nach [§6.19](MATHEMATIK.md#kapitel-6-19). Die Schlussausgabe in SVG und PDF bestätigt die belegte Entscheidung.

Stimmreihenfolge, ein nativer Höhenwert und die Übergabe an den Renderer sind mögliche Mittel für die Umsetzung. Die Fehlerdefinition setzt keines davon voraus. Ein Endrender mit ausreichend großem Abstand deckt nur den tatsächlich gerenderten Zustand ab. Der produktive Nachweis muss auch Mitbewegungen von Hälsen, Balken, Bögen und weiteren Nachbarn sowie nachgelagerte Schreiber berücksichtigen.

## Synthetische Fälle für die spätere Umsetzung

Alle Intervalle sind in Vierteln angegeben. Ein Grundfall verwendet den Takt `[0, 3)` mit einer originalen Pause auf `[0, 1)`, einer einsetzenden Nebenstimme auf `[1, 2)` und `[2, 3)` und einer durchgehend tiefer klingenden Gegenstimme. Der außerhalb von B liegende Ausgang und ein eigener freier Kandidat werden am selben Profil konstruiert.

| Fall | Erwartung |
| --- | --- |
| Wechsel von Tonart, technischer Stimmenbezeichnung oder Taktposition bei transportierter Quellen-, Zeit- und Profilbindung | Gleicher Rollen- und Konturbefund nach Zuordnung der Vorkommen. |
| Nebenstimme liegt in allen klingenden Überlappungen unten | Spiegelbildlicher Seitenbefund aus dem Rollenbeleg. |
| Klingendes Haltefragment derselben Stimme im Anfangsintervall | Die Klasse greift wegen fehlender Stille nicht. |
| Die Stimmen berühren sich nur an einer Zeitgrenze, kreuzen sich oder haben eine gekoppelte dritte Stimme | Der Rollenbefund bleibt offen. |
| Zweite unabhängige Kopie des Grundfalls | Beide Gruppen behalten ihre jeweils eigene Entscheidung. |
| Die reguläre Kontur liegt genau am Referenzrand | Die Bandprüfung besteht. |
| Bei zwei gemeinsam betrachteten Pausen ist eine Lage frei und eine unterschreitet mit 0,45 Linienabständen die Schwelle zum Nachbarhals | Der gemeinsame Kandidat scheidet aus. Andere zulässige Lagen bleiben prüfbar. |
| Ein erreichbarer Satzstand mit relevantem Balken oder Bogen hat eine unbelegte Konturlage | Der Vorschlag bleibt offen, bis der Nachweis diesen Zustand abdeckt. |
