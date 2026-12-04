# EtuSchlopf

[![Lizenz: MIT](https://img.shields.io/badge/Lizenz-MIT-blue.svg)](../LICENSE)

**EtuSchlopf macht Klaviernoten aus deiner Einspielung.** Aus der MIDI-Datei und der zugehörigen WAV-Aufnahme erstellt EtuSchlopf ein Noten-PDF und MusicXML für die Weiterbearbeitung in MuseScore. Bei frei gespielten Aufnahmen leitet es Takt und Notenwerte aus der Einspielung ab.

[Mathematik-Seite](../docs/MATHEMATIK.md)

## Dein erstes Stück

1. Lade die veröffentlichte **Windows-EXE r2082 für x64** herunter. Für die PDF-Ausgabe brauchst du MuseScore. [EtuSchlopf-Windows-x64-r2082.exe](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2082-windows-preview/EtuSchlopf-Windows-x64-r2082.exe) · [MuseScore](https://musescore.org/de/download)
2. Lege `Mein Stück.mid` und `Mein Stück.wav` in denselben Ordner. Beide Dateien müssen zur selben Einspielung gehören. Zum Ausprobieren kannst du das fertige MIDI/WAV-Paar entpacken. [Startbeispiel r2082 als ZIP](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2082-windows-preview/EtuSchlopf-Beispiel-r2082.zip)
3. Ziehe die MIDI-Datei auf die EXE. Du kannst die EXE auch öffnen und den Pfad zur MIDI eingeben.
4. Öffne im neuen Laufordner unter `EtuSchlopf-Ergebnisse` das PDF. Wenn der Lauf eine `.mscx` erzeugt, öffnest du diese für die editierbare Fassung des PDF-Notensatzes. Für den MusicXML-Austausch nutzt du die `.musicxml` oder die `.render.musicxml`.

Der Ergebnisordner liegt neben der MIDI. EtuSchlopf arbeitet dort mit Kopien der Eingaben. Bei einem Fehler zeigt die Konsole die Meldung. Wenn der Lauf einen Bericht geschrieben hat, findest du ihn im Laufordner als `.result.txt`. [Version und Prüfsummen r2082](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2082-windows-preview) · [Windows-Prüfbelege r2082](../docs/evidence/r2082/README.md)

> **In English:** EtuSchlopf uses a matching MIDI and WAV pair to produce piano sheet music as PDF and MusicXML. The Windows x64 preview uses MuseScore for PDF export. Issues in English are welcome.

## Notenbilder

Die Galerie zeigt 15 Partituren mit 58 Seiten aus dem abgenommenen Windows-Vollkorpus r2082. Vier PDFs sind an editierbare MuseScore-Partituren gebunden. [Alle Notenbilder r2082](../docs/examples/README.md#notenbilder) · [Chopin p02 r2070](../docs/examples/README.md#chopin-p02-unter-windows-r2070) · [Musikquellen](../docs/examples/README.md#quellen-und-rechte)

| Bach · Fuge c-Moll BWV 847 | Chopin · Etüde E-Dur op. 10 Nr. 3 | Schubert · Deutscher Tanz As-Dur D. 783 Nr. 15 |
| --- | --- | --- |
| [![Bach, Fuge c-Moll, r2082](../docs/images/bwv847-fuge-r2082-seite1.png)](../docs/examples/bwv847-fuge-r2082.pdf) | [![Chopin, Etüde E-Dur, p02, r2082](../docs/images/chopin-op10-no3-p02-r2082-seite1.png)](../docs/examples/chopin-op10-no3-p02-r2082.pdf) | [![Schubert, Deutscher Tanz, r2082](../docs/images/schubert-d783-no15-p18-r2082-seite1.png)](../docs/examples/schubert-d783-no15-p18-r2082.pdf) |

## Stand auf main

Der Quellstand ist **r2086 / 0.10.1839**. Der Launcher bündelt die laufbezogenen Ausgaben unter `target/etuschlopf_outputs/`. Nach Übernahme eines Vollkorpus-Takes zeigt `Noten/` pro Stück das PDF und seine Druckquelle. [Aus dem Quellcode starten](../README.md#aus-dem-quellcode-starten) · [Windows-Abnahme r2086](../docs/evidence/r2086/README.md)

Galerie und Windows-Vorschau zeigen den geprüften Stand **r2082**. Der portable Einzelstart speichert seine Ausgaben in `EtuSchlopf-Ergebnisse/`. [Prüfnachweis zur Windows-EXE](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2082-windows-preview/Windows-Pruefnachweis-r2082.json)

EtuSchlopf ist experimentell. Bleiben Einsätze oder Taktgrenzen einer frei gespielten Aufnahme mehrdeutig, kann EtuSchlopf den Lauf abbrechen. Chopins Ballade op. 38 wird separat als Stresstest geführt. [Ballade op. 38](../docs/examples/chopin-op38-p01.md)

## Dokumentation und Beiträge

[Dokumentationswegweiser](../docs/README.md) · [Technische Referenz](../docs/DEVELOPMENT.md) · [Mitmachen](../docs/CONTRIBUTING.md) · [Fehler melden](https://github.com/Funcry241/EtuSchlopf/issues/new?template=01_fehler.md)

Nenne im Fehlerbericht die Version, die Meldung und bei einem Notationsfehler die betroffene Stelle. Ein Notenausschnitt hilft bei der Zuordnung.

## Lizenz

Der Code steht unter der [MIT-Lizenz](../LICENSE). Für Fremdkomponenten und Musikdateien gelten die jeweils ausgewiesenen Rechte. [Fremdlizenzen](../docs/THIRD_PARTY_NOTICES.md) · [Musikquellen und Namensnennung](../docs/examples/README.md#quellen-und-rechte) · [Chopin op. 38](../docs/examples/chopin-op38-p01.md)

<a name="fermate"></a>

<details>
<summary>𝄐 Fermate</summary>

<img src="../docs/images/fermate/am-klavier.jpg" width="260" alt="Ein Fischotter am Klavier blickt über seine Schulter. Seine Pfoten liegen auf den Tasten.">

„Vier Töne verraten dir, wer vor mir hier saß.“ Der Otter rückt auf der Bank ein Stück zur Seite. [Auf dem Notenpult liegt ein Zettel.](../docs/examples/README.md#fermate)

</details>
