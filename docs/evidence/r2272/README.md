# EtuSchlopf r2272 · Druckprüfung unter Windows und Linux

[Galerie](../../examples/README.md#notenbilder) · [Druckquelle je Stück](score-source.tsv) · [SHA-256 für PDF und MusicXML](score-sha256.txt) · [Frühere Windows-Prüfung](../r2128/README.md)

## Windows · 24. Dezember 2026

Der Windows-Lauf hat r2272 auf Basis von r2270 angenommen. Alle 16 Projekte wurden frisch erzeugt und vollständig ausgewertet. Der Korpusbericht nennt 0 Blocker, 0 Warnungen und 11 Projekte mit Hinweisen. Der Korpuslauf dauerte 6 Minuten und 23 Sekunden ohne Build und Tests.

Die SHA-256-Werte der 16 Windows-PDFs im Export stimmen mit den Linux-PDFs überein. Alle 16 Master- und 16 Render-MusicXML-Dateien stimmen im direkten Bytevergleich überein. Die Galerie zeigt pro Stück die für den Druck verwendete XML-Datei.

Angenommenes Quellpaket (SHA-256) `fef1d976b2a6b9732a297937e625195fb3b456fd6826e15eacf36fb08c59a320`. Die [portable Windows-EXE r2272](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2272) wurde zusätzlich [in GitHub Actions](https://github.com/Funcry241/EtuSchlopf/actions/runs/51666554570) ohne WAV geprüft. Alle 16 PDFs und 32 MusicXML-Dateien stimmen mit der Referenz überein. [Prüfbericht](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2272/Windows-Pruefnachweis-r2272.json) · [SHA-256](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2272/SHA256SUMS.txt)

## Linux

16 Original-MIDIs, ohne WAV. Der Rust-Druck erstellte 16 PDFs mit 86 Seiten. Alle 16 Projektberichte enthielten den passenden PDF-Fingerabdruck. Der Korpusbericht erfasste alle 16 Projekte. Kein externer Renderer wurde gestartet. Die MusicXML für Mozart ist der Master, die übrigen 15 sind Renderfassungen.

Für den Quellstand bestanden 3.907 Rust-Tests, drei wurden übersprungen. 34 Python-Tests und sieben zusätzliche Druckproben bestanden. Clippy meldete dieselben 16 Warnungstexte wie beim Vergleichsstand r2271.

## Was offen bleibt

Der Vergleich bezieht sich auf die Notenausgaben dieser 16 Stücke. Die Auswertung von WAV-Dateien wurde dabei nicht gesondert verglichen. Eine fertige PDF garantiert keine musikalisch richtige Stimmenaufteilung. Beispielsweise sind bei Bach in Takt 3 die Stimmnummern in der MusicXML noch zu prüfen. Bei verändertem Spieltempo und mehrdeutigen Einsätzen kann der Lauf abbrechen.

## Dateien prüfen

Im Stamm des Repositorys prüft `sha256sum -c docs/evidence/r2272/score-sha256.txt` alle 32 Dateien. Die MIDI-Prüfsummen in der Tabelle kennzeichnen die Eingaben. Die Eingaben selbst sind nicht Teil dieses Nachweises. [Quellen, Bearbeitungen und Rechte](../../examples/README.md#quellen-und-rechte)
