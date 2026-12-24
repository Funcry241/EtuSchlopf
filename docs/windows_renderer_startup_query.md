# Interner Druck ab r2258

Die bisherige interne Startabfrage entfällt. Der Rust-Druck ist fest eingebunden. Die Freigabe für eine konkrete Ausgabe erfordert weiterhin die geprüfte Szene, die geschlossene Schlussnotation und die unveränderte gespeicherte Quelle. Bei einer offenen Prüfung darf kein Ersatzdruck erfolgen.

## Gegenprobe

Mit `ETUSCHLOPF_LAYOUT_AUDIT=1` wird die gebundene Quelle in einem eigenen temporären Verzeichnis nochmals unabhängig geplant. Der Lauf vergleicht die Layoutanweisungen, das gespeicherte Ergebnis mit dem Änderungsbeleg und die Pausen mit dem Ausgangszustand. Die Gegenprobe kann eine Abweichung melden und den Lauf stoppen. Sie darf weder die Druckquelle austauschen noch einen anderen Umbruch auswählen.

Die alte externe Kollisionsbeobachtung liefert keine Freigabe. Bei expliziter Anforderung meldet sie ihre Nichtverfügbarkeit. Der geschützte Launcher berücksichtigt die alte Pfadvariable nur noch im Fingerabdruck der Eingaben. Die Archivwiederherstellung kann ältere Dateipaare weiterhin lesen.
