# Windows-Prüfbau r2272

Dieser Zweig baut die portable EXE für Windows x64 aus dem Quellstand 1c66fda51cbe45eccc651942bc28d67b6c962619. Der interne PDF-Druck benötigt keine zusätzliche Installation.

Der Windows-Runner erzeugt für jeden Versuch einen neuen öffentlichen Schlüssel. Der zugehörige private Schlüssel verbleibt auf dem Runner. Für den Vergleich werden die 16 Original-MIDIs als verschlüsseltes Archiv übergeben. Die Dateinamen und erwarteten Prüfsummen stehen in reference.json. Ohne vollständige Übereinstimmung bricht der Lauf ab.

Das Ergebnis enthält die geprüfte EXE, Lizenzen, Prüfsummen und den Prüfbericht. Es erfolgt keine automatische Veröffentlichung als Release.
