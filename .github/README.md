# EtuSchlopf

[![Lizenz: MIT](https://img.shields.io/badge/Lizenz-MIT-blue.svg)](../LICENSE)

**EtuSchlopf macht Klaviernoten aus deiner Einspielung.** Das Quellprojekt verarbeitet MIDI-Dateien mit optionaler passender WAV. Es erzeugt Noten-PDFs und MusicXML für die Weiterbearbeitung in MuseScore.

[Mathematik-Seite](../docs/MATHEMATIK.md)

## Dein erstes Stück

Die angebotene portable Windows-Fassung verlangt zu jeder MIDI eine
gleichnamige WAV. Für MIDI allein siehe [Quellprojekt starten](../README.md#aus-dem-quellcode-starten).

1. Lade die veröffentlichte **Windows-EXE r2097 für x64** herunter. Für die PDF-Ausgabe brauchst du MuseScore. [EtuSchlopf-Windows-x64-r2097.exe](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2097-windows-preview/EtuSchlopf-Windows-x64-r2097.exe) · [MuseScore](https://musescore.org/de/download)
2. Lege `Mein Stück.mid` und `Mein Stück.wav` in denselben Ordner. Beide Dateien müssen zur selben Einspielung gehören. Zum Ausprobieren kannst du das synthetisch erzeugte MIDI/WAV-Paar entpacken. [Startbeispiel r2097 als ZIP](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2097-windows-preview/EtuSchlopf-Beispiel-r2097.zip)
3. Ziehe die MIDI-Datei auf die EXE. Du kannst die EXE auch öffnen und den Pfad zur MIDI eingeben.
4. Öffne im neuen Laufordner unter `EtuSchlopf-Ergebnisse` das PDF. Wenn der Lauf eine `.mscx` erzeugt, öffnest du diese für die editierbare Fassung des PDF-Notensatzes. Für den MusicXML-Austausch nutzt du die `.musicxml` oder die `.render.musicxml`.

Der Ergebnisordner liegt neben der MIDI. EtuSchlopf arbeitet dort mit Kopien der Eingaben. Bei einem Fehler zeigt die Konsole die Meldung. Wenn der Lauf einen Bericht geschrieben hat, findest du ihn im Laufordner als `.result.txt`. [Version und Prüfsummen r2097](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2097-windows-preview) · [Windows-Vollkorpus r2097](https://github.com/Funcry241/EtuSchlopf/blob/v0.10.1839-r2097-windows-preview/docs/evidence/r2097/README.md)

> **In English:** The portable Windows x64 preview requires a matching MIDI and WAV pair. It uses MuseScore for PDF export and also produces MusicXML. To use MIDI alone, follow the [source project instructions](../README.md#aus-dem-quellcode-starten). Issues in English are welcome.

## Notenbilder

Die Galerie zeigt 15 Partituren mit 58 Seiten aus dem abgenommenen Windows-Vollkorpus r2097. Vier PDFs sind an editierbare MuseScore-Partituren gebunden. [Alle Notenbilder r2097](../docs/examples/README.md#notenbilder) · [Musikquellen](../docs/examples/README.md#quellen-und-rechte)

| Bach · Fuge c-Moll BWV 847 | Chopin · Etüde E-Dur op. 10 Nr. 3 | Schubert · Deutscher Tanz As-Dur D. 783 Nr. 15 |
| --- | --- | --- |
| [![Bach, Fuge c-Moll, r2097](../docs/images/bwv847-fuge-r2097-seite1.png)](../docs/examples/bwv847-fuge-r2097.pdf) | [![Chopin, Etüde E-Dur, p02, r2097](../docs/images/chopin-op10-no3-p02-r2097-seite1.png)](../docs/examples/chopin-op10-no3-p02-r2097.pdf) | [![Schubert, Deutscher Tanz, r2097](../docs/images/schubert-d783-no15-p18-r2097-seite1.png)](../docs/examples/schubert-d783-no15-p18-r2097.pdf) |

## Stand auf main

Der Quellstand ist **r2109 / 0.10.1839**. Der Launcher bündelt die laufbezogenen Ausgaben unter `target/etuschlopf_outputs/`. Nach Übernahme eines Vollkorpus-Takes zeigt `Noten/` pro Stück das PDF und seine Druckquelle. [Aus dem Quellcode starten](../README.md#aus-dem-quellcode-starten) · [Windows-Abnahme des Quellstands](../docs/DEVELOPMENT.md#windows-abnahme)

Galerie und Windows-Vorschau zeigen den geprüften Stand **r2097**. Der portable Einzelstart speichert seine Ausgaben in `EtuSchlopf-Ergebnisse/`. [Prüfnachweis zur Windows-EXE](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2097-windows-preview/Windows-Pruefnachweis-r2097.json)

EtuSchlopf ist experimentell. Bleiben Einsätze oder Taktgrenzen einer frei gespielten Aufnahme mehrdeutig, kann EtuSchlopf den Lauf abbrechen. Chopins Ballade op. 38 wird separat als Stresstest geführt. [Ballade op. 38](../docs/examples/chopin-op38-p01.md)

## Dokumentation und Beiträge

[Dokumentationswegweiser](../docs/README.md) · [Technische Referenz](../docs/DEVELOPMENT.md) · [Mitmachen](../docs/CONTRIBUTING.md) · [Fehler melden](https://github.com/Funcry241/EtuSchlopf/issues/new?template=01_fehler.md)

Nenne im Fehlerbericht die Version, die Meldung und bei einem Notationsfehler die betroffene Stelle. Ein Notenausschnitt hilft bei der Zuordnung.

## Lizenz

Der Code steht unter der [MIT-Lizenz](../LICENSE). Für Fremdkomponenten und Musikdateien gelten die jeweils ausgewiesenen Rechte. [Fremdlizenzen](../docs/THIRD_PARTY_NOTICES.md) · [Lizenzhinweise zur Windows-Vorschau](../docs/THIRD_PARTY_NOTICES.md#windows-vorschau-r2097-lizenzen) · [Musikquellen und Namensnennung](../docs/examples/README.md#quellen-und-rechte) · [Chopin op. 38](../docs/examples/chopin-op38-p01.md)

<a name="fermate"></a>

<details>
<summary>𝄐 Fermate</summary>

<img src="../docs/images/fermate/am-klavier.jpg" width="260" alt="Ein Fischotter am Klavier blickt über seine Schulter. Seine Pfoten liegen auf den Tasten.">

„Vier Töne verraten dir, wer vor mir hier saß.“ Der Otter rückt auf der Bank ein Stück zur Seite. [Auf dem Notenpult liegt ein Zettel.](../docs/examples/README.md#fermate)

</details>
