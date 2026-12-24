# Entscheidungshoheit im Notensatz

## Regel für neue und umgestellte Ausgabepfade

EtuSchlopf entscheidet über den Notensatz und legt einen verbindlichen Noten- und Layoutstand fest. MuseScore erhält diesen Stand und rendert ihn als PDF. Der Aufruf und der Drucknachweis beziehen sich auf genau die gebundenen Eingabebytes und das zugehörige Ausgabeprofil.

Das Rücklesen des fertigen PDF darf einen Befund melden oder die Ausgabe dieses Stands sperren. Der Befund darf weder eine Änderung am Notensatz noch die Auswahl eines anderen Stands oder einen erneuten Entscheidungsdurchlauf auslösen. Das gilt auch für indirekte Rückflüsse über boolesche Werte, optionale Ergebnisse oder abgeleitete Maßzahlen.

## Balkenstil im direkten H3-Pfad

EtuSchlopf legt die Balkenbreite auf 0,5 Notenlinienabstände und den
Abstand der Balkenmittelachsen auf 0,75 Notenlinienabstände fest. Der
gebundene MuseScore-4.7.5-Direktpfad erhält dieselben Stilwerte bei
seiner PDF-Ausgabe und bei den dazugehörigen Vergleichs-SVGs. Die
abgeleitete Entscheidungsgröße kommt aus diesem Stil.

Ein erfolgreicher, ausschließlich lesender SVG-Export kann innerhalb
desselben EtuSchlopf-Prozesses wiederverwendet werden. Erforderlich sind
identische Quellbytes, identischer Renderer, dieselben Aufrufoptionen
und eine Partitur ohne externe Dokumentressourcen. Der Nachweis zählt
Starts und protokolliert die geordnete Folge der Seiten-Hashes. Die
Ausgabe- und Abnahme-PDFs werden frisch erzeugt.

## Prüfbare Umsetzung

Der neue Ausgabepfad soll seinen festgelegten Notenstand als eingebundenen Eingabetyp annehmen. Der aus dem Renderer zurückgelieferte Ergebnistyp gehört zur Druckprüfung und Veröffentlichung. Eine Negativprobe soll belegen, dass auch ein fehlgeschlagener Drucknachweis keinen anderen Stand rendert oder schreibt.

Die zulässigen Rückkanten im Bestand sind anhand der konkreten Aufrufstellen zu prüfen. Dieses Verzeichnis ist eine erste Bestandsaufnahme. Für einen ausführbaren Kodex müssen die Aufrufkanten bestätigt und gegen den angenommenen Vorgänger verglichen werden. Das Verzeichnis darf bei einer Umstellung nur schrumpfen. Eine Quelltextprüfung ersetzt keine vollständige Analyse indirekter Datenflüsse.

| Bestehender Pfad | Rückmeldung, die noch in eine Auswahl eingeht | Ablösung |
|---|---|---|
| H3. `qualify_mixed_print_groups` in `src/structural_write_authority/h3_mixed_release.rs` | Beobachtete Konturen gehen in die Übernahme von Gruppen und die Prüfung ihrer Kombination ein. | EtuSchlopf belegt die Geometrie vor der Ausgabe. |
| H3-Seitenbeleg. `incumbent_page_scene` im selben Modul | Die Wiederverwendung des Seitenbelegs kann scheitern und auf einzelne gedruckte Prüfstände zurückfallen. | Die intern nachgewiesene Gruppe benötigt keinen gedruckten Vergleichsstand. |
| Native Nebenstimmenpausen. `prepare` und `PreviewTrial::run` in `src/structural_write_authority/native_score_release/placement_plan.rs` | Positionsexporte und SVG-Konturen liefern das Einsatzfeld sowie Nachbarschaft und Abstände für die Lagewahl. | EtuSchlopf belegt das Einsatzfeld, bestimmt die Pausenlage und bindet sie vor dem PDF-Aufruf. |
| Systemplanung. `select_renderer_feasibility_productive_plan` in `src/pipeline_shards/horizontal_layout_global_page_system.rs` | Der bestätigte Rendererplan kann den ursprünglichen Plan ersetzen. | EtuSchlopf entscheidet mit einem eigenen horizontalen Platzmodell. |
| Seitenverdichtung. `run_final_notation_oracle` in `src/structural_write_authority/h3_owner_print_trial.rs` | Physische Druckbelege fließen in die Wahl von Seiten- und Abstandsvarianten ein. | EtuSchlopf entscheidet die Verdichtung vor dem PDF-Aufruf. |

Die bestehenden Nachweise gelten, bis die jeweilige Rückkante mit nachgewiesener Gleichwertigkeit abgelöst ist. Diese Festlegung ändert weder die Zulässigkeit der bestehenden Take-Klassen noch die gebundenen Build-Gates.
