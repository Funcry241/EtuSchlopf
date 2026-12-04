# Windows-Prüfbelege für r2067

EtuSchlopf **0.10.1839 r2067** wurde am 1. Dezember 2026 unter Windows angenommen. Build, Strict Clippy, Strict-Tests und Vollkorpuslauf endeten mit Exitcode 0. Strict Clippy meldete null Warnungen. Die Strict-Tests meldeten 3.356 bestandene, null fehlgeschlagene und zehn übersprungene Tests.

## Windows-Vollkorpus

Der Vollkorpus enthält **15 Partituren mit 58 PDF-Seiten**. Der Korpuslauf dauerte 9 Minuten und 55 Sekunden. Alle 15 Projekte endeten mit Exitcode 0. Gegenüber dem Windows-Vollkorpus r2064 sind alle 15 Master- und alle 15 Render-MusicXML-Dateien bytegleich. Die 58 dekomprimierten PDF-Seiteninhalte stimmen überein und alle 58 Seiten sind bei 144 dpi pixelgleich. Die Galerie verwendet die Partituren und die jeweils tatsächlich verwendete PDF-Eingabedatei aus dem Lauf r2067. [Galerie](../../examples/README.md#notenbilder) · [PDF-Quellen](score-source.tsv) · [Prüfsummen der Galerie](score-sha256.txt)

## Chopin p02, Takt 12

Die Sechzehntelpause in Stimme 4 liegt seit r2064 im Basssystem bei den flankierenden Notenköpfen. In der öffentlichen Render-MusicXML-Datei ändern sich gegenüber r2063 nur die beiden Anzeigeparameter dieser Pause, von D3 auf A5. Diese Felder bestimmen die grafische Höhe der Pause. Im Rastervergleich bei 144 dpi zeigen die übrigen 57 Galerieseiten dieselben Notenbilder wie r2063. [Ausschnitt mit Takt 12](../../images/forum/chopin-p02-takt12-r2067.png) · [Pausenhöhe und Konturabstand](../../MATHEMATIK.md#kapitel-10-5) · [Druckquelle r2063](https://github.com/Funcry241/EtuSchlopf/blob/ef6835e2c19dd352567f2bfc273fa74ab98ec77e/docs/examples/chopin-op10-no3-p02-r2063.render.musicxml) · [Druckquelle r2067](../../examples/chopin-op10-no3-p02-r2067.render.musicxml) · [Partitur r2067](../../examples/chopin-op10-no3-p02-r2067.pdf)

## Aufwand im Export

- **r2065.** Die abschließende Pausenprüfung baut die Metrikkarte bei Bedarf auf. Die doppelte Erfassung des Dokuments entfällt bei einer leeren Änderungsliste.
- **r2066.** Der Standardlauf protokolliert für Eingaben des Schlüsselplaners die Größe und SHA-256. Die ausführliche Eingabespur lässt sich mit `--writer-trace` einschalten. Gegenüber r2064 sank die Größe des Standard-Fehlerausgabestroms im Windows-Vollkorpus von 9.557.216 auf 5.915.497 Byte (38,1 Prozent). Die Größen und Prüfsummen aller 69 Eingaben stimmen überein.
- **r2067.** Die XML-Politur liest unveränderte Notenfragmente aus dem ursprünglichen Text. In einem isolierten Linux-Vergleich mit 15 Master- und 13 Render-Eingaben aus r2064 waren die XML-Ausgaben und Operationsjournale bytegleich. Drei Wiederholungen ergaben jeweils 39.349 weniger Allokationen und 14.048.779 weniger kumuliert angeforderte Byte. Die Zeitmessungen der Vergleichsläufe streuten. [Einordnung der Ablaufoptimierungen](../../MATHEMATIK.md#kapitel-6-14)

## Windows-Download r2067

Die Windows-x64-Vorschau hat die Chopin-p02-Startprobe bestanden. Die EXE erzeugte das Master-MusicXML bytegleich zum angenommenen Lauf und das Render-MusicXML bytegleich zur Galerie. Die PDF-Seite ist bei 144 dpi pixelgleich. Der Prüfhash der EXE stimmt mit dem veröffentlichten Download überein. [Windows-Download r2067](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2067-windows-preview) · [Prüfnachweis des Downloadpakets](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2067-windows-preview/Windows-Pruefnachweis-r2067.json)

## Geprüfter Quellstand

Der angenommene Windows-Quellstand umfasst 2.362 Dateien einschließlich `Cargo.lock`. Die sortierte Liste der Pfade und Datei-Prüfsummen ergibt den aggregierten SHA-256-Wert `a91ea841a652bb2687f0c72188f013520d23c42d48b2f40267db3053ae977905`. [Quellstand im Repository](../../../ZIP_KIND.txt)

| Beleg | SHA-256 |
| --- | --- |
| Angenommener Take r2065 | `70b5b18b1b4f4b8ce4a07bc474efafb3623dd7e1155548100b271c2788b60d68` |
| Angenommener Take r2066 | `8960d6e7f226d71085dd3b3a2ae1b2c6aef6a49adb90f72a05bb9f5e5126278c` |
| Angenommener Take r2067 | `4fc1b4a8ab49c4ee05c3565e6837fba307b87138d002b38e095091d23942c64e` |
| Originaler Windows-Annahmebeleg r2067 | `3cf49035946d20fa273ec9c75dedf759dead4b49ef5f23153de133940b771f74` |
| Installierter Windows-Quellsnapshot r2067 | `55ba955b02071212126f1c62ce5759e689debbe53cc3d97ac03b4cc0504a456b` |
| Windows-Vollkorpusexport r2067 | `e278444d384b65e53dd7404f98dcbd6a336ac72da33d89be03bf4658ca98c203` |

[Frühere Windows-Abnahme r2063](../r2063/README.md)
