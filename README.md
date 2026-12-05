# EtuSchlopf

EtuSchlopf macht Klaviernoten aus MIDI. Das Quellprojekt verarbeitet die
MIDI-Datei mit optionaler WAV derselben Einspielung und erzeugt ein Noten-PDF,
MusicXML für die Weiterbearbeitung und einen Laufbericht. Bei nachgewiesenen
Pausenkorrekturen kann die PDF-Ausgabe aus einer mitgelieferten, editierbaren
MuseScore-Partitur entstehen.

[Erster Start mit der Windows-EXE](.github/README.md#dein-erstes-stück) ·
[Notenbilder](docs/examples/README.md#notenbilder) ·
[Mathematik-Seite](docs/MATHEMATIK.md)

## Stand der Notenausgabe

Der Quellstand **r2109 / 0.10.1839** ist unter Windows geprüft. Die 58
PDF-Seiten des Windows-Vollkorpus stimmen im Druckbild mit der Galerie überein.

[Galerie](docs/examples/README.md#notenbilder) ·
[Windows-Abnahme des Quellstands](docs/DEVELOPMENT.md#windows-abnahme) ·
[Windows-x64-Vorschau](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2097-windows-preview) ·
[Prüfnachweis zur Windows-EXE](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2097-windows-preview/Windows-Pruefnachweis-r2097.json)

[![Schubert, Deutscher Tanz in As-Dur](docs/images/schubert-d783-no15-p18-r2097-seite1.png)](docs/examples/schubert-d783-no15-p18-r2097.pdf)

<a name="dein-erstes-stück"></a>

## Aus dem Quellcode starten

Installiere [Rust 1.98.0 mit Clippy und rustfmt](rust-toolchain.toml) und
[MuseScore](https://musescore.org/de/download) für die PDF-Ausgabe. Lege
`Mein Projekt.mid` im Projektordner ab. Du kannst eine gleichnamige WAV derselben
Einspielung dazulegen. Ohne WAV leitet EtuSchlopf den Zeitplan aus der MIDI-Datei
ab. Gelingt das nicht, endet der Lauf mit einer Meldung zur Ursache.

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
