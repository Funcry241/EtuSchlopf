# Windows-Download

Die Windows-Vorschau r2115 enthält die x64-EXE, das Startbeispiel, den
Prüfnachweis und die SHA-256-Prüfsummen. Eine MIDI-Datei genügt. Die EXE
übernimmt eine gleichnamige WAV derselben Einspielung, wenn sie im selben
Ordner liegt. Für PDFs verwendet sie eine lokale MuseScore-Installation.
[Windows-Vorschau r2115](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2115-windows-preview) ·
[Erster Start](../README.md#dein-erstes-stück)

## Abnahme des Windows-Pakets

Der [Build](../workflows/windows-download-r2115.yml) bindet 2.397
Quelldateien an die Windows-Abnahme. Die Prüfdaten nennen die abweichenden
öffentlichen Begleittexte mit ihren Prüfsummen. Gebaut wird mit Rust 1.98.0
für `x86_64-pc-windows-msvc` auf `windows-2025`.
[Quellinventar](../../docs/evidence/r2115/accepted-source.tsv) ·
[Windows-Vollkorpus](../../docs/evidence/r2115/README.md)

Die fertige EXE verarbeitet Chopin p01, Chopin p02 und Mozart p01 je
einmal mit und ohne WAV. Der Workflow vergleicht zwölf Master- und
Render-MusicXML-Dateien mit der Windows-Abnahme. Er prüft für Chopin p02
zusätzlich die MSCX-Pausenpositionen und den PDF-Export nach erneutem
Öffnen der MSCX. MuseScore Studio 4.7.5 reproduziert separat alle 58
Seiten der Galerie.
[Prüfnachweis der EXE](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2115-windows-preview/Windows-Pruefnachweis-r2115.json)

Ein Pull Request prüft Quellinventar und Galerie. Der Windows-Paketbau
läuft nach dem Merge auf `main`. Nach bestandenen Prüfungen veröffentlicht
der Workflow die Downloads und bindet den Release-Tag an den geprüften Commit.

## Startbeispiel

Das Startpaket enthält MIDI und WAV aus dem bisherigen öffentlichen
Beispiel und ein PDF, das die geprüfte EXE erzeugt hat.
[Skript für das Startbeispiel](start-example.ps1)

<a name="fermate"></a>

<details>
<summary>Die Generalpause vor dem ersten Ton</summary>

Deckel auf. Bank zurechtrücken. Einmal tief Luft holen. Das kleine Stück vor dem Stück steht in keinem Download.

</details>
