# EtuSchlopf · Was sich seit dem ersten Clavio-Beitrag geändert hat

Vergleich mit dem [Ausgangsbeitrag vom 25. November 2026](https://www.clavio.de/threads/etuschlopf-klaviernoten-aus-einer-einspielung.33502/). Die Beispiele beziehen sich auf den Entwicklungsstand r2281. Die Vergleichsbilder zeigen r2280. Die PDFs sind in r2281 bytegleich. Die aktuell angebotene Windows-Version steht auf der [Release-Seite](https://github.com/Funcry241/EtuSchlopf/releases).

[Drei Vergleichsbilder als PDF](Clavio-Schubert-Chopin-r2280.pdf) · [Neue Galerie](../examples/README.md#notenbilder) · [Druckprüfung](../evidence/r2281/README.md)

![Schubert, Auftakt und vier volle Takte](../images/Schubert-r2005-r2280.png)

![Chopin, Melodie und Begleitung im sechsten vollen Takt](../images/Chopin-Melodie-r2005-r2280.png)

[Chopin im Zusammenhang](../images/Chopin-Gesamt-r2005-r2280.png)

Einspielungen von Werner Goebl, The Vienna 4×22 Piano Corpus (2017), [Datensatz](https://doi.org/10.21939/4X22), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Die Ausschnitte wurden für den Vergleich neu angeordnet. [Quellen und Bearbeitungen](../examples/README.md#quellen-und-rechte)

## Was brauche ich heute?

- Eine MIDI-Datei genügt. Eine passende WAV derselben Einspielung ist optional. WAV allein reicht bisher nicht.
- EtuSchlopf setzt und druckt die Noten selbst. MuseScore ist dafür nicht erforderlich.
- Unter Windows x64 lässt sich eine MIDI-Datei auf die portable EXE ziehen. Neben der Eingabe entsteht ein eigener Ergebnisordner mit PDF, bearbeitbarem MusicXML und Laufbericht.
- Wer zuerst lesen möchte, findet [Beispiele und Musikquellen in der Galerie](https://github.com/Funcry241/EtuSchlopf/blob/main/docs/examples/README.md).

## Was hat sich für Spielerinnen und Spieler geändert?

| Bereich | Änderung seit dem ersten Beitrag |
|---|---|
| Einstieg | MIDI ohne WAV, portable Windows-Fassung, eigener PDF-Druck und getrennte Ergebnisse je Lauf. |
| Einspielung | Suche nach Taktanfängen und lokalem Puls bei freiem Spiel. Kleine Abweichungen beim Spiel zum Klick und ein gemeinsamer Zeitversatz werden gesondert behandelt. |
| Dauer | Exakte Haltedauern können auch bei versetztem Beginn erhalten bleiben. Verkürzte Töne werden anhand ihrer Umgebung eingeordnet. |
| Stimmen | Melodie und laufende Begleitung lassen sich getrennt verfolgen, auch über Taktgrenzen. Gehaltene Töne können zugleich eine Figur mit einem zweiten Hals eröffnen. |
| Hände und Systeme | Zusammengehörige Figuren bleiben häufiger beieinander. Die Zuordnung zu den Notenzeilen berücksichtigt spielbare Akkorde und den Hilfslinienbedarf einzelner Töne. |
| Tonart | Überarbeitete Tonartvorzeichen, enharmonische Schreibweise in Dur, Prüfung von Doppelkreuzen und einheitlichere Schreibweise gleichzeitiger Töne. |
| Schlüssel und Oktaven | Schlüssel, Hilfslinien und Oktavlinien werden gemeinsam abgewogen. Fortsetzungen werden am Zeilenbeginn bezeichnet. Unnötige kurze Oktavlinien entfallen in geeigneten Fällen. |
| Rhythmus | Pausen folgen stärker dem Metrum. Gleichzeitige Pausen werden nur unter passenden Bedingungen zusammengezogen. Bestimmte kurze Töne mit anschließender Pause erscheinen als Achtel mit Staccatopunkt. |
| Pausen im Druck | Ganztaktpausen stehen mittig. Außen liegende halbe und ganze Pausen erhalten Hilfslinien. Entbehrliche Pausen entfallen, andere rücken näher zur zugehörigen Stimme. |
| Köpfe, Hälse und Balken | Gemeinsame Einsätze stehen häufiger übereinander. Balkenneigung, Halsrichtung und Halslänge berücksichtigen die ganze Gruppe. Vorzeichen und Punkte bekommen eigenen Platz. |
| Bögen und Vorschläge | Haltebögen setzen näher am Kopf an. Die Fortführung am Zeilenumbruch wurde überarbeitet. Mehrere Vorschlagsnoten können gemeinsam gebalkt werden. |
| Seitenbild | Mehr Platz am Taktende, überarbeitete Zeilenanfänge und Seitenumbrüche sowie Werktitel anstelle technischer Dateinamen, soweit bekannt. |
| Weitere Eingaben | Auch Stücke ohne Balken, reine Pausenstimmen und kurze Ausschnitte wurden bei den Druckprüfungen berücksichtigt. |

## Eure Rückmeldungen und der heutige Stand

Die Nummern verweisen auf die drei Seiten des Fadens. Wiederholte Hinweise stehen zusammen. Bei den Taktangaben zählt der Druck den Auftakt nicht als vollen Takt. In den früheren Programmbildern war er Takt 1.

### [Beiträge 1–20](https://www.clavio.de/threads/etuschlopf-klaviernoten-aus-einer-einspielung.33502/)

| Beitrag | Rückmeldung | Stand |
|---|---|---|
| 2, 9 | Braucht man beide Dateien? | Geklärt. MIDI reicht, WAV ist optional. |
| 3, 43 | Schubert, Halsrichtungen | Am Anfang zeigen die Melodiehälse abwärts. Die Begleitung wechselt je nach Lage. Der Wunsch nach durchgehend aufwärts gerichteten Begleithälsen ist damit nur teilweise erfüllt. |
| 4, 6, 26, 34, 49 | Der Name polarisiert. | EtuSchlopf bleibt. |
| 4, 21, 22, 25, 31 | Was programmiere ich, was macht KI? | Ich nutze KI bei der Entwicklung. Beim Umwandeln berechnet EtuSchlopf Notenwerte, Stimmen und Satz nach festen Regeln. |
| 5, 43 | Schubert, oktavierter Bass und falsches Vorzeichen | Am Beginn steht der Bass in klingender Lage. Im vierten vollen Takt folgt auf die Vorschlagsgruppe ein Des. |
| 5, 13, 30, 33, 41 | Lassen sich Ausdruck und Absicht aus MIDI ablesen? | Nur teilweise. Dynamik, Fingersatz, Pedal, Spielanweisungen und Phrasierung der Vorlage lassen sich so nicht eindeutig zurückgewinnen. Haltebögen verbinden Teile desselben Tons. |
| 6, 8 | Gesamteindruck, Position der Noten und Verhältnis von Kopf zu Hals | Kopfpositionen und Hälse überarbeitet. Ob die Strichstärken beim Blattlesen stimmen, ist offen. |
| 7, 9 | Freie Cubase-Aufnahme mit beliebigem Projekttempo | Ohne Klick möglich. Das Programm sucht eine zeitliche Ordnung. Für den konkret beschriebenen Cubase-Export steht die Probe aus. |
| 10–16, 20, 42 | Spart die Transkription Zeit gegenüber Abschreiben oder MIDI-Import? | Offen. Für eigene Stücke und Improvisationen gibt es eine bearbeitbare Fassung. Wie viel Nacharbeit sie spart, lässt sich nur an einer konkreten Einspielung vergleichen. |
| 13 | Pedal lässt den Bass länger klingen. | Tastendauer und hörbarer Nachklang werden unterschieden. Daraus ergibt sich noch keine eindeutige musikalische Bassdauer. |
| 17 | Bach, vier Stimmen und Chormusik | Die Bach-Fuge ist im Prüfsatz. Eine eigenständige Chorübertragung ist offen. |
| 18, 23, 24, 28 | Chopin ist schwer lesbar. | Melodie und Begleitfigur sind im sechsten vollen Takt getrennt. Die kritisierte Sechzehntelpause unten steht in beiden Einspielungen weiterhin im Satz. |
| 19, 20 | Einfache Stücke zuerst, Fehler für Anfänger erkennbar machen | Einfache Eingaben werden mitgeprüft. Ein erfolgreicher Druck schließt musikalische Fehler nicht aus. |

### [Beiträge 21–40](https://www.clavio.de/threads/etuschlopf-klaviernoten-aus-einer-einspielung.33502/page-2)

| Beitrag | Rückmeldung | Stand |
|---|---|---|
| 21, 25, 41 | Was passiert bei der Signalverarbeitung? | MIDI liefert Tasten und Zeiten. Bei freiem Spiel prüft eine passende WAV unter anderem Anstiege der Schallenergie in mehreren Frequenzbereichen gegen die Anschläge. |
| 21, 31, 32 | KI für Stilkorrektur oder direkte Audiotranskription | Beides offen. [Die Mathematik hinter dem aktuellen Verfahren](https://github.com/Funcry241/EtuSchlopf/blob/main/docs/MATHEMATIK.md). |
| 22, 25, 27 | MuseScore installieren oder einen anderen Renderer verwenden? | Der eigene Notensatz erzeugt das PDF direkt. |
| 23, 43, 45 | Chopin, Ais oder B, und was ist mit den Vorschlägen? | Ais ist an den verglichenen Stellen in den Drucktakten 8 und 16 vorhanden. Beim ersten steht es als Vorschlag. Das beantwortet nur die Schreibweise. Die Stimmführung ist gesondert zu beurteilen. |
| 28, 29, 34, 40 | Woher kommen die Noten, wenn ich das Stück selbst nicht spielen kann? Ist es spielbar? | MIDI kann auch Note für Note eingegeben werden. Ob eine Passage gut in der Hand liegt, bleibt eine Frage für Pianisten. Hinweise zu meinen Kompositionen und zum Satz helfen mir getrennt. |
| 35–39 | Ermutigung und Zweifel am Ansatz | Die Frage, wo sich der Aufwand lohnt, möchte ich anhand eurer eigenen Beispiele beurteilen. |

### [Beiträge 41–50](https://www.clavio.de/threads/etuschlopf-klaviernoten-aus-einer-einspielung.33502/page-3)

| Beitrag | Rückmeldung | Stand |
|---|---|---|
| 41, 46 | Wozu WAV bei unterschiedlichem Klavierklang oder Nebengeräuschen? | Der Zeitabgleich ist freiwillig. Wer nur MIDI verwendet, braucht keine Aufnahme. |
| 43–45 | Stimmen und Vorschlagsnoten bleiben trotz richtiger Vorzeichen fraglich. | Teilweise bearbeitet. Bei Schubert sind im vierten vollen Takt drei Vorschlagstöne von der Hauptnote getrennt. Bei Chopin werden zwei Einspielungen einzeln geprüft. Die Lesbarkeit bleibt zur Diskussion. |
| 47 | Woher kommen fremde MIDI-Einspielungen? | Unter anderem aus Werner Goebls Vienna 4×22 Piano Corpus. Die Galerie nennt die Quellen je Beispiel. Bei einer reinen Tonaufnahme fehlt die nötige MIDI-Spur. |
| 48, 50 | Kann ich im Browser ausprobieren? | Die EXE läuft lokal ohne Installation. Eine Browser-Demo für eigene Dateien gibt es bisher nicht. |

## Notensatz in Kürze

- Bei Schubert lohnt sich der Vergleich von Bass und Melodie am Anfang sowie der Vorschlagsgruppe vor dem Des.
- Bei Chopin interessiert mich, ob sich die Melodie über der Begleitung auf den ersten Blick verfolgen lässt.
- In r2278 bis r2280 entfielen im Druck der 16 Beispiele 15 Pausenzeichen, 44 weitere wechselten ihre Lage und drei gleichzeitige Einsätze rückten zusammen. Bei verschachtelten Balken bleiben auffällige Abstände.

## Freies Einspielen in Kürze

- Ohne Klick spielen und MIDI exportieren. Eine gleichnamige WAV derselben Aufnahme kann danebenliegen.
- Bei gleichmäßigem Spiel können kleine zeitliche Abweichungen ausgeglichen werden. Bei freiem Tempo sucht das Programm nach dem örtlichen Puls.
- Ein mehrdeutiger Auftakt, stark wechselndes Tempo oder unklare Notenlängen können zu einer falschen Lesart oder einem Abbruch führen.

## Wo würdet ihr anders schreiben?

Was ist falsch? Wo mache ich es euch beim Spielen unnötig schwer? Was wünscht ihr euch? Stück, Takt und ein Satz dazu reichen. Bei einer eigenen Einspielung hilft mir die Angabe, ob ihr mit oder ohne Klick gespielt habt.
