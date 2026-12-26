# Änderungsprotokoll

## r2281 · Stimmen, Pausen und Prüfberichte

Änderungen gegenüber r2272

- Haltebögen setzen näher an den Notenköpfen an. Die Verteilung von Melodie und Begleitung berücksichtigt den Verlauf der Stimmen über Taktgrenzen.
- Doppelhälse können eine gehaltene Note zugleich als Beginn einer weiteren Figur zeigen. Zusammengehörende Vorschläge können einen gemeinsamen Balken erhalten.
- In den 16 Prüfstücken ließ r2278 im PDF 15 Pausenzeichen weg. r2279 versetzte 44 weitere Zeichen. In r2280 rückten bei drei gemeinsamen Einsätzen die Köpfe zusammen.
- Der lokale Take-Mechanismus und die Tests wurden vereinfacht.
- r2281 trennt Belege für die Satzvorprüfung, den PDF-Druck und den strengen Zusatzvergleich. Ausdrücklich nur für die Wiedergabe bestimmte MIDI-Anschläge werden getrennt ausgewiesen. Gegenüber r2280 blieben alle 16 PDFs und 32 XML-Dateien bytegleich.

[Galerie](docs/examples/README.md#notenbilder) · [Prüfbericht](docs/evidence/r2281/README.md)

## r2272 · Eigener Notendruck

- Die Rust-Ausgabe setzt und prüft das PDF direkt. [16 Partituren und die jeweils verwendete MusicXML](docs/examples/README.md#notenbilder)
- Schlüssel, Oktavlinien, Balken und Stimmen werden gemeinsam auf Lesbarkeit geprüft. Lange Titel passen sich der verfügbaren Breite an.
- Die Klickzeit erkennt kleine gemeinsame Zeitversätze. Mehrdeutige Einspielungen können weiterhin abgewiesen werden.
- Ein Ordnerlauf meldet Erfolg nur mit vollständigen Projektberichten. Werktitel und Projektname bleiben getrennt.

[Windows- und Linux-Prüfung und bekannte Grenzen](docs/evidence/r2272/README.md) · [Portable Windows-Version r2272](.github/README.md#dein-erstes-stück)

Die [GitHub-Änderungshistorie](https://github.com/Funcry241/EtuSchlopf/commits/main/) zeigt die Änderungen des Projekts.

<a name="fermate"></a>

<details>
<summary>Eine alte Korrektur</summary>

Im Stimmenheft ist ein einziges Zeichen nachgetragen: ein ♮ vor dem letzten Ton. Die Maus spielt die Stelle noch einmal. „Ach, so schreibt er sich!“ [Zum Stimmenheft](docs/examples/README.md#fermate)

</details>

<details>
<summary>Eine winzige Verlängerung</summary>

Gestern stand hier eine Viertelnote. Heute hat sie rechts einen Punkt. „So wenig Tinte“, murmelt der Dachs. Die Maus zählt nach. Eine ganze Achtel ist dazugekommen.

</details>
