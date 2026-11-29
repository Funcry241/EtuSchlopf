# Windows-Download

Die Windows-Vorschau r2058 enthält die portable x64-EXE, das Quellpaket, das Startbeispiel, den Build-Nachweis und die SHA-256-Prüfsummen. Die EXE benötigt für die PDF-Ausgabe eine MuseScore-Installation. [Windows-Download r2058](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2058-windows-preview)

[Einstieg](../README.md#dein-erstes-stück) · [Notenbilder r2056](../../docs/examples/README.md#notenbilder) · [Windows-Prüfbelege für r2058 und r2056](../../docs/evidence/r2058/README.md) · [Mathematik der Nebenstimmenpausen](../../docs/MATHEMATIK.md#kapitel-6-20)

## Build und Startbeispiel

Der Windows-Workflow rekonstruiert den [abgenommenen r2058-Quellstand](../../docs/evidence/r2058/README.md#geprüfter-quellstand), baut die Vorschau und prüft das Paket. Für das Startbeispiel übernimmt er MIDI und WAV aus dem r1994-Release. Das Skript prüft die SHA-256-Summe dieses Eingabearchivs und erzeugt das Beispiel-PDF mit der aktuellen EXE. [Windows-Workflow](../workflows/windows-download.yml) · [Skript für das Startbeispiel](start-example.ps1)

Die früheren Windows-Workflows für r1992 und r1994 sind im damaligen Repository-Stand dokumentiert. [Historische Workflows](https://github.com/Funcry241/EtuSchlopf/tree/2f3889216637099de3f66dc7a808fdeac1d11771/.github/workflows)
