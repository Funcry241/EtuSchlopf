# EtuSchlopf

[![Lizenz: MIT](https://img.shields.io/badge/Lizenz-MIT-blue.svg)](../LICENSE)

**EtuSchlopf macht Klaviernoten aus MIDI.** Das Programm verarbeitet MIDI mit oder ohne passende WAV und erzeugt PDF und MusicXML.

[Mathematik-Seite](../docs/MATHEMATIK.md)

**Neu im Quellcode r2272** · Der eigene Rust-Druck erzeugt PDF und MusicXML ohne MuseScore. [Aus dem Quellcode starten](../README.md#aus-dem-quellcode-starten) · [16 Beispiele aus den Prüfläufen unter Windows und Linux](../docs/examples/README.md#notenbilder)

## Dein erstes Stück

Für die Windows-Vorschau r2128 genügt eine MIDI-Datei. Eine gleichnamige WAV derselben Einspielung kannst du dazulegen.

1. Lade die [Windows-EXE r2128 für x64](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2128-windows-preview/EtuSchlopf-Windows-x64-r2128.exe). Für PDFs brauchst du [MuseScore](https://musescore.org/de/download).
2. Lege `Mein Stück.mid` in einen Ordner oder entpacke das [synthetische Startbeispiel als ZIP](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2128-windows-preview/EtuSchlopf-Beispiel-r2128.zip).
3. Ziehe die MIDI auf die EXE oder starte die EXE und gib den MIDI-Pfad ein.
4. Öffne das PDF in `EtuSchlopf-Ergebnisse` neben der MIDI. Eine erzeugte `.mscx` enthält die editierbare Druckfassung. MusicXML dient dem Austausch.

Der Lauf arbeitet mit Kopien. Fehler meldet die Konsole, ein vorhandener Laufbericht steht im Ergebnisordner als `.result.txt`. [Version und Prüfsummen r2128](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2128-windows-preview) · [Windows-Vollkorpus r2128](https://github.com/Funcry241/EtuSchlopf/blob/cd3183e0ba56e508bed3984219a0f2bd15dda2f6/docs/evidence/r2128/README.md)

> **English.** The Windows preview accepts MIDI with an optional matching WAV. It uses MuseScore for PDFs. Issues in English are welcome.

## Notenbilder

Die Galerie zeigt 16 Partituren mit 86 Seiten aus dem MIDI-Lauf unter Linux. [Alle Notenbilder](../docs/examples/README.md#notenbilder) · [Musikquellen](../docs/examples/README.md#quellen-und-rechte)

| Bach · Fuge c-Moll BWV 847 | Chopin · Etüde E-Dur op. 10 Nr. 3 | Schubert · Deutscher Tanz As-Dur D. 783 Nr. 15 |
| --- | --- | --- |
| [![Bach, Fuge c-Moll](../docs/images/bwv847-fuge-r2272-seite1.png)](../docs/examples/bwv847-fuge-r2272.pdf) | [![Chopin, Etüde E-Dur, p02](../docs/images/chopin-op10-no3-p02-r2272-seite1.png)](../docs/examples/chopin-op10-no3-p02-r2272.pdf) | [![Schubert, Deutscher Tanz](../docs/images/schubert-d783-no15-p18-r2272-seite1.png)](../docs/examples/schubert-d783-no15-p18-r2272.pdf) |

<details>
<summary>Was klopft da im Klavier?</summary>

Der Otter drückt das rechte Pedal, ruft ins offene Klavier und lauscht. Die Saiten summen ihm eine Antwort. Er schaut unter den Deckel. „Dachs?“ Der sitzt noch draußen.

</details>

## Zwei Stellen zum Vergleich

**Mozart, KV 331.** Spiele die ersten vier Takte. Wie liest sich die linke Hand mit Hilfslinien im Vergleich zu den früheren Oktavlinien? [r2272](../docs/examples/mozart-k331-p01-r2272.pdf) · [frühere Fassung](../docs/examples/mozart-k331-p01-r2127.pdf)

**Chopin, Etüde op. 10 Nr. 3, p02.** Folge der Melodie über der Begleitfigur. Wo erleichtert die neue Balkenführung das Lesen? [r2272](../docs/examples/chopin-op10-no3-p02-r2272.pdf) · [frühere Fassung](../docs/examples/chopin-op10-no3-p02-r2127.pdf)

Die Läufe unterscheiden sich in Programmstand und Eingaben. [Prüfung r2272](../docs/evidence/r2272/README.md) · [Windows-Abnahme r2128](../docs/evidence/r2128/README.md)

## Dokumentation und Beiträge

[Dokumentationswegweiser](../docs/README.md) · [Technische Referenz](../docs/DEVELOPMENT.md) · [Mitmachen](../docs/CONTRIBUTING.md) · [Fehler melden](https://github.com/Funcry241/EtuSchlopf/issues/new?template=01_fehler.md)

Nenne im Fehlerbericht die Version, die Meldung und bei einem Notationsfehler die betroffene Stelle. Ein Notenausschnitt hilft bei der Zuordnung.

## Lizenz

Der Code steht unter der [MIT-Lizenz](../LICENSE). Für Fremdkomponenten und Musikdateien gelten die jeweils ausgewiesenen Rechte. [Fremdlizenzen](../docs/THIRD_PARTY_NOTICES.md) · [Lizenzhinweise zur Windows-Vorschau](../docs/THIRD_PARTY_NOTICES.md#windows-vorschau-r2128-lizenzen) · [Musikquellen und Namensnennung](../docs/examples/README.md#quellen-und-rechte)

<a name="fermate"></a>

<details>
<summary>𝄐 Fermate</summary>

<img src="../docs/images/fermate/am-klavier.jpg" width="260" alt="Ein Fischotter am Klavier blickt über seine Schulter. Seine Pfoten liegen auf den Tasten.">

„Vier Töne verraten dir, wer vor mir hier saß.“ Der Otter rückt auf der Bank ein Stück zur Seite. [Auf dem Notenpult liegt ein Zettel.](../docs/examples/README.md#fermate)

</details>
