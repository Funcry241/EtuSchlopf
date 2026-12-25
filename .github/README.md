# EtuSchlopf

[![Lizenz: MIT](https://img.shields.io/badge/Lizenz-MIT-blue.svg)](../LICENSE)

**EtuSchlopf macht Klaviernoten aus MIDI.** Das Programm verarbeitet MIDI mit oder ohne passende WAV und erzeugt PDF und MusicXML.

[Mathematik-Seite](../docs/MATHEMATIK.md)

**Windows x64 · r2272** · [EXE herunterladen](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2272/EtuSchlopf-Windows-x64-r2272.exe) · [ZIP mit Lizenzen und Prüfbericht](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2272/EtuSchlopf-Windows-x64-r2272.zip)

## Dein erstes Stück

1. Lade die [portable Windows-EXE](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2272/EtuSchlopf-Windows-x64-r2272.exe) oder das [vollständige ZIP](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2272/EtuSchlopf-Windows-x64-r2272.zip) herunter. Entpacke das ZIP, falls du es gewählt hast. Du brauchst weder eine Installation noch MuseScore.
2. Lege eine `.mid`- oder `.midi`-Datei in einen beschreibbaren Ordner. Eine gleichnamige WAV derselben Einspielung ist optional.
3. Ziehe die MIDI-Datei auf die EXE. Alternativ kannst du die EXE starten und den Pfad eingeben.
4. Öffne neben deiner MIDI den Ordner `EtuSchlopf-Ergebnisse`. Jeder Lauf erhält einen eigenen Unterordner mit PDF zum Lesen, MusicXML zum Bearbeiten und einem Bericht. Die Originaldateien bleiben erhalten.

[Version und Prüfsummen](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2272) · [Druckprüfung mit 16 Stücken](../docs/evidence/r2272/README.md) · [Aus dem Quellcode starten](../README.md#aus-dem-quellcode-starten)

> **English.** Drag a MIDI file onto the portable Windows x64 executable. It writes PDF and MusicXML without MuseScore. A matching WAV is optional. Issues in English are welcome.

## Notenbilder

Die Galerie zeigt 16 Partituren mit 86 Seiten aus den MIDI-Prüfläufen unter Windows und Linux. [Alle Notenbilder](../docs/examples/README.md#notenbilder) · [Musikquellen](../docs/examples/README.md#quellen-und-rechte)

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

Der Code steht unter der [MIT-Lizenz](../LICENSE). Für Fremdkomponenten und Musikdateien gelten die jeweils ausgewiesenen Rechte. [Fremdlizenzen](../docs/THIRD_PARTY_NOTICES.md) · [Lizenzen der Windows-EXE](../docs/THIRD_PARTY_NOTICES.md#windows-r2272-lizenzen) · [Musikquellen und Namensnennung](../docs/examples/README.md#quellen-und-rechte)

<a name="fermate"></a>

<details>
<summary>𝄐 Fermate</summary>

<img src="../docs/images/fermate/am-klavier.jpg" width="260" alt="Ein Fischotter am Klavier blickt über seine Schulter. Seine Pfoten liegen auf den Tasten.">

„Vier Töne verraten dir, wer vor mir hier saß.“ Der Otter rückt auf der Bank ein Stück zur Seite. [Auf dem Notenpult liegt ein Zettel.](../docs/examples/README.md#fermate)

</details>
