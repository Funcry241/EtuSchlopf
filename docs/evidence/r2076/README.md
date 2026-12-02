# Windows-Prüfbelege für Z1 r2076

Der Windows-Vollkorpuslauf von **EtuSchlopf 0.10.1839 r2076** vom
2. Dezember 2026 lieferte 15 vollständige Projekte und 58 PDF-Seiten in
13 Minuten und 6 Sekunden. Build, Strict Clippy, Strict-Tests und
Vollkorpuslauf endeten mit Exitcode 0. Strict Clippy meldete null
Warnungen. 3.389 Tests bestanden und zehn waren ignoriert. Der Lauf
verwendete Rust 1.98.0 auf `x86_64-pc-windows-msvc` und MuseScore 4.7.5.

## Abnahmekette im Windows-Rastervergleich

Der Vergleich verwendet je Schritt die Windows-PDFs beider Revisionen bei
144 dpi. Eine geänderte Rasterseite kann eine ganze Systemzeile betreffen,
wenn MuseScore den verfügbaren Platz neu verteilt.

| Vergleich | Geänderte PDF-Seiten von 58 | Geänderte Pixel | Abgegrenzter Befund |
| --- | ---: | ---: | --- |
| r2073 → r2074 | 4 | 4.800 | Mozart und Schubert, jeweils Seiten 1–2. Master und Render bleiben bytegleich. |
| r2074 → r2075 | 2 | 73.707 | Chopin p02 Seite 1 und Etüde 10 Seite 6. Der jeweils leere Schlusstakt entfällt in Master und Render. |
| r2075 → r2076 | 29 | 886.532 | Z1 ändert Master und Render von zehn Stücken. Etüde 2 verteilt dieselben fünf Seiten auf 15 Systeme. |

Die PDF-Ausgaben von Bach BWV 847, beiden Chopin-Ausschnitten, Mozart und
Etüde 6 sind im Vergleich r2075 zu r2076 pixelgleich. Der Vergleich zur
älteren Galerie r2067 ist davon getrennt.

## Dauerwahl und native Druckquellen

In Master und Render bestätigt der Abnahmevergleich jeweils 60
Änderungsgruppen mit 81 Halben, die jeweils ein gebundenes Viertelpaar
ersetzen. Ein vorangehender Teil einer Haltekette bleibt erhalten. Bei
Schubert zeigt Takt 5 das Des als Halbe. In Etüde 8 Takt 21 bleibt die
punktierte Cis-Achtel an die Halbe auf Schlag 3 gebunden.

Etüde 2 bleibt fünfseitig. Der vorhandene Layoutplaner verteilt die Ausgabe
auf 15 Systeme. Die Seiten 4 und 5 beginnen nun bei Takt 19 und 25. Die Systemdichte liegt im Bereich des
Basiskorpus. Der grafische Kollisionsaudit im lokalen Vergleich meldete
keinen neuen Befund in den geprüften Kategorien.

Bei Chopin p01, Chopin p02, Mozart und Schubert stammt das PDF aus der
jeweils gebundenen MSCX. Die gezeichneten Pausen bleiben an ihren
vereinbarten Trägern. Der bei Schubert Takt 8 gemessene horizontale Rohwert
weicht um rund 0,00037 Notenlinienabstände ab. Etüde 1 nutzt das
Master-MusicXML als Druckquelle. Die übrigen zehn Stücke nutzen das
Render-MusicXML. Die Galerie verwendet die PDF und die jeweils
tatsächlich verwendete Druckquelle aus demselben Lauf.
[Galerie](../../examples/README.md#notenbilder) ·
[Druckquellen](score-source.tsv) ·
[Galerie-Prüfsummen](score-sha256.txt) ·
[Vier native Druckquellen als Archiv](native-scores.zip)

In Etüde 10 verbinden die konkreten Schreibspuren die vier betroffenen
Tonereignisse in Takt 25, 26 und 43 mit ihren Quellen und Anschlägen bis in
die finale Render-Datei. Der offene Gesamtnachweis zur rhythmischen
Herkunft bleibt ein eigener Befund für R1a. Die Abnahmekriterien und
ihre Ergänzungen stehen in den öffentlichen Notizen #340, #351, #352 und
#354. [PotSchlopf](https://potschlopf.alpinesong8.chatgpt.site/)

## Geprüfter Quellstand und Windows-Download

Das sortierte Inventar bindet alle 2.376 Dateien des angenommenen
Windows-Quellstands einschließlich `Cargo.lock`. Die 2.375 Dateien des
installierten Takes stimmen bytegleich mit den entsprechenden Dateien
des Windows-Quellsnapshots überein. Das Archiv `native-documents.zip`
enthält die Originalfassungen der sieben Dokumente, die der bestehende
Quellrekonstruktionsschritt aus dem angenommenen Stand braucht. Die
GitHub-Dokumentation verwendet ihre öffentlich gepflegten Fassungen.
Der Quellprüfer erstellt das Inventar aus dem bereits veröffentlichten
[r2070-Pfadbestand](../r2070/accepted-source.tsv), den vier in
[accepted-release.json](accepted-release.json) ausgewiesenen Erweiterungen
und den geprüften Dateibytes. Die neu berechnete SHA-256 muss exakt der
unten ausgewiesenen r2076-Inventarprüfsumme entsprechen.
[Originaldokumente für den Quellstand](native-documents.zip)

| Beleg | SHA-256 |
| --- | --- |
| Installierter Z1-Take | `5e979dc887121a6953b6af3813ce0a0488423f05cc34b641cc66899109f867dd` |
| Windows-Annahmebeleg | `5b7a1e75a48fbba88b8918dd4c9bef0d1a366c5cb7f7286f78de20715d96e880` |
| Installierter Windows-Quellsnapshot | `e4a838ef08bce083ec7830a866a9c186996e9feadc580a634ef8bf417396b23b` |
| Sortiertes Quellinventar | `488ec584ee0c3dc9d14c7a10b6c9d2d8245438c0373c17378e3e147309856fb5` |

## Prüfung des veröffentlichten Windows-Pakets

Der [geprüfte Paketlauf](https://github.com/Funcry241/EtuSchlopf/actions/runs/46986351948) baute den
[getesteten Commit](https://github.com/Funcry241/EtuSchlopf/commit/47ee278aee28bfe17848fa43f71e69ce13e4664c) auf
Windows 2025 mit Rust 1.98.0 für x64. Die verpackte EXE erzeugte aus
den drei öffentlich bezogenen Originalpaaren Chopin p01, Chopin p02
und Mozart KV 331 p01 sechs bytegleiche Master- und Render-MusicXML.
Für p02 bestätigte sie zusätzlich die zehn nativen Pausenpositionen
und das PDF aus der erneut geöffneten MSCX. MuseScore 4.7.5 öffnete
separat alle 15 veröffentlichten Druckquellen erneut. Die 58 PDF-Seiten
waren bei 144 dpi pixelgleich zu den Ausgaben der Abnahme.

Der oben dokumentierte Windows-Vollkorpuslauf bleibt der Beleg für
die Erzeugung aller 15 Stücke mit dem angenommenen Quellstand.
[Windows-Download r2076](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2076-windows-preview) ·
[Prüfnachweis zur EXE](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2076-windows-preview/Windows-Pruefnachweis-r2076.json) ·
[SHA-256-Prüfsummen der Downloads](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2076-windows-preview/SHA256SUMS.txt) ·
[Abnahmedaten und SHA-256-Werte](accepted-release.json)
