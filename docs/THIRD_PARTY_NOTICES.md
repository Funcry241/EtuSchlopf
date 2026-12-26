# Fremdkomponenten und Lizenzen

Der eigene EtuSchlopf-Code einschließlich der eigenen Hilfsprogramme steht unter
der [MIT-Lizenz](licenses/EtuSchlopf-MIT.txt). Diese Lizenz ersetzt keine Rechte oder Bedingungen
von Fremdkomponenten. Deren Lizenztexte und Urheberrechtshinweise bleiben gültig.

## Rust-Pakete

Die [Paketliste](license_inventory.md) erfasst 189 Registry-Paketversionen aus
drei Lockdateien und zwei Prüf-Snapshots, einschließlich optionaler und
plattformspezifischer Pakete. Die Lockdateien des Quellprojekts, des
Windows-Launchers und von EtuSchlopf Watch enthalten 45, neun beziehungsweise
keine Registry-Paketversionen.

Die [maschinelle Bestandsaufnahme](license_inventory.json) dokumentiert den
SHA-256-Abgleich von Originalarchiven und Lockdateien und ordnet die
[Originaltexte und NOTICE-Dateien](licenses/rust) den Paketversionen zu.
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

## PDF-Prüfung: pypdfium2, PDFium und PyMuPDF

Der Exportvergleich unter `tools/assistant_diagnostics` verwendet
`pypdfium2 5.14.0`. pypdfium2: Copyright 2026 geisserml <geisserml@gmail.com>,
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

Die Prüfskripte des Windows-Pakets unter `.github/distribution` verwenden
`PyMuPDF 1.26.6`. Die Satzprüfung `engraving_check` und `shadow_stem_group.py`
unter `tools/assistant_diagnostics` verwenden ebenfalls PyMuPDF. PyMuPDF steht
unter der AGPL-3.0 oder einer kommerziellen Lizenz von Artifex. Es wird für
diese Prüfungen separat installiert und gehört weder zum Repository noch zum
Windows-Download. [Lizenzangaben von PyMuPDF](https://pymupdf.readthedocs.io/en/latest/about.html#license-and-copyright)

Einzelne Werkzeuge nutzen außerdem die separat installierten Pakete
`fontTools` (MIT) und `pypdf` (BSD-3-Clause).

Im Linux-Lizenzordner entspricht [README.ijg](licenses/pypdfium2-5.14.0/linux-x64-wheel/README.ijg) bytegenau der mitgelieferten Datei `libjpeg_turbo.ijg`. Beide Namen führen zum selben Lizenztext.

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

## Schriftzeichen im eigenen Notensatz

Das Programm enthält Zeichenumrisse aus zwei Schriften und schreibt sie in
seine PDF-Dateien.

- Notenzeichen aus **Bravura**, © Steinberg Media Technologies GmbH, unter der
  [SIL Open Font License 1.1](licenses/Bravura-OFL-1.1.txt). „Bravura“ ist als
  Schriftname vorbehalten.
- Textzeichen aus **DejaVu**, auf Grundlage von Bitstream Vera. Es gelten die
  [Bedingungen für Bitstream Vera und DejaVu](licenses/DejaVu-Lizenz.txt).

## Notensatz, Eingaben und Ausgaben

EtuSchlopf berechnet den Notensatz und schreibt das PDF selbst. Ein fremdes
Notensatzprogramm ist dafür nicht nötig.

Das Repository enthält den Programmquellbaum und ausgewählte von EtuSchlopf
erzeugte [Notensatzbeispiele](examples). Die MIT-Lizenz für den Code erteilt
keine Rechte an eingelesenen Aufnahmen, Aufführungsdaten oder fremden
Notenausgaben. Bei Veröffentlichung von Ein- oder Ausgaben sind die Rechte an
den jeweils enthaltenen Werken, Aufnahmen und Ausgaben zu berücksichtigen.

Die [Quellen, Bearbeitungen und Lizenzangaben für Bach, Chopin, Mendelssohn, Mozart und Schubert](examples/README.md#quellen-und-rechte) stehen bei den Notenbildern.

Die Eingabe zu Mendelssohns Lied ohne Worte op. 19 Nr. 1 ist eine eigene Abschrift für dieses Projekt und steht unter [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/deed.de). Die Vorlage ist der Druck bei Simrock [1834]: Badische Landesbibliothek Karlsruhe, DonMusDr 2012,1, urn:nbn:de:bsz:31-296415, Public Domain Mark 1.0. Die Eingabe ist exakt gerastert und kein echtes Spiel.

<a name="windows-vorschau-r2097-lizenzen"></a>

<a name="windows-vorschau-r2115-lizenzen"></a>
<a name="windows-vorschau-r2128-lizenzen"></a>

<a name="windows-r2281-lizenzen"></a>

### Lizenzhinweise zum portablen Bau r2281

[Lizenzarchiv der Windows-Version](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2281/Lizenzen.zip)

Der [Starter](../portable/Starter/Cargo.toml) und die Engine verwenden die hier dokumentierten Lizenzen. Der Paketbau legt die Lizenztexte der verwendeten Komponenten in der EXE und in einem separaten Archiv ab. Die MIDI-Eingaben der Druckprüfung gehören nicht zur Distribution.

<a name="windows-r2272-lizenzen"></a>

### Lizenzhinweise zur Windows-Version r2272

Das [Lizenzarchiv](https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r2272/Lizenzen.zip) enthält die Hinweise und Lizenztexte des ausgelieferten Pakets. Die Abhängigkeiten stehen in den Lockdateien der [Engine](../Cargo.lock) und des [Starters](../portable/Starter/Cargo.lock). Der PDF-Druck läuft im Programm selbst.

### Historische Windows-Vorschau r2128

Das [Rust-Lizenzinventar](license_inventory.md) erfasst die
Paketversionen aus den Lockdateien der
[Engine](https://github.com/Funcry241/EtuSchlopf/blob/v0.10.1839-r2128-windows-preview/Cargo.lock)
und des
[Windows-Launchers](https://github.com/Funcry241/EtuSchlopf/blob/v0.10.1839-r2128-windows-preview/.github/distribution/Cargo.lock)
am Release-Tag. Die Liste verlinkt auf die Originaltexte zu jeder Paketversion.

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

EtuSchlopf erzeugte Notensatz und Vorschaubild aus Performance-MIDI und WAV von Werner Goebl, *The Vienna 4×22 Piano Corpus*, Version 1.0 (2017), mdw – Universität für Musik und darstellende Kunst Wien. [Datensatz](https://doi.org/10.21939/4X22) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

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

<details>
<summary>Der Gast unter dem Flügel</summary>

Im Programmheft steht als Zugabe „Echo für zwei“. Die Maus spielt drei leise Töne. Unter dem Flügel antwortet der Dachs noch leiser. Zum Verbeugen kommt er dann doch hervor.

</details>
