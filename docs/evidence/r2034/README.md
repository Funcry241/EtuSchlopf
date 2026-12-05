# Windows-Abnahme r2034

EtuSchlopf **0.10.1839 r2034 „Bassstimmrollen“** erzeugte im Windows-Vollkorpus 15 Partituren mit zusammen 58 PDF-Seiten. Alle 15 Projekte meldeten null Blocker, Warnungen und Hinweise. Build, Strict Clippy und der Vollkorpus endeten mit Exitcode 0. Im zuvor abgenommenen Einzellauf bestanden 3.275 Tests, zehn wurden übersprungen. Für den Vollkorpus verwendete der Launcher denselben an Quelle, Toolchain und Binary gebundenen Testbeleg erneut.

[Notenbilder im Git-Archiv](https://github.com/Funcry241/EtuSchlopf/tree/ef6835e2c19dd352567f2bfc273fa74ab98ec77e/docs/examples) · [Tatsächlich verwendete PDF-Quellen](score-source.tsv) · [Prüfsummen der Galerie](score-sha256.txt)

## Vergleich der Notenausgabe

In beiden Chopin-Einspielungen schreibt r2034 die Basspause in Takt 7 und ihre beiden E3-Flanken schon im Master in Stimme 2. Das Render-MusicXML übernimmt dieselbe Stimme. Der Rücktausch von acht Stimmwerten in p01 und sieben in p02 stellt die ursprünglichen Master-Dateien bytegenau wieder her. Die Pause bleibt in beiden PDFs an derselben Stelle und behält rund 0,963 Notenlinienabstände zur nächsten fremden Kontur.

Das p02-PDF behält gegenüber r2032 alle Zeichenkonturen. Dazu gehören die Basspausen in Takt 5 und 7 und beide Bogensegmente über Takt 5 und 6. Die beiden MusicXML-Dateien aus dem r2034-Einzellauf und dem r2034-Vollkorpus sind bytegleich. Die p02-PDFs sind nach Rasterung mit 144 dpi pixelgleich.

Gegenüber der veröffentlichten Galerie r2022 sind bei 13 Projekten die jeweils verwendete MusicXML-Datei bytegleich und alle 56 PDF-Seiten bei 144 dpi pixelgleich. Die beiden Chopin-Projekte haben geänderte Render-Dateien und jeweils eine geänderte PDF-Seite. [Windows-Abnahme r2022](../r2022/README.md)

## Geprüfter Quellstand

Die [Dateiliste](accepted-source.tsv) bindet die 2.304 Dateien des installierten Windows-Quellstands einschließlich `Cargo.lock` an SHA-256-Prüfsummen. Der Windows-Build prüft diese Bytes und setzt dafür Git-Checkout und [Originalfassungen der öffentlich anders dargestellten Dokumente](native-documents.zip) zusammen. Die [maschinell lesbare Freigabedatei](accepted-release.json) enthält die Prüfsummen für Bestandsliste, Dokumentarchiv und Lockdatei.

| Beleg | SHA-256 |
| --- | --- |
| Vorbereitender Take r2033 „RollenschutzKodex“ | `89e7019fd2caa327b5f3e9ea9f5be2561cf2f0876a6f2675b06b87151851f8fc` |
| Angenommener Take r2034 „Bassstimmrollen“ | `9596b8abcb89878f7d2d288f6f61933c20e34df0a8a388a950040e47fcd91fff` |
| Originaler Windows-Annahmebeleg für r2034 | `f859f671686a4c535a9c94852d615b0a8a62bd15c93684493b6f48c6e149cb6f` |
| Installierter Windows-Quellsnapshot | `ce790873209354217c00cd4ecad4b4e2441d7f74eb1fac18787d1d4d9227df0e` |
| Windows-Vollkorpusexport | `39f4bd726ab8f5d7e088bc4799996da7a456f9586a295f92b84d56d55c67b0e3` |
