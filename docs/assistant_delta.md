# Korpusbericht ab r2219

Zuerst assistant_delta.json lesen. Bei einem Take den endgültigen Status in take_lifecycle_handover.txt und den SHA-256-gebundenen accepted-Beleg prüfen. Die Diagnose entsteht vor Abschluss der Übernahme und hat keine Freigabewirkung. Für einzelne Projekte und die visuelle Vorprüfung bleiben die bisherigen Exporte erhalten.

## Kurzbericht mit Schema 2

- source und parent benennen den aktuellen Quellstand und den bei Erzeugung akzeptierten Stand. build_clippy_test_exit enthält die Rückgabewerte von Build, Clippy, Launcher-Tests und Gesamtlauf in dieser Reihenfolge. Bei unbekanntem Testformat bleibt die Originalmeldung erhalten. sounding und declared stammen aus dem Manifest.
- scores zählt alle Ergebnisse. status_changes nennt die Stücke, deren Ergebnis, Plan oder Druckzeitnachweis gewechselt hat. Ab r2236 gilt Ergebnis/Plan/Druckzeitnachweis/Begleitplan/Blocker/Warnungen/Hinweise. Ohne passende Vergleichsbasis stehen die aktuellen Ausnahmen im Kurzbericht.
- delta enthält die Zahl neuer, entfallener und gemeinsamer Befundpositionen sowie die Zahl der gemeinsamen Positionen mit verändertem Erklärungstext. Die vierte Zahl ist eine Teilmenge der dritten. Positionsgleichheit bedeutet keine musikalische Gleichwertigkeit. Grundlage sind die ersten acht Tabellenspalten bis einschließlich Zuständigkeit. Pro Position werden identische Zeilen zuerst paarweise verbraucht. Mehrfachvorkommen zählen einzeln. Änderungen der Ereigniskennung können eine neue Position erzeugen.
- pdf_meta zählt Byteänderungen, bei denen nach Ausblenden der bekannten Qt/MuseScore-Datumsfelder und Dokumentkennungen alle übrigen Bytes übereinstimmen. pdf_check zählt sonstige geänderte PDFs einschließlich unbekannter Formate. Beide Werte sind unabhängig von der optischen Beurteilung. xml_changed listet die geänderten MusicXML-Dateien, sofern vorhanden. Bei delta null ist der Dateivergleich unbekannt.

## Details gezielt lesen

assistant_causes.json gruppiert die aktuellen Ausnahmen. groups enthält je Klasse und Zuständigkeit Anzahl, Delta und bis zu drei Zeilennummern im Korpusbericht ab eins. Bei bekanntem Vergleich steht null innerhalb der Gruppe für keine Änderung. Bei fehlender Basis ist der Gruppenvergleich unbekannt.

assistant_debug.json enthält die Dateinamen beider PDF-Gruppen, Einstiegspunkte im Code, Laufzeit- und Prozessdifferenzen, die erste gesperrte Planmeldung je Ausnahme mit Zeilennummer und maximal 400 Zeichen sowie die Testauswertung mit den ersten fünf Fehlerstellen. Bei Bedarf nur den betroffenen Eintrag laden. Die vollständigen Berichte und Quellbelege bleiben erhalten.

## Lokale Messung

Für jede neue Übernahme im Diagnoseumfeld ausführen. Ohne Argumente werden die passenden ZIP-Dateien im aktuellen Verzeichnis ausgewertet. Das Hilfsprogramm benötigt Python ab 3.10, tiktoken und dessen o200k_base-Daten. Der optionale Bildvergleich benötigt zusätzlich PyMuPDF und vergleicht aufeinanderfolgende Exporte bei 144 dpi. Der Windows-Produktlauf benötigt diese Pakete nicht.

    python tools/assistant_diagnostics/tokenmessung.py EXPORT.zip
    python tools/assistant_diagnostics/tokenmessung.py --pdf VORHER.zip NACHHER.zip

Gemessen werden die separat tokenisierten Texte von Kurzbericht, Übergabebeleg und Annahmequittung. Das Ziel von unter 1.000 Tokens ist keine Kürzungsregel. Warnungen, Rückschritte und fehlende Vergleichsdaten bleiben sichtbar. Die beiden optionalen Dateien und die frühere Vollübergabe werden separat gemessen.

Unter target/assistant_memory_v2 steht je Kandidaten-SHA ein prüfsummengeschützter Index. Er enthält Laufzeit, Prozesszahl, Dateihashes, Projektstatus sowie je Befund die sortierten 128-Bit-Präfixe der beiden SHA-256-Werte für Position und vollständige Zeile. Die Startbasis in docs/assistant_memory/initial_census.md stammt aus dem angenommenen Export r2218. Ein gültiger Vergleich erfordert passende Elternrevision, SHA, Projekt- und Dateimenge. Ältere Indizes bleiben unberührt.
