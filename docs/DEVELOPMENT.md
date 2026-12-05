# Technische Referenz und Quellenarbeit

<a name="windows-abnahme"></a>

## Windows-Abnahme des Quellstands

Windows nahm **r2115 / 0.10.1839** am 5. Dezember 2026 mit
`.\run.cmd --take --all` an. Der Lauf endete mit Exitcode 0.

| Prüfung | Ergebnis |
| --- | --- |
| Eingabeform des Vollkorpus | **15 von 15 Projekten mit MIDI und WAV** |
| Ausgabe | 15 Partituren mit 58 PDF-Seiten |
| Strict Clippy | Exitcode 0 |
| Strict-Tests | 3.480 bestanden, 0 fehlgeschlagen, 10 ignoriert |
| Ausführungsaudit | 11 Stücke vollständig, 4 mit Modellgrenze bei Vorschlagsnoten |
| SHA-256 des angenommenen Quellpakets | `46ddc93087c51ff72890215a1f0e2549ae47b709b8e880df491851d3a25fd0bd` |

[Abnahmebeleg](evidence/r2115/README.md) · [Notenbilder](examples/README.md#notenbilder)

## Vollkorpus-Gegenprobe ohne WAV

Unter Windows lief r2115 für alle 15 Stücke auch mit **MIDI ohne WAV**.
Im Vergleich zum Windows-Lauf mit WAV sind alle 15 Master- und 15
Render-MusicXML bytegleich. Alle 58 PDF-Seiten sind bei 144 dpi pixelgleich.
Die Galerie verwendet die PDFs aus dem Windows-Lauf mit WAV.
[Prüfumfang und Herkunft](evidence/r2115/README.md#gegenprobe-ohne-wav)

## Portabler Windows-Download

Die verfügbare portable Windows-EXE hat den Stand **r2097** und setzt eine
gleichnamige WAV derselben Einspielung voraus.
[Windows-Download](../.github/README.md#dein-erstes-stück) · [Prüfnachweis des Downloadpakets r2097](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2097-windows-preview/Windows-Pruefnachweis-r2097.json) · [Notenbilder r2097](https://github.com/Funcry241/EtuSchlopf/blob/v0.10.1839-r2097-windows-preview/docs/examples/README.md#notenbilder)

Nach Angabe des Projektinhabers entsteht der Code vollständig mit KI-Assistenten.
Zielsetzung, Gegenprüfung und Abnahme liegen beim Menschen.

- [Mathematik in EtuSchlopf](MATHEMATIK.md)
- [Forschungsbezüge](../docs/RESEARCH_CONTEXT.md)
- [Kaltstart und Architektur](../docs/assistant_memory/000_start_here.md)

<a name="etuschlopf"></a>

Fehlerberichte sind willkommen. Größere Änderungen bitte vorab besprechen.
Es gibt keine garantierten Antwortzeiten, Fehlerbehebungen oder Unterstützung
älterer Versionen.

[Beiträge](../docs/CONTRIBUTING.md) · [Sicherheit](../docs/SECURITY.md) ·
[Verhaltenskodex](../docs/CODE_OF_CONDUCT.md) · [Barrierefreiheit](../docs/ACCESSIBILITY.md) ·
[Dokumentationswegweiser](../docs/README.md)

## Die Eingänge

Ein Projekt braucht eine MIDI-Datei, zum Beispiel `Mein Projekt.mid`. Eine
gleichnamige `Mein Projekt.wav` aus derselben Einspielung ist optional. Fehlt
sie, nutzt EtuSchlopf den direkten MIDI-Import oder leitet bei ausreichender
MIDI-Evidenz ein freies Notationsraster ab.

EtuSchlopf meldet einen Eingabefehler, wenn die automatische Suche mehrere
gleichnamige WAV-Dateien findet oder eine zugeordnete WAV unlesbar ist. Beim
freien Raster führt ein gescheiterter Audioabgleich zur Ablehnung. Ein
ausdrücklich angegebener WAV-Pfad muss erreichbar sein.

Beim Audioabgleich prüft EtuSchlopf MIDI-Ereignisse gegen die beobachtete
Klangspur. Die jeweilige Verarbeitungsregel entscheidet über die Notation.

Der Quellprojekt-Launcher schreibt die laufbezogenen Notendateien und
Berichte nach `target/etuschlopf_outputs/`. Dazu gehören die folgenden
Projektdateien und im Vollkorpus auch `corpus_emergence.result.txt`.

| Datei | Rolle |
| --- | --- |
| `Mein Projekt.musicxml` | musikalischer Master für den weiteren Ablauf |
| `Mein Projekt.render.musicxml` | für die sichtbare Notation bestimmte Fassung |
| `Mein Projekt.pdf` | durch einen externen Renderer gesetzte Seiten |
| `Mein Projekt.result.txt` | Befunde, Laufbelege und Ergebnisprojektionen |

Nach erfolgreichen Läufen legt der separate Machine-Evidence-Export seine
ZIPs und Korpus-Commits unter `target/etuschlopf_neuro_evidence/` im jeweiligen
Projektordner ab. Ein fest eingebauter privater Transferordner wird dafür
nicht benötigt. Die Aufräumlogik arbeitet nur in diesem lokalen
Evidence-Verzeichnis; bereits vorhandene externe Archive werden nicht
verschoben oder gelöscht. `assistant_export_latest.zip` bleibt separat im
Projekt-Root.

Ein Unterschied zwischen Master- und Render-MusicXML braucht einen belegten Übergang.

Im Bericht nennt `ProjectInputForm` die Eingabeform `midi_only` oder
`midi_wav`. `NotationTimeInput` zeigt den Importpfad. `midi_free_performance`
steht für das freie Raster ohne WAV. Vollständig leise Anschlagsgruppen bleiben
dort `PlaybackOnly`. Die `QuietCluster`-Zeilen nennen Quellordinal und
Velocity und kennzeichnen die Anschläge als akustisch unbestätigt.

## Eine Maschine in Gang setzen

Der Windows-Launcher `run.cmd` verwendet [Rust 1.98.0 mit Clippy und
rustfmt](../rust-toolchain.toml). Für PDF-Ausgabe braucht er eine externe
MuseScore-Installation. Die separaten
[PDF-Diagnosewerkzeuge](../tools/assistant_diagnostics/README.md) verwenden
Python ab 3.10, pypdfium2 5.14.0 und MuseScore 4.7.4 für ihren Vorabcheck.

1. Repository klonen und in den Projektordner wechseln.
2. Rust mit `rustup` bereitstellen und die festgelegte Toolchain verfügbar machen.
3. Die eigene MIDI-Datei in den Projektordner legen. Eine passende gleichnamige
   WAV-Datei kann danebenliegen.
4. Ein Projekt starten:

```cmd
.\run.cmd "Mein Projekt"
```

Alle erkannten Projekte im Ordner verarbeiten:

```cmd
.\run.cmd --all
```

Der Ordnerlauf verwendet die jeweils zugeordnete WAV, wenn eine vorhanden ist.
Für eine Einzelprobe ohne WAV lege die MIDI-Datei in einen eigenen Ordner ohne
gleichnamige WAV-Aufnahme und gib beim Einzelaufruf den MIDI-Pfad an.

Für diese Befehle brauchst du eigene Eingaben.

Der Launcher koordiniert Build, Prüfungen, Lauf und Belegausgabe. Strict ist
der Standard. Die Wiederverwendung geprüfter Ergebnisse braucht ihre Belege.

## Die GUI: EtuSchlopf Watch

Mit `--watch` öffnet der Launcher die grafische Laufansicht im Browser:

```cmd
.\run.cmd --watch --project "Mein Projekt"
.\run.cmd --watch --all
```

`--show` und `--display` sind gleichwertige Aliase. Der Launcher baut und startet
das mitgelieferte Watch-Programm bei Bedarf automatisch. Die Browseransicht ist
lokal unter `http://127.0.0.1:47623/` erreichbar.

Die GUI zeigt den aktuellen Launcher-, Korpus- und Projektzustand, die laufende
Verarbeitungsphase, Lauf- und Phasenzeiten sowie den Zeitpunkt der letzten
Beobachtung. Im Korpuslauf kommen Fortschrittsbalken, aktive Projekte und eine
aufklappbare Projektliste hinzu. Projektlinks öffnen die bereitgestellten PDFs;
die Ansicht lädt diese vorab als Browser-Blobs, damit geladene PDFs nach dem
Laufende weiter geöffnet werden können.

Watch ist eine beobachtende Oberfläche. Die musikalische Verarbeitung startet
über den Aufruf von `run.cmd`; die GUI verändert weder Eingaben noch
Notationsentscheidungen. Ist Watch nicht verfügbar, meldet der Launcher dies
und setzt den musikalischen Lauf fort. Der vom Launcher gestartete
Watch-Prozess wird am Laufende beendet; die Browserseite bleibt geöffnet und
erhält danach keine neuen Zustände.

Das Watch-Programm liegt in
[`tools/etuschlopf_watch/`](../tools/etuschlopf_watch/). Es lässt sich auch separat
mit `tools\etuschlopf_watch\run.cmd` starten. Bei diesem separaten Einstieg
kann es bei nicht verfügbarer Webansicht auf die native Watch-Oberfläche
zurückfallen; der Windows-Launcher fordert ausdrücklich die Webansicht an.

## Vollständige Aufrufreferenz

Die folgenden Tabellen erfassen die Launcher- und Programmoptionen
einschließlich Aliasen und Standardwerten. Grundlage sind
[`src/cli.rs`](../src/cli.rs),
[`src/bin/etuschlopf_launcher.rs`](../src/bin/etuschlopf_launcher.rs) und der
[Take-Bootstrap](../src/bin/etuschlopf_take_bootstrap.rs).

### Launcher: Projekt, GUI, Prüfungen und Exporte

Aufruf: `.\run.cmd [Launcher-Optionen] "Projektname" [Programmoptionen]`.
Setze in der Windows-Eingabeaufforderung `set "ETUSCHLOPF_LOW_RAM=1"`,
um den Start auf einem speicherbegrenzten Runner zu entlasten. Bootstrap,
Cargo-Build und Clippy verwenden dann je einen Cargo-Job. Die vollständigen
Strict-Tests laufen mit einem Test-Thread und ohne parallelen Test-Vorbau.
Bei `run.cmd --all` startet standardmäßig ein Projekt mit einem Solver-Worker.
Eine bereits gesetzte Vorgabe `ETUSCHLOPF_CORPUS_JOBS` hat Vorrang für den Korpus.
Der RAM-Modus kann die Gesamtlaufzeit verlängern.

Für den regulären Lauf ist ein Projekt, `--all` oder `--visual-preflight`
anzugeben. `--clippy-deep` ist ein eigenständiger Diagnosemodus.

| Option / Argument | Wirkung und Standard |
| --- | --- |
| `"Projektname"` | Verarbeitet die MIDI des Projekts und verwendet eine gegebenenfalls vorhandene gleichnamige WAV. Namen mit Leerzeichen in Anführungszeichen setzen. |
| `--project "Projektname"`, `--project="Projektname"` | Explizite Projektauswahl; der Launcher übersetzt sie in das positionale Programmargument. |
| `--all` | Verarbeitet die Projekte im Ordner mit den jeweils zugeordneten Eingaben und erstellt den Korpusbericht sowie gebundene Korpusbelege. Aliase: `-all`, `/all`. |
| `--watch` | Startet die lokale Watch-GUI für den Lauf. Standard: aus. Aliase: `--show`, `--display`. |
| `--strict` | Kompatibilitätsschalter: Strict samt regulärem Clippy- und Testvertrag ist bereits der Standard. `strict.cmd` ruft `run.cmd --strict` auf. |
| `--force` | Erzwingt einen Build statt der Wiederverwendung eines verifizierten Programm-Binarys. Im Visual-Preflight erzwingt es außerdem erneutes Rendern statt Renderer-Wiederverwendung. Beim Take kann es auch die erneute Übernahme eines gleichen Versionsstands verlangen. Gates bleiben wirksam. |
| `--clippy-deep` | Eigenständige vertiefte Clippy-Diagnose, ohne musikalischen Projektlauf; Ausgabe in `etuschlopf.deep-clippy.txt`. Mit `--force` kombinierbar. |
| `--visual-preflight` | Startet ohne Projektauswahl den eigenen Visual-Preflight-Ablauf mit dessen gebundener Projektauswahl und Renderer-Prüfung. Aliase: `-visual-preflight`, `/visual-preflight`, `--quick-visual`, `--fast-visual`. Mit Projekt oder `--all` bleibt der normale Strict-Lauf das Ziel; das Visual-Preflight-Testgate ist dort bereits integriert. |
| `--assistant-export-pdf` | Nimmt PDFs zusätzlich in den optionalen PDF-Exportumfang des Assistant-Exports auf. Standard: Minimalexport ohne PDF-Opt-in. Aliase: `--export-pdf`, `--with-pdf`. Die normale PDF-Erzeugung steuert weiterhin `--no-pdf`. |
| `--inventory` | Ergänzt einen Einzelprojekt- oder Korpuslauf um `EtuSchlopf.inventory.json` und `EtuSchlopf.inventory.xlsx`, gebunden an Lauf und Quellstand; Verträge ESI-3, ARCH-4, CMS-1 und XLSX-3. Standard: aus. |
| `--take` | Lässt den transaktionalen Bootstrap ein geeignetes Source-/Take-ZIP aus Projektordner oder Benutzer-Downloads auswählen und prüfen. Mit Projekt oder `--all` wird anschließend der entsprechende Lauf gestartet. Ein Assistant-Export ist kein installierbarer Take. |

**Weitergabe im Korpuslauf:** Der aktuelle Launcher startet das Programm bei
`--all` mit `--all` und gegebenenfalls `--writer-trace[=…]`. Weitere
Programmoptionen wie `--jobs`, `--no-pdf`, `--layout-pages` oder `--corpus-out`
werden in diesem Launcherpfad nicht weitergereicht. Die Launcheroptionen
`--watch`, `--inventory`, `--force` und die Exportauswahl verarbeitet der
Launcher selbst. Für einen Batch mit weiteren Programmoptionen ist der direkte
Programmaufruf unten maßgeblich.

Der eigenständige Visual-Preflight wählt sein Projekt aus dem frischen,
hashgebundenen Korpusmanifest und dessen Hotspot-Bericht. Fehlt eine aktuelle
Auswahl, ist zunächst ein vollständiger Korpuslauf erforderlich.

### Programm: Verarbeitung, Ausgaben und Diagnose

Diese Optionen gehören zum Programm `etuschlopf`. Bei einem normalen
Einzelprojekt gibt `run.cmd` sie an das Programm weiter. Der direkte Aufruf
lautet `etuschlopf [OPTIONS] [INPUT]`.

| Option / Argument | Wirkung und Standard |
| --- | --- |
| `[INPUT]` | Projektname oder Eingabepfad (`.mid`, `.midi`, `.wav`). Für ein Projekt muss eine MIDI-Datei verfügbar sein. |
| `--all` | Ordnerlauf mit den jeweils zugeordneten Eingaben, eigenen Ausgaben pro Projekt und anschließendem Korpusbericht. Aliase: `-all`, `/all`. |
| `--corpus-emergence` | Wertet vorhandene `*.result.txt` zu einem Korpusbericht mit PassOrder-/Obstruction-Audit aus, ohne Musikmutation. Für diesen Modus ohne Projekt den direkten Programmaufruf verwenden. |
| `--output-dir <ORDNER>` | Gemeinsames Ausgabeverzeichnis für Projektdateien beim direkten Programmaufruf. Der Quellprojekt-Launcher setzt `target/etuschlopf_outputs/`. |
| `--corpus-out <PFAD>` | Pfad des Korpus-/Mathematikberichts. Standard ist `corpus_emergence.result.txt` im Arbeitsverzeichnis. Bei direktem `--all` mit eigenem `--output-dir` gib einen Berichtspfad unmittelbar in diesem Ordner an. |
| `--use-corpus-cache` | Erlaubt im Einzellauf, eine vorhandene `corpus_emergence.result.txt` als rein beobachtenden Cache zu lesen. Standard: ignorieren. |
| `--out <PFAD>` | Pfad des Ergebnisberichts. Standard: `<Projekt>.result.txt`. |
| `--musicxml-out <PFAD>` | Pfad der erzeugten Master-MusicXML-Datei. Standard: `<Projekt>.musicxml`; die Renderfassung wird separat abgeleitet. Die Ausgabe ist keine alternative Eingabequelle. |
| `--pdf-out <PFAD>` | Pfad der PDF-Ausgabe bei verfügbarem Renderer. Standard: `<Projekt>.pdf`. |
| `--reference-wav <PFAD>` | Explizite WAV-Referenz für den Einzellauf. Eine nicht erreichbare Datei führt zum Abbruch. Ohne Angabe sucht das Programm nach einer gleichnamigen WAV im Eingabeordner. Fehlt sie, kann der Lauf aus der MIDI allein arbeiten. |
| `--no-pdf` | Überspringt die PDF-Erzeugung. Standard: PDF-Erzeugung anfordern. |
| `--renderer-available` | Interne, nur lesende Startabfrage der Download-EXE über die vorhandene MuseScore-Suche. Exit 0: ausführbare Renderer-Datei gefunden; Exit 3: nicht gefunden. Kein Projektlauf und keine PDF-Erzeugung; im normalen Programm-Hilfetext ausgeblendet. |
| `--layout-pages <ANZAHL>` | Feste Zielseitenzahl. Ohne Angabe bestimmt das Programm sie anhand der Dichte. |
| `--no-polish` | Überspringt die Notensatz-Politur; Prüfmodus ohne MusicXML-Ausgabe. Standard: Politur aktiv. |
| `--lenient-partial-voices` | Unterfüllte Nebenstimmen erzeugen Warnungen statt Blockern. Standard: strenge Behandlung. Dies ist eine fachliche Prüfoption, kein Abschalten der Strict-Build-Gates. |
| `--top <ANZAHL>` | Anzahl der wichtigsten Warnungen/Hotspots im Bericht. Standard: `12`. |
| `--writer-trace[=<TAKTE>]` | Zusätzliche Render-Writer-Snapshots und ausführliche Balken-Diagnosen. Ohne Wert für alle Takte, mit `--writer-trace=5,7` nur für diese Takte. Ein Filter muss mit `=` angeschlossen werden. Standard: kein ausführlicher Trace; Balken-Auffälligkeiten und Summen bleiben sichtbar. |
| `--jobs <WERT>` | Gesamtbudget für Rechenparallelität: `auto`, `max` oder eine positive Zahl. Standard: `auto`, erkannte logische Threads minus eins, mindestens eins. `1` für seriellen Betrieb, `max` für volle Parallelität. Beim direkten Batch wird das Budget auf höchstens zwei gleichzeitige Projekte verteilt. Die semantische Suchbreite bleibt davon getrennt festgelegt. |
| `-h`, `--help` | Zeigt die Programmhilfe. |
| `-V`, `--version` | Zeigt die Programmversion. |

**Direkter Programmaufruf:** Nach einem erfolgreichen Strict-Build liegt das
Windows-Programm normalerweise unter `target\strict\etuschlopf.exe`.
Beispielsweise:

```cmd
.\target\strict\etuschlopf.exe --help
.\target\strict\etuschlopf.exe --version
.\target\strict\etuschlopf.exe --corpus-emergence --corpus-out "Korpusbericht.txt"
.\target\strict\etuschlopf.exe --all --jobs 4 --no-pdf
```

Falls das Binary noch fehlt, lässt es sich mit
`cargo build --locked --profile strict --bin etuschlopf` bauen. Der direkte
Programmstart führt die Launcher-Schritte für Tests, Exporte, Inventur und
Watch nicht aus. Für die Programmhilfe ist er auch deshalb der passende Weg:
`run.cmd --help` ohne Laufziel wird vom Launcher als fehlender Aufruf behandelt.

### Interne Schalter

| Schreibweise | Status |
| --- | --- |
| `--recover-pending-take` | Interner Recovery-Einstieg des gesicherten Take-Bootstraps, bei offener Transaktion durch `run.cmd` aufgerufen. |
| `--recover-pending-public-artifacts` | Interner Recovery-Einstieg des gesicherten Bootstraps für einen offenen Public-Artifact-Vorgang, ebenfalls durch `run.cmd` koordiniert. |

### Beispiele für kombinierte Aufrufe

```cmd
.\run.cmd --watch --project "Mein Projekt" --jobs 4
.\run.cmd --project "Mein Projekt" --writer-trace=5,7 --top 20
.\run.cmd --project "Mein Projekt" --layout-pages 6 --pdf-out "Meine Fassung.pdf"
.\run.cmd --watch --all --inventory --assistant-export-pdf
.\run.cmd --visual-preflight
.\run.cmd --clippy-deep
.\run.cmd --take --watch --all
```

### Renderer festlegen und separate Diagnosewerkzeuge

Der Renderer kann über die Umgebungsvariable `ETUSCHLOPF_PDF_RENDERER`
ausdrücklich angegeben werden, zum Beispiel in der Windows-Eingabeaufforderung:

```cmd
set "ETUSCHLOPF_PDF_RENDERER=C:\Program Files\MuseScore 4\bin\MuseScore4.exe"
.\run.cmd --project "Mein Projekt"
```

Ohne diese Angabe sucht EtuSchlopf unter anderem in Windows-Registry und
Standardpfaden sowie im `PATH` nach MuseScore-/mscore-Aufrufen.

Zusätzlich enthält das Projekt separat aufrufbare Python-Diagnosewerkzeuge
für Vorabcheck, Exportvergleich und das Extrahieren von Register-/Schlüssel-
Eingaben. Ihre eigenen Argumente gehören zum jeweiligen Hilfsprogramm;
`run.cmd` startet sie nicht automatisch. Beispiele und Voraussetzungen stehen
in der [Diagnose-README](../tools/assistant_diagnostics/README.md), die vollständige
Argumenthilfe liefert jeweils `python <Skriptpfad> --help`.

## Vom Ereignis zur Gestalt

Die Verarbeitung bindet musikalische Ereignisse an lesbare Notation. Sie umfasst

- Ereignis- und Quellidentität über mehrere Verarbeitungsschritte;
- Stimmen, Hände und zeitliche Belegung;
- rhythmische Darstellung, Pausen und Balkenzusammenhänge;
- Register, Schlüssel und Oktavdarstellung;
- getrennte Master- und Renderzustände;
- Layout, Renderer-Beobachtung und gebundene Ergebnisberichte.

Diese Bereiche besitzen eigene fachliche Grenzen. Eine günstigere Geometrie
begründet für sich noch keinen musikalischen Eingriff. Ein erfolgreiches
Schreiben beweist für sich noch keine zulässige Herkunft.

## Was bleiben muss

Im Quellbaum begegnen einem Begriffe wie *Occurrence*, *Lineage*, *Custody*,
*Receipt*, *Authority* und *Adoption*. Sie beschreiben verschiedene Fragen:

| Begriff | Die Frage dahinter |
| --- | --- |
| Occurrence | Welches konkrete Ereignis ist gemeint? |
| Lineage | Aus welchem Zustand ist dieser Zustand hervorgegangen? |
| Custody | Wie bleibt die Herkunft im Übergang erhalten? |
| Authority | Welche Instanz darf diese Art von Veränderung ausführen? |
| Receipt | Welcher Beleg bindet den ausgeführten Übergang? |
| Adoption | Welcher erzeugte Zustand wurde tatsächlich übernommen? |

Die jeweiligen Verträge und Implementierungen definieren die Begriffe und
zulässigen Übergänge. Ungeklärte Herkunft bleibt offen.

## Zeugen und Übergänge

Die Architektur trennt die Beobachtung eines Sachverhalts von der Befugnis,
aus ihm eine Änderung abzuleiten. Zwischen Vorschlag und übernommener Fassung
liegen Prüfungen und die Bindung an konkrete Zustände. Im Repository finden
sich deshalb neben musikalischer Verarbeitung zahlreiche Verträge, Audits,
Readbacks und Tests für die Grenzen dieser Verarbeitung.

Auch die Grenzen selbst sind Gegenstand der Prüfung. Ein neuer Reparaturpfad
braucht eine kausale Beschreibung seiner Fehlerklasse. Eine bekannte Etüde oder
Taktnummer kann einen Befund zeigen; sie soll die allgemeine Regel nicht ersetzen.
Synthetische Tests untersuchen den Zusammenhang. Der reale Korpus prüft seine
Breite und seine tatsächlichen Folgen.

Der erste systematische Einstieg in diese Ebene ist
[`docs/assistant_memory/000_start_here.md`](../docs/assistant_memory/000_start_here.md).
Die dort beschriebene Lesereihenfolge führt zu den Architekturhinweisen und den
zuständigen Verträgen. Historische Notizen können die Suche verkürzen. Aktuelle
Quellen und gebundene Laufbelege entscheiden über den aktuellen Zustand.

<details>
<summary>Der Taktgeber hat einen freien Abend</summary>

Stell ein Metronom auf 60 und zähle bei jedem Tick eine Viertel. Dann stell es auf 30 und lass jede zweite Viertel in die Stille fallen. Spielst du im selben Tempo weiter, hat das Metronom jetzt halb so viel Arbeit.

</details>

## Der Maschinenraum

| Ort | Inhalt |
| --- | --- |
| `src/` | Verarbeitung, Launcher, Build-Gates und Laufmodell |
| `src/structural_write_authority/` | zuständige strukturelle Schreibpfade und Zustandsübergänge |
| `src/audit_only/` | ausdrücklich beobachtende Auswertungen |
| `tests/` | synthetische Regressionen und Architekturprüfungen |
| `docs/` | Verträge, Entwurfsbegründungen und Entwicklungsspuren |
| `tools/` | Hilfsprogramme und qualifizierte Komponenten |

Die Verzeichnisnamen geben eine erste Orientierung. Die konkrete Zuständigkeit
eines Eingriffs muss an seinem tatsächlichen Aufrufpfad geprüft werden.

## Grün ist ein bestimmtes Versprechen

Ein grüner Lauf bestätigt die Bedingungen seiner Tests und Gates. Lesbarkeit
und Spielbarkeit brauchen zusätzlich eine musikalische und visuelle Bewertung.
Die Abnahme verbindet Quellstand, Laufbeleg, XML, Klang und Druckbild.

## Revisionen, Takes und Rückkehr

Der erste öffentliche Ausgangspunkt dieses Repositorys ist der akzeptierte
Quellstand **r1507**, Paketversion **0.10.1839**. Die öffentliche README, die MIT-Lizenz und die Git-Ausschlussregeln ergänzen
den importierten Quellstand. Der Git-Verlauf dokumentiert die Veröffentlichung.

Verträge und Begründungen der früheren Entwicklung liegen im Quellbaum.

Daneben besitzt EtuSchlopf einen eigenen Take-Ablauf. Ein Take ist ein nach
Projektvertrag verpackter Quellstand mit deklariertem Änderungsumfang. Die
Annahme bindet sich an das konkrete Paket. Ein Git-Commit und ein akzeptierter
Take sind unterschiedliche Identitäten.

Einen solchen Take anwenden und anschließend den Vollkorpus prüfen:

```cmd
.\run.cmd --take --all
```

Ein GitHub-Quellarchiv ist allein durch seine Dateiendung noch kein Take.
`assistant_export_latest.zip` ist ein Belegpaket für die Auswertung und kein
installierbarer Take. Der Root-`Cargo.lock` wird im Git-Repository für die
Abhängigkeitsauflösung mitgeführt; die Regeln für Take-Pakete bleiben gesondert
maßgeblich.

## Wer etwas ändern möchte

Beschreibe die Fehlerursache, den betroffenen Zustand, die zuständige Instanz
und den Beleg für die Korrektur. Die Regel muss auch außerhalb des gefundenen
Falls gelten. Begründe Änderungen an Prüfbedingungen ausdrücklich.

<a name="eine-letzte-schwelle"></a>

## Lizenz

Der eigene EtuSchlopf-Code steht unter der [MIT-Lizenz](../docs/licenses/EtuSchlopf-MIT.txt).
Fremdkomponenten behalten ihre jeweiligen Lizenzen. Die Zuordnung, mitgelieferte
Lizenztexte und Grenzen der Prüfung stehen in
[Fremdlizenzhinweise](../docs/THIRD_PARTY_NOTICES.md).



<a name="fermate"></a>

<details>
<summary>Vier Zahlen auf einem Klebezettel</summary>

Am Monitor klebt ein Zettel mit den MIDI-Notennummern `70 69 72 71`. Der Dachs hat ihn für einen Testwert gehalten. Die Maus hat ihn [aufs Notenpult gelegt](examples/README.md#fermate).

</details>
