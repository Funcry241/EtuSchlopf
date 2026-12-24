# Diagnose-Hilfsmittel

Die Werkzeuge werden separat gestartet. Sie ändern keine Notationsentscheidung,
keine Produktivquelle, keine Gates und keinen akzeptierten Laufbeleg. Ein Take-
Gesamtlauf startet die Python-Hilfsmittel nicht automatisch.

## Voraussetzungen

Python 3.10 oder neuer. Der PDF-Exportvergleich benötigt zusätzlich pypdfium2 5.14.0 (PDFium). Bei Bedarf separat installieren:

```powershell
python -m pip install -r tools\assistant_diagnostics\requirements.txt
```

Der ZIP-Vergleich mit compare_exports.py verwendet PDFium. Der separate Korpusvergleich mit korpusdiff.py verwendet PyMuPDF. Der Bericht nennt die Versionen
von pypdfium2 und PDFium. Pixelgleichheit wird immer mit derselben installierten
Engine geprüft; frühere PyMuPDF-Raster sind kein Referenzbeleg für PDFium-Raster.
Die Bibliothek und ihre Binärdateien werden separat installiert. Ihre eigenen
Lizenzhinweise bleiben maßgeblich; siehe `docs/THIRD_PARTY_NOTICES.md`.

Der Diagnosezusatz verändert weder Cargo-Abhängigkeiten noch Root-Cargo.lock und
installiert keine Python-Pakete automatisch.

## Standardexport kurz prüfen

Im Werkzeugordner zeigt `python -B kurz.py EXPORT.zip status` die gemeldete Revision und den Teststand. Das Feld `acceptance_check` meldet „Belegpaar stimmig“, wenn Revision, Dateiname, Länge, Prüfsummenangaben und Versionsangaben der Übergabe zum Annahmebeleg passen. Ohne Annahmenachweis steht dort „nicht belegt“. Widersprüche brechen die Diagnose ab. Nur der Launcher entscheidet über die Annahme. Der Abgleich ersetzt keine Prüfung des eigentlichen Quell-ZIPs.

Für `index` das Quell-ZIP verwenden. Ein reduzierter Standardexport enthält oft nur den Verweis darauf. [Weitere Befehle](../../docs/kurzdiagnose_r2236.md)

## Zwei Assistant-Exporte vergleichen

```powershell
tools\assistant_diagnostics\exportvergleich.cmd 'C:\Pfad\alt.zip' 'C:\Pfad\neu.zip' --out 'C:\Pfad\neuer_vergleichsordner'
```

Ausgabe: `vergleich.md` und `vergleich.json`. Verwaltete Quellen, vollständiger
Source-Snapshot einschließlich lokaler Locks, XML-Bytes, PDF-Dateihashes und
PDF-Pixel werden getrennt ausgewiesen. Standard: 144 dpi. Testbelege erscheinen
als gemeldeter Ausführungslog, gemeldete Receipt-Wiederverwendung oder unbekannt.
Gemeldete Build-/Clippy-/Exit-Werte bleiben sichtbar. Die Autorität dieser
Belege oder eine native Take-Annahme werden nicht erneut geprüft.

Exit 0 bedeutet gleiche verwaltete Quellen, XMLs und PDF-Raster; 1 bedeutet
vollständig verglichene Änderungen, 2 einen unvollständigen Vergleich oder
Eingabefehler. Pixelgleichheit gilt nur für die aufgezeichnete Raster-Engine
und Auflösung, nicht für interaktive PDF-Funktionen oder jede höhere Auflösung.
Die ZIP-Eingaben werden nur gelesen und nicht entpackt oder verändert.

## Diagnose vorbereiten und Hilfsmittel testen

`DIAGNOSE_CHECKLISTE.md` und `ablehnungen_vorlage.tsv` legen die benötigten
Diagnosefelder fest. Insbesondere bleibt fehlende Geometrie unbekannt und wird
nicht als intakte Gruppe gezählt. Vorgeschlagene Reparatur ist kein Commit-Beleg.

