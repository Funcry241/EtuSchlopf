# Diatonische und chromatische Tonschreibung

## Des im angenommenen Stand r2093

In Schuberts Deutschem Tanz D 783 Nr. 15 gibt die Render-MusicXML vier ♭ und Dur an. In dem mit 4 bezeichneten Takt steht D mit Alteration −1 in Oktave 5. D hat die Tonklasse 2. Der Ton ergibt damit die MIDI-Höhe $12(5+1)+2-1=73$. Cis derselben Oktave ergäbe ebenfalls 73. Von beiden Schreibungen gehört Des zur As-Dur-Tonleiter. [Mathematische Regel](../MATHEMATIK.md#kapitel-6-9-2) · [Druckvorlage und Angaben zur Einspielung](../examples/README.md#schubert--deutscher-tanz-as-dur-d-783-nr-15-aufführung-p18)

## Vergleich der chromatischen Vorschläge in r2094

Der Vergleich verwendet die erste MusicXML-Fassung aller 15 Partituren des angenommenen r2093-Laufs. Er zählt ursprüngliche Anschläge. Ein übergebundener Ton mit mehreren geschriebenen Fragmenten zählt einmal. Die Spalte „Untersucht“ zählt Anschläge außerhalb der jeweils angezeigten diatonischen Skala. Davon entfallen 1.746 auf einen offenen Vorzeichnungswert. Dort behalten beide Regeln die vorhandene Schreibung bei. Auch ein fehlender Anschlagsbeleg, ein Gleichstand oder ein Vorschlag mit Doppelvorzeichen lässt die Schreibung im Vergleich bestehen. [Definition der beiden Regeln](../MATHEMATIK.md#kapitel-6-9-3)

| Partitur | Untersucht | Änderung nach R | Änderung nach R′ |
| --- | ---: | ---: | ---: |
| Bach, Fuge BWV 847 | 114 | 18 | 18 |
| Chopin, op. 10 Nr. 3, p01 | 31 | 20 | 20 |
| Chopin, op. 10 Nr. 3, p02 | 31 | 20 | 20 |
| Mozart, KV 331, p01 | 2 | 2 | 2 |
| Schubert, D 783 Nr. 15, p18 | 20 | 0 | 0 |
| Etüde Nr. 1 | 216 | 0 | 0 |
| Etüde Nr. 2 | 163 | 2 | 2 |
| Etüde Nr. 3 | 634 | 0 | 0 |
| Etüde Nr. 4 | 21 | 5 | 0 |
| Etüde Nr. 5 | 276 | 1 | 1 |
| Etüde Nr. 6 | 201 | 59 | 59 |
| Etüde Nr. 7 | 250 | 47 | 47 |
| Etüde Nr. 8 | 370 | 0 | 0 |
| Etüde Nr. 9 | 99 | 0 | 0 |
| Etüde Nr. 10 | 427 | 0 | 0 |
| **Summe** | **2.855** | **174** | **169** |

Bei den fünf zusätzlichen Vorschlägen in Etüde Nr. 4 ersetzt R jeweils C durch His. Alle 2.855 Vergleiche je Variante erhalten die MIDI-Höhe. Von den 711 im Ausgangslauf dokumentierten lokalen Schreiboperationen treffen beide Varianten jeweils 36 Ziele bereits mit ihrer geänderten Schreibung. Kein geänderter Vorschlag widerspricht einem für denselben Anschlag dokumentierten Ziel. Für Anschläge ohne solches Ziel bleibt die musikalische Beurteilung offen. Die Untersuchung berechnet Vorschläge und wertet sie vor dem Druck aus.

## Gegenproben und Datengrundlage

Eine unabhängige Aufzählung vergleicht die Quintenwahl für 15 Vorzeichnungen, zwölf Tonklassen und elf Oktaven. Alle 1.980 Fälle bestanden. Zehn weitere synthetische Fälle prüfen die engere Regel, darunter einen absteigenden Halbton mit und ohne harmonischen Beleg sowie den Wechsel von C zu His an einer Oktavgrenze.

| Prüfgegenstand | SHA-256 |
| --- | --- |
| Ausgewerteter Vollkorpus-Export r2093 | `3e33d4109d6d638f12e6609a064fea3b4ace9f605cf8fe66310cc2f57c0e2c01` |
| Auswertung nach Anschlag, r2094 (`k1-0-attacks.tsv`) | `7bae05a73baabe37239b0bbc14ad4194da2b385b03eafb12a01bd6e9cd70c234` |
