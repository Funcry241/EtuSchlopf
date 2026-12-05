# Windows-Prüfnachweis für EtuSchlopf r2115

Windows nahm **r2115 / 0.10.1839** am 5. Dezember 2026 mit
`.\run.cmd --take --all` an. Die Galerie zeigt die 15 PDFs mit 58 Seiten,
je eine Vorschau und die zugehörigen bearbeitbaren Druckquellen dieses Laufs.
[Notengalerie](../../examples/README.md#notenbilder) · [Druckquellen](score-source.tsv) · [Dateiprüfsummen](score-sha256.txt)

| Prüfung | Ergebnis |
| --- | --- |
| Eingabeform des Vollkorpus | 15 von 15 Projekten mit MIDI und WAV (`midi_wav`) |
| Build, Strict Clippy, Renderer und Korpuslauf | Exitcode 0 |
| Strict-Tests | 3.480 bestanden, 0 fehlgeschlagen, 10 ignoriert |
| Ausführungsaudit | 11 von 15 vollständig, 5.944 ausgewertete Einsatz- und Loslassgrenzen |
| Offene Modellgrenze | 4 Stücke mit `pitched-grace-note-unmodeled` (Chopin p01 und p02, Mozart, Schubert) |

Der Ausführungsaudit liest die Dezimalwerte für das Tempo in MusicXML und
rundet sie für seine Zeitrechnung auf das nächste Tausendstel BPM. Die 15
Master- und 15 Render-MusicXML des Windows-Laufs sind bytegleich mit r2114.
Alle 58 Windows-PDF-Seiten sind bei 150 dpi pixelgleich mit r2114. Die vier
MuseScore-Druckquellen stimmen nach dem Entfernen der von MuseScore erzeugten
Element-IDs im kanonisierten XML überein.
[Mathematik des Eröffnungstempos](../../MATHEMATIK.md#kapitel-3-4)

## Gegenprobe ohne WAV

Der zweite Windows-Vollkorpuslauf von r2115 meldete für alle 15 Stücke
`midi_only` und Exitcode 0. Im Vergleich zum Lauf mit WAV sind alle 15 Master-
und 15 Render-MusicXML bytegleich. Die Ausführungsaudits melden für jedes
Stück dieselbe Abdeckung. Alle 58 PDF-Seiten sind bei 144 dpi pixelgleich.
Die vier MuseScore-Druckquellen unterscheiden sich nur in den automatisch
erzeugten Element-IDs.

Auch der Linux-Lauf r2114 ohne WAV lieferte dieselben Master- und
Render-MusicXML. Die Linux-PDF-Darstellung wich auf allen 58 Seiten ab.

## Herkunft

| Stand | SHA-256 |
| --- | --- |
| Angenommenes Quellpaket r2114 | `8cf91653ee7d2456d0df89925ea3ef87bc30b6568432fb00df15228162311738` |
| Angenommenes Quellpaket r2115 | `46ddc93087c51ff72890215a1f0e2549ae47b709b8e880df491851d3a25fd0bd` |
| Installierter Quellsnapshot r2115 | `1bb17c9087986bd2fadfaf308ac3c336220692d23901b0b469825245204a4405` |
| Windows-Prüfexport r2115 mit WAV | `65f15dd89a74b7b3ef04bbd959496e89af6204a73071aa5d0bfd7799eb91d42b` |
| Windows-Prüfexport r2115 ohne WAV | `ab198c880dda2d441ea19cd36dd288cf678c626f620c0c52b329037d4a91d521` |
