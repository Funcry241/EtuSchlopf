# Mathematik in EtuSchlopf

**Wie lange soll eine gespielte Note im Notenbild stehen?** EtuSchlopf leitet die
Dauer aus Einsätzen, Artikulation und gleichzeitig laufenden Stimmen ab.
Daraus entstehen Stimmen, Tonschreibung, Schlüssel und Pausen, und am Ende
berechnet ein eigener Notensatz den Platz jedes Zeichens auf der Seite.

[Am Notenbild nachrechnen](MATHEMATIK-VOLLKORPUS.md#lesen-r2281) · [Drei geometrische Entscheidungen](MATHEMATIK-TECHNIK.md#druck-r2281) · [Messwerte für alle 16 Stücke](MATHEMATIK-VOLLKORPUS.md#messung-r2281)

### Eine Melodie über einer laufenden Figur

In [Chopins Etüde, p02](examples/chopin-op10-no3-p02-r2281.pdf) stehen im sechsten vollen Takt acht Töne über der Begleitung. Welcher Ton gehört zur fortlaufenden Linie? [Regel S](Regel_S_r2274.md) berücksichtigt auch einen gehaltenen Ton und die Anschlüsse der Figur. Beginnt eine zweite Figur auf einem gehaltenen Basston, kann [Regel D](Regel_D_r2275.md) beide Aufgaben durch zwei Hälse an einem Kopf zeigen.

Für die Darstellung ist entscheidend, ob sich der nächste Einsatz noch eindeutig lesen lässt. Ein Beispiel für eine verbliebene Pause zeigt der [Vergleich mit der früheren Fassung](community/Clavio-r2281.md).

<a name="klickzeit"></a>
**Wie bleibt ein langer Ton beim Spielen zum Klick erhalten?** Verschiebt man eine ganze Einspielung um denselben kleinen Betrag, ändern sich die Haltedauern nicht. Nach einer eindeutigen Zuordnung der Einsätze prüft EtuSchlopf deshalb alle Dauern gemeinsam. Treffen sie das Sechzehntelraster bis auf einen MIDI-Tick und besteht die Zufallsprüfung, kann auch ein Ton von viereinhalb Vierteln als solcher stehen bleiben. Der nächste Anschlag derselben Taste begrenzt ihn weiterhin.

Aus 4,05 gespielten Vierteln allein lässt sich dagegen nicht schließen, ob jemand 4½ Viertel um 10 Prozent oder fünf Viertel um 19 Prozent verkürzt hat. Fehlt der gemeinsame Nachweis, bleibt die bisherige Dauerschätzung erhalten. [Rechenweg](MATHEMATIK-TECHNIK.md#klickraster) · [Prüffälle](MATHEMATIK-VOLLKORPUS.md#klickprobe)

<details>
<summary>Inhaltsverzeichnis mit allen Kapiteln</summary>

- [1 Wie die Aussagen zu lesen sind](#kapitel-1)
- [2 Projektbegriffe](#kapitel-2)
  - [2.1 SchlopfFormel für belegte Übergänge](#kapitel-2-1)
  - [2.1a SchlopfKopfFormel für allgemeine Notationsentscheidungen](#kapitel-2-1a)
  - [2.2 Schlöpfchen-Formel für die Seitenfüllung](#kapitel-2-2)
  - [2.3 Symbolische Spielformel für Hand und Finger](#kapitel-2-3)
- [3 Vom Anschlag zur geschriebenen Dauer](#kapitel-3)
  - [3.1 Das Zeitraster einer freien Einspielung](#kapitel-3-1)
  - [3.2 Folgeeinsatz oder Akkordende](#kapitel-3-2)
    - [3.2a Ende am Folgeeinsatz derselben Linie](#kapitel-3-2a)
  - [3.3 Ein Quellton über mehrere geschriebene Fragmente](#kapitel-3-3)
  - [3.4 Eröffnungstempo aus der MIDI-Spielzeit](#kapitel-3-4)
  - [3.5 Einzelnote oder Haltebogen](#kapitel-3-5)
- [4 Vom Quellereignis zum Notenbild](#kapitel-4)
- [5 Lokale Entscheidungen zu Pausen und Stimmen](#kapitel-5)
- [6 Zentrale Formeln und ihre Beweisgrenzen](#kapitel-6)
  - [6.1 Bilanz, Identität und Sichtbarkeit](#kapitel-6-1)
  - [6.2 Intervalle, Stimmenbedarf und Stimmenordnung](#kapitel-6-2)
  - [6.3 Welche Balkenpaare bleiben erhalten?](#kapitel-6-3)
  - [6.4 Welche Stimmfortsetzung ist erzwungen?](#kapitel-6-4)
  - [6.5 Notationszeit, Haltebögen und Handzuordnung](#kapitel-6-5)
  - [6.6 Kandidatenauswahl und Pareto-Front](#kapitel-6-6)
  - [6.7 Wiederholung bei anderer Tonhöhe und anderem Tempo](#kapitel-6-7)
  - [6.8 Quadratische Verteilungskosten](#kapitel-6-8)
  - [6.9 Tonartprofil und Schreibweise](#kapitel-6-9)
    - [6.9.1 Gebundene Schreibung der Durterz](#kapitel-6-9-1)
    - [6.9.2 Diatonische Schreibung aus der Vorzeichnung](#kapitel-6-9-2)
    - [6.9.3 Chromatische Schreibung im Quintenvergleich](#kapitel-6-9-3)
  - [6.10 Separater Schlüsselplan und gemeinsamer Registerkurs sind verschiedene Zielfunktionen](#kapitel-6-10)
  - [6.11 Graphzeugen der Spielformel](#kapitel-6-11)
  - [6.12 Audio: Pulsanalyse und Goertzel-Rekurrenz](#kapitel-6-12)
  - [6.13 System- und Seitenumbruch](#kapitel-6-13)
  - [6.14 Passagenkosten und Phrasenvergleich](#kapitel-6-14)
  - [6.15 Metrum und Seitensatz in den Notenbeispielen](#kapitel-6-15)
  - [6.16 Projektion und Integrität](#kapitel-6-16)
  - [6.17 Phrasierungsbögen und Konturabstände](#kapitel-6-17)
  - [6.18 Halsanschluss und Abstände](#kapitel-6-18)
  - [6.19 Dauer, Halsgruppe, Linie, Rolle und Spur](#kapitel-6-19)
  - [6.20 Erhalt sichtbarer Pausen einer gebundenen Nebenlinie](#kapitel-6-20)
  - [6.21 Pausenlage auf der eigenen Notenzeile](#kapitel-6-21)
  - [6.22 Waagerechte Abstände](#kapitel-6-22)
  - [6.23 Gleichzeitige Akkorde nebeneinander](#kapitel-6-23)
  - [6.24 Halslänge und Balkenachse](#kapitel-6-24)
  - [6.25 Sichere Hüllen für gezeichnete Kurven](#kapitel-6-25)
  - [6.26 Vom Rechenwert zur PDF-Datei](#kapitel-6-26)
- [7 Quellzeit, Pausen und Balken](#kapitel-7)
- [8 Stimmfortsetzungen prüfen](#kapitel-8)
- [9 Korpusprüfung und Grenzen](#kapitel-9)
  - [9.1 Vergleich der eigenen Etüden](#kapitel-9-1)
  - [9.2 Aussagekraft der Druckprüfung](#kapitel-9-2)
- [10 Nächste mathematische Vorhaben](#kapitel-10)
  - [10.1 Notendauern freier Einspielungen](#kapitel-10-1)
  - [10.2 Stimme und Hand über eine Passage](#kapitel-10-2)
  - [10.3 Lesbare Seitenfüllung](#kapitel-10-3)
  - [10.4 Vollständiger Registerplan](#kapitel-10-4)
  - [10.5 Pausenhöhe und Seitenlage](#kapitel-10-5)
  - [10.6 Chromatische Töne aus ihrer Auflösung](#kapitel-10-6)
  - [10.7 Figuren über beide Notenzeilen](#kapitel-10-7)
- [11 Herkunft und Eigenanteil](#kapitel-11)
- [12 Quellen](#kapitel-12)
  - [12.1 Mathematische und algorithmische Grundlagen](#kapitel-12-1)
  - [12.2 Programmnachweise und Integrität](#kapitel-12-2)
  - [12.3 Umbruch, Audiomodell und Spielbarkeitskontext](#kapitel-12-3)
  - [12.4 Forschung zu Musiktranskription und Notensatz](#kapitel-12-4)
  - [12.5 Arbeiten aus der OpenAI-Mathematiksammlung](#kapitel-12-5)
  - [12.6 Datensatz und Projektnachweise](#kapitel-12-6)
  - [12.7 Stimmenordnung, Abstände und Druckgeometrie](#kapitel-12-7)

</details>

[Notendauern](#kapitel-3) · [Verfahren](#kapitel-4) · [Formeln](#kapitel-6) ·
[Eigener Notensatz](#kapitel-6-22) ·
[Korpusprüfung](#kapitel-9) · [Notenbeispiele und Druckvorlagen](examples/README.md#aktuelle-referenzen) ·
[Nächste Vorhaben](#kapitel-10) · [Chromatische Schreibungen](#kapitel-6-9-3)

<a name="kapitel-1"></a>
<a name="wie-die-aussagen-zu-lesen-sind"></a>

## 1 Wie die Aussagen zu lesen sind

Hochgestellte Ziffern führen von einer Aussage zu ihrer Fundstelle in [Kapitel 12](#kapitel-12). Dort führt der Pfeil mit der Kapitelnummer zur selben Textstelle zurück. Quellcode und Prüfberichte sind zusätzlich direkt bei den Projektbefunden verlinkt.

| Einordnung | Bedeutung |
|---|---|
| Bekanntes Verfahren | Zum Beispiel Intervallgraphen, dynamische Programmierung, Goertzel-Rekurrenz oder lexikografische Ordnung. |
| Projekteigene Modellierung | Unsere Ereignisdefinitionen, Zulässigkeitsbedingungen, Kosten und Prioritäten. Ihre Allgemeingültigkeit folgt nicht aus der Bekanntheit des Verfahrens. |
| Projekteigene Zusammenstellung | Ein Projektbegriff verbindet mehrere Bedingungen. Daraus folgt keine wissenschaftliche Neuheitsbehauptung. |

| Rolle | Was daraus folgt |
|---|---|
| Entscheidet | Ein bestehender fachlicher Owner kann das Ergebnis unter seinen weiteren Bedingungen für eine Auswahl oder Materialisierung verwenden. Nicht jede Auswertung wird übernommen. |
| Misst / prüft | Liefert Beobachtungen, Gegenbeispiele oder eine Prüfung; erhält dadurch keine musikalische Schreibbefugnis. |
| Technische Erhaltung | Verändert Aufwand oder Aufbewahrung unter einem Äquivalenznachweis, ohne eine neue musikalische Präferenz einzuführen. |
| Geplante Regel | Beschreibt die vorgesehene Gesamtregel. Die jeweiligen Belege weisen aus, welche Teile umgesetzt oder geprüft sind. |

`UNKNOWN`, eine unvollständige Suche und eine bewiesene Unzulässigkeit sind unterschiedliche Ergebnisse. Fehlende Information wird weder zu Nullkosten noch zu einer Erlaubnis. „Optimal“ bedeutet höchstens optimal im ausdrücklich gebundenen Modell und Suchraum.

<a name="kapitel-2"></a>
<a name="die-drei-projektbegriffe"></a>

## 2 Projektbegriffe

<a name="kapitel-2-1"></a>
<a name="schlopfformel-herkunft-zuständigkeit-und-übergangsnachweis"></a>
<a name="schlopfformel-für-belegte-übergänge"></a>

### 2.1 SchlopfFormel für belegte Übergänge

Unter diesem Namen fasst diese Seite die Bedingungen für einen erlaubten, belegten Übergang zusammen. Es gibt im Code keine einzelne kanonische Gesamtfunktion namens SchlopfFormel.

Ein ausführbarer Teilkern ist die Entscheidung über die Einstufung **eines** Änderungsbelegs:

```math
A(e)=[p(e)=1]\land[m(e)+d(e)+i(e)=0].
```

$p$ zählt die erlaubende Einstufung `Permit` des einen Änderungsbelegs. Sie verlangt einen Beleg im Geltungsbereich der Prüfung, eine nachgewiesene Invariante und die nachgewiesene Einhaltung der festgelegten Änderungshülle. $m,d,i$ zählen fehlende, doppelte und ungültige Belege. Die Zähler drücken Prüfergebnisse aus. [`adoption_decision` und Containment-Prüfung](../src/ssc_evidence_proof.rs#L1530-L1661)

Der Gesamtbeleg verlangt außerdem die zuständige Authority, die Herkunft des Belegs, den gebundenen Vor- und Nachzustand, die jeweils erforderlichen Erhaltungsbedingungen und den Schutz gegen unzulässige Wiederverwendung. Die ausführbaren Verträge bestimmen die konkreten Prüfungen und ihre Zuständigkeit. Master und Render besitzen getrennte Herkunftsketten. Vor- und Nachbedingungen haben eine formale Tradition bei Floyd und Hoare.<a name="beleg-2-1-bedingungen"></a><sup><a href="#quelle-hoare">[16]</a></sup> Für die getrennte Prüfung eines mitgelieferten Belegs bietet Neculas *Proof-Carrying Code* einen Vergleich.<a name="beleg-2-1-pruefung"></a><sup><a href="#quelle-necula">[17]</a></sup>

Die SchlopfFormel fasst den Zulässigkeitsnachweis zusammen. SSC erfasst die Notwendigkeit eines Eingriffs als Messgröße. Die fachliche Begründung für die Auswahl liefert die SchlopfKopfFormel. [Kapitel 2.1a](#kapitel-2-1a)

**Grenze:** Eine zulässige Transformation ist damit nicht automatisch musikalisch gut. Ein Fingerprint ersetzt keine Ereignisidentität und kein musikalisches Qualitätsurteil.

<a name="kapitel-2-1a"></a>

### 2.1a SchlopfKopfFormel für allgemeine Notationsentscheidungen

Die SchlopfKopfFormel beschreibt die geplante Auswahlregel für Änderungen im Notenbild. Eine Regel $r$ legt ihren musikalisch relevanten Kontext $\pi_r(s)$ vorab fest. Finden sich dieselben Merkmale und Beziehungen in einer anderen Situation wieder, überträgt sich die Entscheidung über ihre Entsprechung $\psi$.

```math
D_r(s)=d_r\bigl(\pi_r(s)\bigr),\qquad D_r(t)=\psi_*\bigl(D_r(s)\bigr).
```

Bei der Halsregel muss ein Vorschlag mindestens einen belegten Zielverstoß beseitigen und für jeden betroffenen harten Befund die Nichtverschlechterung belegen. Änderungen mit möglicher Wechselwirkung werden gemeinsam geprüft. Bei Gleichstand, unvergleichbaren Vorschlägen oder einem fehlenden Nachweis gilt die Ausgangsfassung.

```math
\mathrm{Freigabe}_r(x_0,x)
=\mathrm{Wahl}_r(x_0,x)\land\mathrm{Beleg}(x_0,x)\land\mathrm{Render}(x_0,x).
```

Für die Übernahme braucht die tatsächlich ausgegebene Fassung $x$ eine begründete Wahl, einen gebundenen Übergangsbeleg und die Prüfung des Druckbilds. Bei der Halsregel gehören dazu der Anschluss am Notenkopf, die Abstände zu benachbarten Zeichen und die Prüfung der tatsächlich gedruckten Fassung. [Geometrie der Halsgruppe](#kapitel-6-18) · [Herleitung und Entscheidungsregeln](MATHEMATIK-TECHNIK.md#herleitung-der-schlopfkopfformel)

<a name="abstandserhalt"></a>
<a name="vollstaendigkeit-paarermittlung"></a>

Die Herleitung zeigt, wie die Prüfung [Abstände erhält](MATHEMATIK-TECHNIK.md#abstandserhalt) und [alle relevanten Zeichenpaare erfasst](MATHEMATIK-TECHNIK.md#vollstaendigkeit-paarermittlung).

<a name="kapitel-2-2"></a>
<a name="schlöpfchen-formel-die-angestrebte-seitenfüllung"></a>
<a name="schlöpfchen-formel-für-die-seitenfüllung"></a>

### 2.2 Schlöpfchen-Formel für die Seitenfüllung

Unter den zulässigen Seitenplänen entscheidet zuerst die Seitenzahl, danach die Dehnung, zuletzt die Ausgewogenheit.

```math
x^\star\in\underset{x\in\mathcal F}{\mathrm{argmin}_{\mathrm{lex}}}
 \bigl(N_{\mathrm{Seiten}}(x),D(x),U(x)\bigr).
```

$\mathcal F$ enthält nur Pläne, die alle geforderten Abstände einhalten. Lesbarkeit ist damit Voraussetzung und wird nicht gegen Papier aufgerechnet. $D$ misst, wie stark Systeme gedehnt oder gestaucht werden, $U$ die Unausgewogenheit der Seitenfüllung. Knuth und Plass bewerten Umbruchpläne für ganze Textabsätze. Renz untersucht im Notensatz, wie die Wahl der Systemumbrüche zugleich die Seitenfüllung beeinflusst.<a name="beleg-2-2-umbruch"></a><sup><a href="#quelle-knuth">[23]</a> <a href="#quelle-renz">[25]</a></sup>

**Stand der Umsetzung.** Der eigene Notensatz berechnet die ersten beiden Stufen exakt über alle zulässigen System- und Seitenumbrüche seines Modells. [Rechenweg und Kosten](#kapitel-6-13) Die dritte Stufe $U$ ist ein Entwurf. [Offene Frage zur Seitenfüllung](#kapitel-10-3)

[Fehlerklasse zur unnötig beibehaltenen Seite](selector_derivation_contract_redundant_page_retention.md) · [Seiten- und Systemplan im veröffentlichten Quellstand](../src/pipeline_shards/horizontal_layout_global_page_system.rs) · [Schuberts Seite in der Galerie](MATHEMATIK-VOLLKORPUS.md#notenbeispiele)

<a name="kapitel-2-3"></a>
<a name="symbolische-spielformel-anforderungen-und-fähigkeiten"></a>
<a name="symbolische-spielformel-für-hand-und-finger"></a>

### 2.3 Symbolische Spielformel für Hand und Finger

```math
\exists a:\ S(a)\land K(a)\land U(a)\land W(a).
```

$a$ belegt physische Verpflichtungen mit Hand-/Finger-Plätzen. $S$ steht für Strukturbedingungen, $K$ für statische Konfigurationen, $U$ für Übergänge und $W$ für Wiederanschläge gleicher Tasten. Anforderungen der Musik und Fähigkeiten eines Pianistenmodells bleiben getrennt. Wie Handspanne und Klaviaturgröße die Muskelaktivität beim Spielen beeinflussen, untersuchen die Forschungsgruppen um Ju-Yang Chi und Craig Turner.<a name="beleg-2-3-handspanne"></a><sup><a href="#quelle-chi">[34]</a> <a href="#quelle-turner">[33]</a></sup>

**Status:** Audit. Die Formel und ein struktureller Beleg können vollständig sein, während die Fähigkeiten eines konkreten Menschen weiterhin nicht modelliert sind. Ein `MODEL_RELATIVE_ONLY`-Urteil beweist weder ein bestimmtes Spieltempo noch menschliche Spielbarkeit. Eine fehlende Fähigkeitseinstufung rechtfertigt keine Notenlöschung.

Quelle: [pianistic_symbolic_capability_reachability.rs](../src/audit_only/pianistic_symbolic_capability_reachability.rs) und die dort konsumierten Fähigkeitsmodelle.

<a name="kapitel-3"></a>
<a name="vom-anschlag-zur-geschriebenen-dauer"></a>

## 3 Vom Anschlag zur geschriebenen Dauer

<a name="kapitel-3-1"></a>
<a name="das-zeitraster-einer-freien-einspielung"></a>

### 3.1 Das Zeitraster einer freien Einspielung

Wenn der direkte MIDI-Import kein geeignetes Raster liefert und keine explizite Notationszeitkarte vorliegt, sucht EtuSchlopf einen durch die MIDI-Einsätze, ihre Anschlüsse und Wiederholungen sowie den örtlichen Puls belegten Taktverlauf. Der freie Pfad berechnet daraus mit und ohne WAV dieselben Notationspositionen und Dauern. Bei zugeordneter WAV prüft EtuSchlopf die zeitliche Übereinstimmung und die akustische Evidenz für vollständig leise Anschlaggruppen. Mehrdeutige MIDI-Evidenz oder ein fehlgeschlagener Audioabgleich können die Übernahme verhindern. Bei erfolgreicher Ableitung bleiben die vollständig leisen Gruppen Wiedergabeereignisse. Fehlt die WAV, weist der Bericht sie als akustisch unbestätigt aus.

Im Notenplan entsprechen 96 Einheiten einer Viertelnote. Für wiederkehrende Passagen vergleicht das Programm die Mengen absoluter MIDI-Tonnummern mit Jaccards Koeffizienten. Die lokale Folgenausrichtung folgt dem Prinzip von Smith und Waterman.<a name="beleg-3-1-wiederholungen"></a><sup><a href="#quelle-jaccard">[2]</a> <a href="#quelle-smith">[3]</a></sup> [Automatische Zeitplanung](../src/free_performance_timing.rs) · [Einbindung in den Projektlauf](../src/pipeline_shards/pipeline_orchestrator_project_setup_stages.rs)

Für einen möglichen Puls glättet die Zeitplanung gemessene Einsatzabstände mit Gauß-Kernen. Die beiden Kurven über jeweils zwei und drei Intervalle entsprechen bei fester Bandbreite bis auf einen Faktor einer Kerndichteschätzung.<a name="beleg-3-1-pulssuche"></a><sup><a href="#quelle-parzen">[14]</a></sup> Bei der Auftaktwahl vergleicht das Programm geglättete Anteile von Basswechseln nach der Laplace-Regel.<a name="beleg-3-1-auftakt"></a><sup><a href="#quelle-laplace">[15]</a></sup>

Angenommen, zwei benachbarte MIDI-Anschlaggruppen setzen bei den Zeiten $t_a,t_b$ ein. Ihre bereits gewählten Positionen im Notenraster seien $q_a,q_b$. Lässt der Pianist eine Taste zum Zeitpunkt $r$ dazwischen los, ergibt die örtliche lineare Zeitabbildung

```math
q(r)=q_a+(q_b-q_a)\frac{r-t_a}{t_b-t_a},\qquad t_a\le r\le t_b.
```

Der Abstand zum Notenanfang liefert einen Hinweis auf die geschriebene Länge. Ein staccato gespieltes Viertel kann dieselbe Tastendauer haben wie ein gebundenes Achtel. Deshalb fließen auch die folgenden Einsätze und andere Töne desselben Akkords ein. Nach dem letzten Anschlag setzt das Modell das örtliche Tempo für die Auswertung der letzten Loslasszeiten fort. Auch die Transkriptionsarbeit *Rubato* unterscheidet die Zeit der Aufführung von der Position in der Partitur.<a name="beleg-3-1-auffuehrungszeit"></a><sup><a href="#quelle-rubato">[35]</a></sup> [Dauerherleitung](../src/free_performance_timing.rs)

#### Rastertreue der ursprünglichen MIDI-Grenzen

Der Audit-Befund Q1 prüft die ursprünglichen MIDI-Ticks der Einsätze und Loslassereignisse gegen die Teilungen des gebundenen Taktrasters. Sei $t$ der ursprüngliche Tick. $a$ und $p$ bezeichnen den Beginn des Taktartabschnitts und die Länge einer Zählzeit, jeweils in halben MIDI-Ticks. Der gekürzte Nenner der Position innerhalb der Zählzeit ist

```math
x=(2t-a)\bmod p,\qquad q=\frac{p}{\gcd(p,x)}.
```

Die Position passt exakt, wenn $q$ zu den für diese Taktart zugelassenen Teilungen gehört. Deckt das Raster in allen Abschnitten mit geprüften Ereignissen jede mögliche Tickposition ab, bleibt der Befund wegen der Auflösung offen. Der Bericht unterscheidet exakte Treffer von Abweichungen bis zu einem Tick und von teilweise passenden Spuren. Q1 beobachtet die Eingabe. Die Dauern bestimmt weiterhin der jeweilige Importpfad. [MIDI-Rastertreue im Programm](../src/audit_only/midi_tick_grid.rs)

<a name="kapitel-3-2"></a>
<a name="folgeeinsatz-oder-akkordende"></a>

### 3.2 Folgeeinsatz oder Akkordende

Im freien Ableitungspfad vergleicht das Modell für jeden regulären MIDI-Anschlag $i$ mögliche Folgeeinsätze $j$. Die Kosten $c_{ij}$ bewerten unter anderem das Verhältnis von beobachteter Dauer zum Abstand der Einsätze, den Tonhöhenabstand und die Notierbarkeit. Zusätzliche freie Spalten erlauben ein eigenes Ende. Jeder reale Folgeeinsatz steht höchstens einmal zur Verfügung. Für die gewählten Zuordnungen $x_{ij}$ gilt

```math
\min_x \sum_{i,j}c_{ij}x_{ij},\qquad
x_{ij}\in\{0,1\},\quad \sum_jx_{ij}=1,\quad \sum_ix_{ij}\le1.
```

Für diese Zuordnung verwendet EtuSchlopf die ungarische Methode mit zusätzlichen Spalten für ein eigenes Tonende. Kuhn und Munkres beschreiben die Verfahrensfamilie. Welche musikalischen Eigenschaften einen Anschluss günstig machen, legt EtuSchlopf in den Kosten fest.<a name="beleg-3-2-zuordnung"></a><sup><a href="#quelle-zuordnung">[4]</a></sup>

Ein Akkordton kann auch dann enden, wenn eine andere Stimme weiterläuft. Für einen Ton ohne eigenen Folgeeinsatz prüft EtuSchlopf die Loslasszeiten der Akkordpartner auf derselben Spur und demselben Kanal. Mit der Streuung $w$ der **Anschlagszeiten** und den **Loslasszeiten** $r_i,r_j$ gilt für einen möglichen Zeugen

```math
w=\max_k t_k-\min_k t_k,\qquad
r_i,r_j\gt\max_k t_k,\qquad |r_i-r_j|\le w.
```

Die passenden Partner mit eigenem Folgeeinsatz müssen sich über das geschriebene Ende einig sein. Ein erneuter Anschlag derselben Taste vor diesem Ende schließt die Übernahme aus. Ein weiterer Fall betrifft die Pause im gleichmäßigen Akkordpuls. Dort müssen an zwei vorherigen Pulsen alle Akkordtöne unabhängig dieselbe Unterteilung bestätigen, die nächste Attacke muss eine Lücke lassen und die gemessene Artikulation muss im zuvor beobachteten Bereich liegen. Offen gebliebene Dauern werden nach der Zuordnung zum Notensystem im Kontext der benachbarten Einsätze entschieden. Auch Nakamura, Yoshii und Dixon werten den mehrstimmigen Kontext für die Wahl des Notenwerts aus. Ihre Arbeit verwendet dafür ein Markov-Zufallsfeld.<a name="beleg-3-2-notenwert"></a><sup><a href="#quelle-nakamura-yoshii-dixon">[36]</a></sup> [Akkordenden und Puls](../src/free_performance_timing.rs) · [Offene Dauern im Notensystem](../src/midi_seed.rs)

<a name="kapitel-3-2a"></a>

#### 3.2a Ende am Folgeeinsatz derselben Linie

Der direkte MIDI-Pfad leitet den Ausgangsnotenwert $d_0(i)$ aus der Tastendauer und dem örtlichen Puls ab. Die folgende Verkürzungsregel ist ein Modell mit synthetischen Proben. Darin liefert ein belegter Folgeeinsatz $j$ derselben Linie einen früheren Endpunkt im Notenraster. Die musikalische Bindung stützt sich auf Quellanschläge, Tonhöhen und Tastenloslasszeiten. Halsgruppen, Darstellungsrollen und MusicXML-Stimmnummern liegen außerhalb dieser Entscheidung. [Direkte MIDI-Dauerableitung](../src/inferred_performance_timing.rs) · [Pfadwahl](../src/pipeline_shards/pipeline_orchestrator_project_setup_stages.rs#L324-L354)

**A1 · Bindung des Folgeeinsatzes.** $F_+(w)$ und $F_-(w)$ sind die besten Kosten vollständiger zulässiger Pläne mit beziehungsweise ohne die Kante $i\to j$ beim Kostenprofil $w$. $W$ enthält die vorab festgelegten Variationen der Kostengewichte, einschließlich der Kosten für ein eigenes Tonende. Die Kante ist unabhängig zu binden und muss in jedem Profil den strikten Abstand einhalten.

```math
\inf_{w\in W}\bigl(F_-(w)-F_+(w)\bigr) > \delta .
```

Bei Gleichheit bleibt der Gegenplan im Toleranzbereich. Die Prüfung verlangt mindestens einen vollständigen Plan mit der Kante. Eine leere Gegenklasse zählt als unzulässig, sobald ihr Ausschluss vollständig belegt ist. Bei einer abgebrochenen Prüfung bleibt der Befund offen. Als Prüfparameter stehen eine Variation der Gewichte um jeweils $\pm25$ % und ein vorab festzulegender Abstand $\delta\ge0$ zur Diskussion. Ein Profil mit zu kleinem Abstand widerlegt die Bedingung bereits. Ein positiver Befund braucht eine Schranke über den ganzen Profilbereich. [Vollständige Gegenpläne und Bindungszeugen](#kapitel-6-4)

<a name="eckenzertifikat-a1"></a>

**Eckenzertifikat für A1.** Bilden $k$ unabhängig variierte Gewichte einen Quader $W$, bleiben die zulässigen Planmengen über $W$ fest und sind die Kosten jedes Plans affin in den Gewichten, genügt folgender Nachweis. Wähle einen festen zulässigen Plan $p^\ast$ mit der Kante $i\to j$ und berechne an jeder der $2^k$ Ecken $v$ die minimalen Gegenplankosten $F_-(v)$. Mit den Kosten $C(p^\ast,w)$ des festen Plans gilt

```math
F_-(w)-F_+(w)\ge F_-(w)-C(p^\ast,w)\ge
\min_{v\in\mathrm{Ecken}(W)}\bigl(F_-(v)-C(p^\ast,v)\bigr).
```

Die erste Schranke folgt aus $F_+(w)\le C(p^\ast,w)$. Die zweite folgt aus der Konkavität von $F_--C(p^\ast,\cdot)$ als Minimum affiner Funktionen. Liegt die untere Schranke strikt über $\delta$, ist A1 für ganz $W$ belegt. Andernfalls bleibt der Befund mit diesem Zertifikat offen. Ein Profil mit nachgewiesenem Abstand $F_-(w)-F_+(w)\le\delta$ entscheidet ihn negativ. Die Differenz der beiden profilabhängigen Optima ist im Allgemeinen weder konkav noch konvex. Ihre Eckwerte allein tragen deshalb keinen Beleg für den ganzen Quader.

**Gegenprobe.** Auf $[15,25]^2$ gelten $F_+(w)=\min(20w_1,22w_2)$ und $F_-(w)=10w_1+11w_2$. Die Differenz $F_--F_+$ beträgt an den Ecken $(15,15)$, $(15,25)$, $(25,15)$ und $(25,25)$ jeweils $15$, $125$, $85$ und $25$. Im Inneren bei $(22,20)$ kosten beide Optima $440$. Damit scheitert A1 bereits für $\delta=0$. [Synthetische Modellprobe](../tests/rollenplan_mathe.rs)

**Positiver Nachweis.** Auf $[3,5]^5$ betragen die beiden Gegenplankosten abzüglich der Kosten des festen Plans $p^\ast$ jeweils $w_1+w_5$ und $2w_2+w_3+w_5$. Das Minimum über alle Ecken beträgt $6$. Für $\delta=5$ besteht das Zertifikat. Bei $\delta=6$ erreicht es nur Gleichheit. [Synthetische Modellprobe](../tests/rollenplan_mathe.rs)

**A2 · Überhang.** Für Einsatzzeiten $t_i,t_j$ und Tastenloslasszeit $r_i$ in der Aufführungszeit verlangt das Modell

```math
0\lt\frac{r_i-t_j}{t_j-t_i}\le\kappa,\qquad r_i\lt t_{j^+} .
```

$j^+$ ist der unabhängig gebundene übernächste Einsatz derselben Linie. $\kappa=\tfrac12$ ist ein vorläufiger Prüfparameter. **A3 · Vorlauf.** Für drei vorangehende, unabhängig gebundene Übergänge bleibt der jeweilige Überhanganteil höchstens $\kappa$. **A4 · Wiederanschlag.** Zwischen $t_i$ und $t_j$ erfolgt kein neuer Anschlag derselben Taste.

Der neue Notenwert ist der Rasterabstand $q_j-q_i$. Er muss exakt darstellbar, positiv und kleiner als $d_0(i)$ sein. Sind A1 bis A4 und diese Bedingungen an den Notenwert belegt, liefert 3.2a die verkürzte Dauer für die nachfolgende Halsgruppenprüfung. Bei offenem oder negativem Befund gilt der Ausgangswert. Die gemessene Tastenloslasszeit bleibt als Quellbeobachtung erhalten. [Halsgruppenprüfung](#kapitel-6-19)

**Synthetische Gegenprobe.** Zwei Fassungen haben denselben Einsatzabstand, Tastenüberhang und drei belegte vorangehende Übergänge. In einer Fassung setzt der neue Anschlag dieselbe Linie fort. In der anderen gehört er nachweislich zu einer zweiten Linie über dem gehaltenen Ton. Die Verkürzung braucht die belegte Fortsetzung der ersten Fassung.

<a name="kapitel-3-3"></a>
<a name="ein-quellton-über-mehrere-geschriebene-fragmente"></a>

### 3.3 Ein Quellton über mehrere geschriebene Fragmente

Ein regulärer Ton soll das halboffene Intervall von $a$ bis $b$ belegen. Die aus demselben Anschlag erzeugten Fragmente müssen eine lückenlose Partition bilden. Für ihre Anfänge $s_k$ und Enden $e_k$ gilt

```math
s_1=a,\qquad e_m=b,\qquad s_k\lt e_k,\qquad e_k=s_{k+1}\quad(1\le k\lt m).
```

Dadurch hat ein bei 72 beginnender Ton mit Dauer 96 auch dann sein Ende bei 168, wenn auf demselben System bei 120 eine andere Note beginnt. EtuSchlopf kann dafür einen weiteren MusicXML-Stimmkanal verwenden. Bei einer Teilung behält jedes Fragment die Quellidentität und Tonhöhe.<a name="beleg-3-3-fragment"></a><sup><a href="#quelle-zeit">[44]</a></sup> Nur das erste trägt den Anschlag, die folgenden schließen mit Haltebögen an. Ein Vorschlag hat eigene Regeln für Nullzeit und Hauptnote. Der Schreibpfad prüft die Zeiten gegen die tatsächlich ausgegebenen Noten und Cursorbewegungen. [Fragmentplanung und Ausgabekontrolle](../src/midi_seed/bound_duration.rs)

Die annotierte Zuordnung aus dem Vienna-4×22-Korpus dient beim Vergleich zur Prüfung der Ausgabe.<a name="beleg-3-3-korpus"></a><sup><a href="#quelle-goebl">[43]</a></sup> Der Erhalt der gewählten Intervalle und die Übereinstimmung dieser Wahl mit der musikalischen Referenz sind getrennt messbar.

<a name="kapitel-3-4"></a>

### 3.4 Eröffnungstempo aus der MIDI-Spielzeit

Eine gültige Partitur-Tempovorgabe hat Vorrang. Für eine berechnete Marke bindet
EtuSchlopf den ersten und letzten regulären Anschlag jeweils an MIDI-Tick und
notierte Position. Sei $Q$ der Abstand der notierten Positionen in Vierteln
und $P$ die MIDI-Auflösung in Ticks pro Viertel. Im halboffenen Intervall
zwischen den Anschlägen hat jeder Tempoabschnitt $i$ eine Länge $\Delta t_i$
in Ticks und einen Tempowert $\mu_i$ in Mikrosekunden pro Viertel. Daraus folgen
die Spielzeit $S$ in Sekunden und die Viertelrate $B$ pro Minute.

```math
S=\frac{\sum_i\Delta t_i\mu_i}{10^6P},\qquad B=\frac{60Q}{S}.
```

Tickgebundene Notationszeit braucht am ersten Anschlag ein bereits wirksames
MIDI-Tempo. Eine darüber konstant belegte Rate ergibt eine exakte Marke.
Wechselnde Tempoabschnitte oder erschlossene Notationszeit ergeben einen
Durchschnitt mit „ca.“. Die Berechnung braucht zwei eindeutig gebundene
Anschläge mit positivem Abstand in beiden Zeitmaßen.

Ist $u$ der notierte Zählwert in Vierteln, rundet EtuSchlopf $B/u$ einmal für
die Anzeige. Im 6/8-Takt gilt beispielsweise $u=3/2$ für die punktierte Viertel.
MusicXML verwendet die berechnete Viertelrate $B$ als Dezimalwert für die
Wiedergabe. Für seine eigene Zeitrechnung rundet der Ausführungsaudit diesen
Wert auf das nächste Tausendstel BPM. Bei exakt einem halben Tausendstel rundet
er auf. Der Audit liest die ausgegebene Partitur.
[Berechnung im Quellcode](../src/reference.rs) · [Kausalvertrag](selector_derivation_contract_bound_opening_tempo_midi_clock.md) · [Ausführungsaudit](../src/audit_only/pianistic_execution_score.rs)

<a name="kapitel-3-5"></a>

### 3.5 Einzelnote oder Haltebogen

**Warum druckt EtuSchlopf Haltebögen, aber keine Phrasierungsbögen?** Ein Haltebogen kann zwei geschriebene Teile eines einzigen Tons verbinden. Die gemeinsame Dauer lässt sich nachrechnen. Bei einer Phrase fehlt diese eindeutige Zuordnung.

Man spiele acht aufeinanderfolgende Töne gleichmäßig legato. Zu denselben acht Einsatz- und Loslasszeiten passen ein langer Phrasierungsbogen und zwei Bögen über jeweils vier Töne. Jede Funktion, die nur diese Zeiten erhält, bekommt in beiden Fällen dieselbe Eingabe. Sie liefert also dieselbe Antwort und liegt bei mindestens einer der beiden Vorlagen falsch. Eine musikalische Vermutung bleibt möglich. Die ursprüngliche Schreibweise ist aus den Tastenzeiten allein nicht eindeutig bestimmbar.

**Wo teilt das Programm einen gehaltenen Ton?**

Eine Dauer lässt sich oft mit einer einzigen Note oder mit zwei gebundenen Noten schreiben. EtuSchlopf entscheidet das aus dem Takt. Jede Position $x$ im Takt erhält eine Stufe $\ell(x)$.

| Stufe | Position |
| --- | --- |
| 0 | Taktanfang |
| 1 | Mitte des 4/4-Takts |
| 2 | Zählzeit |
| 3 und mehr | Unterteilungen der Zählzeit, je Halbierung eine Stufe mehr. Im Achteltakt mit punktierter Zählzeit steht die Drittelung am Anfang. |

Das Intervall $[a,b)$ steht als eine Note, wenn seine Länge ein schreibbarer Notenwert ist und für jede Zählzeit $x$ mit $a\lt x\lt b$ gilt

```math
\ell(x)>\ell(a)\quad\text{oder}\quad \ell(x)=\ell(a)=2.
```

Andernfalls teilt das Programm an der wichtigsten inneren Position und prüft beide Teile erneut.

```math
x^\star=\underset{a\lt x\lt b}{\mathrm{argmin}_{\mathrm{lex}}}\bigl(\ell(x),x\bigr).
```

Eine Dauer von zwei Vierteln ab der zweiten Zählzeit wird im 4/4-Takt zu zwei gebundenen Vierteln, weil sie die Taktmitte überdeckt. Im 3/4-Takt steht dafür eine Halbe. Die punktierte Viertel auf der Eins bleibt ein Zeichen. Beginnt dieselbe Dauer auf der folgenden Achtel, wird die nächste Zählzeit durch Achtel und gebundene Viertel sichtbar. Die übliche Synkope Achtel–Viertel–Achtel darf eine Zählzeit überdecken, aber nicht die Taktmitte des 4/4-Takts.

Tonhöhe und Nachbarstimme gehen in diese Entscheidung nicht ein. Gleiche Lage und Dauer im gleichen Takt ergeben damit immer dieselbe Schreibweise. Ein verkürzter Auftakt zählt vom ersten vollen Taktstrich rückwärts.

<a name="kapitel-4"></a>
<a name="verfahrensfamilien-der-bestandsaufnahme"></a>
<a name="verfahrensfamilien-im-aktuellen-quellstand"></a>

## 4 Vom Quellereignis zum Notenbild

| Aufgabe | Was EtuSchlopf berechnet | Details |
| --- | --- | --- |
| Einspielung prüfen | MIDI liefert die Tonereignisse. Getrennte WAV-Prüfungen messen Puls<a name="beleg-4-verfahren-22"></a><sup><a href="#quelle-dixon">[28]</a></sup> und Frequenzenergie<a name="beleg-4-verfahren-24"></a><sup><a href="#quelle-goertzel">[30]</a></sup>. Basic Pitch dient als Vergleichssensor.<a name="beleg-4-verfahren-25"></a><sup><a href="#quelle-basic">[32]</a></sup> | [Audioanalyse](#kapitel-6-12) |
| Notenwerte schreiben | Rationale Zeitwerte bilden ein gemeinsames Raster.<a name="beleg-4-verfahren-1"></a><sup><a href="#quelle-euklid">[1]</a></sup> Quellereignisse und Metrik begründen die geschriebenen Dauern und Haltefortsetzungen.<a name="beleg-4-verfahren-35"></a><sup><a href="#quelle-zeit">[44]</a></sup> Taktstufen entscheiden zwischen Einzelnote und Haltebogen. | [Notendauern](#kapitel-3) · [Schreibweise](#kapitel-3-5) · [Haltebögen](#kapitel-6-5) |
| Eröffnungstempo setzen | Die MIDI-Tempokarte liefert die Spielzeit zwischen zwei gebundenen Anschlägen. Notierte Viertel und Eröffnungstaktart bestimmen die sichtbare Tempomarke. | [Eröffnungstempo](#kapitel-3-4) |
| Hände zuordnen | Dynamische Programmierung vergleicht für jeden Einsatz alle Aufteilungen der klingenden Tasten auf zwei Hände. | [Handzuordnung](#kapitel-6-5) |
| Stimmen zuordnen und prüfen | Ein Intervallgraph bestimmt die Mindestzahl der Stimmen im gewählten Modell. Die Höhenlage ordnet sie.<a name="beleg-4-verfahren-6"></a><sup><a href="#quelle-golumbic">[7]</a></sup> Eine lokale Suche prüft, welche Fortsetzungen in allen zulässigen Belegungen vorkommen.<a name="beleg-4-verfahren-39"></a><sup><a href="#quelle-backtrack">[8]</a></sup> | [Stimmenbedarf](#kapitel-6-2) · [Stimmfortsetzung](#kapitel-6-4) |
| Pausen und Notenhälse setzen | Belegte Zeitintervalle und metrische Gruppen bestimmen die Pausenzerlegung. Für Notenhälse und Balken zählen die sichtbaren Stimmen am Einsatz und bereits belegte Gruppen. | [Lokale Regeln](#kapitel-5) · [Balken](#kapitel-6-3) |
| Tonart, Schreibweise und Harmonik bewerten | Gewichtete Tonklassen und Vorzeichenkosten bewerten Tonart und Schreibweisen. Bei Harmonik-Kandidaten berücksichtigt der Pareto-Vergleich mehrere Kriterien zugleich.<a name="beleg-4-verfahren-16"></a><sup><a href="#quelle-pareto">[10]</a></sup> | [Tonart und Schreibweise](#kapitel-6-9) · [Kandidatenwahl](#kapitel-6-6) |
| Schlüssel und Oktavlagen wählen | Dynamische Programmierung bewertet die Lesbarkeit eines Schlüsselverlaufs.<a name="beleg-4-verfahren-12"></a><sup><a href="#quelle-bellman">[12]</a></sup> Der gemeinsame Registerplan berücksichtigt zusätzlich die zulässigen Oktavierungen. | [Registerplan](#kapitel-6-10) |
| Spielanforderungen prüfen | Ein Graph modelliert, welche Fingerplätze gleichzeitig verschieden sein müssen.<a name="beleg-4-verfahren-20"></a><sup><a href="#quelle-matula">[9]</a></sup> Der Färbungszeuge gilt für die modellierte Belegung. | [Spielformel](#kapitel-6-11) |
| Zeichen auf der Zeile verteilen | Abstandsbedingungen zwischen Zeitspalten liefern die kleinste zulässige und die gewünschte Breite. Gleichzeitige Akkorde weichen einander auf kürzestem Weg aus. | [Abstände](#kapitel-6-22) · [Gleichzeitige Akkorde](#kapitel-6-23) |
| Hälse, Balken, Bögen und Pausen setzen | Hüllen um die gezeichneten Konturen belegen freie Lagen. Gewählt wird die erste freie Lage in fester Reihenfolge. | [Balkenachse](#kapitel-6-24) · [Bögen](#kapitel-6-17) · [Pausenlage](#kapitel-6-21) |
| Systeme und Seiten umbrechen | Dynamische Programmierung vergleicht alle zulässigen Umbrüche nach Seitenzahl und Dehnung.<a name="beleg-4-verfahren-26"></a><sup><a href="#quelle-hegazy">[24]</a></sup> Systeme und Seiten werden gemeinsam geplant.<a name="beleg-4-verfahren-37"></a><sup><a href="#quelle-renz">[25]</a></sup> | [Umbruch](#kapitel-6-13) |
| PDF schreiben | Alle Koordinaten stehen auf einem festen Dezimalraster. Eine getrennte Prüfung liest die Zeichenbefehle der fertigen Datei zurück. | [Ausgabe](#kapitel-6-26) |

Die Materialbilanz zählt Quellanschläge, geschriebene Ereignisse und sichtbare Notenköpfe jeweils für sich.<a name="beleg-4-verfahren-3"></a><sup><a href="#quelle-bilanzen">[46]</a></sup> [Bilanz und Identität](#kapitel-6-1)

Die Vertiefung erklärt die [Kosten einer Schlüsselpassage](MATHEMATIK-TECHNIK.md#kapitel-6-14) und die [Prüfsummen der Druckquellen](MATHEMATIK-TECHNIK.md#kapitel-6-16).<a name="beleg-4-verfahren-33"></a><sup><a href="#quelle-fnv">[21]</a> <a href="#quelle-nist">[22]</a></sup>

<a name="beleg-4-verfahren-38"></a>Die [Partituren der Galerie](examples/README.md#notenbilder) zeigen die Ergebnisse des Notensatzes.<sup><a href="#quelle-notenbeispiele">[48]</a></sup>

<a name="kapitel-5"></a>
<a name="lokale-entscheidungen-zu-pausen-und-stimmen"></a>

## 5 Lokale Entscheidungen zu Pausen und Stimmen

Bei einer gebundenen Innenpause helfen die notierten Klangintervalle, die Tonhöhen und die flankierenden Noten, die Stimmrolle zu prüfen.<a name="beleg-5-notation"></a><sup><a href="#quelle-lokal">[45]</a></sup> Für die Drucklage gelten dann zusätzlich die Abstände der gezeichneten Zeichen. [Metrische Pausen](../src/model/metric_rest_notation.rs) · [Stimmrolle](#kapitel-6-19) · [Drucklage](#kapitel-6-21)

<a name="kapitel-6"></a>
<a name="zentrale-formeln-und-ihre-beweisgrenzen"></a>

## 6 Zentrale Formeln und ihre Beweisgrenzen

<a name="kapitel-6-1"></a>
<a name="bilanz-identität-und-sichtbarkeit"></a>

### 6.1 Bilanz, Identität und Sichtbarkeit

```math
N_{\mathrm{Quelle}}=N_{\mathrm{aktiv}}+N_{\mathrm{inaktiv}},\qquad
N_{\mathrm{aktiv}}=N_{\mathrm{sichtbar}}+N_{\mathrm{verborgen}}.
```

Die Bilanz gilt für die jeweils gezählte Menge. Quellanschläge, geschriebene Fragmente und sichtbare Notenköpfe haben eigene Nenner.<a name="beleg-6-1-bilanz"></a><sup><a href="#quelle-bilanzen">[46]</a></sup> Eine gelöschte und eine neu eingefügte Note können sich in der Anzahl ausgleichen. Den individuellen Erhalt prüft EtuSchlopf über die [Quellbindung](#kapitel-3-3). Verborgene Noten können im Arrangement erhalten bleiben. Die Spielbarkeit erfordert die [eigene Prüfung](#kapitel-6-11).

<a name="kapitel-6-2"></a>
<a name="intervalle-und-stimmenbedarf"></a>

### 6.2 Intervalle, Stimmenbedarf und Stimmenordnung

Für die Berechnung des Stimmenbedarfs bündelt EtuSchlopf Ereignisse mit gleichem Einsatz und gleicher Dauer je Part, Notenzeile und Takt. Es modelliert sie als halboffene Intervalle $[t,t+d)$ und verbindet überlappende Intervalle zu einem Graphen $G$. Die minimale Farbzahl $\chi(G)$ entspricht der größten Zahl gleichzeitig belegter Intervalle $\omega(G)$.

```math
\chi(G)=\omega(G).
```

Drei gleichzeitig belegte Intervalle brauchen im Graphen drei Farben. Nach Dilworth entsprechen überlappungsfreie Kanäle den Ketten und gleichzeitig belegte Intervalle einer Antikette.<a name="beleg-6-2-faerbung"></a><sup><a href="#quelle-dilworth">[6]</a> <a href="#quelle-golumbic">[7]</a></sup> Die musikalische Stimmenzuordnung muss zusätzlich Linien, Akkorde, Balken und Pausenpflichten wahren.

**Welche Stimme liegt oben?** Bei exakt getakteter MIDI legt EtuSchlopf die Stimmen vor der ersten MusicXML-Ausgabe fest. Töne mit gleichem Einsatz und gleichem Ende bilden einen Akkord. Überlappen sich zwei Akkorde $u,v$ einer Notenzeile zeitlich und liegt der tiefste Ton von $u$ über dem höchsten von $v$, schreibt man $u\succ v$. Die Nummer eines Akkords zählt die längste Folge über ihm.

```math
r(v)=\begin{cases}0,&\text{wenn nichts über } v \text{ liegt},\\ 1+\max\{r(u)\mid u\succ v\},&\text{sonst.}\end{cases}
```

Sind in einem zusammenhängenden Abschnitt alle gleichzeitig klingenden Akkorde so geordnet und gilt $1+\max_v r(v)=\omega(G)$, erfüllt diese Nummerierung zwei Forderungen zugleich. Sie braucht die kleinstmögliche Stimmenzahl, und jede höhere Lage steht in der höheren Stimme. Die Stufung nach der längsten Kette entspricht Mirskys Gegenstück zum Satz von Dilworth.<a name="beleg-6-2-ordnung"></a><sup><a href="#quelle-mirsky">[49]</a></sup> Kreuzen sich die Lagen oder ist die Kette länger als $\omega(G)$, erhält jeder Akkord die erste freie Stimme. Die Zahl der Stimmen bleibt auch dann minimal, und der Höhenrang gilt als offen.

Je Notenzeile sind höchstens vier Stimmen vorgesehen. Wären mehr nötig, fasst das Programm Töne mit gleichem Einsatz trotz verschiedener Enden in einem Akkord zusammen. Reicht auch das nicht, meldet es die überlappenden Töne.

<a name="kapitel-6-3"></a>
<a name="welche-balkenpaare-bleiben-verbunden"></a>
<a name="welche-balkenpaare-bleiben-erhalten"></a>

### 6.3 Welche Balkenpaare bleiben erhalten?

Seien $R$ und $V$ die Mengen der verbundenen ursprünglichen Primärbalkenpaare in Referenz und Ausgabe. EtuSchlopf bindet die Endpunkte an Quellnoten und Fragmente. Die Verbindungen sind erhalten, wenn $R\subseteq V$.<a name="beleg-6-3-balken"></a><sup><a href="#quelle-beams">[47]</a></sup>

Blockiert eine sichtbare Pause einen gebundenen Balken, müssen Quelllücken $G_i$ und notierte Pausen $P_j$ dasselbe Schweigeintervall $I=[a,b)$ jeweils lückenlos und überlappungsfrei zerlegen.

```math
I = \bigsqcup_i G_i = \bigsqcup_j P_j.
```

Am rechten Rand muss ein belegter Einsatz dieselbe Linie fortsetzen. EtuSchlopf prüft den freien Kanal auf $I$, die Balkengrenzen und die Pausen gemeinsam. [Herleitung und Voraussetzungen](selector_derivation_contract_original_beam_companion_rest_partition.md)

<a name="kapitel-6-4"></a>
<a name="welche-stimmfortsetzung-ist-erzwungen"></a>

### 6.4 Welche Stimmfortsetzung ist erzwungen?

Drei Linien enden auf A, B und C. An derselben Grenze setzen X, Y und Z ein. A kann jede neue Note erreichen. Die gebundenen Rollen erlauben B und C jeweils Y oder Z. Ein *perfektes Matching* ordnet jeder endenden Linie genau eine neue Note zu und umgekehrt.

| Zulässige Paarung | Anschluss von A | Anschluss von B | Anschluss von C |
|---|---|---|---|
| 1 | X | Y | Z |
| 2 | X | Z | Y |

B und C schöpfen mit Y und Z ihre gemeinsame Nachbarmenge aus. Damit ist A → X erzwungen, wie der endliche Heiratssatz von Philip Hall zeigt.<a name="beleg-6-4-hall"></a><sup><a href="#quelle-hall">[5]</a></sup> Die Tabelle belegt beide Fortsetzungen für B. Überspannt eine Note mehrere Einsätze, gelten die Zeit- und Randbedingungen der ganzen Passage für denselben Plan.

Sei $P$ die Menge aller im lokalen Modell zulässigen Stimmpläne und $E(p)$ die Menge der darin realisierten Anschlüsse. Für eine Beziehung $e$ gilt

```math
e\text{ ist im Modell erzwungen}\quad\Longleftrightarrow\quad P\ne\varnothing\ \land\ \forall p\in P:\ e\in E(p).
```

Die lokale Suche hält die Umgebung fest und prüft für zwei gebundene Noten beide Belegungen, im selben oder in verschiedenen Ausgabekanälen. Sie berücksichtigt notierte und klingende Zeit, Rollen, Pausen, vorhandene Verbindungen und gebundene Randnachbarn. Zwei gegensätzliche Zeugen belegen Mehrdeutigkeit. Zwang verlangt einen positiven Zeugen und den vollständigen Ausschluss von Gegenplänen. Bei leerer Lösungsmenge oder ausgeschöpftem Suchbudget bleibt der Zwang offen. Backtracking erweitert Teilpläne und kehrt bei einem Widerspruch zum letzten Entscheidungspunkt zurück.<a name="beleg-6-4-suche"></a><sup><a href="#quelle-backtrack">[8]</a></sup> [Suchkern und synthetische Gegenprobe](../src/structural_write_authority/exact_voice_passages.rs) · [Modellgrenzen](selector_derivation_contract_exact_voice_passages.md)

<a name="kapitel-6-5"></a>
<a name="notationszeit-haltebögen-und-handzuordnung"></a>

### 6.5 Notationszeit, Haltebögen und Handzuordnung

Überschreitet ein gebundener Anschlag $[t,e)$ die Taktgrenze $b$, kann der MIDI-Seed ihn bei belegter Metrik und exakt darstellbaren Dauern teilen.

```math
[t,e)=[t,b)\cup[b,e),\qquad e-t=(b-t)+(e-b).
```

Der Haltebogen bindet beide Fragmente an denselben Anschlag. Ein konkurrierender Anschlag derselben Tonhöhe kann die Teilung ausschließen. [Quellcode](../src/midi_seed.rs)

**Wiederholungsakkorde.** Bei einem geteilten Wiederholungsakkord kann ein Nachbarakkord mit gleichem Tastensatz die Zuordnung belegen, wenn er vollständig einer Hand zugeordnet ist. Widersprechende Zeugen lassen die Einteilung bestehen. Für die klingenden Tasten $K_h(u)$ jeder Hand müssen an den geprüften Anschlagsgrenzen gelten

```math
|K_h(u)|\le 5,\qquad \max K_h(u)-\min K_h(u)\le 12\quad\text{für }K_h(u)\ne\varnothing.
```

Die linke Hand muss bei gleichzeitiger Belegung unter der rechten bleiben. Konkurrierende Anschläge derselben Akkordtaste schließen den Wechsel aus. Die fünf Tasten und zwölf Halbtöne sind Modellgrenzen. Ein Fingersatz braucht zusätzlich die konkrete Handkonfiguration.<a name="beleg-6-5-ergonomie"></a><sup><a href="#quelle-chi">[34]</a> <a href="#quelle-turner">[33]</a></sup> [Handzuordnung bei Wiederholungsakkorden](selector_derivation_contract_repeated_accompaniment_hand_implementation.md) · [Sprungwarnung](../src/rules.rs)

**Aufteilung über das ganze Stück.** An jedem Einsatz und jedem Tastenende $u$ klingt eine Menge verschiedener Tasten. Eine Aufteilung $\alpha_u$ ordnet jeder davon die linke oder rechte Hand zu. Eine gehaltene Taste behält ihre Hand bis zum Loslassen. Für die Kosten eines vollständigen Verlaufs zählt das Programm der Reihe nach

```math
\bigl(v,\ f,\ s,\ x,\ m\bigr)_{\mathrm{lex}}.
```

$v$ ist die Zahl der verletzten Griffgrenzen, $f$ die Zahl überzähliger Tasten, $s$ die Summe der Halbtöne über der Oktave, $x$ die Zahl der Überkreuzungen und $m$ die Zahl der Anschläge, die ihre Notenzeile wechseln. Gewichte zwischen den Kriterien gibt es nicht. Bei höchstens zehn gleichzeitig klingenden Tasten sind höchstens $2^{10}=1024$ Aufteilungen je Zeitpunkt zu vergleichen. Die Bellman-Rekurrenz liefert daraus einen besten Verlauf für das ganze Stück.<a name="beleg-6-5-haende"></a><sup><a href="#quelle-bellman">[12]</a></sup> Eine zweite Durchsicht darf einen Griff tauschen, wenn dadurch weniger Sprünge ab 19 Halbtönen entstehen und kein anderer Wert der Prüfung schlechter wird.

<a name="kapitel-6-6"></a>
<a name="kandidatenauswahl-und-pareto-front"></a>

### 6.6 Kandidatenauswahl und Pareto-Front

Der lexikografische Vergleich entscheidet beim ersten Unterschied.

```math
K=(B,C,H,W,I,\mathrm{rev}(R),M).
```

Auf Blocker $B$, kritische Fälle $C$ und maximale kritische Härte $H$ folgen Warnungen $W$, Hinweise $I$, möglichst hoher Notenerhalt $R$ und möglichst wenige verschobene Noten $M$. Die geringere Blockerzahl entscheidet vor allen späteren Kriterien. [Kandidatenauswahl](../src/pipeline_shards/staff_voice_move_restify_atomic_patch_tail.rs)

In der lokalen Harmonik haben neun Kostenkoordinaten $z_k$ ihre eigene Bedeutung. Nutzen geht mit negativem Vorzeichen ein.

```math
a\prec b\;\Longleftrightarrow\;
\left(\forall k\colon z_k(a)\le z_k(b)\right)
\land\left(\exists k\colon z_k(a)\lt z_k(b)\right).
```

Auf der Pareto-Front liegen die Kandidaten, die keiner dominiert. Mehrere bleiben möglich, wenn sie in verschiedenen Kriterien Vorteile haben.<a name="beleg-6-6-dominanz"></a><sup><a href="#quelle-pareto">[10]</a></sup> [Harmonikvergleich](../src/pipeline_shards/sheaf_noether_projection_core.rs)

<a name="kapitel-6-7"></a>
<a name="wiederholung-bei-anderer-tonhöhe-und-anderem-tempo"></a>

### 6.7 Wiederholung bei anderer Tonhöhe und anderem Tempo

Die Phrasenanalyse vergleicht positive ganzzahlige Einsatzabstände und Dauern im Zeitvektor $v$ sowie die Tonhöhenschwerpunkte $p_i$.

```math
g=\gcd(v_1,\ldots,v_n),\qquad \rho(v)=v/g,\qquad
\Delta p_i=p_{i+1}-p_i.
```

Die Zeitfolgen $(2,4,2)$ und $(4,8,4)$ ergeben beide $(1,2,1)$. Der größte gemeinsame Teiler kürzt die Folgen.<a name="beleg-6-7-ggt"></a><sup><a href="#quelle-euklid">[1]</a></sup> Eine gemeinsame Transposition erhält die Schwerpunktdifferenzen. Bei belegtem Zeitmodell prüft EtuSchlopf außerdem die Akkordbesetzung. Ein Treffer belegt strukturelle Wiederholung. Artikulation und Stimmfortsetzung erfordern eigene Belege. [Phrasenanalyse](../src/audit_only/phrase_boundary_evidence.rs)

<a name="kapitel-6-8"></a>
<a name="quadratische-verteilungskosten"></a>

### 6.8 Quadratische Verteilungskosten

Die Verteilung verdeckter Akkordtöne bewertet mögliche Zielplätze. $\Delta t$ misst den Zeitversatz bei 96 Ticks pro Viertel, $\Delta p$ den Tonhöhenabstand in Halbtönen. Für Position $k$ in der Folge ab null beträgt der angestrebte Zeitversatz $24k$ Ticks. Die Klammern bewerten die jeweilige Bedingung mit 0 oder 1.

```math
E(t,s)=3\Delta t^2+24\Delta p^2+42^2[\text{System verschieden}]
+12^2[\text{Stimme verschieden}]+2(\Delta t-24k)^2+12000[\text{Platz bereits verwendet}].
```

Die quadratischen Terme gewichten wachsende Abweichungen stärker. Doppelte Tonhöhenabweichung vervierfacht ihren Kostenbeitrag.<a name="beleg-6-8-quadratsumme"></a><sup><a href="#quelle-quadrate">[11]</a></sup> Die Gewichte gehören zum Projektmodell. Kandidatengrenzen und Zielbelegung bestimmen zusätzlich, welche Plätze zulässig sind. [Verteilungskosten](../src/pipeline_shards/hidden_chord_reduction_texture_rebuild_tail.rs)

<a name="kapitel-6-9"></a>
<a name="tonartprofil-und-schreibweise"></a>

### 6.9 Tonartprofil und Schreibweise

Für ein Tonartprofil $P$ summiert EtuSchlopf nach Tongewicht $w_n$ und Tonklasse.

```math
\begin{aligned}
T(P)&=\sum_n w_n\bigl(3S_n-4(1-S_n)+2T_n+D_n+L_n\bigr).
\end{aligned}
```

$S_n$, $T_n$, $D_n$ und $L_n$ stehen für Skalenmitgliedschaft, Tonika, Dominante und erhöhten Leitton in Moll. Der Skalenterm bewertet einen Ton außerhalb der Skala mit $-4w_n$. Eine verbindliche Schreibweise braucht zusätzlich einen stabilen Geltungsbereich, den Vergleich anderer Lesarten und die Prüfung der Vorzeichenkosten. Sie muss dieselbe klingende Tonhöhe ergeben.<a name="beleg-6-9-tonart"></a><sup><a href="#quelle-bouquillard-jacquemard">[39]</a></sup> [Profilbewertung](../src/pipeline_shards/key_signature_enharmonic_report_core.rs)

**Wann eine Vorzeichnung gesetzt wird.** Nennt die MIDI-Datei keine Tonart, vergleicht EtuSchlopf das Profil mit dem Schlussbass und mit der Zahl der Vorzeichen im Notentext. $v(k)$ zählt die Vorzeichen, die bei einer Vorzeichnung mit $k$ Quinten vor den Noten stehen müssten. Eine Vorzeichnung mit $1\le|k|\le5$ kommt infrage, wenn

```math
v(0)-v(k)\ge\tfrac14\,v(0)\gt0
\qquad\text{und}\qquad
v(k)\le 1{,}15\cdot\max\Bigl(1,\min_{j}v(j)\Bigr).
```

Außerdem muss der Grundton des besten Profils der Schlusston im Bass sein. Endet ein Stück in Moll auf dem Grundton, während das Gesamtprofil auf dessen Quinte zeigt, genügt für die Molltonart mindestens 35 % der besten Profilbewertung. Unter 24 sichtbaren Noten oder bei widersprüchlichen Zeugen bleibt die Vorzeichnung offen.

<a name="kapitel-6-9-1"></a>

#### 6.9.1 Gebundene Schreibung der Durterz

Für Tonhöhe $p_n$, Einsatz $a_n$ und Dauer $d_n$ erfasst $K_r(t)$ die zum Zeitpunkt $t$ klingenden Tonklassen relativ zum Grundton $r$ einmal pro Klasse.

```math
K_r(t)=\bigl\{(p_n-r)\bmod 12\;\bigm|\;d_n>0,\ a_n\le t<a_n+d_n\bigr\}.
```

Durdreiklang und Dominantseptakkord haben die Klassen $\{0,4,7\}$ und $\{0,4,7,10\}$. Für vier Halbtöne über dem Grundton legt dessen Buchstabe $i$ im Zyklus C–D–E–F–G–A–H die Schreibung als Terz $i+2\pmod 7$ fest. Oktave und Vorzeichen müssen dieselbe MIDI-Tonhöhe ergeben. Neue und oktavierte Vorkommen brauchen eigene Fortsetzungsbelege. [Fehlerklassendefinition](selector_derivation_contract_bound_chromatic_chord_third.md)

In Chopin p02, Takt 9 belegt die Folge Fis-Dur über Cis, H7 und E-Dur drei Schreibungen als Ais. Die vollständige Gruppe muss im Master und in der Render-Fassung belegt sein. Eine uneindeutige Zuordnung oder ein ungeklärter Vorzeichenkonflikt hält die Gruppe offen. Das Modell kennt außerdem die [Fortsetzung in eine französische übermäßige Sexte](selector_derivation_contract_bound_chromatic_chord_third_implementation.md). [Regel für die Doppeldominante](selector_derivation_contract_bound_dominant_continuation_implementation.md)

<a name="kapitel-6-9-2"></a>

#### 6.9.2 Diatonische Schreibung aus der Vorzeichnung

Cis und Des liegen auf derselben Klaviertaste. Schuberts Deutscher Tanz in As-Dur verwendet hier Des, weil es zur Tonleiter gehört. [Stück und Druckvorlage](examples/README.md#schubert--deutscher-tanz-as-dur-d-783-nr-15-aufführung-p18) · [Prüfbeleg](evidence/tonschreibung.md#des-im-schubert-beispiel)

Für die MIDI-Tonhöhe $m$ sei $n_s$ die Tonklasse des Stammtons $s$ und $a_k(s)$ seine Veränderung durch die gebundene Vorzeichnung $k$ in Halbtönen. EtuSchlopf sucht unter den sieben Stammtönen denjenigen, für den gilt

```math
(n_s+a_k(s))\bmod 12 = m\bmod 12.
```

Für jede diatonische Tonklasse ist der Buchstabe eindeutig. EtuSchlopf bindet die Schreibung an den ursprünglichen Anschlag und seine belegten Haltefortsetzungen. Bei offener Vorzeichnung oder Konflikt mit einer belegten lokalen Schreibweise gilt die bisherige Fassung. [Buchstabe, Vorzeichen und Oktave im Programm](../src/model/key_spelling.rs) · [Geltungsbereich der Regel](selector_derivation_contract_bound_key_diatonic_spelling.md)

<a name="kapitel-6-9-3"></a>

#### 6.9.3 Chromatische Schreibung im Quintenvergleich

Der Quintenvergleich wertet die erste MusicXML-Fassung aus. Auf der Quintenachse liegen F, C, G, D, A, E und H auf den Positionen $-1$ bis $5$. Ein Kreuz verschiebt einen Buchstaben um sieben Positionen nach rechts, ein ♭ um sieben nach links. Zählt $k$ die Kreuze positiv und die ♭ negativ, liegen die diatonischen Schreibungen im Intervall $[k-1,k+5]$ mit Mitte $k+2$.

Die Regel $R$ sucht für dieselbe MIDI-Tonhöhe die Quintenposition mit dem kleinsten Abstand zur Mitte. Bei Gleichstand, offener Vorzeichnung, ungebundenem Anschlag oder nötigem Doppelvorzeichen gilt die vorhandene Schreibung. Die Variante $R'$ beschränkt den Vorschlag auf den Wechsel zwischen einfachem Kreuz und einfachem ♭. Vor einem möglichen absteigenden Halbton an der nächsten Einsatzstelle derselben geschriebenen Stimme und Notenzeile setzt sie ein Kreuz nur bei einem eindeutig übereinstimmenden harmonischen Ziel aus dem Laufbericht.

Die Regel $R$ kann C als His der nächsttieferen Oktave schreiben. Beide Schreibweisen bezeichnen dieselbe Klaviertaste. Eine Umdeutung im Notentext braucht einen melodischen oder harmonischen Beleg. [Beispiele zur Tonschreibung](evidence/tonschreibung.md)

<a name="kapitel-6-10"></a>
<a name="separater-schlüsselplan-und-gemeinsamer-registerkurs-sind-verschiedene-zielfunktionen"></a>

### 6.10 Separater Schlüsselplan und gemeinsamer Registerkurs sind verschiedene Zielfunktionen

Der separate Schlüsselplan bewertet die Hilfslinienzahl $l$ mit einem graduellen Aufwand und addiert Kosten für Schlüsselwechsel und kurze Ausflüge.

```math
p(l)=l^2+8\max(l-3,0)
```

Der gemeinsame Schlüssel- und Oktavkurs ordnet die Kosten lexikografisch.

```math
(h_8,h_7,h_6,h_5,h_4,\ k_o,u_k,k_s,g_b,\ 4c_h+h_3,\ c_h,h_3,h_2,h_1).
```

$h_i$ zählt Köpfe mit $i$ Hilfslinien, wobei $h_8$ acht und mehr umfasst. $k_o$ zählt gleichzeitige Schlüssel- und Oktavwechsel, $u_k$ Köpfe in ungebräuchlichen Kombinationen, $k_s$ kurze Abschnitte, $g_b$ Grenzen innerhalb gebundener Gruppen und $c_h$ Registerzeichen-Operationen. Die Behandlung von Erinnerungszeichen knüpft an Elaine Goulds Beschreibung von Oktavlinien an.<a name="beleg-6-10-oktavlinie"></a><sup><a href="#quelle-gould">[27]</a></sup> Der Eintrag $4c_h+h_3$ wägt ab. Ein zusätzliches Registerzeichen lohnt sich erst, wenn es mehr als vier Köpfe mit drei Hilfslinien erspart, bei genau vier gewinnt der Plan mit weniger Zeichen. [Definition der Zähler](joint_register_dp_policy_c4_v1.md)

Bei einer Oktavverschiebung um $q$ berechnet sich die geschriebene diatonische Position als $d-7q$. Die zulässigen Zustände hängen vom tatsächlich verfügbaren Register der jeweiligen Notenzeile und vom gebundenen Anschluss ab. Für die Hilfslinienzahl jedes Kopfs $n$ in Kandidat und Ausgang gilt

```math
\neg\big(L_z(n)\ge4\ \land\ L_z(n)\gt L_0(n)\big).
```

Ein Kandidat darf ab vier Hilfslinien keinen Kopf neu oder stärker belasten. Unter zulässigen Plänen kann ein kurzer Wechsel gewinnen, wenn er einen Vier-Hilfslinien-Kopf vermeidet. Ein Gleichstand erhält den Ausgang.

Der Planer merkt sich für Abschnitt $i$ und Endzustand $z$ die beste Bewertung. Er führt das genaue, bei einer Taktlänge gesättigte Abschnittsalter im Zustand mit.

```math
D_i(z)=\min_{y\to z}\bigl(D_{i-1}(y)+c_i(y,z)\bigr).
```

Der Zustand muss alle Informationen für künftige Übergänge tragen, wie es die Bellman-Rekurrenz verlangt.<a name="beleg-6-10-rekurrenz"></a><sup><a href="#quelle-bellman">[12]</a></sup> Eine verwandte Pfadsuche verwendet Viterbi.<a name="beleg-6-10-pfad"></a><sup><a href="#quelle-viterbi">[13]</a></sup> Ein Ressourcenabbruch oder eine unbekannte Kopplung zwischen Systemen lässt das Optimum offen. [Schlüsselplanung](../src/structural_write_authority/rustig_clef_planning.rs) · [Gemeinsamer Registerkurs](../src/pipeline_shards/joint_reading_c3_course.rs)

<a name="kapitel-6-11"></a>
<a name="graphzeugen-der-spielformel"></a>

### 6.11 Graphzeugen der Spielformel

$V$ enthält zu belegende Ereignisse, $E$ die gleichzeitig unverträglichen Paare und $F$ die verfügbaren Plätze. Die Spielformel prüft einen strukturellen Zeugen der Form

```math
a\colon V\to F,\qquad (u,v)\in E\ \Longrightarrow\ a(u)\ne a(v).
```

Eine Zuordnung nach Degenerationsordnung muss jede Kante erfüllen.<a name="beleg-6-11-ordnung"></a><sup><a href="#quelle-matula">[9]</a></sup> Eine Clique aus drei Ereignissen verlangt beispielsweise drei unterschiedliche Plätze. Ein ausführbarer Fingersatz braucht zusätzlich Handkonfigurationen, erlaubte Übergänge und ein gültiges Zeitmodell.

<a name="kapitel-6-12"></a>
<a name="audio-pulsanalyse-und-goertzel-rekurrenz"></a>

### 6.12 Audio: Pulsanalyse und Goertzel-Rekurrenz

Die WAV-Pulsanalyse sucht Anstiege im mittleren Betrag der Samples und ihrer Differenzen. Die Zeitabstände der Spitzen liefern Puls- und Phasenhypothesen.<a name="beleg-6-12-puls"></a><sup><a href="#quelle-dixon">[28]</a></sup> Ein gleitender Dreiermedian glättet die inneren Zeitversätze ab vier Stützstellen.<a name="beleg-6-12-median"></a><sup><a href="#quelle-tukey">[29]</a></sup> EtuSchlopf hält die WAV-Hypothesen vor dem MIDI-Vergleich fest.

Die Goertzel-Probe wertet ausgewählte Frequenzen $f$ in einem Fenster von $N$ Mono-Samples bei Abtastrate $f_s$ aus.<a name="beleg-6-12-rekurrenz"></a><sup><a href="#quelle-goertzel">[30]</a></sup>

```math
s_j=x_j+2\cos(\omega)s_{j-1}-s_{j-2},\qquad \omega=2\pi f/f_s.
```

```math
P(f)=\max\left(0,\frac{s_{N-1}^2+s_{N-2}^2-2\cos(\omega)s_{N-1}s_{N-2}}{N^2}\right).
```

Für MIDI 69 ergibt $f(m)=440\cdot2^{(m-69)/12}$ genau 440 Hz. Die Frequenz kann zwischen Gitterpunkten der diskreten Fouriertransformation liegen.<a name="beleg-6-12-frequenz"></a><sup><a href="#quelle-sysel">[31]</a></sup> Ein hoher Wert kann von Obertönen oder Überlagerungen stammen. Basic Pitch liefert eine weitere unabhängige WAV-Beobachtung.<a name="beleg-6-12-basic-pitch"></a><sup><a href="#quelle-basic">[32]</a></sup> Die Notationsentscheidung stützt sich auf ihre eigenen gebundenen Ereignisse. [WAV-Pulsanalyse](../src/audit_only/wav_attack_pulse_metric.rs) · [Frequenzprobe](../src/audit_only/wav_pitch_harmonic_evidence.rs) · <a name="beleg-6-12-fourier"></a><a href="#quelle-openai-130">Weiterführende Literatur zu Fourier-Schaltungen [42]</a>

<a name="kapitel-6-13"></a>
<a name="systemplanung-ist-nicht-seitenoptimierung"></a>
<a name="horizontaler-umbruch-und-begrenzte-gemeinsame-planung"></a>

### 6.13 System- und Seitenumbruch

**Druck.** Der eigene Notensatz prüft für jeden Taktbereich $[a,b)$, ob er in ein System passt. Maßgeblich ist die kleinste zulässige Breite aus [Kapitel 6.22](#kapitel-6-22). Mit der Satzbreite $W$ und der gewünschten Breite $w$ kostet ein passendes System

```math
c(a,b)=1+\left(\frac{W-w(a,b)}{W}\right)^{2}.
```

Der Summand 1 begünstigt weniger Systeme, das Quadrat bestraft Dehnung und Stauchung. Das letzte System darf in natürlicher Breite enden, sein Rest bleibt kostenfrei. Unter allen vollständigen Umbrüchen gewinnt

```math
\min_{\mathrm{lex}}\Bigl(N_{\mathrm{Seiten}},\ \sum c(a,b)\Bigr).
```

Die Planung merkt sich an jeder Taktgrenze nur Zwischenstände $(p,h,c)$ aus Seite, belegter Höhe und Kosten, die kein anderer in allen drei Werten erreicht oder unterbietet. Jede Fortsetzung eines schlechteren Stands ist auch vom besseren aus möglich und kostet dort nicht mehr. Das Ergebnis ist deshalb im Modell optimal. [Begründung](MATHEMATIK-TECHNIK.md#pareto-umbruch) Übrige Seitenhöhe verteilt sich gleichmäßig zwischen den Systemen, höchstens bis zum Anderthalbfachen des Mindestabstands.

Diese Verbindung von Zeilen- und Seitenumbruch steht in der Tradition von Hegazy, Gourlay und Renz.<a name="beleg-6-13-systeme"></a><sup><a href="#quelle-hegazy">[24]</a></sup><a name="beleg-6-13-seiten"></a><sup> <a href="#quelle-renz">[25]</a></sup>

**Vorplanung in der MusicXML.** Vor dem Druck schätzt das Programm die Systemeinteilung aus der Notendichte. Sei $C$ die Kapazität und $L_j$ der Bedarf des Systems $j$. Bei $S$ Systemen, $E$ Ein-Takt-Systemen, $U$ erzwungenen überfüllten Ein-Takt-Systemen und dem Taktzahlenvektor $n$ minimiert der Planer

```math
\left(S,E,U,\sum_{j=1}^{S}\max(0,C-L_j)^2,\ n\right)_{\mathrm{lex}}.
```

Bleiben in zwei Systemen zusammen vier Kapazitätseinheiten frei, kosten die Verteilungen 2 und 2 beziehungsweise 0 und 4 in diesem Term $8$ und $16$. Bei gleichen vorrangigen Kriterien gewinnt die erste. [Vorplanung](../src/pipeline_shards/horizontal_layout_global_reflow.rs) · [Schlöpfchen-Formel](#kapitel-2-2)

<a name="kapitel-6-14"></a>

### 6.14 Passagenkosten und Phrasenvergleich

Die Kosten einer Schlüsselpassage entsprechen der Summe ihrer Einzelkosten. Anfang und Ende der Passage bestimmen, welche Noten zur Summe beitragen. Die Wiederholungssuche verwendet einen lokalen Sequenzvergleich.<a name="beleg-6-14-wiederholungen"></a><sup><a href="#quelle-smith">[3]</a></sup> [Entwicklerdokumentation](MATHEMATIK-TECHNIK.md#kapitel-6-14)

<a name="kapitel-6-15"></a>
<a name="speicherplanung-für-den-korpus"></a>

<a name="615-speicherplanung-für-den-korpus"></a>

### 6.15 Metrum und Seitensatz in den Notenbeispielen

Mozarts Sonate KV 331 beginnt im 6/8-Takt mit einer punktierten Viertel als Metronomschlag. [Tempomarke in der Partitur](examples/mozart-k331-p01-r2281.pdf)

Schuberts Deutscher Tanz D 783 Nr. 15 umfasst sechs Klaviersysteme auf einer Seite.<a name="beleg-6-15-speicher"></a><sup><a href="#quelle-notenbeispiele">[48]</a></sup> [Abstände zwischen den Notenzeilen und Systemen](MATHEMATIK-TECHNIK.md#kapitel-6-15)

<a name="kapitel-6-16"></a>
<a name="projektion-und-integrität"></a>

### 6.16 Projektion und Integrität

Eine Datenprojektion $\pi$ erhält eine Beobachtung $O_L$, wenn für die tatsächlich erreichbaren Leser $L$ und ihre Fortsetzungen gilt

```math
\pi(D_1)=\pi(D_2)\Rightarrow O_L(D_1)=O_L(D_2)
```

Die Take-Prüfung bindet Paketbytes mit FNV-1a und SHA-256 unter den jeweiligen Annahmen.<a name="beleg-6-16-hash"></a><sup><a href="#quelle-fnv">[21]</a> <a href="#quelle-nist">[22]</a></sup> [Projektion und Prüfsummen](MATHEMATIK-TECHNIK.md#kapitel-6-16)

<a name="kapitel-6-17"></a>

### 6.17 Phrasierungsbögen und Konturabstände

Ein Bogen ist eine kubische Bézierkurve. Ihre inneren Stützpunkte liegen auf den Dritteln der Bogenlänge und bei Haltebögen einen, bei Phrasierungsbögen zwei Notenlinienabstände weiter außen als die Enden. Über einen Systemumbruch hinweg gehören alle Teilstücke zum selben Bogen.

Das Programm geht mögliche Lagen in fester Reihenfolge durch. Es beginnt dicht an den Noten und rückt in Schritten von einem Viertel Linienabstand nach außen, jeweils zuerst oberhalb, dann unterhalb. Für jede Lage prüft es auch seitlich versetzte Enden. Gewählt wird die erste Lage $l$, deren Abstand zu jedem schon gesetzten Zeichen $A$ des Systems den Mindestabstand $g$ einhält.

```math
\min_A L\bigl(B_l,A\bigr)\ge g .
```

$L$ ist die Untergrenze aus den Hüllen in [Kapitel 6.25](#kapitel-6-25). Hälse, Balken und Vorzeichen stehen zu diesem Zeitpunkt fest, damit bewegliche Bögen festen Zeichen ausweichen. Findet sich keine freie Lage, meldet die Schlussprüfung den Kontakt. [Kriterien für Phrasierungsbögen](selector_derivation_contract_phrase_slur_clearance_implementation.md)

<a name="kapitel-6-18"></a>

### 6.18 Halsanschluss und Abstände

Ein Akkord hat einen gemeinsamen Hals. Zeigt er nach oben, beginnt er am tiefsten Kopf, sonst am höchsten. Für die Fläche $\widehat H$ um diesen Kopf, den Halsfuß $f$ und die Halsspitze $p$ gilt nach dem Setzen aller Köpfe

```math
f\in\widehat H,\qquad p\notin\widehat H.
```

Der Hals muss außerdem an jedem weiteren Kopf des Akkords vorbeiführen und jenseits aller Köpfe enden. Die Prüfung liest die endgültigen Lagen und berechnet sie nicht aus der Halsrichtung nach.

Für fremde Zeichen $A$ und $B$ liefern umschließende Rechtecke einen konservativen Abstand.

```math
L(A,B)=d\bigl(R(A),R(B)\bigr)\le d(A,B).
```

Eine zu kleine Untergrenze widerlegt die Lage noch nicht. Dann entscheidet die feinere Zerlegung der Konturen. Balken verschiedener Ebenen vergleicht das Programm senkrecht an gleicher Stelle, ihre Mittellinien liegen mindestens 0,75 Linienabstände auseinander. [Hüllen um Kurven](#kapitel-6-25) · [Übernahmebedingungen](#kapitel-2-1a)

<a name="kapitel-6-19"></a>

### 6.19 Dauer, Halsgruppe, Linie, Rolle und Spur

Das Modell ordnet die Entscheidungen nach ihren Abhängigkeiten. Für gebundene Bass-Innenpausen nutzt EtuSchlopf die unten beschriebene Teilregel.

```math
\text{Quellanschlag}\longrightarrow\text{geschriebene Dauer}\longrightarrow
\text{Halsgruppe}\longrightarrow\text{Linie}\longrightarrow\text{Rolle}\longrightarrow\text{Spur}.
```

Jede Dauer braucht ihren eigenen rhythmischen Beleg. Anschließend liefert der Mitlauf aufeinanderfolgender gleicher Einsätze und Notenwerte Vorschläge für Halsgruppen. Im Modell treten gemeinsame und getrennte Hälse als vollständige Pläne gegeneinander an. Der Render muss einen harten Zielbefund beseitigen und jeden übrigen betroffenen harten Befund erhalten oder verbessern. Ein Kandidat muss zudem fachlich strikt besser sein als jeder zulässige Gegenplan einschließlich des Ausgangs. Bei Gleichwertigkeit, Unvergleichbarkeit oder unvollständigem Beleg gilt der Ausgang. [Dauernachweis](#kapitel-3-2a) · [SchlopfKopfFormel](#kapitel-2-1a) · [Gegenproben](../tests/rollenplan_mathe.rs)

Die Linie bezeichnet den musikalischen Zusammenhang, die Rolle seine Darstellung und die Spur ihre technische Speicherung. Eine Übernahme bindet jedes Vorkommen und seine Fragmente an denselben Einsatz, dieselbe Dauer und Tonhöhe. Der Render bestätigt Spur und Zeichenlage.

#### Rollen aus notierten Klangintervallen

Die Rollenprüfung fasst Haltefragmente zu halboffenen Klangintervallen zusammen. Töne mit gleichem Intervall auf derselben Notenzeile bilden einen Knoten. Überlappungen bilden Kanten. Für eine zusammenhängende zweifärbbare Komponente ist die Färbung bis auf Tausch eindeutig. Zwei aktive Vorgänger beim Einsatz eines dritten Knotens bilden ein Dreieck. Für die Rollenwahl muss eine Beziehung wie $\max H_A\le\min H_B$ mit mindestens einem strikten Tonhöhenvergleich über alle betreffenden Überlappungen dieselbe Orientierung ergeben. [Intervallgraph und Beweisfälle](../src/midi_seed/interior_rest_role/graph.rs)

#### Halsrichtung in der Druckausgabe

Bei freien Einzelköpfen mit eindeutiger Drucklage bestimmt die Mittellinie die Richtung. Der Hals zeigt oberhalb der mittleren Linie nach unten und unterhalb nach oben. Auf der mittleren Linie lässt die Regel die Richtung offen. Für Halteketten über den Taktstrich müssen alle Fragmente demselben Quellanschlag zugeordnet sein und dieselbe Richtung ergeben. Im direkt gedruckten Master erfasst die Regel freie, ungebundene Viertel und Halbe ohne konkurrierende Stimme. [Vertrag zur Mittellinienregel](selector_derivation_contract_final_stem_direction.md)

Zwei freie Einzelköpfe mit gleichem notiertem Intervall können auf derselben Zeile je einen eigenen Hals erhalten, wenn sie zu verschiedenen Stimmen gehören, ihre Höhen eindeutig geordnet sind und keine weitere Gruppe überlappt. Der obere Kopf weist nach oben, der untere nach unten. Bei gleicher Höhe oder unklarer Rollenbindung bleibt die vorhandene Darstellung. Ist ein Kopf Teil einer Haltekette, muss die ganze Kette belegt sein. Ihre anderen Fragmente behalten die Richtung aus ihrem eigenen Stimmenkontext. [Vertrag für gleichzeitige Einzelköpfe](selector_derivation_contract_simultaneous_stem_pair_implementation.md)

Im Auftakt von Schuberts Deutschem Tanz D 783 Nr. 15 zeigen die Hälse des C und seiner angebundenen Fortsetzung nach unten. [Befund in der Render-MusicXML](evidence/tonschreibung.md#des-im-schubert-beispiel)

#### Halsrichtung bei einer isolierten Balkengruppe

Für den Richtungsvorschlag sei $p_i$ die geschriebene Lage eines Notenkopfs
relativ zur Mittellinie, positiv oberhalb. Schlüssel, Oktavierung und
endgültige Schreibung bestimmen $p_i$. Ist $s=\max_i p_i+\min_i p_i$ positiv,
zeigt der Hals nach unten. Bei negativem $s$ zeigt er nach oben. Bei $s=0$
entscheidet die Seite mit mehr Köpfen. Sind beide Seiten gleich stark besetzt,
behält die Gruppe ihre bisherige Halsrichtung.

Der Halsplan verlangt eine vollständig gebundene Gruppe ohne konkurrierende
Stimme. Halteketten können die Änderung ausschließen. Liegen die Köpfe auf
beiden Seiten der Mittellinie, wird der Richtungsvorschlag für die gesamte
Primärbalkengruppe gemeinsam geprüft. Das Druckbild muss die Richtung und die
Anschlüsse aller Hälse, Balken und Haken bestätigen. Fehlt der Nachweis, gilt
die bestätigte Ausgangsfassung.
[Prüfung des Halsanschlusses](#kapitel-6-18) · [Halslänge und Balkenachse](#kapitel-6-24)

#### Belege zu 6.19

Vor dem ersten MusicXML-Schreiben prüft die Regel die Bindung der Pausen, Flankennoten und Zeitspuren. Ein Stimmenwechsel setzt voraus, dass die gebundenen Pausen auch im Druck an der vorgesehenen Stelle bleiben. Fehlt dieser Nachweis, behält die Pause ihre Zuordnung. [Zulassungsregel](selector_derivation_contract_owned_inner_role_channels.md)

Die Stimmnummer kann die Lage von Bögen und Pausen beeinflussen. Bei der gemeinsamen Planung müssen die Abstände deshalb im Druckbild geprüft werden. [Wiederholungsmessung](../src/pipeline_shards/pipeline_orchestrator_metric_final_notation_stage.rs)

<a name="kapitel-6-20"></a>

### 6.20 Erhalt sichtbarer Pausen einer gebundenen Nebenlinie

Sei $M$ der physische Takt eines Parts und $L$ eine gebundene Nebenlinie, die in $M$ für positive Dauer klingt. Ihre klingende Belegung $S_L$ umfasst Haltefortsetzungen, verborgene Noten und Träger auf anderen Notenzeilen. Eine maximale Lücke $J$ in $M\setminus S_L$ fällt unter die Regel, wenn sie metrisch exakt schreibbar ist und die ursprünglichen sichtbaren Pausen derselben Linie sie lückenlos und überlappungsfrei decken.

Sei $V$ die Vereinigung der sichtbaren Pausenintervalle, die diese Pflicht in der nachgewiesenen geschriebenen Stimme von $L$ fortführen. Die Erhaltung verlangt mit der Dauer $|\cdot|$

```math
|J\setminus V|=0,
```

Ein MusicXML-Forward bewegt den Cursor und trägt null zur sichtbaren Deckung bei. Die technische Stimmnummer darf wechseln, wenn die ursprünglichen Vorkommen und ihr metrischer Verlauf eindeutig gebunden sind. [Mathematische Definition](selector_derivation_contract_bound_local_side_line_rest_retention.md) · [Fortführung im Programm](selector_derivation_contract_bound_local_side_line_rest_custody.md)

**Was bleibt auf dem Papier sichtbar?** Die Deckung im geschriebenen Plan und die Sichtbarkeit im fertigen PDF sind zwei verschiedene Prüfungen. Bei einer führenden Pause kann eine eigenständig zählbare Balkengruppe der anderen Zeile den Einsatz kenntlich machen. Eine Pause mitten in der Stimme fällt nicht unter diese Regel. [Gegenbeispiel bei Chopin](MATHEMATIK-VOLLKORPUS.md#lesen-r2281) · [Zeitbeleg aus der anderen Zeile](MATHEMATIK-TECHNIK.md#druck-r2281)

<a name="kapitel-6-21"></a>

<a name="pausenlage-auf-der-eigenen-notenzeile"></a>

### 6.21 Pausenlage auf der eigenen Notenzeile

Pausen kommen nach den Köpfen und Hälsen derselben Zeitspalte an die Reihe. Eine Pause beginnt an ihrer üblichen Höhe $y_0$. Ist der Platz belegt, wechselt sie in ganzen Linienabständen auf beide Seiten.

```math
y\in\{y_0,\ y_0\pm1,\ y_0\pm2,\dots\}.
```

Gewählt wird die erste Lage, in der die Pause samt Punktierung zu allen Zeichen der Spalte einen halben Linienabstand hält. Mehrere Pausen derselben Spalte gehen nach ihrer Stimmenfolge und weichen abwechselnd zuerst nach oben und nach unten aus.

**Eine Pause für mehrere Stimmen.** Schweigen alle Stimmen einer Notenzeile über genau dasselbe Intervall und tragen sie dasselbe Pausenzeichen, genügt ein gedrucktes Zeichen. Eine einzige klingende oder anders gegliederte Stimme schließt die Zusammenfassung aus. Im MusicXML behält jede Stimme ihre eigene Pause, damit die Zeitbilanz stimmt.

Zu welcher Stimme eine Pause gehört, ist vorher entschieden. [Stimm- und Einsatzbindung](selector_derivation_contract_native_rest_voice_onset_binding.md) · [Abstandsregel auf der eigenen Zeile](selector_derivation_contract_native_own_staff_rest_contour.md) · [Erhalt gebundener Pausen](#kapitel-6-20)

Nach dem Seitenumbruch prüft der Setzer noch einmal, ob eine Reihe kurzer Pausen gemeinsam nach innen rücken kann. Die Balken und Bögen stehen zu diesem Zeitpunkt bereits fest. [Abstände auf der fertigen Seite](MATHEMATIK-TECHNIK.md#pause-r2281)

<a name="kapitel-6-22"></a>

### 6.22 Waagerechte Abstände

[Wie weit darf ein einzelner Kopf an einen Akkord heranrücken?](MATHEMATIK-TECHNIK.md#kopf-r2281)

Alle Zeichen mit gleichem Einsatz bilden eine Zeitspalte. Sie ragt um $l_i$ nach links und um $r_i$ nach rechts über ihre gemeinsame Achse $x_i$ hinaus. Vorzeichen und Schlüssel zählen zum linken Überstand, Punkte und Fähnchen zum rechten. Zwischen benachbarten Spalten gelten der Mindestabstand $\delta_i$ und der gewünschte Abstand $\omega_i$.

```math
\delta_i=r_i+l_{i+1}+g,\qquad
\omega_i=\delta_i+0{,}8\sqrt{\min(\Delta t_i,9)} .
```

$\Delta t_i$ ist der Abstand der Einsätze in Vierteln, $g$ der Mindestabstand der Zeichen von einem halben Linienabstand. Alle Längen zählen in Notenlinienabständen. Eine längere Note erhält mehr Platz, aber nicht im Verhältnis ihrer Dauer. Der rhythmische Zuschlag beträgt für die Viertel $0{,}8$, für die Halbe rund $1{,}13$ und für die Ganze $1{,}6$. Ein unterproportionaler Zuwachs entspricht der Stichpraxis. Gourlay beschreibt den Zeilensatz mit Dauern und Zeichenbreiten.<a name="beleg-6-22-abstand"></a><sup><a href="#quelle-gourlay">[52]</a></sup> Die Wurzel und der Faktor $0{,}8$ sind unsere Wahl.

Die kleinste zulässige Lage folgt von links nach rechts aus allen Bedingungen, auch aus solchen zwischen nicht benachbarten Spalten $j\lt k$ mit Abstand $d_{jk}$.

```math
x_k=\max_{j\lt k}\bigl(x_j+d_{jk}\bigr).
```

Mit $d=\delta$ entsteht die engste, mit $d=\omega$ die gewünschte Zeile. Passt die gewünschte Breite $w_\omega$ in die Satzbreite $W$, verteilt sich der Rest gleichmäßig. Andernfalls liegt jede Spalte zwischen beiden Lagen.

```math
x_i=x_i^{\delta}+\lambda\,(x_i^{\omega}-x_i^{\delta}),\qquad
\lambda=\frac{W-w_\delta}{w_\omega-w_\delta}\in[0,1].
```

Als Mischung zweier zulässiger Lagen hält auch die Zwischenlage jeden Mindestabstand ein.

<a name="kapitel-6-23"></a>

### 6.23 Gleichzeitige Akkorde nebeneinander

Setzen mehrere Stimmen gleichzeitig ein, teilen sie sich möglichst eine Achse. Stoßen Köpfe, Hälse oder Fähnchen zusammen, rücken ganze Akkorde zur Seite. Berühren sich die Akkorde $i$ und $j$ in der Höhe, muss einer rechts vom anderen stehen.

```math
x_j\ge x_i+d_{ij}\qquad\text{oder}\qquad x_i\ge x_j+d_{ji}.
```

Ist für jedes Paar eine Seite gewählt, bleiben Differenzbedingungen. Ihre kleinste Lösung sind die längsten Wege im Bedingungsgraphen. Ein Kreis mit positiver Länge zeigt, dass die Wahl unmöglich ist. Das Rechenverfahren folgt der schrittweisen Verbesserung, die Bellman für kürzeste Wege angibt.<a name="beleg-6-23-wege"></a><sup><a href="#quelle-bellman-wege">[50]</a></sup> Die Suche verzweigt bei jedem noch verletzten Paar in beide Seiten und bricht einen Zweig ab, sobald er mindestens so breit ist wie die beste bekannte Lösung. Dieses Prinzip geht auf Land und Doig zurück.<a name="beleg-6-23-verzweigung"></a><sup><a href="#quelle-land-doig">[51]</a></sup>

Vor der Anordnung kann [Regel T](selector_derivation_contract_regel_t.md) gleich lange Töne verschiedener Stimmen an einem Hals zusammenfassen. Die [Platzierung](../src/satz_z2_attack.rs) berücksichtigt unter anderem die Lage von Einzelhälsen am Balkenrand und die Lesbarkeit von Verlängerungspunkten. Bei gleicher Zahl erfüllter Platzierungswünsche zählt die kleinste Kopfspanne. Passt die gemeinsame Achse ohne Verschiebung, bleibt sie erhalten. Umschließt ein Balken eine andere Gruppe, steht deren Reihenfolge von vornherein fest.

<a name="kapitel-6-24"></a>

### 6.24 Halslänge und Balkenachse

Im eigenen Druck beträgt die [Grundlänge](../src/satz_z2_notes.rs) bei normaler Größe 3,5 Linienabstände bis zur Außenkante des Balkens, also 3,25 bis zur Achse. Erst ab der dritten Balkenebene kommen je 0,75 hinzu. Für einzelne Fähnchenhälse gilt eine eigene Berechnung. Die Richtung der Gruppe steht nach [Kapitel 6.19](#kapitel-6-19) fest.

Zunächst wird eine waagerechte Achse bestimmt. Dabei berücksichtigt die Gruppe die Pausen ihrer eigenen Stimme. Fremde Pausen werden [gegen die fertigen Balken gesetzt](../src/satz_z2_attack.rs). Die [Balkenneigung](../src/satz_z5_neigung.rs) kann nach Festlegung der horizontalen Positionen die Hälse verkürzen.

Liegt ein fremdes Zeichen im Weg, rückt die Achse nach außen. Sei $a$ ihre Entfernung von der Mittellinie in Halsrichtung. Ein Zeichen, das in dieser Richtung von $u$ bis $v$ reicht, sperrt bei $k$ Balkenebenen das Intervall

```math
J=\bigl(u-\tfrac14-g,\ \ v+\tfrac14+\tfrac34(k-1)+g\bigr).
```

Die Viertel stehen für die halbe Balkendicke, die Dreiviertel für den Abstand der Ebenen. Das Programm ordnet die Sperrintervalle nach ihrem Anfang und setzt $a$ jeweils auf das Ende eines getroffenen Intervalls. So entsteht in einem Durchgang die nächste freie Achse. [Begründung](MATHEMATIK-TECHNIK.md#balkenachse)

<a name="kapitel-6-25"></a>

### 6.25 Sichere Hüllen für gezeichnete Kurven

Notenköpfe, Schlüssel und Bögen bestehen aus kubischen Kurven

```math
B(t)=(1-t)^3P_0+3(1-t)^2t\,P_1+3(1-t)t^2P_2+t^3P_3,\qquad 0\le t\le1.
```

Die vier Gewichte sind nichtnegativ und ergeben zusammen 1. Die Kurve verlässt deshalb nie die konvexe Hülle ihrer Stützpunkte. Ein Rechteck um $P_0,\dots,P_3$, vergrößert um die halbe Strichbreite, enthält das gezeichnete Zeichen vollständig. Halbiert man die Kurve fortgesetzt, werden die Rechtecke enger und bleiben sicher.<a name="beleg-6-25-bernstein"></a><sup><a href="#quelle-farouki">[53]</a></sup>

Ein positiver Abstand zwischen den Hüllen beweist damit den Abstand der Zeichen. Überlappen sich nur die Hüllen, ist noch nichts bewiesen. Auf einzelne Messpunkte der Kurve stützt sich keine Freigabe.

<a name="kapitel-6-26"></a>

### 6.26 Vom Rechenwert zur PDF-Datei

Beim Schreiben der Datei wird jede Koordinate gerundet. Ein knapp eingehaltener Abstand darf dabei nicht verloren gehen. EtuSchlopf prüft ihn zweimal, mit den gespeicherten Binärzahlen und mit den ganzen Zahlen des Dezimalrasters von $10^{-10}$ Linienabständen.

Zwei Striche liegen nebeneinander. Ihre Mittellinien enden einander zugewandt bei $b_1$ und $a_2$, ihre Strichbreiten sind $w_1,w_2$. Der Mindestabstand $m$ ist eingehalten, wenn gilt

```math
2a_2-2b_1-w_1-w_2-2m\ge0 .
```

Bei Binärzahlen führt das Programm die Rundungsfehler jeder Addition als eigene Summanden mit. Das Vorzeichen der Summe ist dadurch exakt. Shewchuk beschreibt diese Rechnung für geometrische Prüfungen.<a name="beleg-6-26-summe"></a><sup><a href="#quelle-shewchuk">[54]</a></sup> Auf dem Dezimalraster genügt ganzzahlige Arithmetik.

Eine getrennte Prüfung liest anschließend die Zeichenbefehle aus der fertigen PDF-Datei und vergleicht sie mit der berechneten Szene. Fehlt ein Nachweis, entsteht keine Druckfreigabe, und der Laufbericht nennt den Grund. Ob ein Notenbild auch schön ist, beantwortet diese Prüfung nicht.

<a name="kapitel-7"></a>

## 7 Quellzeit, Pausen und Balken

Ein Ton belegt das halboffene Quellzeitintervall $[s,e)$. Der MIDI-Seed hält den Quellanschlag und die Loslasszeit zusammen.<a name="beleg-7-zeit"></a><sup><a href="#quelle-zeit">[44]</a></sup> Für eine gehaltene Oberstimme prüft er, ob sich deren Fortsetzung im vorhandenen metrischen Zeitfenster eindeutig bestimmen lässt. Jeder Folgeanschlag muss an die belegte Loslasszeit des vorigen Tons anschließen. Die Dauern müssen sich im Notenraster exakt darstellen lassen und das Fenster vollständig ausfüllen. Ein erneuter Anschlag derselben Tonhöhe innerhalb des Halteintervalls verhindert die Trennung. Wenn die neue Zuordnung uneindeutig ist, gilt der bisherige Ableitungsweg. [MIDI-Seed](../src/midi_seed.rs) · [Vertrag der zeitlich belegten Fortsetzung](selector_derivation_contract_timed_held_upper_voice_implementation.md)

Für das metrische Einsatzfenster $M$ einer geschriebenen Stimme sammelt EtuSchlopf deren klingende Intervalle $I_j$ systemübergreifend. Bereits sichtbare Belegung im Zielsystem sei $V$. Kandidaten für sichtbare Pausen sind die zusammenhängenden Teilintervalle von

```math
M \setminus \left(V \cup \bigcup_j I_j\right).
```

Der zuständige Planer übernimmt nur Teilintervalle, deren Anfang und Ende sich exakt im metrischen Raster schreiben lassen. Gleichzeitige Töne zählen bei der Intervallvereinigung einmal. [Planer für sichtbare Pausen](../src/pipeline_shards/composer_beat_scoped_rest_completion_planning_core.rs) · [Vertrag der exakten Pausenprojektion](written_voice_entry_rest_exact_projection.md) · [Erhalt bereits gebundener Pausen](#kapitel-6-20)

Ein Balkenplan verbindet metrisch zusammengehörige Anschläge. Auf höheren Ebenen prüft die Rücklesung zusammenhängende Segmente gegen die gebundene Vorlage. Ein fehlendes Segment kann am Anfang, im Inneren oder am Ende auftreten. Eine Pause kann zwei freie Anschläge verbinden, wenn beide jeweils nur diesen passenden Nachbarn haben. Vollständige Balkengruppen behalten ihre Zugehörigkeit. [Metrische Balkenplanung](../src/pipeline_shards/composer_metric_beam_planning_core.rs) · [Rücklesung](../src/render/final_beam_observation_planning_core.rs)

Ein vorläufiges Tonende kann einen zusätzlichen Schlusstakt eröffnen. Die Zeitplanung übernimmt den belegten Taktpräfix, wenn die geschriebene Schlusszeit genau auf den Beginn dieses leeren Reservetakts fällt und die Prüfung die vorhandenen Taktartgrenzen bewahrt. [Metrische Karte](../src/source_time.rs)

Welche Schreibweise eine Dauer im Takt erhält, folgt aus [Kapitel 3.5](#kapitel-3-5). Zwei aus demselben gebundenen Ton erzeugte Viertelfragmente können eine Halbe bilden, wenn sie in eine vollständige metrische Zweiviertelgruppe passen. Der Vertrag betrachtet die erste Zweiviertelspanne eines vollständigen 3/4-Takts und die zweite Zweiviertelgruppe eines vollständigen 4/4-Takts. Die zweite Variante lässt die vorhandene Zerlegung vor der Taktmitte und den Anschluss der Halbe bestehen. Für Akkorde gilt der Quellbeleg für jedes Mitglied. Anschlag und notiertes Gesamtintervall bleiben erhalten. [Vertrag zur Dauerschreibung](selector_derivation_contract_bound_aligned_half_spelling_implementation.md)

Der Korpusnachweis unterscheidet zwischen einer beobachteten Render-Materialisierung und einem belegten direkten PDF-Export aus der Master-Quelle. Mozart KV 331 belegt den zweiten Weg. [Manifestprüfung](../src/corpus_run_manifest.rs)

<a name="kapitel-8"></a>
<a name="stimmfortsetzungen-prüfen"></a>

## 8 Stimmfortsetzungen prüfen

Zwei zeitlich gebundene Noten können denselben Ausgabekanal belegen, wenn eine zulässige Stimmzuordnung beide verbindet. Die Gegenprobe und ihre Beweisgrenzen stehen in [Kapitel 6.4](#kapitel-6-4). Die zuständige musikalische Regel prüft die Übernahme und den Erhalt bereits gebundener Anschlüsse. [Suchraum und Prüfung positiver Zeugen](selector_derivation_contract_exact_voice_passages.md)

<a name="kapitel-9"></a>
<a name="korpusprüfung-und-grenzen"></a>

## 9 Korpusprüfung und Grenzen

Die Galerie zeigt Partituren, die EtuSchlopf selbst gesetzt hat. [Notengalerie](examples/README.md#notenbilder)

An den Notenbeispielen lassen sich Metrum, Stimmen und Seitensatz ablesen. [Mozart, Chopin und Schubert](MATHEMATIK-VOLLKORPUS.md#notenbeispiele)

| Aussage | Was sie trägt |
| --- | --- |
| Kleinste Stimmenzahl, bester Umbruch, schmalste Anordnung | Ein Beweis im jeweils genannten Modell |
| Tonhöhe, Einsatz und Dauer | Der Vergleich mit einer unabhängigen Vorlage, soweit es sie für das Stück gibt |
| Lesbarkeit und Stil | Das Urteil am gedruckten Blatt |

Ein optimaler Plan kann also gegen die Stichpraxis verstoßen, wenn das Modell eine Regel nicht kennt. Solche Fälle sind Anlass für ein besseres Modell. Ausnahmen für einzelne Stücke oder Takte sieht EtuSchlopf nicht vor.

Unter der [Fermate](#fermate) steht ein Notenrätsel.

<a name="kapitel-9-1"></a>

### 9.1 Vergleich der eigenen Etüden

Die zehn Etüden belegen in r2281 zusammen **69 Seiten**. Die sechs weiteren Partituren belegen 17 Seiten. Die beiden Einspielungen der Chopin-Etüde zählen dabei einzeln. [Seitenzahlen und Druckeingriffe je Stück](MATHEMATIK-VOLLKORPUS.md#messung-r2281)

<a name="kapitel-9-2"></a>

### 9.2 Was lässt sich aus einem erfolgreichen Druck schließen?

Der Windows-Starter hat für alle 16 Eingaben dieselben PDF- und MusicXML-Dateien erzeugt wie der Referenzlauf. Das belegt die Wiederholbarkeit für diese Eingaben. Ob eine Stimme musikalisch richtig geführt ist, lässt sich an zwei identischen Dateien allein nicht entscheiden.

Bei Schubert werden 323 von 330 Anschlägen für die Notation übernommen. Die übrigen sieben sind im Import ausdrücklich nur für die Wiedergabe markiert. Diese Trennung beruht auf einer Angabe der Quelle. Sie ließe sich aus den Anschlagzeiten allein nicht begründen.

Bei 15 Partituren bleibt ein zusätzlicher Vergleich mit einer unabhängigen Herleitung des Quellplans offen. Für die Druckprüfung ist jeweils die tatsächlich verwendete Fassung maßgeblich. [Druckquellen und Grenzen](evidence/r2281/README.md)

<a name="kapitel-10"></a>
<a name="nächste-mathematische-vorhaben"></a>

## 10 Nächste mathematische Vorhaben

<a name="kapitel-10-1"></a>

### 10.1 Notendauern freier Einspielungen

Welche Anschlüsse bleiben bei verändertem Tempo und veränderter Artikulation zulässig? Eine Probe mit überlappenden Stimmen soll auf zusätzlichen Einspielungen gewonnene und verlorene Dauertreffer ausweisen. Werden MIDI-Auflösung und Tickpositionen gemeinsam verdoppelt, müssen die rationalen Dauern gleich bleiben. [Dauerentscheidung](#kapitel-3-2)<a name="beleg-10-1-dauer"></a><a name="beleg-10-1-transkription"></a><a name="beleg-10-1-test"></a><sup> <a href="#quelle-nakamura-yoshii-dixon">[36]</a> <a href="#quelle-beyer-dai">[40]</a> <a href="#quelle-metamorphische-tests">[20]</a></sup>

<a name="kapitel-10-2"></a>

### 10.2 Stimme und Hand über eine Passage

Offen ist, welche Stimmfortsetzungen erhalten bleiben, wenn die Handzuordnung über eine ganze Passage mitgeprüft wird.

Für Anschlüsse im zeitlichen Belegungsgraphen sollen die Nachweise aus [Kapitel 6.4](#kapitel-6-4) als prüfbare Zertifikate vorliegen. Koops und Mitautoren behandeln Nachweise für Optimalität und Unlösbarkeit in der pseudo-booleschen Optimierung, Flippo, Sidorov und Mitautoren in Constraint-Programmen.<a name="beleg-10-2-zertifikate"></a><sup><a href="#quelle-koops">[18]</a> <a href="#quelle-flippo-sidorov">[19]</a></sup>

Foscarin, Karystinaios und ihre Mitautoren unterscheiden Akkordzugehörigkeit, Stimmfortsetzung und Notensystem.<a name="beleg-10-2-stimmen"></a><sup><a href="#quelle-cluster-and-separate">[37]</a></sup> Eine Folgearbeit betrachtet mehrere Satzentscheidungen gemeinsam.<a name="beleg-10-2-satz"></a><sup><a href="#quelle-engravinggnn">[38]</a></sup> Das OpenAI-Manuskript approximiert die Anzahl perfekter Matchings.<a name="beleg-10-2-matching"></a><sup><a href="#quelle-openai-113">[41]</a></sup> Für einzelne Linien ist entscheidend, welche Kanten alle zulässigen Pläne gemeinsam haben.

<a name="kapitel-10-3"></a>

### 10.3 Lesbare Seitenfüllung

Der Umbruch findet die kleinste Seitenzahl und die geringste Dehnung. Wie lässt sich danach eine halbleere letzte Seite vermeiden, ohne eine Seite mehr zu brauchen oder Systeme sichtbar zu strecken? Ein drittes Kriterium für die Ausgewogenheit müsste in den Zwischenständen der Planung mitlaufen. [Schlöpfchen-Formel](#kapitel-2-2) · [Umbruch](#kapitel-6-13)<a name="beleg-10-3-lilypond"></a><sup> <a href="#quelle-lilypond">[26]</a></sup>

<a name="kapitel-10-4"></a>

### 10.4 Vollständiger Registerplan

Bei unbekannten Kopplungen lässt der gemeinsame Registerplan das Optimum offen, und der Ausgang bleibt stehen. Kann er stattdessen jede zulässige Lesart der Kopplung durchrechnen und einen Kurs übernehmen, der in allen gewinnt? Welche Zustände haben dabei für jede Fortsetzung dieselben Kosten und Bedingungen? Die Probe gegen vollständige Suche muss denselben Kurs und dieselbe Gleichstandsentscheidung liefern. [Registerplan](#kapitel-6-10)<a name="beleg-10-4-zustand"></a><sup> <a href="#quelle-bellman">[12]</a></sup>

<a name="kapitel-10-5"></a>

### 10.5 Pausenhöhe und Seitenlage

Welche seitliche Position und Zielhöhe eignen sich für kurze Basspausen zwischen unterschiedlich hohen Flankennoten? Die Probe muss eine Annäherung an die Zielhöhe und die Abstände im Druckbild bestätigen. [Pausenlage und Abstandsbedingung](#kapitel-6-21)

<a name="automatische-pausen-und-zulässige-layoutlagen"></a>

Kann die Stimmregel eine neue Pausenbindung schon vor der ersten MusicXML-Ausgabe zulassen? Dafür braucht sie eine Untergrenze von 0,50 Notenlinienabständen über alle erlaubten Layoutlagen. [Rollenregel](#kapitel-6-19) · [Abstände in der Druckausgabe](#kapitel-6-21)

<a name="ersatzentscheidung-a-prime"></a>

Für welche weiteren Pausen lässt sich belegen, dass das ursprüngliche Vorkommen in derselben Stimme bis ins Druckbild erhalten bleibt? [Erhalt gebundener Pausen](#kapitel-6-20)

<a name="konservative-abstandsmessung"></a>

[Konservative Abstandsmessung mit Begrenzungsrechtecken und Konturen](MATHEMATIK-TECHNIK.md#konservative-abstandsmessung)

<a name="kapitel-10-6"></a>

### 10.6 Chromatische Töne aus ihrer Auflösung

Ob eine schwarze Taste Ais oder B heißt, zeigt oft erst der nächste Ton. Löst sich ein leiterfremder Ton im folgenden Einsatz um einen Halbton in einen Leiterton auf, spricht das für den benachbarten Stammton, also für Ais vor H und für B vor A. Eine Schreibregel könnte der Reihe nach die Auflösung, den Dreiklang der Zählzeit und erst danach eine Grundtabelle der Tonart befragen. Zu prüfen ist sie an Drucken, deren Schreibweise unabhängig vorliegt. [Heutige Regeln](#kapitel-6-9)

<a name="kapitel-10-7"></a>

### 10.7 Figuren über beide Notenzeilen

In Liedern ohne Worte und ähnlichen Sätzen wandert eine Begleitfigur zwischen den Händen. Getrennt nach Notenzeilen entstehen daraus zwei lückenhafte Stimmen mit vielen Pausen. Wann belegt ein gleichmäßiges Raster mit genau einem Ton je Platz, dass beide Teile eine einzige Stimme bilden? Die Notenzeilen der Töne blieben gleich, die Zwischenpausen entfielen. Wo zwei selbständige Stimmen zufällig ineinandergreifen, darf die Regel nicht zusammenfassen. [Stimmenordnung](#kapitel-6-2) · [Stimmfortsetzung](#kapitel-6-4)

<a name="kapitel-11"></a>
<a name="herkunft-und-eigenanteil"></a>

## 11 Herkunft und Eigenanteil

Standardverfahren bleiben Standardverfahren: dynamische Programmierung, lexikografische Ordnung, Intervallgraphen, Färbung, Nichtdominanz, rationale Arithmetik, Differenzbedingungen, Verzweigen und Begrenzen, Bézierhüllen, quadratische Kosten, Spektralrekurrenzen, Deskriptivstatistik und Hashfunktionen wurden nicht für EtuSchlopf erfunden.

EtuSchlopfs Eigenanteil liegt in den musikalischen Modellen, dem Zusammenspiel der Bedingungen, den gebundenen Owner-Übergängen und den gewählten Prioritäten. Die Projektbegriffe benennen diese Zusammenstellungen.

Die Quellenziffern führen zum jeweiligen Beitrag. So lässt sich etwa die optimale Zuordnung in [Kapitel 3.2](#kapitel-3-2) bis zu den Arbeiten von Kuhn und Munkres zurückverfolgen.<a name="beleg-11-eigenanteil"></a><sup><a href="#quelle-zuordnung">[4]</a></sup> Die dort verlinkte Implementierung zeigt, wie EtuSchlopf gespielte Dauer, Abstand der Einsätze und Tonhöhenabstand in der Zuordnung bewertet.

<a name="kapitel-12"></a>
<a name="quellen"></a>

## 12 Quellen

Die Einträge erläutern den Beitrag der Quellen und verlinken die Projektnachweise für Messwerte und Regeln.

<a name="kapitel-12-1"></a>
<a name="mathematische-und-algorithmische-grundlagen"></a>

### 12.1 Mathematische und algorithmische Grundlagen

<a name="quelle-euklid"></a>**[1]** Euklid, *Elemente* (um 300 v. Chr.), Buch VII, Propositionen 1–3. Die ersten beiden Sätze behandeln gemeinsame Maße zweier ganzer Zahlen, der dritte erweitert das Verfahren auf drei. EtuSchlopf teilt die ganzzahligen Zeitabstände einer Phrase durch ihren größten gemeinsamen Teiler. So erhalten die Abstandsfolgen 12–24–12 und 24–48–24 dieselbe Darstellung 1–2–1. [Buch VII mit den einzelnen Propositionen](https://www.claymath.org/library/historical/euclid/book07.html) · [↑ 6.7](#beleg-6-7-ggt) · [↑ 4](#beleg-4-verfahren-1)

<a name="quelle-jaccard"></a>**[2]** Paul Jaccard, *Distribution de la flore alpine dans le Bassin des Dranses et dans quelques régions voisines* (1901), S. 241–272, und *Étude comparative de la distribution florale dans une portion des Alpes et du Jura* (1901), S. 547–579. Jaccard verglich die floristische Zusammensetzung von Standorten. In der musikalischen Wiederholungssuche misst derselbe Koeffizient den Anteil gemeinsamer Tonhöhen an der Menge aller Tonhöhen zweier Anschlagsgruppen. [Erste Untersuchung](https://doi.org/10.5169/seals-266440) · [Vergleichsstudie](https://doi.org/10.5169/seals-266450) · [↑ 3.1](#beleg-3-1-wiederholungen)

<a name="quelle-smith"></a>**[3]** Temple F. Smith und Michael S. Waterman, *Identification of Common Molecular Subsequences* (1981), S. 195–197. Ihr lokaler Sequenzvergleich kann eine Teilfolge neu beginnen, eine Position überspringen oder zwei Positionen einander zuordnen. EtuSchlopf verwendet dieses Prinzip bei der Suche nach wiederkehrenden Passagen innerhalb einer Einspielung. Tonmengenähnlichkeit, Lückenkosten und Mindestabstand der Passagen sind projektspezifisch. [Originalartikel](https://doi.org/10.1016/0022-2836(81)90087-5) · [↑ 3.1](#beleg-3-1-wiederholungen) · [↑ 6.14](#beleg-6-14-wiederholungen)

<a name="quelle-zuordnung"></a>**[4]** Harold W. Kuhn, *The Hungarian Method for the Assignment Problem* (1955), S. 83–97, und James Munkres, *Algorithms for the Assignment and Transportation Problems* (1957), S. 32–38, behandeln die optimale gewichtete Zuordnung. Kuhn knüpft an Dénes König, *Graphok és mátrixok*, und Jenő Egerváry, *Mátrixok kombinatorius tulajdonságairól* (beide 1931), an. Eine frühere unabhängige Herleitung steht in Carl Gustav Jacob Jacobis posthum veröffentlichtem *De investigando ordine systematis aequationum differentialium vulgarium cujuscunque* (1865), S. 297–320. Sigismund Cohn begann die Transkription des Manuskripts. Carl Wilhelm Borchardt vollendete die Herausgabe. EtuSchlopf verwendet eine rechteckige Zuordnung mit zusätzlichen Spalten für Töne ohne Folgeeinsatz. Die musikalischen Kosten legt das Projekt fest. [Kuhn](https://doi.org/10.1002/nav.3800020109) · [Munkres](https://doi.org/10.1137/0105003) · [König und Egerváry im Originalband](https://real-j.mtak.hu/7307/1/MTA_MatematikaiEsPhysikaiLapok_38.pdf#page=22) · [Jacobi](https://doi.org/10.1515/crll.1865.64.297) · [Geschichte der Handschrift](https://www.lix.polytechnique.fr/~ollivier/PRODUCTION_SCIENT/AAECC_Jacobi/jacobi1V3.pdf) · [↑ 3.2](#beleg-3-2-zuordnung) · [↑ 11](#beleg-11-eigenanteil)

<a name="quelle-hall"></a>**[5]** Philip Hall, *On Representatives of Subsets* (1935), S. 26–30. Verschiedene Vertreter lassen sich genau dann auswählen, wenn jede Teilfamilie zusammen mindestens so viele Möglichkeiten hat, wie sie Mitglieder enthält. Im Beispiel der drei Stimmen brauchen B und C ihre beiden möglichen Anschlüsse Y und Z vollständig auf. Für A bleibt damit nur X. [Originalartikel](https://doi.org/10.1112/jlms/s1-10.37.26) · [↑ 6.4](#beleg-6-4-hall)

<a name="quelle-dilworth"></a>**[6]** Robert P. Dilworth, *A Decomposition Theorem for Partially Ordered Sets* (1950), S. 161–166, Satz 1.1. Im vereinfachten Stimmenmodell bilden zeitlich aufeinanderfolgende, überlappungsfreie Töne eine Kette. Eine Antikette besteht aus paarweise überlappenden Zeitintervallen. Dilworths Satz erklärt, warum die kleinste Zahl solcher Ketten der größten gleichzeitigen Belegung entspricht. Für musikalische Stimmführungen kommen weitere Bedingungen hinzu. [Originalartikel](https://mathweb.ucsd.edu/~asuk/dilworth.pdf) · [↑ 6.2](#beleg-6-2-faerbung)

<a name="quelle-golumbic"></a>**[7]** Martin Charles Golumbic, *Algorithmic Graph Theory and Perfect Graphs* (1980). Das Lehrbuch erläutert Intervallgraphen und ihre Färbung. Im zeitlichen Stimmenmodell entspricht eine Farbe einem überlappungsfrei belegten Kanal. [Originalausgabe](https://www.sciencedirect.com/science/book/9780122892608) · [↑ 6.2](#beleg-6-2-faerbung) · [↑ 4](#beleg-4-verfahren-6)

<a name="quelle-backtrack"></a>**[8]** Robert M. Haralick und Gordon L. Elliott, *Increasing Tree Search Efficiency for Constraint Satisfaction Problems* (1980), S. 263–313. Die Autoren vergleichen klassische Backtracking-Suche mit vorausschauenden Verfahren für binäre Nebenbedingungen. Die EtuSchlopf-Passagensuche belegt jeweils einen weiteren Kanal und verwirft Teilpläne, die bereits belegten Nachbarn widersprechen. Ein Zwang ist erst belegt, wenn ein zulässiger Plan vorliegt und die Suche alle Gegenpläne ausgeschlossen hat. [Originalartikel](https://doi.org/10.1016/0004-3702(80)90051-X) · [↑ 6.4](#beleg-6-4-suche) · [↑ 4](#beleg-4-verfahren-39)

<a name="quelle-matula"></a>**[9]** David W. Matula, George Marble und Joel D. Isaacson, *Graph Coloring Algorithms* (1972), S. 109–122, sowie David W. Matula und Leland L. Beck, *Smallest-Last Ordering and Clustering and Graph Coloring Algorithms* (1983), S. 417–427. Bei dieser Ordnung entfernt man schrittweise einen Knoten mit kleinstem verbliebenen Grad und färbt in umgekehrter Reihenfolge. EtuSchlopf prüft auf diese Weise, ob sich die modellierten Fingerplätze ohne Kantenkonflikt belegen lassen. [Matula, Marble und Isaacson](https://doi.org/10.1016/B978-1-4832-3187-7.50015-5) · [Matula und Beck](https://doi.org/10.1145/2402.322385) · [↑ 6.11](#beleg-6-11-ordnung) · [↑ 4](#beleg-4-verfahren-20)

<a name="quelle-pareto"></a>**[10]** Francis Ysidro Edgeworth, *Mathematical Psychics* (1881), S. 20–29, beschreibt die Kontraktkurve beim Tausch zwischen zwei Parteien. Vilfredo Pareto formuliert das Wohlfahrtskriterium im *Manuale di economia politica* (1906), Kapitel VI, § 33. EtuSchlopf überträgt den Vergleich auf musikalische Merkmale. Ein Kandidat dominiert einen anderen, wenn er in keinem Merkmal schlechter und in mindestens einem besser abschneidet. Auf der ersten Front können mehrere Kandidaten verbleiben. [Edgeworths Originalausgabe](https://socserv2.mcmaster.ca/~econ/ugcm/3ll3/edgeworth/mathpsychics.pdf) · [Paretos Originaltext, Kapitel VI](https://it.wikisource.org/wiki/Manuale_di_economia_politica_con_una_introduzione_alla_scienza_sociale/Capitolo_VI) · [↑ 6.6](#beleg-6-6-dominanz) · [↑ 4](#beleg-4-verfahren-16)

<a name="quelle-quadrate"></a>**[11]** Adrien-Marie Legendre, *Nouvelles méthodes pour la détermination des orbites des comètes* (1805), Anhang „Sur la méthode des moindres quarrés“, und Carl Friedrich Gauß, *Theoria motus corporum coelestium* (1809), untersuchen den Ausgleich von Beobachtungsfehlern durch Quadratsummen. In EtuSchlopf gehören Gewichte, diskrete Strafen und die Wahl der musikalischen Abstände zum Modell. [Legendre, Originalausgabe im BnF-Katalog](https://catalogue.bnf.fr/ark:/12148/cb30775990h) · [Gauß, Digitalisat](https://doi.org/10.3931/e-rara-522) · [↑ 6.8](#beleg-6-8-quadratsumme)

<a name="quelle-bellman"></a>**[12]** Richard Bellman, *On the Theory of Dynamic Programming* (1952), S. 716–719, und *Dynamic Programming* (1957). Der beste weitere Plan hängt vom erreichten Zustand ab. Welche Vorgeschichte EtuSchlopf im Registerzustand aufbewahren muss, ergibt sich aus den musikalischen Anschlussbedingungen. [Originalartikel](https://doi.org/10.1073/pnas.38.8.716) · [Monografie](https://press.princeton.edu/books/paperback/9780691146683/dynamic-programming) · [↑ 6.5](#beleg-6-5-haende) · [↑ 6.10](#beleg-6-10-rekurrenz) · [↑ 10.4](#beleg-10-4-zustand) · [↑ 4](#beleg-4-verfahren-12)

<a name="quelle-viterbi"></a>**[13]** Andrew J. Viterbi, *Error Bounds for Convolutional Codes and an Asymptotically Optimum Decoding Algorithm* (1967), S. 260–269. Ein früher Anwendungsfall der Pfadsuche in Zustandsfolgen. EtuSchlopf bewertet den Registerverlauf anhand von Lesbarkeitskosten. [Originalartikel](https://doi.org/10.1109/TIT.1967.1054010) · [↑ 6.10](#beleg-6-10-pfad)

<a name="quelle-parzen"></a>**[14]** **Kernglättung bei der Pulssuche.** Murray Rosenblatt, *Remarks on Some Nonparametric Estimates of a Density Function* (1956), und Emanuel Parzen, *On Estimation of a Probability Density Function and Mode* (1962). EtuSchlopf glättet Zeitspannen über zwei und über drei aufeinanderfolgende Einsatzintervalle mit Gauß-Kernen. Bei fester Bandbreite ist jede Kurve proportional zu einer Kerndichteschätzung. Die Auswahl des Pulses nach der schwächeren der beiden Kurven und die Prüfung in drei Aufnahmeabschnitten sind eigene Regeln. [Rosenblatt](https://doi.org/10.1214/aoms/1177728190) · [Parzen](https://doi.org/10.1214/aoms/1177704472) · [↑ 3.1](#beleg-3-1-pulssuche)

<a name="quelle-laplace"></a>**[15]** **Glättung bei der Auftaktbestimmung.** Pierre-Simon Laplace, *Essai philosophique sur les probabilités* (1814). Edwin B. Wilson gibt in *Probable Inference, the Law of Succession, and Statistical Inference* (1927), S. 210, die allgemeine Formel $(k+1)/(n+2)$ für $k$ Erfolge bei $n$ Beobachtungen an. EtuSchlopf verwendet diesen geglätteten Anteil, um Basswechsel an möglichen Taktpositionen zu vergleichen. So erhält jede Position rechnerisch einen zusätzlichen Wechsel und einen zusätzlichen unveränderten Übergang. [Laplaces Originalausgabe](https://www.e-rara.ch/zut/content/pagetext/1090777) · [Formel bei Wilson](https://jhanley.biostat.mcgill.ca/c607/ch08/wilson_jasa_1927.pdf) · [↑ 3.1](#beleg-3-1-auftakt)

<a name="kapitel-12-2"></a>
<a name="programmnachweise-und-integrität"></a>

### 12.2 Programmnachweise und Integrität

<a name="quelle-hoare"></a>**[16]** Robert W. Floyd, *Assigning Meanings to Programs* (1967), S. 19–32, und C. A. R. Hoare, *An Axiomatic Basis for Computer Programming* (1969), S. 576–580 und 583. Floyd verknüpft Programmpunkte mit Zusicherungen. Hoare gibt Regeln für Vor- und Nachbedingungen an. Diese Unterscheidung hilft beim Lesen der projektspezifischen Übergangsbedingungen. [Floyd](https://userweb.cs.txstate.edu/~rp31/papers/Floyd.pdf) · [Hoare](https://doi.org/10.1145/363235.363259) · [↑ 2.1](#beleg-2-1-bedingungen)

<a name="quelle-necula"></a>**[17]** George C. Necula, *Proof-Carrying Code* (1997), S. 106–119. Ein Empfänger prüft einen mitgelieferten Beweis gegen eine festgelegte Sicherheitspolitik. In EtuSchlopf ist die getrennte Prüfung eines mitgelieferten Übergangsbelegs der konzeptionelle Bezug. [Originalartikel](https://doi.org/10.1145/263699.263712) · [↑ 2.1](#beleg-2-1-pruefung)

<a name="quelle-koops"></a>**[18]** Wietze Koops, Daniel Le Berre, Magnus O. Myreen, Jakob Nordström, Andy Oertel, Yong Kiam Tan und Marc Vinyals, *Practically Feasible Proof Logging for Pseudo-Boolean Optimization* (CP 2025). Für die Kandidatensuche ist die Trennung zweier Nachweise relevant. Ein gültiger Notenplan belegt, dass die Bedingungen erfüllbar sind. Eine Behauptung über seine Optimalität erfordert einen zusätzlichen Beleg. [Originalarbeit](https://doi.org/10.4230/LIPIcs.CP.2025.21) · [↑ 10.2](#beleg-10-2-zertifikate)

<a name="quelle-flippo-sidorov"></a>**[19]** Maarten Flippo und Konstantin Sidorov (gleichberechtigte Erstautoren), Tip ten Brink, Clément Pit-Claudel und Emir Demirović, *Formally Verified Certification of Constraint Programming Proofs* (CP 2026). Vorbild für die Prüfung einer behaupteten Unlösbarkeit oder Optimalität im benannten Suchraum, etwa beim Ausschluss alternativer Stimmanschlüsse. [Originalarbeit](https://doi.org/10.4230/LIPIcs.CP.2026.24) · [↑ 10.2](#beleg-10-2-zertifikate)

<a name="quelle-metamorphische-tests"></a>**[20]** Tsong Yueh Chen, Shing-Chi Cheung und Siu Ming Yiu, *Metamorphic Testing: A New Approach for Generating Next Test Cases* (HKUST-CS98-01, 1998). Den Forschungsstand fassen Tsong Yueh Chen, Fei-Ching Kuo, Huai Liu, Pak-Lok Poon, Dave Towey, T. H. Tse und Zhi Quan Zhou in *Metamorphic Testing: A Review of Challenges and Opportunities* (ACM Computing Surveys, 2018) zusammen. Für die Projektprüfung lässt sich etwa die MIDI-Auflösung samt Tickpositionen verdoppeln und anschließend prüfen, ob die rationalen Notendauern erhalten bleiben. [Originalbericht](https://www.cse.ust.hk/faculty/scc/publ/CS98-01-metamorphictesting.pdf) · [Übersichtsarbeit](https://i.cs.hku.hk/~tse/Papers/2010s/hlmtCSUR.html) · [↑ 10.1](#beleg-10-1-test)

<a name="quelle-fnv"></a>**[21]** Glenn Fowler, Landon Curt Noll und Kiem-Phong Vo entwickelten FNV. RFC 9923 dokumentiert die Beiträge und den Unterschied zwischen FNV-1 und FNV-1a. EtuSchlopf verwendet FNV-1a für nichtkryptografische Fingerprints. [Beschreibung der Entwickler](https://www.isthe.com/chongo/tech/comp/fnv/index.html) · [RFC 9923, Abschnitte 2 und 7](https://www.rfc-editor.org/rfc/rfc9923.html#section-7) · [↑ 6.16](#beleg-6-16-hash) · [↑ 4](#beleg-4-verfahren-33)

<a name="quelle-nist"></a>**[22]** National Institute of Standards and Technology, *Secure Hash Standard*, FIPS PUB 180-4 (2015), Abschnitt 6.2. Der Standard spezifiziert SHA-256 für die kryptografische Bindung von Bytes. [Norm](https://doi.org/10.6028/NIST.FIPS.180-4) · [↑ 6.16](#beleg-6-16-hash) · [↑ 4](#beleg-4-verfahren-33)

<a name="kapitel-12-3"></a>
<a name="umbruch-audiomodell-und-spielbarkeitskontext"></a>

### 12.3 Umbruch, Audiomodell und Spielbarkeitskontext

<a name="quelle-knuth"></a>**[23]** Donald E. Knuth und Michael F. Plass, *Breaking Paragraphs into Lines* (1981), S. 1119–1184. Die Autoren vergleichen Umbruchstellen über einen ganzen Textabsatz hinweg. Im Notensatz treten Taktgrenzen, Systemhöhen und die Geometrie der Zeichen als eigene Bedingungen hinzu. [Originalartikel](https://doi.org/10.1002/spe.4380111102) · [↑ 2.2](#beleg-2-2-umbruch)

<a name="quelle-hegazy"></a>**[24]** Wael A. Hegazy und John S. Gourlay, *Optimal Line Breaking in Music*, Ohio State University, Forschungsbericht OSU-CISRC-8/87-TR33 (August 1987). Die Arbeit überträgt den globalen Umbruch auf die Verteilung musikalischer Abschnitte auf Notensysteme. EtuSchlopfs Kosten und Gleichstandsregeln stehen in Kapitel 6.13. [Bibliografischer Nachweis der University of Illinois](https://courses.grainger.illinois.edu/ece402/webECE402-Readings.pdf) · [Darstellung bei Renz, Abschnitt 4.5.2](https://tuprints.ulb.tu-darmstadt.de/265/1/kai_renz_diss.pdf) · [↑ 6.13](#beleg-6-13-systeme) · [↑ 4](#beleg-4-verfahren-26)

<a name="quelle-renz"></a>**[25]** Kai Renz, *Algorithms and Data Structures for a Music Notation System based on GUIDO Music Notation*, Dissertation, TU Darmstadt (2002), Abschnitte 4.5.2 und 4.5.3, ab S. 100 und 109. Renz erweitert den optimalen Systemumbruch um die Seitenfüllung. Sein Modell bietet einen fachlichen Vergleich für EtuSchlopfs gemeinsame Planung von Systemen und Seiten und für die Schlöpfchen-Formel. [Dissertation im Original](https://tuprints.ulb.tu-darmstadt.de/265/1/kai_renz_diss.pdf) · [↑ 2.2](#beleg-2-2-umbruch) · [↑ 6.13](#beleg-6-13-seiten) · [↑ 4](#beleg-4-verfahren-37)

<a name="quelle-lilypond"></a>**[26]** LilyPond-Projekt, *LilyPond Notation Reference 2.26*, Abschnitt *Page breaking* (2026). Das Handbuch zeigt, wie sich die Verteilung der Takte auf Systeme und der Systeme auf Seiten gemeinsam bewerten lässt. Das ist eine technische Referenz für EtuSchlopfs Umbruchplanung. Han-Wen Nienhuys und Jan Nieuwenhuizen sind die Hauptautoren des Gesamtprojekts. [Handbuch](https://lilypond.org/doc/v2.26/Documentation/notation/page-breaking) · [Projektmitwirkende](https://lilypond.org/doc/v2.26/Documentation/web/authors) · [↑ 10.3](#beleg-10-3-lilypond)

<a name="quelle-gould"></a>**[27]** Elaine Gould, *Behind Bars: The Definitive Guide to Music Notation*, Faber Music (2011), S. 29. Gould erläutert die Platzierung einer Oktavlinie über ein ganzes System und ihre Orientierungsfunktion beim Lesen. Darauf bezieht sich EtuSchlopfs Vertrag zur Darstellung von Oktavierungszeichen in Kapitel 6.10. [Originalseite in der Verlagsleseprobe](https://www.behindbarsnotation.co.uk/contents/sample_pages.pdf#page=4) · [↑ 6.10](#beleg-6-10-oktavlinie)

<a name="quelle-dixon"></a>**[28]** **Tempo aus Anschlagsabständen.** Simon Dixon, *Automatic Extraction of Tempo and Beat From Expressive Performances* (2001). Dixon leitet aus den Abständen rhythmischer Ereignisse mehrere Tempohypothesen ab. Der WAV-Audit von EtuSchlopf zählt dazu skalierte Anschlagsabstände in Zeitklassen und stimmt über die Pulsphase ab. Diese Abstimmung ist projektspezifisch. [Originalarbeit](https://doi.org/10.1076/jnmr.30.1.39.7119) · [↑ 6.12](#beleg-6-12-puls) · [↑ 4](#beleg-4-verfahren-22)

<a name="quelle-tukey"></a>**[29]** **Gleitender Dreiermedian.** John W. Tukey, *Exploratory Data Analysis* (1977), Kapitel 7A „Medians of 3“, S. 210. Bei mindestens vier Stützstellen glättet der WAV-Audit die inneren Zeitversätze in einem Durchgang. Jeder neue innere Wert ist der Median aus seinem bisherigen Wert und den beiden Nachbarn. Die beiden Endpunkte bleiben erhalten. [Buch und Inhaltsverzeichnis](https://openlibrary.org/books/OL4877620M/Exploratory_data_analysis) · [↑ 6.12](#beleg-6-12-median)

<a name="quelle-goertzel"></a>**[30]** Gerald Goertzel, *An Algorithm for the Evaluation of Finite Trigonometric Series* (1958), S. 34–35. Die Rekurrenz ermöglicht die gezielte Auswertung einzelner Frequenzen aus den Samples eines Fensters. [Originalartikel](https://doi.org/10.2307/2310304) · [↑ 6.12](#beleg-6-12-rekurrenz) · [↑ 4](#beleg-4-verfahren-24)

<a name="quelle-sysel"></a>**[31]** **Spektralmessung zwischen DFT-Frequenzpunkten.** Petr Sysel und Pavel Rajmic, *Goertzel algorithm generalized to non-integer multiples of fundamental frequency* (2012). Die Arbeit behandelt die gezielte Spektralauswertung bei frei gewählten Frequenzen. Die WAV-Probe setzt die Frequenz jeder Klaviertaste direkt in die Goertzel-Rekurrenz ein und wertet das durch das Quadrat der Fensterlänge normierte Betragsquadrat aus. [Originalarbeit](https://doi.org/10.1186/1687-6180-2012-56) · [↑ 6.12](#beleg-6-12-frequenz)

<a name="quelle-basic"></a>**[32]** Rachel M. Bittner, Juan José Bosch, David Rubinstein, Gabriel Meseguer-Brocal und Sebastian Ewert, *A Lightweight Instrument-Agnostic Model for Polyphonic Note Transcription and Multipitch Estimation* (ICASSP 2022). EtuSchlopf verwendet Basic Pitch als externes Modell zur WAV-Analyse. Der Sensor liefert Beobachtungen für den Vergleich. [Autorenfassung](https://arxiv.org/abs/2203.09893) · [Einbindung und Grenzen](https://github.com/Funcry241/EtuSchlopf/blob/a4ed96c401ed2ab133a91806de5996e1332a7bb0/docs/RESEARCH_CONTEXT.md) · [↑ 6.12](#beleg-6-12-basic-pitch) · [↑ 4](#beleg-4-verfahren-25)

<a name="quelle-turner"></a>**[33]** Craig Turner, Justine Pelletier, Robin Mailly, Luis Angel Rivera, Fabien Dal Maso, Mickaël Begon und Felipe Verdugo, „An alternative 6-inch octave keyboard reduces forearm muscle activation level and improves finger postures in expert pianists with smaller hand spans“, *Applied Ergonomics* 133 (2026, online 2025), Artikel 104709. Die Studie untersucht Muskelaktivität und Fingerhaltung bei kleiner Handspanne auf zwei Klaviaturgrößen. Sie liefert empirischen Kontext zur Instrumentengeometrie in Kapitel 2.3. [Publikation](https://doi.org/10.1016/j.apergo.2025.104709) · [↑ 2.3](#beleg-2-3-handspanne) · [↑ 6.5](#beleg-6-5-ergonomie)

<a name="quelle-chi"></a>**[34]** Ju-Yang Chi, Mark Halaki, Erica Booker, Rhonda Boyle und Bronwen J. Ackermann, „Interaction between hand span and different sizes of keyboards on EMG activity in pianists: An observational study“, *Applied Ergonomics* 97 (2021), Artikel 103518. Die Beobachtungsstudie untersucht das Zusammenspiel von Handspanne und Klaviaturgröße anhand gemessener Muskelaktivität. EtuSchlopfs Spielbarkeitsmodell setzt seine eigenen Bedingungen für die jeweilige Passage. [Publikation](https://doi.org/10.1016/j.apergo.2021.103518) · [↑ 2.3](#beleg-2-3-handspanne) · [↑ 6.5](#beleg-6-5-ergonomie)

<a name="kapitel-12-4"></a>

### 12.4 Forschung zu Musiktranskription und Notensatz

<a name="quelle-rubato"></a>**[35]** Nazif Can Tamer, Victoria Ebert, Guang Yang und Noah A. Smith, *Rubato: Transcribing Piano Music with Timestamps* (Preprint 2026). Das Modell gewinnt Notation mit Aufführungszeitstempeln aus Audio. Diese Darstellung ist ein Vergleich für EtuSchlopfs Zuordnung gespielter Zeitpunkte zu erschlossenen Notenpositionen. [Originalarbeit](https://arxiv.org/abs/2605.24291) · [↑ 3.1](#beleg-3-1-auffuehrungszeit)

<a name="quelle-nakamura-yoshii-dixon"></a>**[36]** Eita Nakamura, Kazuyoshi Yoshii und Simon Dixon, *Note Value Recognition for Piano Transcription Using Markov Random Fields* (IEEE/ACM TASLP 2017). Das Modell schätzt notierte Dauern aus Aufführungsdaten und dem mehrstimmigen Kontext. Damit bietet es einen Vergleich für EtuSchlopfs Entscheidung, welchen Notenwert ein real gespielter Anschlag erhält. [Originalarbeit](https://webspace.eecs.qmul.ac.uk/s.e.dixon/pub/2017/NakamuraYoshiiDixon-TASLP2017.pdf) · [↑ 10.1](#beleg-10-1-dauer) · [↑ 3.2](#beleg-3-2-notenwert)

<a name="quelle-cluster-and-separate"></a>**[37]** Francesco Foscarin und Emmanouil Karystinaios (gleichberechtigte Erstautoren), Eita Nakamura und Gerhard Widmer, *Cluster and Separate: a GNN Approach to Voice and Staff Prediction for Score Engraving* (ISMIR 2024). Für EtuSchlopfs Stimmführung liefert die Arbeit getrennte Kriterien für Akkordgruppen, Stimmfortsetzungen und die Zugehörigkeit zum Notensystem, auch bei systemübergreifenden Stimmen. [Originalarbeit](https://arxiv.org/pdf/2407.21030) · [↑ 10.2](#beleg-10-2-stimmen)

<a name="quelle-engravinggnn"></a>**[38]** Emmanouil Karystinaios und Francesco Foscarin (gleichberechtigte Erstautoren) sowie Gerhard Widmer, *EngravingGNN: A Hybrid Graph Neural Network for End-to-End Piano Score Engraving* (TENOR 2025). Die gemeinsame Vorhersage von Stimmen, Systemen, Hälsen und Schlüsseln liefert einen Vergleich für gekoppelte Satzentscheidungen in EtuSchlopf. [Originalarbeit](https://www.tenor-conference.org/proceedings/2025/06_TENOR2025_Emmanouil_Karystinaios.pdf) · [↑ 10.2](#beleg-10-2-satz)

<a name="quelle-bouquillard-jacquemard"></a>**[39]** Augustin Bouquillard und Florent Jacquemard, *Engraving Oriented Joint Estimation of Pitch Spelling and Local and Global Keys* (TENOR 2024). Die gemeinsame Schätzung von Tonbuchstabierung und Tonarten bietet einen Vergleich für die Wahl enharmonischer Schreibweisen bei wechselndem lokalem Tonartkontext. [Originalarbeit](https://www.tenor-conference.org/proceedings/2024/14_TENOR2024_Bouquillard.pdf) · [↑ 6.9](#beleg-6-9-tonart)

<a name="quelle-beyer-dai"></a>**[40]** Tim Beyer und Angela Dai, *End-to-End Piano Performance-MIDI to Score Conversion with Transformers* (ISMIR 2024). Die direkte Übersetzung einer Klavieraufführung aus MIDI in Notenschrift ist ein möglicher Vergleich für die Gesamtausgabe von EtuSchlopf. [Originalarbeit](https://zenodo.org/record/14877339/files/000033.pdf) · [↑ 10.1](#beleg-10-1-transkription)

<a name="kapitel-12-5"></a>

### 12.5 Arbeiten aus der OpenAI-Mathematiksammlung

<a name="quelle-openai-113"></a>**[41]** OpenAI, *A Fully Polynomial Randomized Approximation Scheme for Perfect Matchings in General Graphs* (23. September 2026, Familie 113). Die Arbeit approximiert die Anzahl perfekter Matchings. Für die Stimmführung ist das Zählen möglicher Zuordnungen an einer Zeitgrenze von der musikalischen Bewertung ganzer Stimmverläufe zu unterscheiden. [Manuskript](https://github.com/openai/math/tree/main/preprints/A-Fully-Polynomial-Randomized-Approximation-Scheme-for-Perfect-Matchings-in-General-Graphs-September-23-2026) · [Formalisierte Aussage](https://github.com/openai/math/blob/main/lean/docs/113.md) · [↑ 10.2](#beleg-10-2-matching)

<a name="quelle-openai-130"></a>**[42]** OpenAI, *Finite tensor savings and exact Fourier circuits* und *An explicit power saving for the exact discrete Fourier transform* (beide 25. September 2026, Familie 130). Die erste Arbeit behandelt exakte Fourier-Schaltungen für eine unbeschränkte Teilfolge von Längen, die zweite ein Verfahren für jede positive Länge mit exakter komplexer Arithmetik. Für EtuSchlopfs WAV-Analyse wäre die numerische Abweichung gegenüber Goertzel an denselben Frequenzen und Fenstern zu prüfen. [Finite tensor savings and exact Fourier circuits](https://github.com/openai/math/tree/main/preprints/Finite-tensor-savings-and-exact-Fourier-circuits-September-25-2026) · [An explicit power saving for the exact discrete Fourier transform](https://github.com/openai/math/tree/main/preprints/An-explicit-power-saving-for-the-exact-discrete-Fourier-transform-September-25-2026) · [Formalisierte Aussagen](https://github.com/openai/math/blob/main/lean/docs/130.md) · [↑ 6.12](#beleg-6-12-fourier)

<a name="kapitel-12-6"></a>

### 12.6 Datensatz und Projektnachweise

<a name="quelle-goebl"></a>**[43]** Werner Goebl, *The Vienna 4×22 Piano Corpus*, Version 1.0 (31. Januar 2017), mdw – Universität für Musik und darstellende Kunst Wien. Zu den Aufnahmen gehören Aufführungs-MIDI und Zuordnungen zur Partitur. Die verwendeten Einspielungen, Bearbeitungen und verfügbaren Angaben zu Interpretation und Annotation sind je Stück nachgewiesen. [Aufnahmen und Zuordnungsdateien](https://repo.mdw.ac.at/projects/IWK/the_vienna_4x22_piano_corpus/) · [Katalog der mdw, DOI 10.21939/4X22](https://datasets.mdw.ac.at/datasets/dataset/98ea25fa-2468-43ff-929b-3c926e163583?view=full) · [Aufnahmen und Mitwirkende](examples/README.md) · [↑ 3.3](#beleg-3-3-korpus)

<a name="quelle-zeit"></a>**[44]** EtuSchlopf, *Gebundene Notendauer und Quellzeit*. Der MIDI-Import bindet die Ausgabe von Fragmenten und Haltefortsetzungen an den ursprünglichen Anschlag. [Fragmentprüfung](../src/midi_seed/bound_duration.rs) · [Zeitlich belegte Oberstimme](selector_derivation_contract_timed_held_upper_voice_implementation.md) · [↑ 3.3](#beleg-3-3-fragment) · [↑ 7](#beleg-7-zeit) · [↑ 4](#beleg-4-verfahren-35)

<a name="quelle-lokal"></a>**[45]** EtuSchlopf, *Lokale Notationsentscheidungen*. Die Implementierungsverträge legen fest, wie das Programm sichtbare Stimmen, gemessene Pausenintervalle und Notenhälse am Einsatz behandelt. [Lokale Entscheidungen](selector_derivation_contract_final_local_notation_owners.md) · [Pausenintervalle](selector_derivation_contract_final_local_rest_intervals.md) · [↑ 5](#beleg-5-notation)

<a name="quelle-bilanzen"></a>**[46]** EtuSchlopf, *Materialbilanz und sichtbarer Notenerhalt*. Der Bericht zählt Quelltöne, geschriebene Ereignisse und sichtbare Köpfe jeweils in ihrer eigenen Grundgesamtheit. [Bericht im Quellcode](../src/audit_only/material_conservation.rs) · [↑ 6.1](#beleg-6-1-bilanz) · [↑ 4](#beleg-4-verfahren-3)

<a name="quelle-beams"></a>**[47]** EtuSchlopf, *Ursprüngliche Gegenstimmen und verbundene Primärbalkenpaare*. Die Rücklesung identifiziert die beiden Endnoten jeder Verbindung vor und nach einem Stimmenwechsel. [Rücklesung](../src/structural_write_authority/primary_beam_pair_readback.rs) · [↑ 6.3](#beleg-6-3-balken)

<a name="quelle-speicher"></a><a name="quelle-notenbeispiele"></a>**[48]** EtuSchlopf, *Notenbeispiele und Druckquellen*. [Galerie](examples/README.md#notenbilder) · [Druckquellennachweis](evidence/r2281/README.md) · [↑ 6.15](#beleg-6-15-speicher) · [↑ 4](#beleg-4-verfahren-38)

<a name="kapitel-12-7"></a>

### 12.7 Stimmenordnung, Abstände und Druckgeometrie

<a name="quelle-mirsky"></a>**[49]** Leon Mirsky, *A Dual of Dilworth’s Decomposition Theorem* (1971), S. 876–877. In einer endlichen teilweise geordneten Menge entspricht die Länge der längsten Kette der kleinsten Zahl von Antiketten, die sie zerlegen. EtuSchlopf stuft Akkorde nach der längsten Folge höher liegender Akkorde ein. [Originalartikel](https://doi.org/10.2307/2316481) · [↑ 6.2](#beleg-6-2-ordnung)

<a name="quelle-bellman-wege"></a>**[50]** Richard Bellman, *On a Routing Problem* (1958), S. 87–90. Bellman bestimmt günstigste Wege durch wiederholte Verbesserung. EtuSchlopf verwendet die Rechnung mit umgekehrtem Vorzeichen für die längsten Wege im Graphen der Abstandsbedingungen. [Originalartikel](https://doi.org/10.1090/qam/102435) · [↑ 6.23](#beleg-6-23-wege)

<a name="quelle-land-doig"></a>**[51]** Ailsa H. Land und Alison G. Doig, *An Automatic Method of Solving Discrete Programming Problems* (1960), S. 497–520. Die Arbeit löst Optimierungsaufgaben mit ganzzahligen Größen durch Fallunterscheidung und Schranken. EtuSchlopf unterscheidet, welcher von zwei Akkorden links steht. [Originalartikel](https://www.jstor.org/stable/1910129) · [↑ 6.23](#beleg-6-23-verzweigung)

<a name="quelle-gourlay"></a>**[52]** John S. Gourlay, *Spacing a Line of Music*, Ohio State University, Forschungsbericht OSU-CISRC-10/87-TR35 (1987). Der Bericht behandelt die waagerechte Verteilung der Zeichen in einer Notenzeile. Die Abstandsfunktion in Kapitel 6.22 ist projektspezifisch. Eine Einordnung gibt die Dissertation von Renz. [Dissertation](https://tuprints.ulb.tu-darmstadt.de/265/1/kai_renz_diss.pdf) · [↑ 6.22](#beleg-6-22-abstand)

<a name="quelle-farouki"></a>**[53]** Rida T. Farouki, *The Bernstein Polynomial Basis: A Centennial Retrospective* (2012), S. 379–419. Der Überblick führt von Bernsteins Beweis zu den Kurven des rechnergestützten Entwurfs. EtuSchlopf nutzt die nichtnegativen Gewichte dieser Darstellung für sichere Hüllen um Notenzeichen. [Originalartikel](https://doi.org/10.1016/j.cagd.2012.03.001) · [↑ 6.25](#beleg-6-25-bernstein)

<a name="quelle-shewchuk"></a>**[54]** Jonathan Richard Shewchuk, *Adaptive Precision Floating-Point Arithmetic and Fast Robust Geometric Predicates* (1997), S. 305–363. Die Arbeit entwickelt exakte Rechenverfahren mit Gleitkommazahlen für geometrische Entscheidungen. EtuSchlopf bestimmt damit das Vorzeichen einer Abstandsreserve. [Originalartikel](https://doi.org/10.1007/PL00009321) · [↑ 6.26](#beleg-6-26-summe)

<a name="fermate"></a>

<details>
<summary>Am Rand des Rechenblatts</summary>

**B – A – C – H.** Auf der mittleren Linie im Violinschlüssel sitzt das H. Das Be macht beim ersten Ton ein B daraus. Beim letzten hebt das Auflösungszeichen das Be wieder auf.

Der Otter schreibt die drei Tonschritte in Halbtönen darunter: **−1, +3, −1**. Spiel sie von einem beliebigen anderen Ton aus. Die kleine Melodie zieht mit, der Name bleibt hier. [Unter der Klavierbank liegt noch etwas.](../README.md#fermate)

</details>

<details>
<summary>Die Maus faltet einen Takt</summary>

Auf einem Papierstreifen liegt ein Viervierteltakt. Die Maus faltet ihn dreimal in der Mitte und streicht ihn wieder glatt. Der Dachs tippt mit der Pfote von Feld zu Feld. Acht gleich lange Felder, acht Achtel, und kein einziges Mal musste er bis acht falten.

</details>