```powershell
tools\assistant_diagnostics\tests.cmd
```

Unter Linux beziehungsweise ohne Starter:

```text
python -B -m unittest discover -s tools/assistant_diagnostics/tests -v
```

Immer `-B` verwenden, damit keine Python-Bytecode-Dateien im verwalteten Baum
entstehen. Tests sind synthetisch und unabhängig vom tatsächlichen Etüdenkorpus.
Der normale Strict-Cargo-Testvertrag wird nicht verändert. Die ergänzenden
Python-Tests ersetzen ihn nicht. Die Windows-Starter werden lokal in diesem
Linux-Arbeitslauf nur auf ihre Aufrufstruktur geprüft, nicht nativ ausgeführt.

## Korpuslauf und kurze Druckprüfung

Siehe [Kurzübergabe](../../docs/assistant_memory/UEBERGABE.md) für den aktuellen Einstieg. Die folgenden Beispiele starten in diesem Werkzeugordner.

```sh
python -B korpuslauf.py PROGRAMM MIDI NEU --jobs 2
python -B korpusdiff.py NEU --basis ALT
python -B korpusdiff.py NEU --basis druck_r2271.json --strikt
python -B korpusdiff.py NEU --referenz neue_referenz.json
python -B korpusdiff.py NEU --basis neue_referenz.json --strikt
```

- Der Lauf kopiert die 16 .mid-Dateien der obersten Ebene und die Projektdokumentation in einen frischen Ordner. Er verwendet den übergebenen Drucker direkt, ohne WAV. Standard ist ein Prozess. Fehler stehen in den .log-Dateien. Nach einem Abbruch immer neu starten und das Ergebnis mit korpusdiff prüfen.
- ALT und NEU sind flache Laufordner mit MIDI, Master-XML, Render-XML, PDF und .result.txt je Stück. Für Teilproben bei beiden Befehlen ausdrücklich `--anzahl N` setzen. Die Vollprüfung bleibt bei 16. Als Basis funktioniert auch ein gespeicherter JSON-Stand.
- Der Vergleich prüft Namen, Erfolg, Blocker, Warnungen und den PDF-Fingerabdruck im Bericht. Die vier Dateien werden bytegenau per SHA-256 verglichen. Die Seitenliste zeigt zusätzlich Unterschiede im Graustufenbild bei 144 dpi nach Seitennummer einschließlich neuer und entfallener Seiten. Ein reiner PDF-Byteunterschied bleibt sichtbar. Ein Umbruch kann alle Folgeseiten verschieben.
- Rückgabe 2 bei unvollständiger oder ungültiger Prüfung, 1 bei geänderten MIDI- oder XML-Dateien, sonst 0. Mit `--strikt` ergibt jede gemeldete Abweichung 1, auch eine andere Anzahl Hinweise. Bei erwarteter Druckänderung die Seitenliste auswerten. Code 0 allein ist keine musikalische Freigabe.
- Python ab 3.10, für den Vergleich PyMuPDF (Import fitz). Mit identischer Version vergleichen. Bei Versionswechsel beide Laufordner zusammen auswerten. Unterschiedliche Plattformen können Rasterabweichungen erzeugen. Das Werkzeug misst keine musikalischen Eigenschaften wie Hilfslinien oder Balkenzugehörigkeit. Für Detailfragen die [Geometrieprüfung](engraving_check/README.md) und die zuständigen Fachtests ergänzen.
- `--referenz` schreibt nur eine neue Datei. Erst einen freigegebenen Vergleichsstand auswählen, dann dessen Referenz speichern. Die JSON-Datei enthält Namen, Prüfsummen, Hinweiszahlen und Version, keine Noten. Sie dokumentiert keine Windows-Annahme.

<a name="fermate"></a>

<details>
<summary>Die Probe vor der Probe</summary>

Die Maus schlägt einmal leise und einmal kräftig dieselbe Taste an. „Zwei verschiedene Töne?“, fragt der Dachs. „Dieselbe Taste. Diesmal hast du besser zugehört.“

</details>
