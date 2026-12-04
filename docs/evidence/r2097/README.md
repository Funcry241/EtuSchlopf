# Windows-Prüfnachweis für EtuSchlopf r2097

Der Vollkorpuslauf für **r2097 / 0.10.1839** endete mit Exitcode 0. Die Galerie verwendet die 15 Partituren mit 58 PDF-Seiten aus diesem Windows-Lauf. Jede Partitur ist über ihre Prüfsumme an die zugehörige Druckquelle gebunden. [Notengalerie](../../examples/README.md#notenbilder) · [Druckquellen](score-source.tsv) · [Dateiprüfsummen](score-sha256.txt)

| Prüfung | Ergebnis |
| --- | --- |
| Windows-Ziel | `x86_64-pc-windows-msvc` |
| Werkzeuge | Rust 1.98.0 und MuseScore 4.7.5 |
| Build, Strict Clippy und Renderer | erfolgreich |
| Korpusprojekte | 15 von 15 erfolgreich |
| Strict-Tests | 3.444 bestanden, 0 fehlgeschlagen, 10 ignoriert |
| MusicXML im Vergleich zur Basis | 30 Dateien bytegleich |
| PDF im Vergleich zur Basis | 58 Seiten pixelgleich |
| MuseScore im Vergleich zur Basis | 4 Druckquellen nach Normalisierung generierter IDs und des Datums bytegleich |

Die Balkenanker-Legende erscheint vor den Abschnitten für Master und Render einmal. Alle 711 Kandidatenzeilen der Schreibprüfung #66 sind im Vergleich zur Basis unverändert.

| Herkunft | SHA-256 |
| --- | --- |
| Basis r2096 | `bd1ac1efe349400c38792ae14f30fd6451e1b79e50dd21aa67d7d75e193c7a71` |
| Angenommenes Paket r2097 | `81735cbe7ed39994b7c32bc6bba9dac28af40887d58f397fd00eaea73b1ae9f5` |
| Installierter Quellsnapshot | `5b7ec8a73e8cb86f1b07f9421c91eaea3f930ae5d0cd4a6fcf5799a109da1013` |

Die [Quellinventur](accepted-source.tsv) bindet den angenommenen Stand. Der veröffentlichte [Prüfnachweis zur Windows-EXE](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2097-windows-preview/Windows-Pruefnachweis-r2097.json) dokumentiert den separaten Build und die Startprobe des Downloads.

## Mathe-Datei im öffentlichen Checkout

Die auf GitHub gepflegte Mathe-Seite hat eine eigene redaktionelle Fassung.
Der Build prüft diese Fassung mit ihrem FNV-1a-64-Wert. In der
Änderungsliste des öffentlichen Checkouts ist dafür genau ein Wert angepasst.
Die Änderungsliste des angenommenen Pakets ist im Beleg unverändert enthalten.
Der Windows-Download verweist auf den geprüften Git-Tag. Auf `main`
sind zusätzlich die musikalischen Fermaten in den Dokumentseiten enthalten.

| Mathe-Datei | FNV-1a 64 |
| --- | --- |
| Angenommenes Paket | `ed4e0d73c6927e00` |
| Git-Tag des Windows-Downloads | `361fa44c478a8adf` |
| `main` mit Fermaten | `a7925ba3098e14d1` |

[Originale Änderungsliste](accepted-take-change-class.txt) ·
[Vergleich der Änderungslisten für `main`](public-math-change-class.diff) ·
[Beleg am Git-Tag](https://github.com/Funcry241/EtuSchlopf/blob/v0.10.1839-r2097-windows-preview/docs/evidence/r2097/README.md)
