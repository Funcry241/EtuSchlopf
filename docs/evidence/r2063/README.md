# Windows-Prüfbelege für r2063

EtuSchlopf **0.10.1839 r2063** wurde am 30. November 2026 unter Windows angenommen. Build, Strict Clippy, Strict-Tests und Vollkorpuslauf endeten mit Exitcode 0. Die Strict-Tests melden 3.352 bestandene, null fehlgeschlagene und zehn übersprungene Tests. Strict Clippy meldet null Warnungen.

## Windows-Vollkorpus

Der Annahmelauf und der Wiederholungslauf lieferten je 15 Partituren mit insgesamt 58 PDF-Seiten. Alle 15 Master- und 15 Render-MusicXML-Dateien stimmen zwischen den Läufen bytegleich überein. Alle 58 PDF-Seiten sind bei 144 dpi pixelgleich. Der Annahmelauf führte Strict Clippy und die Strict-Tests aus. Der Wiederholungslauf verwendete beide Prüfbelege bei identischem Quellstand und identischer Toolchain erneut. Der Strict-Test-Beleg war zusätzlich an dieselbe Binärdatei gebunden. Die Galerie verwendet die Partituren und die tatsächlichen PDF-Eingabedateien des Wiederholungslaufs. [Galerie](../../examples/README.md#notenbilder) · [PDF-Quellen](score-source.tsv) · [Prüfsummen der Galerie](score-sha256.txt)

## Gebundene Durterzen

In Takt 9 der Chopin-Etüde op. 10 Nr. 3 schreibt r2063 in Aufnahme p02 drei gebundene Ais in Master und Render. Das PDF zeigt das Auflösungszeichen am folgenden A. In Aufnahme p01 behält die ganze Gruppe mit dem Vorschlag ihre Schreibung aus r2062. Takt 17 enthält in beiden Aufnahmen jeweils 15 Ais aus der bestehenden Auflösungsregel. [Fachliche Herleitung](../../MATHEMATIK.md#kapitel-6-9-1) · [Implementierungsvertrag](../../selector_derivation_contract_bound_dominant_continuation_implementation.md)

Gegenüber dem Windows-Vollkorpus r2062 ändern sich nur die beiden MusicXML-Dateien und die PDF-Seite von Chopin p02. Die übrigen 28 MusicXML-Dateien sind bytegleich und die übrigen 57 PDF-Seiten sind bei 144 dpi pixelgleich.

## Pausenträger zwischen IR16 und IR17

Im Windows-Annahmelauf ließen sich 58 vorübergehende Übergänge von einer Pause zu einem Forward und zurück eindeutig an derselben Stelle binden. Es waren elf in der BWV-847-Fuge, 25 in Chopin p01 und 22 in p02. Die wiedereingesetzten Pausen haben dieselben XML-Felder und andere Leerraumbytes. Am Ende stimmen bei elf, sechs beziehungsweise vier dieser Pausen auch die ursprünglichen Stimmkoordinaten eindeutig überein. Ein Nachweis über spätere Stimmwechsel braucht die fortgesetzte Bindung der Pausenwurzel. [Rollenregel und Schlussprüfung](../../MATHEMATIK.md#kapitel-10-5)

## Geprüfter Quellstand

Der Download-Prüfnachweis nennt die aggregierte SHA-256-Prüfsumme der rekonstruierten Quelldateien. Die folgende Tabelle nennt den SHA-256-Wert des Windows-Snapshot-ZIPs.

Der installierte Windows-Quellsnapshot umfasst 2.362 Dateien einschließlich `Cargo.lock`. Annahme- und Wiederholungslauf weisen denselben Snapshot aus. Der Quellstand und die Galerie im Repository gehören zu r2063. Die veröffentlichte Windows-x64-Vorschau r2063 hat die Chopin-p02-Startprobe bestanden. Das Downloadpaket liefert bytegleiche Master- und Render-MusicXML und eine pixelgleiche PDF-Seite bei 144 dpi. [Quellstand im Repository](../../../ZIP_KIND.txt) · [Windows-Download r2063](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2063-windows-preview) · [Prüfnachweis des Downloadpakets](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2063-windows-preview/Windows-Pruefnachweis-r2063.json)

| Beleg | SHA-256 |
| --- | --- |
| Angenommener Take r2063 „GebundeneDurterzFortsetzung“ | `3e961f2deefbcb4be0277feef1ba87f6b0982030c2a804c8740bf7a49db9a222` |
| Originaler Windows-Annahmebeleg r2063 | `cdefeb49684937826776289237e6dc346c6f2109cb7c82191640c6e8cdc004df` |
| Installierter Windows-Quellsnapshot beider Läufe | `6b33532ac853695e198fef06141fb19dbcc0afdd970f730b2432ca85e485aa11` |
| Windows-Vollkorpusexport des Annahmelaufs | `17db595983ba32909681741073fafe759732fb33d380114580aa676648ae9636` |
| Windows-Vollkorpusexport des Wiederholungslaufs | `6d702d6562f075e5673901abfa2178307846ed9fd0ad9549b87ac35b907b4723` |

[Frühere Windows-Abnahme r2058](../r2058/README.md)
