# EtuSchlopf

[![Lizenz: MIT](https://img.shields.io/badge/Lizenz-MIT-blue.svg)](../LICENSE)

**EtuSchlopf macht Klaviernoten aus deiner Einspielung.** Aus der MIDI-Datei und der zugehörigen WAV-Aufnahme erstellt EtuSchlopf ein Noten-PDF und MusicXML für die Weiterbearbeitung in MuseScore. Bei frei gespielten Aufnahmen leitet es Takt und Notenwerte aus der Einspielung ab.

## Dein erstes Stück

1. Lade die veröffentlichte **Windows-EXE r2063 für x64** herunter. Für die PDF-Ausgabe brauchst du MuseScore. [EtuSchlopf-Windows-x64-r2063.exe](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2063-windows-preview/EtuSchlopf-Windows-x64-r2063.exe) · [MuseScore](https://musescore.org/de/download)
2. Lege `Mein Stück.mid` und `Mein Stück.wav` in denselben Ordner. Beide Dateien müssen zur selben Einspielung gehören. Zum Ausprobieren kannst du das fertige MIDI/WAV-Paar entpacken. [Startbeispiel r2063 als ZIP](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2063-windows-preview/EtuSchlopf-Beispiel-r2063.zip)
3. Ziehe die MIDI-Datei auf die EXE. Du kannst die EXE auch öffnen und den Pfad zur MIDI eingeben.
4. Öffne im neuen Laufordner unter `EtuSchlopf-Ergebnisse` das PDF. Für die Weiterbearbeitung in MuseScore öffnest du die `.render.musicxml`. Verwendet der PDF-Export direkt den Master, öffnest du die `.musicxml`.

Der Ergebnisordner liegt neben der MIDI. EtuSchlopf arbeitet dort mit Kopien der Eingaben. Bei einem Fehler zeigt die Konsole die Meldung. Wenn der Lauf einen Bericht geschrieben hat, findest du ihn im Laufordner als `.result.txt`. [Version und Prüfsummen r2063](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2063-windows-preview) · [Windows-Prüfbelege r2063](../docs/evidence/r2063/README.md)

> **In English:** EtuSchlopf uses a matching MIDI and WAV pair to produce piano sheet music as PDF and MusicXML. The Windows x64 preview uses MuseScore for PDF export. Issues in English are welcome.

## Notenbilder

Die Galerie enthält alle 15 Partituren aus dem abgenommenen Windows-Vollkorpus r2067. [Alle Notenbilder r2067](../docs/examples/README.md#notenbilder) · [Musikquellen](../docs/examples/README.md#quellen-und-rechte)

| Bach · Fuge c-Moll BWV 847 | Chopin · Etüde E-Dur op. 10 Nr. 3 | Schubert · Deutscher Tanz As-Dur D. 783 Nr. 15 |
| --- | --- | --- |
| [![Bach, Fuge c-Moll, r2067](../docs/images/bwv847-fuge-r2067-ausschnitt.png)](../docs/examples/bwv847-fuge-r2067.pdf) | [![Chopin, Etüde E-Dur, r2067](../docs/images/chopin-op10-no3-p01-r2067-ausschnitt.png)](../docs/examples/chopin-op10-no3-p01-r2067.pdf) | [![Schubert, Deutscher Tanz, r2067](../docs/images/schubert-d783-no15-p18-r2067-ausschnitt.png)](../docs/examples/schubert-d783-no15-p18-r2067.pdf) |

## Stand auf main

Unter Windows wurde **r2067 / 0.10.1839** mit 15 Partituren und 58 PDF-Seiten abgenommen. Seit r2064 liegt in Chopins Etüde op. 10 Nr. 3 (p02) eine Sechzehntelpause in Takt 12 im Basssystem bei den flankierenden Notenköpfen. Der Vergleich r2067 gegen r2064 bestätigt alle 30 Master- und Render-MusicXML-Dateien und alle 58 Seitenbilder. [Windows-Prüfbelege](../docs/evidence/r2067/README.md) · [Mathematik der Nebenstimmenpausen](../docs/MATHEMATIK.md#kapitel-6-20)

EtuSchlopf ist experimentell. Bleiben Einsätze oder Taktgrenzen einer frei gespielten Aufnahme mehrdeutig, kann EtuSchlopf den Lauf abbrechen. Chopins Ballade op. 38 wird separat als Stresstest geführt. [Ballade op. 38](../docs/examples/chopin-op38-p01.md)

## Dokumentation und Beiträge

[Dokumentationswegweiser](../docs/README.md) · [Technische Referenz](../docs/DEVELOPMENT.md) · [Mitmachen](../docs/CONTRIBUTING.md) · [Fehler melden](https://github.com/Funcry241/EtuSchlopf/issues/new?template=01_fehler.md)

Nenne im Fehlerbericht die Version, die Meldung und bei einem Notationsfehler die betroffene Stelle. Ein Notenausschnitt hilft bei der Zuordnung.

## Lizenz

Der Code steht unter der [MIT-Lizenz](../LICENSE). Für Fremdkomponenten und Musikdateien gelten die jeweils ausgewiesenen Rechte. [Fremdlizenzen](../docs/THIRD_PARTY_NOTICES.md) · [Musikquellen und Namensnennung](../docs/examples/README.md#quellen-und-rechte) · [Chopin op. 38](../docs/examples/chopin-op38-p01.md)
