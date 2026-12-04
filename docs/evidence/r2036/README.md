# Windows-Abnahme r2036

EtuSchlopf **0.10.1839 r2036 „Pausennachweis“** lief am 28. November 2026 unter Windows mit 19 Cargo-Jobs. Alle **15 Projekte** meldeten Status OK, Exitcode 0 und vollständige Ausgabedateien. Die Projektberichte weisen jeweils null Blocker, Warnungen und Hinweise aus. Der Build und Strict Clippy endeten mit Exitcode 0. Im Launcher-Test bestanden 3.286 Tests, zehn waren als `ignored` markiert. MuseScore Studio 4.7.5 erzeugte **58 PDF-Seiten**.

[Notenbilder im Git-Archiv](https://github.com/Funcry241/EtuSchlopf/tree/ef6835e2c19dd352567f2bfc273fa74ab98ec77e/docs/examples) · [Tatsächlich verwendete PDF-Quellen](score-source.tsv) · [Prüfsummen der Galerie](score-sha256.txt)

## Pausennachweis und Druckvergleich

Der Stimmrollen-Owner protokolliert den Ausgang jeder erkannten Pausengruppe vor der MusicXML-Ausgabe. In Chopin p01 meldet er für Takt 8 im unteren System `NoProof` („kein Nachweis“). Die bestehende Zuordnung bleibt erhalten und der PDF-Export läuft durch. Für Takt 5 von p02 meldet er ebenfalls „kein Nachweis“. Die bereits zulässige Bindung in Takt 7 bleibt in beiden Einspielungen erhalten.

Die tatsächlich für den Druck verwendeten MusicXML-Dateien stimmen bei allen 15 Projekten bytegenau mit r2034 überein. Alle 58 PDF-Seiten sind im Seitenvergleich bei 144 dpi pixelgleich. Die aktualisierte Galerie verwendet die Ausgabedateien des r2036-Laufs. [Windows-Abnahme r2034](../r2034/README.md)

## Geprüfter Quellstand

r2036 folgt auf den angenommenen Take r2034. Die [Dateiliste](accepted-source.tsv) bindet die 2.307 Dateien des installierten Windows-Quellstands einschließlich `Cargo.lock` an SHA-256-Prüfsummen. Der Windows-Build setzt diese Bytes aus dem Git-Checkout und den [Originalfassungen der öffentlich anders dargestellten Dokumente](native-documents.zip) zusammen. Die [Freigabedatei](accepted-release.json) enthält die Prüfsummen für Bestandsliste, Dokumentarchiv und Lockdatei.

| Beleg | SHA-256 |
| --- | --- |
| Angenommener Take r2036 „Pausennachweis“ | `d85d7f1a0ac15e54bd63754775924ad28898026a01c9d31e48bea176ec8b5593` |
| Originaler Windows-Annahmebeleg für r2036 | `4982501bbf7d98930dc36b6307ebef34e02a0e1b840053b731e8fd619d2dbebe` |
| Installierter Windows-Quellsnapshot | `71b6d6a84396368e8c3a09ed5935185370675695e935c8dc979f91914c9807c9` |
| Windows-Vollkorpusexport | `432408d2eb4a843a0b2663fca194d43321af2a91e941bce8afc9267a65f3bb92` |
