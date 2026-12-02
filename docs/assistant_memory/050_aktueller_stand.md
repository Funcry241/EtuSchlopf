# 050 – Aktueller Stand

Der unter Windows abgenommene Quellstand ist **r2076 / 0.10.1839**. Der
Vollkorpuslauf umfasst 15 Projekte und 58 PDF-Seiten. Vier MuseScore-Dateien
sind an die zugehörigen Druckausgaben gebunden. Der Vergleich zu r2075
belegt die geänderte Dauerschreibung und den neuen Umbruch in Etüde 2.
[Windows-Prüfbeleg r2076](../evidence/r2076/README.md) ·
[Partituren und Druckquellen](../examples/README.md#notenbilder)

Die veröffentlichte Windows-Vorschau hat den Stand
[r2070](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2070-windows-preview).
Der allgemeine Herkunftsbericht für Etüde 10 bleibt ein Prüfpunkt für
R1a. Die betroffenen Z1-Tonereignisse sind über die Schreibfolge bis zur
finalen Render-Datei belegt. [Abnahme und Prüfgrenzen](../evidence/r2076/README.md)

## Historische Windows-Prüfbelege

Stand der Windows-Prüfbelege vom 29. November 2026. Der abgenommene
Quellstand ist **r2058 / 0.10.1839**. Beim Strict-Lauf mit Schuberts
Deutschem Tanz D. 783 Nr. 15 bestanden 3.345 Tests, zehn waren als
`ignored` markiert. Clippy meldete null Warnungen. Die beiden
MusicXML-Dateien und die beiden PDF-Seitenbilder stimmen mit r2056
überein. [Windows-Prüfbelege r2058 und r2056](../evidence/r2058/README.md)

Der damalige Windows-Vollkorpus **r2056** umfasst 15 Projekte und 58 PDF-Seiten.
Im Wiederholungslauf blieben alle MusicXML-Dateien bytegleich und bei 144 dpi
alle Seitenbilder pixelgleich. In Schuberts Tanz bleiben gegenüber r2050
zwölf zusätzliche Viertelpausen in lokalen Nebenstimmen sichtbar.
[Vollkorpus r2056](../evidence/r2058/README.md#r2056-vollkorpus-unter-windows) ·
[Mathematik der Nebenstimmenpausen](../MATHEMATIK.md#kapitel-6-20)

## Historische Einzelprüfung zu BWV 847

| Revision | Änderung | Beleg |
| --- | --- | --- |
| r1745 | Halbe mit gebundenem Achtel in Takt 24. Der Notenwert-Abgleich für BWV 847 ist abgeschlossen. | Windows hat r1745 angenommen. Im Referenzvergleich stimmen 754 Notenansätze, geschriebene Notenwerte und Haltebögen überein. |
| r1746 | E057 überspringt den frühen Cursor-Austausch ohne aktuellen gebundenen Plan. | Windows hat r1746 angenommen. |
| r1747 | Anfangspausen verwenden die Position und Metrik des tatsächlichen Takts. Gleichlautende numerische Taktnummern können unabhängige Entscheidungen nicht mehr zusammenlegen. | Windows hat r1747 angenommen. Build, Clippy und MuseScore waren erfolgreich. 3.041 Tests bestanden, vier wurden ignoriert. |
| r1748 | Der Pausen-Owner steuert die Folgerunden der Konsolidierung. Eine Runde ohne Änderung beendet die Wiederholung. | Lokal sind Zulassung, Clippy und 2.247 Hauptprogrammtests bestanden. Beide MusicXML-Dateien und die vier gerenderten PDF-Seiten stimmen mit r1747 überein. Ein Windows-Annahmebeleg für r1748 liegt hier noch nicht vor. |

Der bestätigte r1747-Export bindet den Take an die SHA-256
`31e6b0caff51bfcd108271dcb2dccb9a90a11c1a5c3ad278316d1f46803eaedb`.

## Geltungsbereich der Nachweise

Die historischen BWV-847-Einzelläufe betreffen die oben aufgeführten
Revisionen. Die früheren Windows-Abnahmen halten die damaligen Befunde
zu Stimmzuordnung und Pausen fest.
[Windows-Abnahme r2034](../evidence/r2034/README.md) ·
[Windows-Abnahme r2036](../evidence/r2036/README.md)

Die Schlöpfchen-Formel bleibt ein Entwurf für die Seitenfüllung.
Ein Versuch zur Seitenverdichtung setzt begründete sichtbare Mindestabstände
und einen frischen PDF-Vergleich voraus.
