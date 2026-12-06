# Windows-Download

Die Windows-Vorschau r2115 enthält die x64-EXE, das Startbeispiel, den
Prüfnachweis und die SHA-256-Prüfsummen. Eine MIDI-Datei genügt. Die EXE
übernimmt eine gleichnamige WAV derselben Einspielung, wenn sie im selben
Ordner liegt. Für PDFs verwendet sie eine lokale MuseScore-Installation.
[Windows-Vorschau r2115](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2115-windows-preview) ·
[Erster Start](../README.md#dein-erstes-stück)

## Windows-Paket vorbereiten

Der [Windows-Workflow](../workflows/windows-paket.yml) baut den aktuellen
Paketkandidaten r2126 auf Anforderung. In GitHub Actions wird
**Windows-Paket vorbereiten** für den zu prüfenden Git-Stand gestartet. Als
Eingabe dient die SHA-256 der anhand des Windows-Exports geprüften
[`accepted-release.json`](../../docs/evidence/r2126/accepted-release.json).

Der Workflow prüft die Windows-Quittung, 45 Galeriedateien und die Prüfsumme
der öffentlichen Build-Eingaben. Auf `windows-2025` baut Cargo die Engine
direkt aus diesem Git-Stand mit Rust 1.98.0 für `x86_64-pc-windows-msvc`.
[Windows-Abnahme und Prüfsummen](../../docs/evidence/r2126/README.md)

Die Startproben verwenden die paketierte EXE für Chopin p01, Chopin p02
und Mozart p01, jeweils mit WAV und mit MIDI allein. Sie vergleichen
zwölf Master- und Render-MusicXML-Dateien mit dem angenommenen Lauf.
Für Chopin p02 prüfen sie außerdem die Pausenpositionen in der MSCX und
das Druckbild nach erneutem Öffnen. MuseScore Studio 4.7.5 rendert
die 57 Seiten der Galerie zum Vergleich erneut.

Nach erfolgreicher Prüfung stehen EXE, Startbeispiel, Prüfnachweis und
Prüfsummenliste als Actions-Artefakt bereit. Der öffentliche Release und
der Wechsel der Downloadlinks sind eigene Schritte. Für die veröffentlichte
Vorschau r2115 stehen der [Prüfnachweis der EXE](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2115-windows-preview/Windows-Pruefnachweis-r2115.json),
der [angenommene Vollkorpus](https://github.com/Funcry241/EtuSchlopf/blob/v0.10.1839-r2115-windows-preview/docs/evidence/r2115/README.md)
und die [damalige Build-Anleitung](https://github.com/Funcry241/EtuSchlopf/blob/v0.10.1839-r2115-windows-preview/.github/workflows/windows-download-r2115.yml)
am Release-Tag.

## Startbeispiel

Das Startpaket enthält MIDI und WAV aus dem bisherigen öffentlichen
Beispiel und ein PDF, das die geprüfte EXE erzeugt hat.
[Skript für das Startbeispiel](start-example.ps1)

<a name="fermate"></a>

<details>
<summary>Die Generalpause vor dem ersten Ton</summary>

Deckel auf. Bank zurechtrücken. Einmal tief Luft holen. Das kleine Stück vor dem Stück steht in keinem Download.

</details>
