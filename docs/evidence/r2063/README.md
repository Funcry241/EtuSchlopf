# Windows-Prüfbelege für r2063

EtuSchlopf **0.10.1839 r2063** wurde am 30. November 2026 unter Windows angenommen. Build, Strict Clippy, Strict-Tests und Vollkorpuslauf endeten mit Exitcode 0. Die Strict-Tests melden 3.352 bestandene, null fehlgeschlagene und zehn übersprungene Tests. Strict Clippy meldet null Warnungen.

## Windows-Vollkorpus

Der Annahmelauf und der Wiederholungslauf lieferten je 15 Partituren mit insgesamt 58 PDF-Seiten. Alle 15 Master- und 15 Render-MusicXML-Dateien stimmen zwischen den Läufen bytegleich überein. Alle 58 PDF-Seiten sind bei 144 dpi pixelgleich. Der Annahmelauf führte Strict Clippy und die Strict-Tests aus. Der Wiederholungslauf verwendete beide Prüfbelege bei identischem Quellstand und identischer Toolchain erneut. Der Strict-Test-Beleg war zusätzlich an dieselbe Binärdatei gebunden. Die Galerie verwendet die Partituren und die tatsächlichen PDF-Eingabedateien des Wiederholungslaufs. [Notenbilder im Git-Archiv](https://github.com/Funcry241/EtuSchlopf/tree/ef6835e2c19dd352567f2bfc273fa74ab98ec77e/docs/examples) · [PDF-Quellen](score-source.tsv) · [Prüfsummen der Galerie](score-sha256.txt)

## Gebundene Durterzen

In Takt 9 der Chopin-Etüde op. 10 Nr. 3 schreibt r2063 in Aufnahme p02 drei gebundene Ais in Master und Render. Das PDF zeigt das Auflösungszeichen am folgenden A. In Aufnahme p01 behält die ganze Gruppe mit dem Vorschlag ihre Schreibung aus r2062. Takt 17 enthält in beiden Aufnahmen jeweils 15 Ais aus der bestehenden Auflösungsregel. [Fachliche Herleitung](../../MATHEMATIK.md#kapitel-6-9-1) · [Implementierungsvertrag](../../selector_derivation_contract_bound_dominant_continuation_implementation.md)

Gegenüber dem Windows-Vollkorpus r2062 ändern sich nur die beiden MusicXML-Dateien und die PDF-Seite von Chopin p02. Die übrigen 28 MusicXML-Dateien sind bytegleich und die übrigen 57 PDF-Seiten sind bei 144 dpi pixelgleich.

## Pausenträger zwischen IR16 und IR17

Im Windows-Annahmelauf ließen sich 58 vorübergehende Übergänge von einer Pause zu einem Forward und zurück eindeutig an derselben Stelle binden. Es waren elf in der BWV-847-Fuge, 25 in Chopin p01 und 22 in p02. Die wiedereingesetzten Pausen haben dieselben XML-Felder und andere Leerraumbytes. Am Ende stimmen bei elf, sechs beziehungsweise vier dieser Pausen auch die ursprünglichen Stimmkoordinaten eindeutig überein. Ein Nachweis über spätere Stimmwechsel braucht die fortgesetzte Bindung der Pausenwurzel. [Rollenregel und Schlussprüfung](../../MATHEMATIK.md#kapitel-10-5)

## Windows-Download r2063

Die Windows-x64-Vorschau hat die Chopin-p02-Startprobe bestanden. Die EXE erzeugte das Master-MusicXML bytegleich zum angenommenen Lauf und das Render-MusicXML bytegleich zur Galerie. Die PDF-Seite ist bei 144 dpi pixelgleich. Der Prüfhash der EXE stimmt mit dem veröffentlichten Download überein. [Windows-Download r2063](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2063-windows-preview) · [Prüfnachweis des Downloadpakets](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2063-windows-preview/Windows-Pruefnachweis-r2063.json)

Der Windows-Runner reproduzierte aus den 15 öffentlichen Druckquellen **58 von 58 PDF-Seiten pixelgleich bei 144 dpi**. Der Renderer war MuseScore Studio 4.7.5 mit Leland 0.77 und den zugehörigen SMuFL-Metadaten. Die verwendete `Leland.otf` hat den SHA-256-Wert `cacca69cb750d851023d52a8e41d3373904aa82afc7247085f37d4ee6823506c`. [Windows-Prüflauf](https://github.com/Funcry241/EtuSchlopf/actions/runs/46503286534)

## Geprüfter Quellstand

Der angenommene Windows-Quellstand umfasst 2.362 Dateien einschließlich `Cargo.lock`. Seine rekonstruierten Dateibytes ergeben über die sortierte Liste der Pfade und ihrer Datei-Prüfsummen den aggregierten SHA-256-Wert `6ef80034b7d752d28648f300cfddd82f48d827b61e4991be1c80292935238ca4`. Das ist der Wert `source_sha256` im Download-Prüfnachweis. Der SHA-256-Wert des ursprünglichen Windows-Snapshot-ZIPs steht in der Tabelle. [Quellstand im Repository](../../../ZIP_KIND.txt)

| Beleg | SHA-256 |
| --- | --- |
| Angenommener Take r2063 „GebundeneDurterzFortsetzung“ | `3e961f2deefbcb4be0277feef1ba87f6b0982030c2a804c8740bf7a49db9a222` |
| Originaler Windows-Annahmebeleg r2063 | `cdefeb49684937826776289237e6dc346c6f2109cb7c82191640c6e8cdc004df` |
| Installierter Windows-Quellsnapshot beider Läufe | `6b33532ac853695e198fef06141fb19dbcc0afdd970f730b2432ca85e485aa11` |
| Windows-Vollkorpusexport des Annahmelaufs | `17db595983ba32909681741073fafe759732fb33d380114580aa676648ae9636` |
| Windows-Vollkorpusexport des Wiederholungslaufs | `6d702d6562f075e5673901abfa2178307846ed9fd0ad9549b87ac35b907b4723` |

[Frühere Windows-Abnahme r2058](../r2058/README.md)
