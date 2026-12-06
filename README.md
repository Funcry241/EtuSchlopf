# EtuSchlopf

EtuSchlopf erzeugt aus MIDI mit optionaler WAV derselben Einspielung ein PDF,
MusicXML und einen Laufbericht. Bei bestätigter nativer Ausgabe liefert es
auch die editierbare MuseScore-Druckquelle.

[Erster Start mit der Windows-EXE](.github/README.md#dein-erstes-stück) ·
[Notenbilder](docs/examples/README.md#notenbilder) ·
[Mathematik-Seite](docs/MATHEMATIK.md)

## Stand der Notenausgabe

Die Galerie zeigt 15 Partituren mit 57 PDF-Seiten aus der Windows-Abnahme des
Quellstands **r2126 / 0.10.1839**. Die portable Windows-Vorschau r2115 verarbeitet
MIDI mit oder ohne WAV.

[Galerie](docs/examples/README.md#notenbilder) ·
[Windows-Abnahme des Quellstands](docs/DEVELOPMENT.md#windows-abnahme) ·
[Windows-x64-Vorschau](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2115-windows-preview) ·
[Prüfnachweis zur Windows-EXE](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2115-windows-preview/Windows-Pruefnachweis-r2115.json)

[![Schubert, Deutscher Tanz in As-Dur](docs/images/schubert-d783-no15-p18-r2126-seite1.png)](docs/examples/schubert-d783-no15-p18-r2126.pdf)

<a name="dein-erstes-stück"></a>

## Aus dem Quellcode starten

Installiere [Rust 1.98.0 mit Clippy und rustfmt](rust-toolchain.toml) und
[MuseScore](https://musescore.org/de/download) für den PDF-Export. Lege
`Mein Projekt.mid` im Projektordner ab. Eine gleichnamige WAV derselben
Einspielung ist optional. Ohne WAV nutzt EtuSchlopf die MIDI-Zeitdaten.
Scheitert die Ableitung, meldet der Lauf die Ursache.

| Aufgabe | Windows-Aufruf |
| --- | --- |
| Ein Stück verarbeiten | `.\run.cmd "Mein Projekt"` |
| Alle Stücke im Ordner verarbeiten | `.\run.cmd --all` |
| Den Korpuslauf im Browser verfolgen | `.\run.cmd --watch --all` |
| Einen passenden Take einspielen und den Korpus prüfen | `.\run.cmd --take --all` |

Watch zeigt den Fortschritt für jedes Stück und verlinkt die fertigen PDFs.

## Vollständige Aufrufreferenz

[Launcher- und Programmoptionen, Renderer und Diagnoseaufrufe](docs/DEVELOPMENT.md#vollständige-aufrufreferenz)

## Ausgaben

Partituren und Berichte liegen unter `target/etuschlopf_outputs/`. Dazu
gehört im Vollkorpuslauf `corpus_emergence.result.txt`. Nach einem
angenommenen Vollkorpus-Take übernimmt der nächste Start die geprüften
Notenpaare in `Noten/`.

| Datei oder Ordner | Inhalt |
| --- | --- |
| `Noten/` | Pro Stück das PDF zum Ansehen und die zugehörige Druckquelle (`.mscx` oder `.musicxml`) zum Bearbeiten |
| `Mein Projekt.pdf` | Druckfertige Partitur |
| `Mein Projekt.mscx` | Editierbare Druckquelle bei bestätigter nativer Ausgabe mit MuseScore 4.7.5 |
| `Mein Projekt.render.musicxml` | Für den Notensatz aufbereitete MusicXML-Fassung |
| `Mein Projekt.musicxml` | Musikalischer Master für die Analyse. Zum Ansehen dient das PDF. |
| `Mein Projekt.result.txt` | Laufbericht und Prüfbefunde |

`--all` legt Laufstatus und verfügbare Prüfbelege als
`assistant_export_latest.zip` im Projektordner ab.

<details>
<summary>Ein Walzer für zwei Pfoten</summary>

Klopfe abwechselnd links und rechts und zähle dabei immer bis drei. Betone jede Eins. Nach zwei Takten weißt du, welche Pfote der ersten zum Tanz geantwortet hat.

</details>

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
