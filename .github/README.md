# EtuSchlopf

[![Lizenz: MIT](https://img.shields.io/badge/Lizenz-MIT-blue.svg)](../LICENSE)

**EtuSchlopf macht Klaviernoten aus MIDI.** Das Programm verarbeitet MIDI mit oder ohne passende WAV und erzeugt PDF und MusicXML.

[Mathematik-Seite](../docs/MATHEMATIK.md)

## Dein erstes Stück

Für die Windows-Vorschau r2115 genügt eine MIDI-Datei. Eine gleichnamige WAV derselben Einspielung kannst du dazulegen.

1. Lade die [Windows-EXE r2115 für x64](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2115-windows-preview/EtuSchlopf-Windows-x64-r2115.exe). Für PDFs brauchst du [MuseScore](https://musescore.org/de/download).
2. Lege `Mein Stück.mid` in einen Ordner oder entpacke das [synthetische Startbeispiel als ZIP](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2115-windows-preview/EtuSchlopf-Beispiel-r2115.zip).
3. Ziehe die MIDI auf die EXE oder starte die EXE und gib den MIDI-Pfad ein.
4. Öffne das PDF in `EtuSchlopf-Ergebnisse` neben der MIDI. Eine erzeugte `.mscx` enthält die editierbare Druckfassung. MusicXML dient dem Austausch.

Der Lauf arbeitet mit Kopien. Fehler meldet die Konsole, ein vorhandener Laufbericht steht im Ergebnisordner als `.result.txt`. [Version und Prüfsummen r2115](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2115-windows-preview) · [Windows-Vollkorpus r2115](https://github.com/Funcry241/EtuSchlopf/blob/a2d04f2ea8bb608a8161f8d2b694e5cf13ef2867/docs/evidence/r2115/README.md)

> **English.** The Windows preview accepts MIDI with an optional matching WAV. It uses MuseScore for PDFs. Issues in English are welcome.

## Notenbilder

Die Galerie r2126 umfasst 15 Partituren mit 57 Seiten. [Alle Notenbilder r2126](../docs/examples/README.md#notenbilder) · [Musikquellen](../docs/examples/README.md#quellen-und-rechte)

| Bach · Fuge c-Moll BWV 847 | Chopin · Etüde E-Dur op. 10 Nr. 3 | Schubert · Deutscher Tanz As-Dur D. 783 Nr. 15 |
| --- | --- | --- |
| [![Bach, Fuge c-Moll, r2126](../docs/images/bwv847-fuge-r2126-seite1.png)](../docs/examples/bwv847-fuge-r2126.pdf) | [![Chopin, Etüde E-Dur, p02, r2126](../docs/images/chopin-op10-no3-p02-r2126-seite1.png)](../docs/examples/chopin-op10-no3-p02-r2126.pdf) | [![Schubert, Deutscher Tanz, r2126](../docs/images/schubert-d783-no15-p18-r2126-seite1.png)](../docs/examples/schubert-d783-no15-p18-r2126.pdf) |

<details>
<summary>Was klopft da im Klavier?</summary>

Der Otter drückt das rechte Pedal, ruft ins offene Klavier und lauscht. Die Saiten summen ihm eine Antwort. Er schaut unter den Deckel. „Dachs?“ Der sitzt noch draußen.

</details>

## Stand auf main

Der Quellstand **r2126 / 0.10.1839** ist unter Windows geprüft. Bei mehrdeutigen Einsätzen oder Taktgrenzen kann der Lauf abbrechen. [Aus dem Quellcode starten](../README.md#aus-dem-quellcode-starten) · [Windows-Abnahme](../docs/DEVELOPMENT.md#windows-abnahme) · [Prüfnachweis zur Windows-EXE r2115](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2115-windows-preview/Windows-Pruefnachweis-r2115.json)

## Dokumentation und Beiträge

[Dokumentationswegweiser](../docs/README.md) · [Technische Referenz](../docs/DEVELOPMENT.md) · [Mitmachen](../docs/CONTRIBUTING.md) · [Fehler melden](https://github.com/Funcry241/EtuSchlopf/issues/new?template=01_fehler.md)

Nenne im Fehlerbericht die Version, die Meldung und bei einem Notationsfehler die betroffene Stelle. Ein Notenausschnitt hilft bei der Zuordnung.

## Lizenz

Der Code steht unter der [MIT-Lizenz](../LICENSE). Für Fremdkomponenten und Musikdateien gelten die jeweils ausgewiesenen Rechte. [Fremdlizenzen](../docs/THIRD_PARTY_NOTICES.md) · [Lizenzhinweise zur Windows-Vorschau](../docs/THIRD_PARTY_NOTICES.md#windows-vorschau-r2115-lizenzen) · [Musikquellen und Namensnennung](../docs/examples/README.md#quellen-und-rechte)

<a name="fermate"></a>

<details>
<summary>𝄐 Fermate</summary>

<img src="../docs/images/fermate/am-klavier.jpg" width="260" alt="Ein Fischotter am Klavier blickt über seine Schulter. Seine Pfoten liegen auf den Tasten.">

„Vier Töne verraten dir, wer vor mir hier saß.“ Der Otter rückt auf der Bank ein Stück zur Seite. [Auf dem Notenpult liegt ein Zettel.](../docs/examples/README.md#fermate)

</details>
