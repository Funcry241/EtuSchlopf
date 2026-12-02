# Windows-Download

Die Windows-Vorschau enthält die x64-EXE, das Startbeispiel, den Prüfnachweis und die SHA-256-Prüfsummen der Downloads. GitHub bietet den öffentlichen Quellcode des Release-Commits als Archiv an. Die EXE benötigt für die PDF-Ausgabe eine MuseScore-Installation. [Windows-Downloads](https://github.com/Funcry241/EtuSchlopf/releases)

Der Windows-Einzellauf mit **r2070** bestätigt die neue Lage von neun Pausen in Chopins Etüde op. 10 Nr. 3, p02. Die editierbare MSCX ist die Quelle des zugehörigen PDFs. Der Windows-Vollkorpus r2067 umfasst 15 Partituren und 58 PDF-Seiten. [Windows-Prüfbeleg r2070](../../docs/evidence/r2070/README.md) · [Windows-Vollkorpus r2067](../../docs/evidence/r2067/README.md)

## Abnahme des Windows-Pakets

Der Workflow rekonstruiert den angenommenen r2070-Quellstand und prüft die SHA-256-Prüfsumme seines Dateiinventars. Er startet Chopin p02 mit der fertigen EXE und vergleicht Master- und Render-MusicXML anhand ihrer Prüfsummen mit dem Windows-Einzellauf. Der Laufbericht muss PDF und MSCX mit den passenden Prüfsummen bestätigen. Ein separater MuseScore-Aufruf öffnet die ausgegebene MSCX erneut und prüft das daraus erzeugte PDF.

Die p02-Prüfung verlangt bei 144 dpi pixelgleiche PDFs zur r2070-Referenz und zur erneut gerenderten MSCX. MuseScore Studio 4.7.5 verwendet dafür das Referenzprofil mit Leland 0.77 und den zugehörigen SMuFL-Metadaten. Der Workflow prüft in demselben Profil auch die Reproduzierbarkeit der 58 Galerieseiten aus r2067. [Windows-Workflow](../workflows/windows-download.yml)

## Startbeispiel

Das Startpaket enthält MIDI und WAV aus dem bisherigen öffentlichen Beispiel. Der Workflow prüft die SHA-256-Prüfsumme des Eingabearchivs und erzeugt das Beispiel-PDF mit der geprüften EXE. [Erster Start](../README.md#dein-erstes-stück) · [Skript für das Startbeispiel](start-example.ps1)

Die früheren Windows-Workflows für r1992 und r1994 sind im damaligen Repository-Stand dokumentiert. [Historische Workflows](https://github.com/Funcry241/EtuSchlopf/tree/2f3889216637099de3f66dc7a808fdeac1d11771/.github/workflows)
