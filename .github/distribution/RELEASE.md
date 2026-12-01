# Windows-Download

Der bisher veröffentlichte Windows-Download **r2063** enthält die x64-EXE, das Startbeispiel, den Prüfnachweis und die SHA-256-Prüfsummen der Downloads. Die EXE benötigt für die PDF-Ausgabe eine MuseScore-Installation. [Windows-Download r2063](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2063-windows-preview) · [Prüfnachweis r2063](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2063-windows-preview/Windows-Pruefnachweis-r2063.json)

Der aktuelle Quellstand und die abgenommenen Partituren gehören zu **r2067**. Der Windows-Vollkorpus dieser Revision umfasst 15 Partituren und 58 PDF-Seiten. [Quellstand r2067](../../ZIP_KIND.txt) · [Notenbilder r2067](../../docs/examples/README.md#notenbilder) · [Windows-Prüfbelege r2067](../../docs/evidence/r2067/README.md)

## Abnahme des Windows-Pakets

Zur Freigabe rekonstruiert der Workflow den angenommenen r2067-Quellstand und prüft seine aggregierte SHA-256-Prüfsumme. Die gebaute EXE muss für Chopin p02 ein bytegleiches Master-MusicXML zum angenommenen Lauf und ein bytegleiches Render-MusicXML zur Galerie erzeugen.

Der PDF-Vergleich prüft die p02-Seite sowie alle 58 Galerieseiten bei 144 dpi. Für den Vergleich verwendet MuseScore Studio 4.7.5 das Referenzprofil mit Leland 0.77 und den zugehörigen SMuFL-Metadaten. [Geprüfter Quellstand r2067](../../docs/evidence/r2067/README.md#geprüfter-quellstand) · [Windows-Workflow](../workflows/windows-download.yml)

## Startbeispiel

Das Startpaket enthält MIDI und WAV aus dem bisherigen öffentlichen Beispiel. Der Workflow prüft die SHA-256-Prüfsumme des Eingabearchivs und erzeugt das Beispiel-PDF mit der EXE der jeweiligen Vorschau. [Erster Start](../README.md#dein-erstes-stück) · [Skript für das Startbeispiel](start-example.ps1)

Die früheren Windows-Workflows für r1992 und r1994 sind im damaligen Repository-Stand dokumentiert. [Historische Workflows](https://github.com/Funcry241/EtuSchlopf/tree/2f3889216637099de3f66dc7a808fdeac1d11771/.github/workflows)
