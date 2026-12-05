# Diatonische und chromatische Tonschreibung

## Des im Schubert-Beispiel

Die Render-MusicXML aus r2096 für Schuberts Deutschen Tanz D 783 Nr. 15 nennt vier ♭ und Dur. Im MusicXML-Takt 4 steht Des in Oktave 5. Des und Cis ergeben die MIDI-Höhe 73. Des gehört zur As-Dur-Tonleiter. Auftakt und angebundene Fortsetzung des C in Oktave 5 tragen beide einen Hals nach unten. [Diatonische Schreibung](../MATHEMATIK.md#kapitel-6-9-2) · [Druckvorlage und Angaben zur Einspielung](../examples/README.md#schubert--deutscher-tanz-as-dur-d-783-nr-15-aufführung-p18)

## Vergleich zweier Regeln für chromatische Töne

Die Auswertung vergleicht die Quintenregel R und die auf einfache Kreuz- und ♭-Schreibungen begrenzte Variante R′. Grundlage ist die erste MusicXML-Fassung jeder Partitur aus dem Windows-Vollkorpus r2096. Jeder ursprüngliche Anschlag zählt einmal, auch wenn ihn ein Haltebogen mit weiteren Fragmenten verbindet. „Untersucht“ zählt die Anschläge außerhalb der angezeigten diatonischen Skala. Bei 1.746 davon ist die Vorzeichnung offen. Beide Regeln behalten dort die Schreibweise bei. [Definition der Regeln](../MATHEMATIK.md#kapitel-6-9-3)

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

Die fünf zusätzlichen Vorschläge in Etüde Nr. 4 ersetzen C durch His der nächsttieferen geschriebenen Oktave. Beide Regeln erhalten bei allen 2.855 Anschlägen die MIDI-Höhe. Aus den Laufberichten sind 711 lokale Schreiboperationen bekannt. Beide Regeln schlagen in je 36 Fällen bereits die dort belegte Zielschreibung vor. Kein geänderter Vorschlag widerspricht einem Ziel, das für denselben Anschlag vorliegt. Die Auswertung vergleicht die Vorschläge mit den aufgezeichneten Zielen des ursprünglichen Laufs. Über ihre Wirkung im Satzlauf entscheidet ein eigener Nachweis.

## Prüfung und Datengrundlage

Die SHA-256-Prüfsumme jeder der 15 ersten MusicXML-Fassungen stimmt mit der im jeweiligen Laufbericht aufgezeichneten Prüfsumme überein. Eine unabhängige Aufzählung bestätigt die Quintenwahl für 15 Vorzeichnungen, zwölf Tonklassen und elf Oktaven (1.980 Fälle). Zehn weitere Fälle prüfen die engere Regel, darunter einen absteigenden Halbton mit und ohne harmonischen Beleg und den Übergang von C zu His an einer Oktavgrenze.

| Prüfgegenstand | SHA-256 |
| --- | --- |
| Ausgewerteter Windows-Vollkorpus r2096 | `59c1a80959bba98ae2deaca03c7b876ce80b43c4dbd3092bb91282e58a495042` |
| Auswertung nach Anschlag | `7bae05a73baabe37239b0bbc14ad4194da2b385b03eafb12a01bd6e9cd70c234` |
