# EtuSchlopf

EtuSchlopf erzeugt aus MIDI mit optionaler WAV derselben Einspielung ein PDF,
MusicXML und einen Laufbericht. Den Notensatz und das PDF berechnet das
Programm selbst.

EtuSchlopf ist ein Experiment und sagt kein Ergebnis zu. Nicht jede MIDI-Datei
oder Aufnahme ergibt eine Partitur, und eine fertige Partitur kann Fehler
enthalten.

[Erster Start mit der Windows-EXE](.github/README.md#dein-erstes-stück) ·
[Notenbilder](docs/examples/README.md#notenbilder) ·
[Warum bleibt die Pause bei Chopin stehen?](docs/MATHEMATIK-VOLLKORPUS.md#lesen-r2281) · [Mathematik](docs/MATHEMATIK.md)

## Stand der Notenausgabe

**r2281** · EtuSchlopf setzt und druckt die Noten selbst. Für den PDF-Druck brauchst du kein MuseScore. Die [16 Partituren](docs/examples/README.md#notenbilder) zeigen 86 Seiten aus dem Linux-Lauf. [Prüfung und Grenzen](docs/evidence/r2281/README.md) · [Schubert und Chopin im Vergleich](docs/community/Clavio-r2281.md)

[Portable Windows-Version r2281](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2281)

[Windows x64 · EXE](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2281/EtuSchlopf-Windows-x64-r2281.exe) · [ZIP mit Lizenzen und Prüfbericht](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2281/EtuSchlopf-Windows-x64-r2281.zip)

[16 Partituren mit Druckquellen](docs/examples/README.md#notenbilder) · [Klickzeit bei kleinen Spielungenauigkeiten](docs/MATHEMATIK.md#klickzeit)

[![Schubert, Deutscher Tanz in As-Dur](docs/images/schubert-d783-no15-p18-r2281-seite1.png)](docs/examples/schubert-d783-no15-p18-r2281.pdf)

<a name="dein-erstes-stück"></a>

## Aus dem Quellcode starten

Installiere [Rust 1.98.0 mit Clippy und rustfmt](rust-toolchain.toml). Lege
`Mein Projekt.mid` im Projektordner ab. Eine gleichnamige WAV derselben
Einspielung ist optional. Ohne WAV nutzt EtuSchlopf die MIDI-Zeitdaten.
Scheitert die Ableitung, meldet der Lauf die Ursache.

| Aufgabe | Windows-Aufruf |
| --- | --- |
| Ein Stück verarbeiten | `.\run.cmd "Mein Projekt"` |
| Alle Stücke im Ordner verarbeiten | `.\run.cmd --all` |
| Den Korpuslauf im Browser verfolgen | `.\run.cmd --watch --all` |
| Einen passenden Take einspielen und den Korpus prüfen | `.\run.cmd --take --all` |

Für den Ordnerlauf bitte eindeutige Projektnamen ohne doppelte Eingabeendung verwenden. Eine WAV ohne zugehörige MIDI-Datei bleibt unberührt. Der Ordnerlauf braucht den PDF-Nachweis. `--no-pdf` ist für den Einzelaufruf vorgesehen. Bei `--all` ignoriert der Launcher diese Option, die direkt gestartete Programmdatei lehnt die Kombination ab.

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
| `Noten/` | Pro Stück das PDF zum Ansehen und die MusicXML zum Bearbeiten |
| `Mein Projekt.pdf` | Gesetzte Partitur als PDF |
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
