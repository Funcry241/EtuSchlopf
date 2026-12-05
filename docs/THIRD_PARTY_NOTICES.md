# Fremdkomponenten und Lizenzen

Der eigene EtuSchlopf-Code einschließlich der eigenen Hilfsprogramme steht unter
der [MIT-Lizenz](licenses/EtuSchlopf-MIT.txt). Diese Lizenz ersetzt keine Rechte oder Bedingungen
von Fremdkomponenten. Deren Lizenztexte und Urheberrechtshinweise bleiben gültig.

## Rust-Pakete

Die [Paketliste](license_inventory.md) ordnet 189 unterschiedliche
Registry-Paketversionen aus drei Lockdateien und zwei Prüf-Snapshots ihren
Lizenztexten zu. Sie umfasst auch optionale und plattformspezifische
Abhängigkeiten. Die Lockdatei des Quellprojekts enthält 45 Registry-Paketversionen,
die des Windows-Launchers neun und die von EtuSchlopf Watch keine.
Gemeinsame Paketversionen erscheinen im Inventar einmal.

Die Originalarchive wurden gegen die SHA-256-Prüfsummen der Lockfiles geprüft.
Ihre Lizenz- und NOTICE-Dateien liegen unter [licenses/rust](licenses/rust).
Die [maschinelle Bestandsaufnahme](license_inventory.json) enthält die
Prüfsummen, Quellarchive, Lizenztexte und die Zuordnung zu den Lockfiles.
`MIT/Apache-2.0` und `Unlicense/MIT` sind unverändert übernommene ältere
Paketangaben für alternative Lizenzen. Bei alternativen Lizenzen kann eine
zulässige Alternative gewählt werden; mit `AND` verbundene Bedingungen gelten
gemeinsam. Insbesondere bleibt bei `unicode-ident` die Unicode-Lizenz erhalten.

`nom-language 0.1.0` deklariert MIT, enthält aber keinen Lizenztext im Crate.
Der nachgereichte Originaltext stammt aus dem Repository-Commit
`2cec1b3e4c9ccac62c902d60c00de6d1549ccbe1`, den das Crate selbst nennt.
Die genaue Quelle steht im Inventar.

### MPL-Komponente im separaten Sensor

`webpki-roots 0.25.4` steht unter MPL-2.0 und gehört zur Abhängigkeit des
separaten WAV-Sensors. Es wird hier nicht unter MIT umgelizenziert. Sein
unveränderter Quellcode einschließlich MPL-Hinweisen ist hier erhältlich:

