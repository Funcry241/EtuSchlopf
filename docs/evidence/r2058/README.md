# Windows-Prüfbelege für r2058 und r2056

EtuSchlopf **0.10.1839 r2058** wurde am 29. November 2026 unter Windows mit Schuberts Deutschem Tanz D. 783 Nr. 15 geprüft. Build, Strict Clippy, Strict-Tests und der Gesamtlauf endeten mit Exitcode 0. Das Clippy-Protokoll weist null Warnungen aus. Die Strict-Tests melden 3.345 bestandene und zehn übersprungene Tests. Der Projektbericht weist null Blocker, Warnungen und Hinweise aus.

Master- und Render-MusicXML von Schubert stimmen bytegenau mit dem Windows-Vollkorpus **r2056** überein. Beide PDF-Seiten sind bei 144 dpi pixelgleich. Die Galerie enthält die Dateien des r2056-Vollkorpus. [Notenbilder im Git-Archiv](https://github.com/Funcry241/EtuSchlopf/tree/ef6835e2c19dd352567f2bfc273fa74ab98ec77e/docs/examples) · [Tatsächlich verwendete PDF-Quellen](score-source.tsv) · [Prüfsummen der Galerie](score-sha256.txt)

## r2056-Vollkorpus unter Windows

Die erste Abnahme und der Wiederholungslauf für r2056 umfassten alle 15 Projekte und 58 PDF-Seiten. Beide Läufe endeten mit Exitcode 0. Die 15 Master- und 15 Render-MusicXML-Dateien sind zwischen den Läufen bytegleich. Alle 58 PDF-Seiten sind bei 144 dpi pixelgleich.

Gegenüber r2050 bleiben die klingenden Ereignisse im Korpus gleich. In Schuberts Deutschem Tanz erhöht sich die Zahl sichtbarer Viertelpausen in der Druckfassung von sechs auf 18. Die zwölf zusätzlichen Pausen gehören zu lokalen Nebenstimmen. Für dieses Projekt schreibt IR16 in r2056 keine dieser Pausen zu Forwards um und IR17 setzt sie nicht erneut ein. In r2050 protokollierten beide Schreiber je zwölf Änderungen. [Mathematik der Nebenstimmenpausen](../../MATHEMATIK.md#kapitel-6-20)

## Geprüfter Quellstand

Die [Dateiliste](accepted-source.tsv) bindet die 2.356 Dateien des installierten r2058-Quellstands einschließlich `Cargo.lock` an SHA-256-Prüfsummen. Der Windows-Build setzt diese Bytes aus dem Git-Checkout und den [Originalfassungen der öffentlich anders dargestellten Dokumente](native-documents.zip) zusammen. Die [Freigabedatei](accepted-release.json) verbindet die Prüfsummen mit dem angenommenen Take.

| Beleg | SHA-256 |
| --- | --- |
| Angenommener Take r2058 „BPrimeWarnungsbereinigung“ | `b89a52042046d3488e3293eb31d761f8cbde0de498854485cd3a1cded7ba256a` |
| Originaler Windows-Annahmebeleg r2058 | `d63bc5bc93dd4a2c84dee2410754f1d4eea48e401383f94cc8b6c030da5f23b2` |
| Installierter Windows-Quellsnapshot r2058 | `67f817325caf7e6d8b5d9872509d22e85e8af5343fa3181fbf555ee7cd54b76e` |
| Windows-Export r2058 mit Schubert | `1133039c3db846960732bc505ff3ca46601e02a1c2ce5a07688c392342a081de` |
| Windows-Vollkorpusexport r2056 für die Galerie | `38522d0bad84ef672b52eb5aa06849586e0dde3bc19bf7747ecb930d64e51f67` |
| Windows-Vollkorpusexport r2056 aus dem Wiederholungslauf | `d1de0f57125b3ae0c75e7e77be5bc340199271ddab9ab2afab43e8c452cd50fe` |

[Frühere Abnahme r2036](../r2036/README.md)
