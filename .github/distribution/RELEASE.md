# Windows-Download

Die veröffentlichte Windows-Vorschau **r2063** enthält die x64-EXE, das Startbeispiel, den Prüfnachweis und die SHA-256-Prüfsummen der Downloads. GitHub bietet den öffentlichen Quellcode des Release-Commits als Archiv an. Die EXE benötigt für die PDF-Ausgabe eine MuseScore-Installation. [Windows-Download r2063](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2063-windows-preview) · [Prüfnachweis des Downloadpakets](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2063-windows-preview/Windows-Pruefnachweis-r2063.json)

Der Quellstand und die abgenommenen Partituren im Repository gehören zu **r2063**. Der Windows-Vollkorpus dieser Revision umfasst 15 Partituren und 58 PDF-Seiten. [Quellstand r2063](../../ZIP_KIND.txt) · [Notenbilder r2063](../../docs/examples/README.md#notenbilder) · [Windows-Prüfbelege für r2063](../../docs/evidence/r2063/README.md)

## Abnahme des Windows-Pakets

Der Workflow rekonstruiert den angenommenen r2063-Quellstand und prüft seine aggregierte SHA-256-Prüfsumme. Die fertige EXE erzeugt für Chopin p02 ein bytegleiches Master-MusicXML zum angenommenen Lauf und ein bytegleiches Render-MusicXML zur Galerie.

Die p02-PDF-Seite stimmt bei 144 dpi pixelgenau mit der Galerie überein. Für den Vergleich verwendet MuseScore Studio 4.7.5 das Referenzprofil mit Leland 0.77 und den zugehörigen SMuFL-Metadaten. In dieser Umgebung reproduziert der Workflow alle 58 Galerieseiten. [Geprüfter Quellstand r2063](../../docs/evidence/r2063/README.md#geprüfter-quellstand) · [Windows-Workflow](../workflows/windows-download.yml)

## Startbeispiel

Das Startpaket enthält MIDI und WAV aus dem bisherigen öffentlichen Beispiel. Der Workflow prüft die SHA-256-Prüfsumme des Eingabearchivs und erzeugt das Beispiel-PDF mit der r2063-EXE. [Erster Start](../README.md#dein-erstes-stück) · [Skript für das Startbeispiel](start-example.ps1)

Die früheren Windows-Workflows für r1992 und r1994 sind im damaligen Repository-Stand dokumentiert. [Historische Workflows](https://github.com/Funcry241/EtuSchlopf/tree/2f3889216637099de3f66dc7a808fdeac1d11771/.github/workflows)
