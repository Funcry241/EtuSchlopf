# EtuSchlopf

EtuSchlopf macht Klaviernoten aus einer Einspielung. Aus einer passenden
MIDI-Datei und WAV-Aufnahme erzeugt das Rust-Programm ein Noten-PDF, MusicXML
für die Weiterbearbeitung und einen Laufbericht. Bei nachgewiesenen
Pausenkorrekturen kann die PDF-Ausgabe aus einer mitgelieferten, editierbaren
MuseScore-Partitur entstehen.

[Erster Start mit der Windows-EXE](.github/README.md#dein-erstes-stück) ·
[Notenbilder](docs/examples/README.md#notenbilder) ·
[Mathematik-Seite](docs/MATHEMATIK.md)

## Stand der Notenausgabe

Der Quellstand **r2086 / 0.10.1839** bündelt die technischen Ausgaben des
Launchers unter `target/etuschlopf_outputs/`. Alle 58 PDF-Seiten des
Windows-Vollkorpus sind pixelgleich mit der Galerie r2082. EtuSchlopf
richtet Notenhälse in belegten Halteketten und bei freien Vierteln und
Halben aus. Eindeutig geordnete Einzelköpfe verschiedener Stimmen
erhalten getrennte Hälse.
[Windows-Abnahme r2086](docs/evidence/r2086/README.md) ·
[Änderungsprotokoll](CHANGELOG.md#r2086--0101839) ·
[Vorher-Nachher-Ausschnitte für Schubert und Mozart](docs/images/forum/README.md#halsrichtung-in-r2077-und-r2078)

[![Schubert, geänderte Notenhälse in Halteketten](docs/images/forum/schubert-halsrichtung-r2076-r2077.png)](docs/images/forum/README.md#halsrichtung-in-r2077-und-r2078)

Die Galerie zeigt 15 Partituren aus der Windows-Abnahme **r2082**.
Die Windows-Vorschau hat den geprüften Stand **r2082**.
[Galerie](docs/examples/README.md#notenbilder) ·
[Windows-Vorschau r2082](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2082-windows-preview) ·
[Prüfnachweis zur Windows-EXE](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2082-windows-preview/Windows-Pruefnachweis-r2082.json) ·
[Frühere Prüfbelege](docs/examples/README.md#ältere-stände)

<a name="dein-erstes-stück"></a>

## Aus dem Quellcode starten

Installiere [Rust 1.98.0 mit Clippy und rustfmt](rust-toolchain.toml) und
[MuseScore](https://musescore.org/de/download) für die PDF-Ausgabe. Lege
`Mein Projekt.mid` und `Mein Projekt.wav` im Projektordner ab. Beide Dateien
müssen zur selben Einspielung gehören.

Führe im Projektordner den passenden Befehl aus.

| Aufgabe | Windows-Aufruf |
| --- | --- |
| Ein Stück verarbeiten | `.\run.cmd "Mein Projekt"` |
| Alle Stücke im Ordner verarbeiten | `.\run.cmd --all` |
| Den Korpuslauf im Browser verfolgen | `.\run.cmd --watch --all` |
| Einen passenden Take einspielen und den Korpus prüfen | `.\run.cmd --take --all` |

Der Launcher koordiniert Build, Strict-Prüfungen und Export. EtuSchlopf Watch
zeigt Fortschritt, Laufzeiten und die Links zu den erzeugten PDFs.

## Vollständige Aufrufreferenz

Die [technische Referenz](docs/DEVELOPMENT.md#vollständige-aufrufreferenz)
enthält alle Launcher- und Programmoptionen, die Renderer-Konfiguration und
Beispiele für Diagnoseaufrufe.

## Ausgaben

Nach einem angenommenen Vollkorpus-Take übernimmt der nächste reguläre
Start die geprüften Notenpaare in `Noten/`. Der Quellprojekt-Launcher
schreibt die laufbezogenen Partituren und Berichte einschließlich
`corpus_emergence.result.txt` unter `target/etuschlopf_outputs/`.

| Datei oder Ordner | Inhalt |
| --- | --- |
| `Noten/` | Pro Stück das PDF zum Ansehen und die zugehörige Druckquelle (`.mscx` oder `.musicxml`) zum Bearbeiten |
| `Mein Projekt.pdf` | Druckfertige Partitur |
| `Mein Projekt.mscx` | Editierbare Druckquelle bei bestätigter nativer Ausgabe mit MuseScore 4.7.5 |
| `Mein Projekt.render.musicxml` | Für den Notensatz aufbereitete MusicXML-Fassung |
| `Mein Projekt.musicxml` | Musikalischer Master für die Analyse. Zum Ansehen dient das PDF. |
| `Mein Projekt.result.txt` | Laufbericht und Prüfbefunde |

Für den Vollkorpus erstellt `--all` zusätzlich `assistant_export_latest.zip`
im Projektordner. Der Export enthält den Laufstatus und die verfügbaren
Prüfbelege.

## Dokumentation und Beiträge

- [Dokumentationswegweiser](docs/README.md)
- [Änderungsprotokoll](CHANGELOG.md)
- [Beiträge und Fehlerberichte](docs/CONTRIBUTING.md)
- [Sicherheit](docs/SECURITY.md)
- [Umgang miteinander](docs/CODE_OF_CONDUCT.md)
- [Barrierefreiheit](docs/ACCESSIBILITY.md)

## Lizenz

Der eigene EtuSchlopf-Code steht unter der
[MIT-Lizenz](docs/licenses/EtuSchlopf-MIT.txt).
[Fremdlizenzhinweise](docs/THIRD_PARTY_NOTICES.md) ·
[Musikquellen und Rechte](docs/examples/README.md#quellen-und-rechte)

<a name="fermate"></a>

<details>
<summary>Unter der Klavierbank</summary>

Ein zweiter Zettel, diesmal verkehrt herum: **H – C – A – B**. Der Otter spielt von rechts nach links. Schon sitzt Bach wieder am Klavier.

Auf der Rückseite steht nur [„Da capo“](.github/README.md#fermate).

</details>
