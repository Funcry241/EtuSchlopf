# Änderungsprotokoll

## r2115 · 0.10.1839

- EtuSchlopf berechnet die Eröffnungstempomarke aus der MIDI-Spielzeit und den notierten Vierteln zwischen zwei gebundenen Anschlägen. Die sichtbare Marke verwendet den Zählwert der Eröffnungstaktart.
- Der Ausführungsaudit liest die Dezimalwerte aus MusicXML und rundet sie für seine Zeitrechnung auf Tausendstel BPM. Elf Stücke haben vollständige Audit-Abdeckung. In vier Stücken meldet das Modell Vorschlagsnoten als offene Grenze.
- Die Windows-Abnahme mit MIDI und WAV umfasst 15 Stücke mit 58 PDF-Seiten und 3.480 bestandenen Tests. Der Windows-Vollkorpus r2115 ohne WAV lieferte für alle 15 Stücke dieselben Master- und Render-MusicXML-Dateien.

[Windows-Abnahme und MIDI-Gegenprobe](docs/evidence/r2115/README.md) · [Galerie](docs/examples/README.md#notenbilder) · [Mathematik des Eröffnungstempos](docs/MATHEMATIK.md#kapitel-3-4)

## r2097 · 0.10.1839

- Die Windows-Abnahme umfasst 15 Stücke mit 58 PDF-Seiten und 3.444 bestandenen Tests.
- Im Bericht steht die Legende für Balkenanker einmal vor den jeweiligen Ausgaben für Master und Render. Mehrere Tests teilen sich die Vorbereitung ihrer Eingabedaten.
- Die Mathematik-Seite erklärt den Beleg für erzwungene Stimmfortsetzungen in §6.4.

[Windows-Vollkorpus](docs/evidence/r2097/README.md) · [Galerie r2097](https://github.com/Funcry241/EtuSchlopf/blob/v0.10.1839-r2097-windows-preview/docs/examples/README.md#notenbilder)

## r2086 · 0.10.1839

- Der Quellprojekt-Launcher bündelt Partituren, Laufberichte und den Korpusbericht unter `target/etuschlopf_outputs/`. Die Eingabepaare liegen im Projektordner.
- Die Windows-Abnahme umfasst alle 15 Korpusprojekte und 3.429 bestandene Tests. Alle 58 PDF-Seiten sind pixelgleich mit der öffentlichen Galerie r2082.

[Ausgabeorte im Quellprojekt](README.md#ausgaben) · [Windows-Abnahme r2086](docs/evidence/r2086/README.md)

## r2082 · 0.10.1839

- H1a richtet Hälse in belegten Halteketten nach der Mittellinie aus. Jede Kette braucht einen durchgehenden Quellanschlag über einen Taktstrich und eine gemeinsame Richtung für ihre Fragmente. Schuberts Deutscher Tanz zeigt diese Änderung.
- H1b wendet die Mittellinienregel auch auf freie, ungebundene Viertel und Halbe an, wenn EtuSchlopf direkt aus dem musikalischen Master druckt. Mozarts KV 331 zeigt diese Änderung.
- Nach einem angenommenen Vollkorpus-Take zeigt `Noten/` je Stück das PDF und die tatsächlich verwendete Druckquelle. Der nächste reguläre Start übernimmt die geprüften Paare. Die Übernahme berücksichtigt auch aufeinanderfolgende Takes.
- H2a gibt zwei unabhängigen Einzelköpfen verschiedener Stimmen bei gleichem notiertem Intervall und belegter Höhenordnung getrennte Hälse. Benachbarte Haltefragmente behalten ihre jeweilige Richtung.

[Notenausgabe im Quellprojekt](README.md#ausgaben) · [Regeln zur Halsrichtung](docs/MATHEMATIK.md#halsrichtung-in-der-druckausgabe)

## r2076 · 0.10.1839

- EtuSchlopf schreibt zwei Viertelfragmente eines gebundenen Tonereignisses als Halbe, wenn ihr gemeinsames Intervall in die vorgesehene metrische Gruppe passt. Der Windows-Vergleich mit r2075 bestätigt 81 Halbe an 60 Stellen in zehn Stücken. Der Quellanschlag und die erforderlichen Haltebögen bleiben erhalten. Schubert Takt 5 und Etüde 8 Takt 21 zeigen die geänderte Schreibung.
- Etüde 2 erhält bei weiterhin fünf Seiten eine neue Systemaufteilung. Der Vergleich prüft Dichte und Kollisionsbefunde.
- Der Windows-Vollkorpus umfasst 15 Partituren und 58 PDF-Seiten. Für Chopin p01 und p02, Mozart KV 331 und Schubert D 783 Nr. 15 bindet der Lauf das PDF an die zugehörige MuseScore-Partitur.

- Die Windows-Vorschau r2076 enthält die geprüfte x64-EXE und das Startbeispiel. Der Paketlauf bestätigt sechs MusicXML-Dateien aus drei öffentlichen Eingabepaaren. MuseScore öffnet separat die 15 Druckquellen der Galerie erneut.

[Windows-Download und Prüfsummen](https://github.com/Funcry241/EtuSchlopf/releases/tag/v0.10.1839-r2076-windows-preview) · [Windows-Prüfbeleg und Abnahmekette bis r2076](docs/evidence/r2076/README.md) · [Galerie r2076](https://github.com/Funcry241/EtuSchlopf/blob/v0.10.1839-r2076-windows-preview/docs/examples/README.md#notenbilder)

## Vorangegangene Änderungen bis r2075

- Die native Pausenplatzierung prüft Einsatzspalte, Stimmseite und zusammenhängende Pausenläufe. Die Prüfung umfasst die Konturen bei erneuter Öffnung der Druckquelle.
- Die Zeitplanung entfernt einen leeren Reservetakt am Schluss, wenn die geschriebene Schlusszeit auf dessen Beginn fällt und die vorhandenen Taktartgrenzen gewahrt bleiben. Der Korpusvergleich belegt das für Chopin p02 und Etüde 10.

[Frühere Windows-Prüfbelege](docs/evidence/r2070/README.md) · [Mathematik der Pausenlage](docs/MATHEMATIK.md#kapitel-6-21)

<a name="fermate"></a>

<details>
<summary>Eine alte Korrektur</summary>

Im Stimmenheft ist ein einziges Zeichen nachgetragen: ein ♮ vor dem letzten Ton. Die Maus spielt die Stelle noch einmal. „Ach, so schreibt er sich!“ [Zum Stimmenheft](docs/examples/README.md#fermate)

</details>

<details>
<summary>Eine winzige Verlängerung</summary>

Gestern stand hier eine Viertelnote. Heute hat sie rechts einen Punkt. „So wenig Tinte“, murmelt der Dachs. Die Maus zählt nach. Eine ganze Achtel ist dazugekommen.

</details>
