# Kurzübergabe EtuSchlopf · r2272

**Elternstand r2270.** r2269 legt die Schranke fest. r2270 führt die Klickzeit und den Rundungsschutz bei Kopfberührung ein. r2271 ergänzt den gemeinsamen Nachweis exakter Haltedauern. Die bisherige Schätzung bleibt als Rückfall erhalten. Zeitweg und Titel getrennt prüfen. Der Seed schreibt den Anzeigetitel einmal in MusicXML. Projektpfade und Dateistämme bleiben unverändert. Track 0 darf nur eine eindeutige Eröffnungsbezeichnung liefern. Seiten- und Teilkürzel bleiben wörtlich erhalten.

r2272 enthält r2271 und dazu Laufzeit, Projektbindung und Notenbild. Neu im Druckplan sind Regel O (Oktavlinie auf den nötigen Teil), R (Pausen nach dem Metrum), V (Vorschlagsgruppe unter gemeinsamem Balken) und X (übergebundener Anfangston bleibt am oberen Balken). Ein Schlüssel am Zeilen- oder Taktanfang belegt keinen zweiten Platz mehr. Die Tempoangabe steht über den Noten und braucht zwischen ihnen keine eigene Breite. Der Auftakt zählt nicht als Takt. Die Referenz `druck_r2271.json` beschreibt den Stand davor. Druck-XML und PDF weichen deshalb ab, bis eine neue Referenz erstellt ist.

**Tests** Die 18 Kanaltests gegen Tonverlust und beide Integritätsprüfungen der unterschiedlichen Klaviermodelle bleiben erhalten. Die drei mehrdeutigen MIDI-Fälle getrennt vom reinen Zeitversatz auswerten. Bei Änderungen der gemeinsamen MIDI-Module die Sensoridentität erneut prüfen.

**Druckvergleich** Die [Linux-Referenz r2271](../../tools/assistant_diagnostics/druck_r2271.json) umfasst 16 Stücke und 87 Seiten einschließlich der sechs neuen Werktitel. PROGRAMM bezeichnet den eigenen Drucker, MIDI das Eingabeverzeichnis und NEU einen freien Ordner.

```sh
python -B tools/assistant_diagnostics/korpuslauf.py PROGRAMM MIDI NEU
python -B tools/assistant_diagnostics/korpusdiff.py NEU --basis tools/assistant_diagnostics/druck_r2271.json --strikt
```

[Optionen und Grenzen](../../tools/assistant_diagnostics/README.md) · Die Referenz dokumentiert keine Windows-Abnahme. Die acht neu überlangen Hälse und sieben nach außen gerückten Pausen aus r2267 bleiben für einen späteren Satz-Take offen.

**Export** Galerie und Vorschau r2128 bleiben eigenständige Veröffentlichungen. Vor einem GitHub-Abgleich neuere Hinweise und Dateien außerhalb des Take-Bestands erhalten. Die externen Dokumentationsziele sind auf den geprüften Commit festgelegt.

## Gemeinsamer Abschluss r2272

Der übersprungene Diagnosestand ist eingearbeitet. Bei der Prüfung zählt der Projektname im Bericht, der Werktitel bleibt in beiden XML-Dateien gleich. Fehlende Berichte im beauftragten Lauf verhindern eine Erfolgsmeldung. Die sieben Grenzproben prüfen insbesondere den Umbruch dichter Takte und ortsfeste Pausen bei geteilter Stimme. Der Druck verkleinert oder bricht lange Titel um und stellt fehlende Schriftzeichen als Unicode-Codes dar. Die Referenz r2271 bleibt bis zur Annahme erhalten.
