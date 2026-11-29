# IR14-Pausenschutz nach r2044

r2045 bindet den geprüften Nachfolger aus IR14-Stufe, IR14-Schreiber und Selektorvertrag. Der nachfolgende Take r2046 übernimmt diese drei Bilder gemeinsam. Die Rollenleser, IR16, IR17 und der Abschluss der Quellwahl verwenden weiterhin die mit r2044 gebundenen Bilder.

Die neue Stufe fragt den Lesebeleg am tatsächlichen IR14-Renderzustand ab. Der IR14-Schreiber liest den Beleg der vorhandenen geschützten Pause, bevor er eine Ersetzung durch einen Forward vorbereiten kann. Die bereits zugelassene Duplikatbehandlung arbeitet in ihrem bisherigen Bereich.

Checkpoint58 verlangt für die IR14-Stufe die vollständige Kombination der Quellen und des Selektorvertrags. Der Übergang ist an die Annahme von r2045 und die eigene GovernedChange-Identität von r2046 gebunden. Die Prüfungen lehnen fehlende, vermischte und zurückgenommene Bilder ab.
