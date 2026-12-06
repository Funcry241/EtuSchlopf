# 050 – Aktueller Stand

Der unter Windows abgenommene Quellstand ist **r2115 / 0.10.1839**.
Der Vollkorpus mit MIDI und WAV umfasst 15 Partituren und 58 PDF-Seiten.
Strict meldet 3.480 bestandene Tests, 0 fehlgeschlagene und 10 ignorierte.
Build, Strict Clippy und Renderer meldeten Exitcode 0.

Der Windows-Vollkorpus r2115 lief mit und ohne WAV für alle 15 Stücke.
Master- und Render-MusicXML sind in beiden Läufen bytegleich. Der Zeitplan
entsteht aus der MIDI. Beim freien Raster bleiben vollständig leise
Anschlagsgruppen `PlaybackOnly` und erscheinen ohne WAV im Bericht als
akustisch unbestätigt.
[Windows-Abnahme und Gegenprobe](https://github.com/Funcry241/EtuSchlopf/blob/a2d04f2ea8bb608a8161f8d2b694e5cf13ef2867/docs/evidence/r2115/README.md)

Die portable Windows-EXE **r2115** verarbeitet MIDI mit oder ohne WAV. Die
Partiturgalerie zeigt die native Windows-Abnahme von **r2115**.
[Windows-Vorschau r2115](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2115-windows-preview) ·
[Notenbilder r2115](../examples/README.md#notenbilder)

Bei Schuberts Deutschem Tanz in As-Dur zeigen die Hälse der gebundenen
Melodienote im Auftakt und am Beginn des ersten Volltakts nach unten. Die
Balkenanker-Legende erscheint vor Master und Render einmal. Der Nachweis zur
erzwungenen Stimmfortsetzung steht in [Kapitel 6.4](../MATHEMATIK.md#kapitel-6-4).
