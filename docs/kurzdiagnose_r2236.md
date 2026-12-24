# Kurzanalyse ab r2236

Der Windows-Aufruf bleibt `.\run.cmd --take --all`. Der Launcher schreibt die Projektdiagnose beim bisherigen Export. Alle Kurzangaben sind Lesehilfen ohne Freigabewirkung. Erst den finalen Annahmebeleg samt Revision und Hash gegen den gelieferten Take prüfen. Die lokale Vorabkopie full.zip entscheidet nicht über die Annahme.

* assistant_delta.json enthält Summen und Änderungen. assistant_debug.json enthält projects in der Reihenfolge project_fields. Die Zähler stammen aus dem Berichtskopf. direct bezeichnet den belegten direkten Druckweg. Ein fehlender dritter Plan allein genügt dafür nicht. Ein offener Zeitnachweis bleibt unresolved. Der Zustand des Begleitplans bleibt separat sichtbar.
* assistant_debug.json enthält unter report_evidence je Stück Belegzeilen ab 1 und kurze Auszüge. Es gibt höchstens drei Zeilennummern pro angezeigter Regel und acht Detailauszüge. Die Berichtsliste selbst kann gekürzt sein. Für den Gesamtumfang gelten die Zähler. assistant_causes.json führt die Satzbefunde getrennt.
* Verglichen wird nur mit dem durch die Transaktion bestimmten Eltern-Hash bei passender Revision, intakter Prüfsumme und identischer Projekt- und Ausgabemenge. Die Startbasis in initial_census.md stammt aus dem angenommenen Windows-Lauf r2235. Weitere Basen liegen in target/assistant_memory_v2. delta zeigt neue, entfallene, gemeinsame und textlich geänderte Satzbefunde. status_changes vergleicht die sieben Felder je Stück. Diese Summen erkennen keinen Austausch gleich vieler Hinweise derselben Kategorie. pdf_check verlangt Sichtung. xml_changed nennt geänderte XML-Dateien. Fehlende Basis ergibt null. Ein unvollständiger Lauf oder eine unbekannte Druckroute behält den vollständigen Export.
* full.zip und visual.zip liegen bei erfolgreicher Reduktion unter target/etuschlopf_assistant_export. Originalberichte stehen in full.zip. Ohne verifizierten Bezug zum Quell-ZIP bleibt die Quellkopie im Standardexport. Der Dateikatalog local_full_only.tsv bindet ausgelagerte Dateien über SHA-256.

## Selektiver Zugriff

Nur für die lokale Analyse mit Python ab 3.10. Kein zusätzlicher Windows-Schritt. Im Verzeichnis tools/assistant_diagnostics mit tatsächlichen Archivpfaden arbeiten.

```
python kurz.py export.zip status
python kurz.py export.zip stuecke
python kurz.py export.zip delta
python kurz.py export.zip beleg "Projektname"
python kurz.py --count 5 full.zip zeilen "Projektname.result.txt" 42
python kurz.py quelle.zip index > index.json
python kurz.py quelle.zip quelle index.json src/bin/etuschlopf_launcher/assistant_brief.rs plan
```

Den Index einmal pro Quellstand lokal erzeugen. Bei Windows PowerShell 5 die Umleitung über cmd ausführen, damit die JSON-Datei als ASCII lesbar bleibt. Pro Rust-Datei stehen Pfad, SHA-256, Modulbeschreibung oder Modulpfad sowie Funktionen mit erster und letzter Zeile im Index. Die lexikalische Suche berücksichtigt Kommentare und Literale. Sie expandiert keine Makros und ersetzt keine Compileranalyse. Bei mehreren Treffern mit zeilen gezielt weiterlesen. quelle prüft den Dateihash. Ausgaben sind auf 80 Zeilen und 480 Zeichen pro Zeile begrenzt.

## Messung

Für Annahme, Stückübersicht, Versionsvergleich und Ursachenanalyse dieselbe Frage und denselben Datenstand vor und nach der Verdichtung verwenden. Nur angezeigte UTF-8-Daten und deren Tokenisierung zählen. Werkzeugcode, interne lokale Dateizugriffe und Abrechnung getrennt halten. Für die Annahmekette steht weiterhin tokenmessung.py bereit.
