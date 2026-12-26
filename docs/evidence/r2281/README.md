# EtuSchlopf r2281 · Druckprüfung

[Galerie](../../examples/README.md#notenbilder) · [Druckquelle je Stück](score-source.tsv) · [SHA-256 der Galeriedateien](score-sha256.txt) · [Vorheriger Release r2272](../r2272/README.md)

## Linux

Alle 16 Original-MIDIs liefen ohne WAV durch den eigenen Rust-Druck. Die 16 PDFs mit insgesamt 86 Seiten und die 32 MusicXML-Dateien waren bytegleich zu r2280 unter Linux und zum angenommenen Windows-Export **von r2280**. Die Dateiprüfung sagt nichts darüber aus, ob ein Pianist eine Passage anders schreiben würde.

3.381 Rust-Tests bestanden, drei ignoriert. Clippy für Bibliothek und Programme ohne Warnungen. Installation und Rücknahme des Take-Pakets wurden in einer Kopie von r2280 geprüft.

[Seiten, Pausen und Kopfpositionen je Stück](../../MATHEMATIK-VOLLKORPUS.md#messung-r2281) · [Drei Entscheidungen im fertigen Notenbild](../../MATHEMATIK-TECHNIK.md#druck-r2281)

## Was die Prüfungen aussagen

- **Quellanschläge** · Von 13.695 MIDI-Anschlägen sind 13.688 für die Notation übernommen. Bei Schubert p18 sind sieben von 330 Anschlägen in der Import-MIDI ausdrücklich nur für die Wiedergabe vorgesehen. Genau diese sieben sind in der ursprünglichen Zuordnung als zusätzliche Spielereignisse markiert. Alle 323 vorgesehenen Anschläge sind in beiden XML-Fassungen enthalten.
- **Satzvorprüfung** · Die 3.861 Einzelzeilen der 16 Projekte blieben im Linux-Vergleich mit r2280 unverändert. Ein Einzelaufruf hat keinen zweiten Prüflauf. Im vollständigen Korpuslauf wird die Vorprüfung mit der Hauptausführung abgeglichen.
- **Strenger Zusatzvergleich** · Für 15 Stücke ist die unabhängige Herleitung offen. Geänderte Stimmen, Halsrichtungen, Schreibweisen und Pausen können den exakten Vergleich stoppen. Die Druckfreigabe beruht auf dem eigenen versiegelten Satzplan. Bei Mozart wird direkt aus dem Master gedruckt. Die beiden XML-Ausgaben sind dort identisch.
- **Druck** · 15 Partituren verwenden die Renderfassung, Mozart den Master. Die Galerie verlinkt pro Stück die jeweilige Druckquelle. Die PDF-Prüfsummen wurden gegen die 16 Druckberichte geprüft.

## Windows

Der lokale Windows-Lauf hat r2281 angenommen. Alle 16 Projekte wurden erfolgreich abgeschlossen. 3.378 Tests bestanden, keiner schlug fehl, drei wurden ignoriert. Clippy meldete keine Warnungen. Die drei zusätzlichen Tests unter Linux prüfen die Speichergrenze über cgroups und zwei Fälle mit symbolischen Links.

Alle 16 PDFs mit 86 Seiten und 32 MusicXML-Dateien stimmen bytegenau mit dem Linux-Lauf von r2281 und dem Windows-Lauf von r2280 überein.

## Portable Windows-EXE

Der [Windows-Lauf](https://github.com/Funcry241/EtuSchlopf/actions/runs/51967033876) baute die EXE aus [f9aa77f](https://github.com/Funcry241/EtuSchlopf/commit/f9aa77fe888ecef7b28c1a15781a27bb8c272348). Die EXE verarbeitete alle 16 Original-MIDIs ohne WAV. Der Test verglich je Stück das PDF, beide MusicXML-Dateien und den Druckbeleg mit der Referenz. Alle 48 Notendateien stimmen bytegenau überein. Außerdem geprüft wurden Hilfe, Versionsangabe, ungültige Eingaben, Umlaute, reine XML-Ausgabe und der Schutz älterer Ergebnisse bei erneutem Start.

[Windows-Prüfnachweis](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2281/Windows-Pruefnachweis-r2281.json) · [Prüfsummen](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2281/SHA256SUMS.txt) · [Release](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2281)

## Grenzen

Die optionale WAV-Verarbeitung war kein Teil dieses Vergleichs. Der Schubert-Import enthält eine Notationszeitkarte. Die Ergebnisse lassen sich nicht auf beliebige freie Aufnahmen übertragen. Der Vergleich der Druckausgaben ist kein Beweis für die Übereinstimmung mit einer historischen Ausgabe.
