# Windows-Download

Die Windows-Vorschau enthält die x64-EXE, das Startbeispiel, den
Prüfnachweis und die SHA-256-Prüfsummen der Downloads. GitHub bietet den
öffentlichen Quellcode des Release-Commits als Archiv an. Die EXE
benötigt für die PDF-Ausgabe eine MuseScore-Installation.
[Windows-Downloads](https://github.com/Funcry241/EtuSchlopf/releases)

Der [Windows-Vollkorpus r2082](../../docs/evidence/r2082/README.md) umfasst
15 Partituren und 58 PDF-Seiten. Der Beleg nennt die Druckquellen und
Dateiprüfsummen für alle Stücke.

## Abnahme des Windows-Pakets

Das [Windows-Paket](../workflows/windows-download.yml) verwendet
2.380 Dateien anhand des veröffentlichten r2082-Inventars. Es prüft
2.374 Dateien gegen die Abnahme und sechs redaktionelle Begleitdateien
gegen die in den Abnahmedaten verzeichneten öffentlichen Fassungen.
Es baut mit Rust 1.98.0 für
`x86_64-pc-windows-msvc` auf dem Runner `windows-2025`. Der Prüfnachweis
bindet den getesteten Commit, das Inventar, den angenommenen Take,
den Buildkontext und die SHA-256-Werte der Downloads zusammen.

Die Prüfungen mit der fertigen EXE verwenden die öffentlich verfügbaren,
per SHA-256 gebundenen MIDI/WAV-Paare Chopin p01, Chopin p02 und Mozart
p01. Jedes Projekt liefert zwei MusicXML-Dateien. Die Master- und
Render-Dateien müssen exakt zur Windows-Abnahme passen. Für Chopin p02
bindet der Laufbericht auch PDF und MSCX. Der Prüfer vergleicht die zehn gesetzten
Pausenoffsets in der MSCX und die PDF-Seite mit der Abnahme. Ein
separater MuseScore-Aufruf öffnet die ausgegebene MSCX erneut und
prüft das daraus erzeugte PDF.

Die GitHub-Prüfung reproduziert zusätzlich alle 58 Galerieseiten bei
144 dpi aus ihren veröffentlichten Druckquellen. MuseScore Studio 4.7.5
verwendet dabei das Referenzprofil mit Leland 0.77 und den zugehörigen
SMuFL-Metadaten. Im Release-Beleg sind dieser Renderer-Lauf und der
MusicXML-Vergleich aus der paketierten Engine als getrennte Prüfungen
ausgewiesen. Die übrigen zwölf Projekte stützen sich auf den bestätigten
Windows-Vollkorpus für denselben Quellstand und dieselben
Werkzeugversionen.

Ein Pull Request kann das Paket prüfen. Der Veröffentlichungsschritt
ist auf die Hauptlinie beschränkt. Er bindet den Release-Tag an den
geprüften Commit und überprüft die Prüfsummen vor dem Upload.

## Startbeispiel

Das Startpaket enthält MIDI und WAV aus dem bisherigen öffentlichen
Beispiel. Der Workflow prüft die SHA-256-Prüfsumme des Eingabearchivs
und erzeugt das Beispiel-PDF mit der geprüften EXE. [Erster Start](../README.md#dein-erstes-stück) ·
[Skript für das Startbeispiel](start-example.ps1)

[Windows-Einzelbeleg r2070](../../docs/evidence/r2070/README.md) ·
[Windows-Vollkorpus r2067](../../docs/evidence/r2067/README.md) ·
[Historische Workflows r1992 und r1994](https://github.com/Funcry241/EtuSchlopf/tree/2f3889216637099de3f66dc7a808fdeac1d11771/.github/workflows)

<a name="fermate"></a>

<details>
<summary>Die Generalpause vor dem ersten Ton</summary>

Deckel auf. Bank zurechtrücken. Einmal tief Luft holen. Das kleine Stück vor dem Stück steht in keinem Download.

</details>
