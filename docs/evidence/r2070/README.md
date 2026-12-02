# Windows-Prüfbelege für r2070

Windows hat **EtuSchlopf 0.10.1839 r2070** am 1. Dezember 2026 angenommen.
Die Einzelprobe für Chopins Etüde op. 10 Nr. 3 (`Chopin_op10_no3_p02`)
endete mit Exitcode 0. Der Laufbericht enthält 450 von 450 erhaltenen
Noten, null Blocker, null Warnungen und null Hinweise. Strict-Clippy meldete
null Warnungen. 3.366 Strict-Tests bestanden und zehn waren ignoriert.
Rust 1.98.0 lief auf `x86_64-pc-windows-msvc`, der Notensatz mit MuseScore
4.7.5.

## Pausenlage in Chopin p02

Die neun verschobenen Pausen liegen in Takt 4, 13, 16, 21 und 22. Ein
Vergleich der Glyphenpositionen mit dem Windows-PDF von r2067 bestätigt
bei 0,01 pt Toleranz neun verschobene Pausenglyphen und einen mitgeführten
Punkt. Das PDF und die editierbare MSCX gehören zum selben Lauf. Ihre
SHA-256-Werte stimmen mit dem Ergebnisbeleg überein.
[PDF aus r2070](../../examples/chopin-op10-no3-p02-r2070.pdf) ·
[Editierbare MSCX aus r2070](../../examples/chopin-op10-no3-p02-r2070.mscx) ·
[Vergleichs-PDF aus r2067](../../examples/chopin-op10-no3-p02-r2067.pdf)

## Quellstand und Prüfsummen

Das sortierte Inventar bindet die 2.372 Dateien des angenommenen
Windows-Quellstands einschließlich `Cargo.lock`. Daraus rekonstruiert der
Download-Workflow den Build-Eingang. Die Windows-Vorschau wird mit der
gebauten EXE separat an p02 geprüft.
[Quellinventar](accepted-source.tsv) ·
[Annahmebeleg und SHA-256-Werte](accepted-release.json)

Der Vergleich für den gesamten Korpus stammt aus dem Windows-Lauf r2067
mit 15 Projekten und 58 PDF-Seiten. [Windows-Vollkorpus r2067](../r2067/README.md)
