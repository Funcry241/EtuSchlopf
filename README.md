# EtuSchlopf

EtuSchlopf macht Klaviernoten aus einer Einspielung. Aus einer passenden
MIDI-Datei und WAV-Aufnahme erzeugt das Rust-Programm ein Noten-PDF, MusicXML
für die Weiterbearbeitung und einen Laufbericht. Bei nachgewiesenen
Pausenkorrekturen kann die PDF-Ausgabe aus einer mitgelieferten, editierbaren
MuseScore-Partitur entstehen.

[Erster Start mit der Windows-EXE](.github/README.md#dein-erstes-stück) ·
[Notenbilder](docs/examples/README.md#notenbilder) ·
[Mathematik-Seite](docs/MATHEMATIK.md)

## Stand der Notenausgabe

Der Windows-Vollkorpus **r2076 / 0.10.1839** umfasst **15 Partituren mit
58 PDF-Seiten**. Für Chopin p01 und p02, Mozart KV 331 und Schuberts
Deutschen Tanz D 783 Nr. 15 bindet der Lauf das PDF an die jeweils zugehörige
editierbare MuseScore-Partitur. [Galerie r2076](docs/examples/README.md#notenbilder) ·
[Windows-Prüfbeleg r2076](docs/evidence/r2076/README.md)

Der Vergleich mit r2075 weist in zehn Stücken 81 Halbe an 60 Stellen nach.
Jede Halbe fasst zwei gebundene Viertel zusammen. In Schubert Takt 5
erscheint das Des als Halbe. In Etüde 8 Takt 21 folgt auf die punktierte
Cis-Achtel eine gebundene Halbe auf der dritten Zählzeit. Belegte klingende
Dauern und äußere Haltebögen bleiben dabei erhalten. Etüde 2 erhält bei
weiterhin fünf Seiten eine neue Systemaufteilung. In Chopin p02 und Etüde
10 entfällt gegenüber r2074 der durch die frühere Zeitplanung entstandene
leere Schlusstakt.
[Diffklassen und Grenzen der Abnahme](docs/evidence/r2076/README.md)

Der Windows-Einzellauf **r2070 / 0.10.1839** belegt die neue Pausenlage in
Chopins Etüde op. 10 Nr. 3, Einspielung p02. In den Takten 4, 13, 16, 21 und
22 korrigiert EtuSchlopf neun Pausen samt einem zugehörigen Punkt. MuseScore
4.7.5 erzeugt das PDF aus der mitgelieferten MSCX-Datei.
[PDF und editierbare Partitur](docs/examples/README.md#chopin-p02-unter-windows-r2070) ·
[Vorher-Nachher-Vergleich](docs/images/forum/chopin-p02-pausenvergleich-r2070.png) ·
[Windows-Prüfbeleg r2070](docs/evidence/r2070/README.md)

EtuSchlopf erhält nachgewiesene lokale Pausen in Nebenstimmen bis zur
Druckausgabe. In Schuberts Deutschem Tanz D. 783 Nr. 15 bleiben zwölf
zusätzliche Viertelpausen sichtbar.

Der frühere Windows-Vollkorpus **r2067 / 0.10.1839** umfasst ebenfalls
15 Partituren mit 58 PDF-Seiten. Gegenüber r2064 sind alle 30 Master- und
Render-MusicXML-Dateien bytegleich und alle 58 PDF-Seiten bei 144 dpi
pixelgleich.

In Chopins Etüde op. 10 Nr. 3 (p02) liegt eine Sechzehntelpause in Takt 12
seit r2064 im Basssystem bei den flankierenden Notenköpfen.
[Notenausschnitt mit Takt 12](docs/images/forum/chopin-p02-takt12-r2067.png)

Die früheren Vergleichsbilder zeigen in Takt 7 die automatische Lage einer
Sechzehntelpause in der oberen Bassstimme. Die Takte 9 und 17 zeigen die
enharmonische Schreibung gebundener Akkordtöne. Die Bildpaare vergleichen
jeweils dieselbe Einspielung. [Pausenlage in Takt 7](docs/images/forum/chopin-p02-takt7-pausenlage-r2063.png) ·
[Schreibweise in den Takten 9 und 17](docs/images/forum/chopin-p02-takte9-17-vorher-nachher-r2063.png)

Der Quellstand ist **r2082 / 0.10.1839**. Die Notenbeispiele und die
veröffentlichte Windows-Vorschau zeigen den geprüften Stand **r2076**.
[Windows-Vorschau r2076](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2076-windows-preview) · [Prüfnachweis zur Windows-EXE](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2076-windows-preview/Windows-Pruefnachweis-r2076.json) ·
[Windows-Vollkorpus r2067](docs/evidence/r2067/README.md) ·
[Mathematik der Nebenstimmenpausen](docs/MATHEMATIK.md#kapitel-6-20)

<a name="dein-erstes-stück"></a>

## Aus dem Quellcode starten

Installiere [Rust 1.98.0 mit Clippy und rustfmt](rust-toolchain.toml) und
[MuseScore](https://musescore.org/de/download) für die PDF-Ausgabe. Lege
`Mein Projekt.mid` und `Mein Projekt.wav` im Projektordner ab. Beide Dateien
müssen zur selben Einspielung gehören.

Führe im Projektordner den passenden Befehl aus.

| Aufgabe | Windows-Aufruf |
| --- | --- |
| Ein Stück verarbeiten | `.\run.cmd "Mein Projekt"` |
| Alle Stücke im Ordner verarbeiten | `.\run.cmd --all` |
| Den Korpuslauf im Browser verfolgen | `.\run.cmd --watch --all` |
| Einen passenden Take einspielen und den Korpus prüfen | `.\run.cmd --take --all` |

Der Launcher koordiniert Build, Strict-Prüfungen und Export. EtuSchlopf Watch
zeigt Fortschritt, Laufzeiten und die Links zu den erzeugten PDFs.

## Vollständige Aufrufreferenz

Die [technische Referenz](docs/DEVELOPMENT.md#vollständige-aufrufreferenz)
enthält alle Launcher- und Programmoptionen, die Renderer-Konfiguration und
Beispiele für Diagnoseaufrufe.

## Ausgaben

Nach einem angenommenen Vollkorpus-Take übernimmt der nächste reguläre
Start den Notenstand. In `Noten/` findest du pro Stück das PDF und genau
die zugehörige Druckquelle als MuseScore-Partitur (`.mscx`) oder MusicXML
(`.musicxml`). Öffne diese Druckquelle, wenn du den gedruckten Satz
bearbeiten möchtest.

Die folgenden Dateien gehören zu den Laufdetails im Quellprojekt.

| Datei | Inhalt |
| --- | --- |
| `Mein Projekt.pdf` | Druckfertige Partitur |
| `Mein Projekt.mscx` | Editierbare Druckquelle bei bestätigter nativer Ausgabe mit MuseScore 4.7.5 |
| `Mein Projekt.render.musicxml` | Für den Notensatz aufbereitete MusicXML-Fassung |
| `Mein Projekt.musicxml` | Musikalischer Master |
| `Mein Projekt.result.txt` | Laufbericht und Prüfbefunde |

Für den Vollkorpus erstellt `--all` zusätzlich `assistant_export_latest.zip`
mit Laufstatus und verfügbaren Prüfbelegen.

## Dokumentation und Beiträge

- [Dokumentationswegweiser](docs/README.md)
- [Änderungsprotokoll](CHANGELOG.md)
- [Beiträge und Fehlerberichte](docs/CONTRIBUTING.md)
- [Sicherheit](docs/SECURITY.md)
- [Umgang miteinander](docs/CODE_OF_CONDUCT.md)
- [Barrierefreiheit](docs/ACCESSIBILITY.md)

## Lizenz

Der eigene EtuSchlopf-Code steht unter der
[MIT-Lizenz](docs/licenses/EtuSchlopf-MIT.txt).
[Fremdlizenzhinweise](docs/THIRD_PARTY_NOTICES.md) ·
[Musikquellen und Rechte](docs/examples/README.md#quellen-und-rechte)
