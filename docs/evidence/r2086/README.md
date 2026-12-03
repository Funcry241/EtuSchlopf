# Windows-Prüfnachweis zum Quellstand r2086

Der Take r2086 der Version 0.10.1839 wurde unter Windows angenommen. Der Launcher schloss den Vollkorpuslauf `--all` mit Exitcode `0` ab. Das Konsolenprotokoll bestätigt die Ergebnisausgabe im internen Launcher-Verzeichnis `target/etuschlopf_outputs`. Alle 15 Projekte lieferten vollständige Ergebnisse und insgesamt 58 PDF-Seiten.

| Prüfung | r2086 | r2082 |
| --- | ---: | ---: |
| Strikte Tests bestanden | 3.429 | 3.418 |
| Strikte Tests fehlgeschlagen | 0 | 0 |
| Strikte Tests ignoriert | 10 | 10 |

Build und Clippy waren erfolgreich. Clippy meldete keine Warnungen.

## Vergleich mit der Galerie r2082

Alle 58 PDF-Seiten sind bei 144 dpi pixelgleich mit der Galerie r2082. Alle 15 PDFs und zugehörigen Druckquellen aus dem Windows-Lauf stimmen mit den Prüfsummen ihrer Ergebnisberichte überein. Die elf als Druckquelle verwendeten MusicXML-Dateien sind bytegleich mit den Galeriedateien aus r2082. Bei den vier MuseScore-Partituren unterscheiden sich ausschließlich die von MuseScore vergebenen `<eid>`-Werte. Die öffentliche [Notengalerie](../../examples/README.md#notenbilder) und die [Windows-Vorschau](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2082-windows-preview) führen den geprüften Stand r2082.

## SHA-256 der Windows-Abnahme

Die Prüfsummen beziehen sich auf die Gegenstände der Windows-Abnahme. Der öffentliche Git-Stand übernimmt die Quelldateien bytegenau und führt die öffentlich gepflegte Dokumentation weiter.

| Gegenstand | SHA-256 |
| --- | --- |
| Vollständiger Quell-Snapshot aus dem Windows-Lauf (2.380 Dateien) | `781249ab4a79cc593b34b61cbd07e84374ad11498a252372a0cd298cf3d9e3f8` |
| Angenommenes Take-Paket | `fae7b76a04db926e340c0208beb392ccb32c9d8fba4dc27f16e3d2d23785673c` |
| Annahmevermerk | `e4fc67c68dbc9f2d18ea4290697949cd53e51e4aa49ae61247f78d53d41d4d64` |