- [Original-Quellarchiv](https://static.crates.io/crates/webpki-roots/webpki-roots-0.25.4.crate)
- SHA-256: `5f20c57d8d7db6d3b86154206ae5d8fba62dd39573114de97c2cb0578251f8e1`
- [MPL-2.0-Lizenztext](licenses/rust/texts/6a70a4bf6b010016d59a.txt)

Wer eine daraus gebaute Sensor-Binärdatei weitergibt, muss die Empfänger auf die
Verfügbarkeit dieses MPL-Quellcodes hinweisen. Änderungen an MPL-Dateien müssen
ebenfalls unter MPL zugänglich sein. Die getrennten eigenen MIT-Dateien behalten
ihre Lizenz. Dieser Hinweis und die zugehörigen Lizenztexte gehören deshalb auch
in ein späteres Binärpaket.

## MusicXML und W3C

Die Dateien `musicxml.xsd` und `xlink.xsd` unter
`docs/normative_sources/musicxml/3.1/schema` und `4.0/schema` stammen aus
**MusicXML 3.1** beziehungsweise **MusicXML 4.0**. Copyright © 2004–2017
beziehungsweise © 2004–2021, Contributors to the MusicXML Specification.
Veröffentlicht durch die W3C Music Notation Community Group unter dem
[W3C Community Final Specification Agreement](licenses/W3C/w3c-fsa.txt).

Die jeweiligen `xml.xsd` sind die mit den Upstream-Versionen gelieferten
W3C-Schemas für den XML-Namensraum. Dazu werden die
[W3C Software License 2002](licenses/W3C/w3c-software.txt) und deren
[Software and Document License 2015](licenses/W3C/w3c-software-2015.txt)
mitgeführt. W3C hat die 2015-Fassung auch auf zuvor unter der 2002-Fassung
veröffentlichte Dokumente angewandt. Die Rechte an diesen W3C-Dateien bleiben
bei ihren jeweiligen Rechteinhabern.

Die sechs XSD-Dateien wurden für diese Lizenzkorrektur **nicht verändert**.
Ihre eingebetteten Herkunftshinweise bleiben erhalten. Die eigene
Schemaschlopf-Implementierung ist davon getrennt unter MIT lizenziert.

Quellen:

- [MusicXML 3.1](https://www.w3.org/2017/12/musicxml31/)
- [MusicXML 4.0](https://www.w3.org/2021/06/musicxml40/)
- [W3C FSA](https://www.w3.org/community/about/agreements/final/)
- [W3C Software and Document License 2015](https://www.w3.org/copyright/software-license-2015/)

## PDF-Diagnose: pypdfium2 und PDFium

Die separaten Python-Diagnosewerkzeuge verwenden `pypdfium2 5.14.0` anstelle
von PyMuPDF. pypdfium2: Copyright 2026 geisserml <geisserml@gmail.com>,
Apache-2.0 **oder** BSD-3-Clause. Seine Dokumentation und Beispiele stehen unter
CC-BY-4.0. PDFium und die im jeweiligen Binärbuild enthaltenen Fremdkomponenten
besitzen zusätzliche Lizenzen.

Diese Bibliotheken werden separat installiert; das Repository liefert keine
PDFium-Binärdatei oder Python-Wheels aus. Unter
[licenses/pypdfium2-5.14.0](licenses/pypdfium2-5.14.0) liegen die pypdfium2-Texte
und die Hinweise des hier geprüften Linux-x64-Wheels. Diese Linux-Hinweise sind
keine pauschale Freigabe anderer Plattformbuilds. Wer Wheels oder PDFium später
mitliefert, muss die vollständigen Lizenzhinweise **genau dieser Binärbuilds**
mitliefern. Der normale separate Installationsweg behält die im Wheel
enthaltenen Hinweise bei.

- [Upstream-Lizenzinformationen](https://pypdfium2-team.github.io/pypdfium2/readme.html#licensing)

Die früheren Diagnoseversionen mit PyMuPDF bleiben im Git-Verlauf sichtbar.
Für diese Kombination waren zusätzlich die AGPL- oder kommerziellen Bedingungen
von PyMuPDF maßgeblich. Die MIT-Lizenz eigener Dateien allein macht sie nicht
unzulässig, ersetzt aber auch nicht diese zusätzlichen Bedingungen. Die aktuelle
Diagnoseimplementierung importiert PyMuPDF nicht mehr.

## Basic Pitch

Das optionale Sensormodell stammt aus Spotify Basic Pitch, Copyright 2022
Spotify AB, Apache-2.0. Das Modell liegt nicht im Repository. Der bereits
vorgesehene Bootstrap lädt es separat und prüft seine festgelegte Prüfsumme.
Die Primärquelle wurde beim Audit gegen diese Prüfsumme geprüft.

- [Herkunft und Modellidentität](../tools/wav_pitch_external_sensor_audit/BASIC_PITCH_NOTICE.md)
- [Apache-2.0-Lizenztext](licenses/Basic-Pitch-Apache-2.0.txt)
- [Upstream](https://github.com/spotify/basic-pitch)

Wer das Modell separat ausliefert, muss dessen Apache-Lizenz und anwendbare
Upstream-Hinweise erhalten. Eine eventuelle Spiegelquelle ändert diese Lizenz
nicht und ersetzt nicht den Identitätsnachweis.

## MuseScore, Eingaben und Ausgaben

EtuSchlopf ruft MuseScore als separates Programm auf. Der optionale Satzfix-Renderer basiert auf MuseScore Studio 4.7.5. Der Patch und der zugehörige C++-Header stehen unter der [GNU General Public License, Version 3](../tools/satzfix_renderer/MuseScore-LICENSE.txt). Die [Renderer-Dokumentation](../tools/satzfix_renderer/README.md) nennt den zugrunde liegenden MuseScore-Commit und die Änderungen. Die Windows-Vorschau enthält den EtuSchlopf-Programmcode und nutzt eine separat installierte MuseScore-Version.

Das Repository enthält den Programmquellbaum und ausgewählte von EtuSchlopf
erzeugte [Notensatzbeispiele](examples). Die MIT-Lizenz für den Code erteilt
keine Rechte an eingelesenen Aufnahmen, Aufführungsdaten oder fremden
Notenausgaben. Bei Veröffentlichung von Ein- oder Ausgaben sind die Rechte an
den jeweils enthaltenen Werken, Aufnahmen und Ausgaben zu berücksichtigen.

Die [Quellen, Bearbeitungen und Lizenzangaben für Bach, Chopin, Mozart und Schubert](examples/README.md#quellen-und-rechte) stehen bei den Notenbildern.

<a name="windows-vorschau-r2097-lizenzen"></a>

### Lizenzhinweise zur Windows-Vorschau r2097

Das aktualisierte [Rust-Lizenzinventar](license_inventory.md) erfasst die
Paketversionen aus den Lockdateien der
[Engine](https://github.com/Funcry241/EtuSchlopf/blob/v0.10.1839-r2097-windows-preview/Cargo.lock)
und des
[Windows-Launchers](https://github.com/Funcry241/EtuSchlopf/blob/v0.10.1839-r2097-windows-preview/.github/distribution/Cargo.lock)
am Release-Tag. Die Liste verlinkt auf die Originaltexte zu jeder Paketversion.
Die Inventardateien sind hier im Repository verfügbar.

### Chopin, Etüde E-Dur op. 10 Nr. 3, Aufführung p01

Die WAV-Aufnahme und das Performance-MIDI stammen aus demselben eingespielten
Ausschnitt des Vienna 4x22 Piano Corpus. Die Originaldateien
`Chopin_op10_no3_p01.wav` und `Chopin_op10_no3_p01.mid` werden separat
bereitgestellt und gehören nicht zum Quellbaum oder Windows-Paket.

Bei einer Weitergabe die folgende Namensnennung, den Quellenlink und den
Lizenzlink mitführen und Änderungen kenntlich machen. Das separat bereitgestellte
Referenzpaar enthält die beiden Dateien unverändert.

> Werner Goebl, *The Vienna 4x22 Piano Corpus*, Version 1.0 (2017),
> mdw – Universität für Musik und darstellende Kunst Wien.
> Chopin op. 10 Nr. 3, Aufführung p01, WAV und Performance-MIDI.
> [DOI 10.21939/4X22](https://doi.org/10.21939/4X22) ·
> [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

Für gedruckte oder gescannte Notenausgaben gelten die Rechte der jeweiligen
Ausgabe. Die als Vergleich verlinkte [Henle-Urtext-Ausgabe HN 656](https://www.henle.de/de/Etuede-E-dur-op.-10-Nr.-3/HN-656)
wird separat vom Verlag angeboten.

### Chopin, Etüde E-Dur op. 10 Nr. 3, Aufführung p02

`Chopin_op10_no3_p02.mid` (Performance-MIDI) und `Chopin_op10_no3_p02.wav`
(Aufnahme) stammen aus derselben Einspielung und wurden unverändert aus
den Originalarchiven der mdw übernommen. Die Zuordnungsdatei bezeichnet
den Interpreten als „Pianist 02“. [Zuordnungsdatei](https://github.com/wergo/vienna4x22/blob/53872cd670182b039ff118d27abcba30de1e0785/match/Chopin_op10_no3_p02.match#L1-L8)

> Werner Goebl, *The Vienna 4×22 Piano Corpus*, Version 1.0 (2017),
> mdw – Universität für Musik und darstellende Kunst Wien.
> Chopin op. 10 Nr. 3, Aufführung p02, WAV und Performance-MIDI.
> [Datensatz, DOI 10.21939/4X22](https://doi.org/10.21939/4X22) ·
> [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

[MIDI-Originalarchiv](https://repo.mdw.ac.at/projects/IWK/the_vienna_4x22_piano_corpus/data/midi.zip) ·
[Audio-Originalarchiv](https://repo.mdw.ac.at/projects/IWK/the_vienna_4x22_piano_corpus/data/audio.zip)

Bei der Weitergabe einer oder beider Dateien die Namensnennung, Quellen- und
Lizenzlinks sowie vorhandene Rechtehinweise mitführen. Bearbeitungen sind
kenntlich zu machen. [CC BY 4.0, Abschnitt 3](https://creativecommons.org/licenses/by/4.0/legalcode)

### Mozart, KV 331, Andante grazioso, Einspielung p01

**Mozart, Klaviersonate A-Dur KV 331, Andante grazioso, Einspielung p01.** Quelle der Performance-MIDI und WAV ist Werner Goebl, *The Vienna 4×22 Piano Corpus*, Version 1.0 (2017), mdw – Universität für Musik und darstellende Kunst Wien. [Datensatz](https://doi.org/10.21939/4X22) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). EtuSchlopf hat daraus den Notensatz und dessen Vorschaubild erzeugt.

### Chopin, Ballade Nr. 2 F-Dur op. 38, Andantino, Einspielung p01

Für die nächste Referenz sind Original-WAV und Performance-MIDI derselben
Einspielung aus Werner Goebls *The Vienna 4×22 Piano Corpus*, Version 1.0
(2017), mdw – Universität für Musik und darstellende Kunst Wien, vorgesehen.
Für beide Originaldateien gilt CC BY 4.0. Die Vergleichsvorlage ist die
gemeinfreie deutsche Erstausgabe von Breitkopf & Härtel. Die Herkunft,
Archiveinträge und SHA-256-Prüfsummen stehen beim Referenzpaar.
[Quellen und Namensnennung](examples/chopin-op38-p01.md) ·
[Datensatz](https://doi.org/10.21939/4X22) ·
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

## Umfang und Wiederholung der Prüfung

Stand 05.12.2026. Die [Bestandsaufnahme](license_inventory.json) nennt den
geprüften Git-Commit und die SHA-256-Prüfsummen der fünf Lockdateien.
Die zwei Cargo-Auflösungen unter `docs/license_lock_snapshots` dokumentieren
die Lizenzprüfung von Schemaschlopf und WAV-Sensor. Ein separater Build mit
abweichender Auflösung benötigt einen Abgleich mit seinen eigenen Lockdaten.

Geprüft wurden Paketmetadaten, Archividentitäten, vorhandene Lizenztexte,
mitgelieferte Fremdschemas und die genannten externen Komponenten. Dies ist
keine Prüfung jeder Quellzeile auf fremde Herkunft und kein Nachweis der
Urheberschaft sämtlicher eigener Beiträge. Neue Abhängigkeiten, veränderte
Lockfiles und Binärpakete benötigen eine erneute Prüfung ihres konkreten Inhalts.
Ein separat verpackter nativer Take oder Assistant-Source-Snapshot muss seine
Lizenz- und Fremdhinweise ebenfalls vollständig mitführen; die Prüfung dieses
GitHub-Quellbaums bescheinigt nicht automatisch den Inhalt solcher ZIP-Pakete.

<a name="fermate"></a>

<details>
<summary>Im Programmheft</summary>

„Wer hat das gespielt?“, fragt der Otter. Die Maus schreibt ihren Namen unter das Stück. Der Gast am Klavier nimmt dafür [vier Noten](examples/README.md#fermate).

</details>
