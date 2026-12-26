# Mathematik in EtuSchlopf · Notenbeispiele

Diese Seite erklärt die Verfahren an der veröffentlichten Galerie. Den eigenen Notensatz des aktuellen Programms beschreibt die [Mathematik-Seite](MATHEMATIK.md#kapitel-6-22).


## Vergleich r2281

Die [neue Galerie](examples/README.md#notenbilder) zeigt den Stand r2281. Bei gleicher Tonhöhe, gleichem Einsatz und gleicher Dauer kann sich die gedruckte Stimmenzuordnung unterscheiden. Am [Beispiel von Chopin](community/Clavio-r2281.md) lassen sich Melodie und Begleitung getrennt verfolgen. Bei Schubert stehen die sieben nur zur Wiedergabe markierten Anschläge außerhalb der 323 notierten Einsätze. [Prüfbedingungen und Grenzen](evidence/r2281/README.md)

<a name="lesen-r2281"></a>

### Chopin · Warum bleibt diese Pause stehen?

[Notenblatt p02](examples/chopin-op10-no3-p02-r2281.pdf) · [Druckquelle](examples/chopin-op10-no3-p02-r2281.render.musicxml) · [Frühere und heutige Fassung](community/Clavio-r2281.md)

![Chopin, sechster voller Takt im Vergleich](images/Chopin-Melodie-r2005-r2280.png)

Das Bild vergleicht r2005 mit r2280. Der Druck von r2281 ist an dieser Stelle und auf allen übrigen Seiten bytegleich mit r2280. Die Bildquelle und die Lizenz der Einspielung stehen im [Vergleich](community/Clavio-r2281.md).

Der sechste volle Takt ist wegen des Auftakts das siebte Taktelement der Datei. Im oberen System enthalten Stimme 1 und Stimme 3 jeweils acht Sechzehntel mit entgegengesetzten Halsrichtungen. Mit 96 Einheiten pro Viertel füllt jede Stimme für sich den ganzen 2/4-Takt aus. Es gilt $8\cdot24=192$.

Unten in Stimme 2 läuft die Zeit anders. Die Zahlen beginnen am linken Taktstrich bei null.

| Vorgang in der Druckquelle | Beginn | Ende |
| --- | ---: | ---: |
| Zeitvorschub durch `forward` | 0 | 24 |
| Achtel | 24 | 72 |
| Sechzehntel | 72 | 96 |
| Sechzehntelpause | 96 | 120 |
| Punktierte Achtel | 120 | 192 |

Die Pause beginnt genau auf Schlag zwei. Die nächste Note folgt eine Sechzehntel später. Schon **vor** der Pause hat diese Stimme zwei Töne gespielt. Deshalb darf die [Regel für führende Pausen](MATHEMATIK-TECHNIK.md#druck-r2281) hier nicht greifen. Ob ein Pianist den Einsatz auch ohne Pause lesen könnte, ist eine andere Frage.

### Schubert · Drei Vorschläge und ein voller Takt

[Notenblatt](examples/schubert-d783-no15-p18-r2281.pdf) · [Druckquelle](examples/schubert-d783-no15-p18-r2281.render.musicxml)

Im vierten vollen Takt stehen in der Oberstimme drei Vorschläge vor dem Des. In der Druckquelle haben diese drei Noten ein `grace`-Element und keine eigene metrische Dauer. Die halbe Note und die folgende Viertel belegen zusammen $192+96=288$ Einheiten. Das füllt den 3/4-Takt. Die Vorschläge kosten beim Spielen Zeit, auch wenn sie in dieser Summe nicht mitzählen.

<a name="messung-r2281"></a>

### Was hat der Druck bei den 16 Stücken geändert?

Die letzten drei Spalten lesen die Zähler `Einsatzpausen`, `Pausenlage` und `Kopfversatz` aus den Linux-Druckberichten von r2281. Gezählt werden weggelassene Pausenzeichen, verschobene Pausenzeichen und nachträglich zusammengerückte Anschläge. Die letzte Zahl gibt also **keine Zahl verbleibender Fehler** an.

| Partitur | Seiten | Weggelassen | Verschoben | Zusammengerückt |
| --- | ---: | ---: | ---: | ---: |
| [Bach BWV 847](examples/bwv847-fuge-r2281.pdf) | 4 | 0 | 3 | 0 |
| [Chopin p01](examples/chopin-op10-no3-p01-r2281.pdf) | 2 | 3 | 0 | 0 |
| [Chopin p02](examples/chopin-op10-no3-p02-r2281.pdf) | 2 | 6 | 0 | 1 |
| [Mozart p01](examples/mozart-k331-p01-r2281.pdf) | 2 | 2 | 4 | 0 |
| [Schubert p18](examples/schubert-d783-no15-p18-r2281.pdf) | 1 | 0 | 0 | 0 |
| [Etüde Nr. 1](examples/etude-1-r2281.pdf) | 3 | 0 | 1 | 0 |
| [Etüde Nr. 2](examples/etude-2-r2281.pdf) | 5 | 0 | 1 | 1 |
| [Etüde Nr. 3](examples/etude-3-r2281.pdf) | 4 | 0 | 1 | 0 |
| [Etüde Nr. 4](examples/etude-4-r2281.pdf) | 6 | 0 | 3 | 1 |
| [Etüde Nr. 5](examples/etude-5-r2281.pdf) | 8 | 0 | 5 | 0 |
| [Etüde Nr. 6](examples/etude-6-r2281.pdf) | 8 | 0 | 4 | 0 |
| [Etüde Nr. 7](examples/etude-7-r2281.pdf) | 13 | 3 | 5 | 0 |
| [Etüde Nr. 8](examples/etude-8-r2281.pdf) | 8 | 0 | 7 | 0 |
| [Etüde Nr. 9](examples/etude-9-r2281.pdf) | 7 | 1 | 7 | 0 |
| [Etüde Nr. 10](examples/etude-10-r2281.pdf) | 7 | 0 | 1 | 0 |
| [Mendelssohn op. 19 Nr. 1](examples/mendelssohn-op19-no1-r2281.pdf) | 6 | 0 | 2 | 0 |
| **Gesamt** | **86** | **15** | **44** | **3** |

Die drei Schritte ändern die Zeichnung. Ihre Zähler lassen sich nicht durch bloßes Zählen der MusicXML-Pausen rekonstruieren. [Formeln und Quellcode](MATHEMATIK-TECHNIK.md#druck-r2281) · [Prüfung unter Windows und Linux](evidence/r2281/README.md)

### Frühere Messungen

Die nachfolgenden Detailmessungen und ihre verlinkten Notenbeispiele bleiben beim jeweils untersuchten Stand.

<a name="klickprobe"></a>
**Frühere Prüfung der Klickzeit** · Für die Klickzeit werden zusätzlich sieben MIDI-Fassungen eines 24-Takte-Ausschnitts geprüft. Exakte Zeiten und ein gemeinsamer Versatz von 29 Ticks ergeben dieselben 527 Einsätze und Dauern. Bei zehn Prozent kürzeren Tönen sowie in den angenommenen Varianten mit 10 und 20 ms Streuung bleibt ein langer Ton mehrdeutig. Die zweite 20-ms-Fassung und die Temposchwankung enden ohne Druck.

Die Galerie zeigt zu jeder Partitur das PDF und seine Druckquelle. [Notengalerie](examples/README.md#notenbilder) · [Notennachweis](evidence/r2281/README.md)

<a name="wie-die-aussagen-zu-lesen-sind"></a>
<a name="prüfstände-und-verbleibende-grenzen"></a>
<a name="veröffentlichte-einzelbelege"></a>
<a name="historischer-vollkorpuslauf-r1683"></a>
<a name="eröffnungstempo-und-ausführungsaudit-im-vollkorpus-r2115"></a>

## Notenbeispiele

Die folgende Tabelle verweist auf die ältere Galerie r2272. Die [aktuellen Beispiele](#lesen-r2281) stehen oben.

| Stück | Was im Notenbild steht | Musikalische Erklärung |
| --- | --- | --- |
| Mozart, KV 331, Andante grazioso | Über dem ersten System steht die punktierte Viertel mit „ca. 43“. Der Takt ist 6/8. | Eine punktierte Viertel umfasst drei Achtel. Die rund 64,39 Viertel pro Minute der Wiedergabe ergeben auf dieser Zählzeit $64{,}39 / 1{,}5 \approx 42{,}93$, gerundet 43. [Mozart, Seite 1](examples/mozart-k331-p01-r2272.pdf) |
| Chopin, Etüde op. 10 Nr. 3, Einspielung p02 | In Takt 12 richtet sich die Sechzehntelpause im Bass nach den flankierenden Noten. | Die gezeichneten Konturen der Pause und der Nachbarzeichen lassen sich getrennt verfolgen, auch wenn ihre umschließenden Rechtecke überlappen. Für die verankerte Lage verlangt die Regel mindestens 0,50 Notenlinienabstände. [Chopin, Takt 12](examples/chopin-op10-no3-p02-r2272.pdf) |
| Schubert, Deutscher Tanz As-Dur D. 783 Nr. 15 | Die sechs Klaviersysteme stehen auf einer Seite. | Die im Abstandsnachweis gemessene kleinste Reserve beträgt 4,418 Notenlinienabstände zwischen aufeinanderfolgenden Klaviersystemen und 2,147 innerhalb eines Klaviersystems. [Abstandsnachweis](https://github.com/Funcry241/EtuSchlopf/blob/074046df10ff480c31b79bede2eab86890762f52/docs/MATHEMATIK-VOLLKORPUS.md#notenbeispiele) · [Schuberts Notenseite](examples/schubert-d783-no15-p18-r2272.pdf) |

<a name="windows-abnahme-r2121-und-vergleich-mit-r2125"></a>

### Schuberts Seitensatz

Schuberts Seite lässt Platz für Bögen und Dynamikzeichen zwischen den Notenzeilen jedes Klaviersystems. Der Abstand zum nächsten System wird zwischen den äußersten Zeichen beider Gruppen bestimmt. [Bedingungen für den Seitensatz](MATHEMATIK.md#kapitel-2-2) · [Notenseite](examples/schubert-d783-no15-p18-r2272.pdf)

## Vom Anschlag zur geschriebenen Dauer

### Das Zeitraster einer freien Einspielung

Im Notenraster entsprechen 96 Einheiten einer Viertelnote. Setzen zwei benachbarte Anschlaggruppen bei $t_a$ und $t_b$ ein, stehen ihnen die gewählten Rasterpositionen $q_a$ und $q_b$ gegenüber. Für das Loslassen einer Taste zum Zeitpunkt $r$ dazwischen gilt die lineare Abbildung

```math
q(r)=q_a+(q_b-q_a)\frac{r-t_a}{t_b-t_a},\qquad t_a\le r\le t_b.
```

Beim Staccato endet der Tastendruck oft vor dem geschriebenen Notenwert. Für die Dauer zählen deshalb auch folgende Einsätze, wiederkehrende rhythmische Muster und die Enden der anderen Töne desselben Akkords.

### Folgeeinsatz oder Akkordende

Für einen Anschlag $i$ bewertet $c_{ij}$ den möglichen Folgeeinsatz $j$ nach Artikulation, Tonhöhenabstand und Notierbarkeit. Eine eigene Endposition ist ebenfalls möglich. Jeder Anschlag bekommt einen Abschluss, und jeder wirkliche Folgeeinsatz kann höchstens einer Vorgängernote zugeordnet werden.

```math
\min_x \sum_{i,j}c_{ij}x_{ij},\qquad
x_{ij}\in\{0,1\},\quad \sum_jx_{ij}=1,\quad \sum_ix_{ij}\le1.
```

Ein anderer Ton des Akkords kann das gemeinsame Ende belegen. Bei Anschlagszeiten $t_k$ und Loslasszeiten $r_i,r_j$ muss ein solches Paar innerhalb der Streuung $w$ zusammen enden.

```math
w=\max_k t_k-\min_k t_k,\qquad
r_i,r_j>\max_k t_k,\qquad |r_i-r_j|\le w.
```

Die passenden Akkordpartner müssen auf dasselbe geschriebene Ende führen. Wird die Taste vorher erneut angeschlagen, endet dort die Möglichkeit einer ununterbrochenen Fortsetzung.

### Ein Quellton über mehrere geschriebene Fragmente

Dauert ein Ton von $a$ bis $b$, können mehrere geschriebene Noten zu diesem einen Anschlag gehören. Für ihre Anfänge $s_k$ und Enden $e_k$ gilt

```math
s_1=a,\qquad e_m=b,\qquad s_k<e_k,\qquad e_k=s_{k+1}\quad(1\le k<m).
```

Der erste Kopf trägt den Anschlag. Jeder folgende Kopf bewahrt seine Tonhöhe und schließt mit einem Haltebogen an. Für eine Taktgrenze $b$ zwischen Einsatz $t$ und Ende $e$ ergibt sich

```math
[t,e)=[t,b)\cup[b,e),\qquad e-t=(b-t)+(e-b).
```

Im Auftakt von Schuberts Tanz verbindet der Bogen eine Viertel mit einer punktierten Viertel im Folgetakt. Zusammen belegen beide Fragmente $96+144=240$ Einheiten. [Schuberts Auftakt](examples/schubert-d783-no15-p18-r2272.pdf)

<a name="quellzeit-pausen-und-balken-in-r1938"></a>
<a name="stimmfortsetzungen-im-vollkorpus-r1961"></a>

## Lokale Entscheidungen zu Pausen und Stimmen

### Wo eine Stimme pausiert

Sei $M$ das metrische Zeitfenster einer Stimme, $V$ ihre bereits sichtbare Belegung in der betrachteten Notenzeile und $I_j$ ihre klingenden Intervalle über beide Notenzeilen. Die zusammenhängenden Teile der folgenden Menge sind mögliche Pausenintervalle.

```math
M \setminus \left(V \cup \bigcup_j I_j\right).
```

Eine Pause muss sich mit ihrem Anfang und Ende exakt im Takt notieren lassen. Ein über die Notenzeile wechselnder, weiterhin klingender Ton belegt die Zeit seiner Stimme auch dort. Erst nach der zeitlichen Zuordnung stellt sich die Frage nach der Höhe der Pausenglyphe. Für eine gebundene Innenpause prüft EtuSchlopf den freien Abstand zu den gezeichneten Nachbarzeichen in der endgültigen Drucklage. [Regeln für Innenpausen](MATHEMATIK.md#kapitel-6-19) · [Abstände in der Partitur](MATHEMATIK.md#kapitel-6-21)

### Intervalle und Stimmenbedarf

Ein geschriebenes Ereignis mit Einsatz $t$ und Dauer $d$ belegt das halboffene Intervall $[t,t+d)$. An derselben Zeitgrenze kann eine Note enden und die nächste beginnen. Im vereinfachten Intervallmodell werden identische Einsätze und Dauern innerhalb einer Notenzeile und eines Takts zusammengefasst. Für den entstehenden Intervallgraphen gilt

```math
\chi(G)=\omega(G).
```

Die maximale Anzahl gleichzeitig überlappender Intervalle entspricht der minimal nötigen Zahl von Farben. Bei der musikalischen Stimmzuordnung kommen die Zugehörigkeit zu Akkorden und Balkengruppen sowie die Fortsetzungen über Taktgrenzen hinzu.

### Welche Balkenpaare bleiben erhalten?

Bei zwei Lesarten einer Passage seien $R$ und $V$ die Mengen der verbundenen ursprünglichen Primärbalkenpaare. Jedes Paar wird über seine beiden Noten identifiziert. $R\cap V$ enthält die gemeinsamen Anschlüsse, $V\setminus R$ die hinzugekommenen und $R\setminus V$ die fehlenden. So lässt sich auch bei gleicher Gesamtzahl feststellen, ob zum Beispiel die Verbindung zwischen zwei bestimmten Achteln erhalten ist. [Balkenpaare in der Notenausgabe](../src/structural_write_authority/primary_beam_pair_readback.rs)

### Welche Stimmfortsetzung ist erzwungen?

Drei Linien A, B und C treffen auf drei mögliche Fortsetzungen X, Y und Z. Wenn jede Linie genau eine Fortsetzung braucht und für B und C nur Y und Z zulässig sind, muss A nach X weitergehen. B kann Y oder Z übernehmen. Sei $P$ die Menge der zulässigen vollständigen Stimmpläne und $E(p)$ die Menge der in Plan $p$ realisierten Anschlüsse. Dann gilt

```math
e\text{ ist im Modell erzwungen}\quad\Longleftrightarrow\quad P\ne\varnothing\ \land\ \forall p\in P:\ e\in E(p).
```

Auch eine gehaltene Note, eine Pause oder eine über die Passage hinausführende Balkengruppe kann einen Anschluss festlegen. Fehlt ein zulässiger vollständiger Plan, lässt sich aus dieser Bedingung keine einzelne Stimmfortsetzung ableiten.

<a name="verfahrensfamilien-im-aktuellen-quellstand"></a>
<a name="mathematische-und-algorithmische-grundlagen"></a>
<a name="projektion-und-integrität"></a>

## Zentrale Formeln und ihre Beweisgrenzen

### Bilanz, Identität und Sichtbarkeit

```math
N_{\mathrm{Quelle}}=N_{\mathrm{aktiv}}+N_{\mathrm{inaktiv}},\qquad
N_{\mathrm{aktiv}}=N_{\mathrm{sichtbar}}+N_{\mathrm{verborgen}}.
```

Die erste Bilanz bezieht sich auf Quellereignisse, die zweite auf die aktiven Ereignisse und ihre Sichtbarkeit. Für den Nachweis, *welcher* Ton erhalten ist, müssen zusätzlich der konkrete Anschlag, seine Fragmente, die Tonhöhe und die Zeit zusammenpassen.

### Notationszeit, Haltebögen und Handzuordnung

Bei Wiederholungsakkorden können benachbarte, vollständig einer Hand zugeordnete Akkorde die Zuordnung eines geteilten Akkords belegen.

Für die gleichzeitig klingenden MIDI-Tasten $K_h(u)$ der Hand $h$ an der Einsatzgrenze $u$ verlangt diese Regel

```math
|K_h(u)|\le 5,\qquad \max K_h(u)-\min K_h(u)\le 12\quad\text{für }K_h(u)\ne\varnothing.
```

Die größte zulässige Spannweite dieses Modells beträgt eine Oktave. Sind beide Hände belegt, muss die höchste linke Taste unter der tiefsten rechten liegen. Welcher Fingersatz für eine bestimmte Person bequem ist, hängt zusätzlich von deren Hand und von der Bewegung davor und danach ab.

### Kandidatenauswahl und Pareto-Front

Beim lexikografischen Vergleich gibt der erste unterschiedliche Eintrag den Ausschlag. Der allgemeine Schlüssel enthält schwere Konflikte $B,C,H$, Warnungen und Hinweise $W,I$, absteigend geordneten Notenerhalt $R$ sowie die Zahl verschobener Noten $M$.

```math
K=(B,C,H,W,I,\operatorname{rev}(R),M).
```

Harmonikvarianten können sich in mehreren Merkmalen unterscheiden. Für ihre Kostenvektoren $z$ dominiert eine Variante $a$ eine Variante $b$, wenn alle Kriterien mindestens gleich gut und wenigstens eines besser ausfallen.

```math
a\prec b\;\Longleftrightarrow\;
\left(\forall k\colon z_k(a)\le z_k(b)\right)
\land\left(\exists k\colon z_k(a)<z_k(b)\right).
```

Auf der Pareto-Front liegen die Varianten, die von keiner anderen dominiert werden. Bei gegensätzlichen musikalischen Vorzügen kann es mehrere geben.

<a name="passagenkosten-und-phrasenvergleich"></a>

### Wiederholung bei anderer Tonhöhe und anderem Tempo

Für die positiven ganzzahligen Zeitwerte $v$ einer Passage und die Tonhöhenschwerpunkte $p_i$ gilt

```math
g=\gcd(v_1,\ldots,v_n),\qquad \rho(v)=v/g,\qquad
\Delta p_i=p_{i+1}-p_i.
```

Die Teilung durch den größten gemeinsamen Teiler bewahrt die rhythmischen Verhältnisse bei einer gemeinsamen Vervielfachung aller Dauern. Die Differenzen der Tonhöhenschwerpunkte bewahren die Kontur bei Transposition. Die beiden Merkmale können so eine wiederholte Figur beschreiben. Ihre Artikulation und die Verbindung zur nächsten Phrase sind eigene musikalische Fragen.

### Quadratische Verteilungskosten

Bei der Einordnung verborgener Akkordtöne bewertet EtuSchlopf unter anderem den zeitlichen Abstand $\Delta t$ in 96 Einheiten pro Viertel und den Tonhöhenabstand $\Delta p$ in Halbtönen. Abweichungen zwischen Stimmen oder Notenzeilen und ein bereits belegter Platz tragen eigene Kosten.

```math
E(t,s)=3\Delta t^2+24\Delta p^2+42^2[\text{System verschieden}]
+12^2[\text{Stimme verschieden}]+2(\Delta t-24k)^2+12000[\text{Platz bereits verwendet}].
```

Die eckigen Klammern stehen für Bedingungen mit den Werten null oder eins. Der Term um $24k$ bewertet den Abstand zu einem Raster aus Sechzehntelwerten. Die Gewichte gehören zur projektspezifischen Verteilungsregel.

### Tonartprofil und Schreibweise

Für jeden Ton gewichtet $w_n$ seinen Beitrag zum Tonartprofil $P$. Die Indikatoren $S_n,T_n,D_n,L_n$ bezeichnen Zugehörigkeit zur Skala, Tonika, Dominante und erhöhten Leitton in Moll.

```math
\begin{aligned}
T(P)&=\sum_n w_n\bigl(3S_n-4(1-S_n)+2T_n+D_n+L_n\bigr).
\end{aligned}
```

Die Schreibweise hängt außerdem von benachbarten Tönen und den Vorzeichen des Abschnitts ab. In Schuberts As-Dur steht Des für die zum Tonvorrat gehörige vierte Stufe. Die Taste ist dieselbe wie bei Cis. [Schuberts Tonart und Schreibweise](evidence/tonschreibung.md#des-im-schubert-beispiel)

### Separater Schlüsselplan und gemeinsamer Registerkurs sind verschiedene Zielfunktionen

Im separaten Schlüsselplan wächst der Kostenbeitrag einer Note mit ihrer Hilfslinienzahl $l$.

```math
p(l)=l^2+8\max(l-3,0)
```

Beim gemeinsamen Plan für Schlüssel und Oktavzeichen werden die Kriterien in dieser Reihenfolge verglichen.

```math
(h_8,h_7,h_6,h_5,h_4,\ k_o,u_k,k_s,g_b,\ 4c_h+h_3,\ c_h,h_3,h_2,h_1).
```

$h_j$ zählt Köpfe mit $j$ Hilfslinien, $h_8$ bündelt acht und mehr. Danach berücksichtigen $k_o$ einen gleichzeitigen Schlüssel- und Oktavwechsel, $u_k$ ungewöhnliche Schlüssel-Oktav-Kombinationen, $k_s$ Abschnitte kürzer als ein Takt und $g_b$ Grenzen innerhalb gebundener Gruppen. $c_h$ zählt wirksame Registerzeichenwechsel. Ein Wechsel wiegt so viel wie vier Köpfe mit drei Hilfslinien. Für eine diatonische Tonposition $d$ und eine Verschiebung um $q$ Oktaven steht der Kopf an der geschriebenen Position $d-7q$.

Ein zulässiger Plan darf die Hilfslinienzahl eines Kopfes $n$ gegenüber der Ausgangslage $L_0(n)$ ab vier Hilfslinien weder neu erreichen noch weiter erhöhen.

```math
\neg\big(L_z(n)\ge4\ \land\ L_z(n)>L_0(n)\big).
```

Ein vollständiger Schlüsselverlauf setzt sich aus örtlich zulässigen Übergängen zusammen. Bezeichnet $D_i(z)$ die beste Bewertung bis zum Abschnitt $i$ mit Endzustand $z$, ergibt sich das Bellman-Prinzip

```math
D_i(z)=\min_{y\to z}\bigl(D_{i-1}(y)+c_i(y,z)\bigr).
```

Der Zustand berücksichtigt auch bereits begonnene Abschnitte und fortlaufende Gruppen. Dadurch kann eine gebundene Figur einen Schlüsselwechsel über ihre ganze Dauer einschränken. [Gemeinsamer Registerplan](joint_register_dp_policy_c4_v1.md)

### Audio: Pulsanalyse und Goertzel-Rekurrenz

Energieanstiege und zeitliche Abstände in der Aufnahme geben Hinweise auf Puls und Phase. Für einen Ausschnitt aus $N$ Mono-Abtastwerten $x_j$ mit Abtastrate $f_s$ lässt sich der Energieanteil bei einer gewählten Frequenz $f$ so bestimmen.

```math
s_j=x_j+2\cos(\omega)s_{j-1}-s_{j-2},\qquad \omega=2\pi f/f_s.
```

```math
P(f)=\max\left(0,\frac{s_{N-1}^2+s_{N-2}^2-2\cos(\omega)s_{N-1}s_{N-2}}{N^2}\right).
```

Für die Frequenz einer MIDI-Taste $m$ verwendet das Modell $f(m)=440\cdot2^{(m-69)/12}$ Hz. Ein Teilton eines tieferen Klaviertons kann ebenfalls Energie an der untersuchten Frequenz erzeugen. Für einen zusätzlichen notierten Anschlag ist deshalb ein eigener Beleg erforderlich.

### Horizontaler Umbruch und begrenzte gemeinsame Planung

Sei $L_j$ der Platzbedarf der Takte im System $j$ und $C$ die verfügbare Breite im Modell. Die Kriterien sind der Reihe nach die Systemzahl $S$, die Zahl der Ein-Takt-Systeme $E$, die Zahl erzwungener überbreiter Ein-Takt-Systeme $U$, die Verteilung der freien Breite und die Folge $n$ der Taktzahlen je System.

```math
\left(S,E,U,\sum_{j=1}^{S}\max(0,C-L_j)^2,\ n\right)_{\mathrm{lex}}.
```

Haben zwei Systeme zusammen vier Einheiten frei, ergibt eine Verteilung von null und vier den Beitrag $0^2+4^2=16$. Zwei und zwei ergeben $2^2+2^2=8$. Bei gleichen vorrangigen Kriterien gewinnt die gleichmäßige Verteilung. Für die Seitenaufteilung zählt zusätzlich der vertikale Platz für Noten, Text und Bögen im Druck.

<a name="nächste-mathematische-vorhaben"></a>

## Die drei Projektbegriffe

### SchlopfFormel für belegte Übergänge

Der Ausdruck bezeichnet die Bedingungen, unter denen eine Änderung zugelassen werden kann. Bei der Einstufung eines einzelnen Belegs zählt $p$ die erlaubenden und $m,d,i$ die fehlenden, doppelten und ungültigen Einstufungen.

```math
A(e)=[p(e)=1]\land[m(e)+d(e)+i(e)=0].
```

Eine musikalische Änderung erfordert außerdem den Bezug auf ihre konkreten Quellereignisse und die für sie geltenden Erhaltungsbedingungen. Bei einem Haltebogen betrifft das etwa den Anschlag, dessen Dauer sich über beide Köpfe erstreckt.

### Schlöpfchen-Formel für die Seitenfüllung

Für eine Menge $\mathcal F$ lesbarer Seitenpläne vergleicht der Entwurf die Zahl der Seiten, übermäßige Dehnung $D$ und Unausgewogenheit $U$ der Füllung.

```math
x^\star\in\underset{x\in\mathcal F}{\operatorname{argmin}_{\mathrm{lex}}}
 \bigl(N_{\mathrm{Seiten}}(x),D(x),U(x)\bigr).
```

Die Seitenzahl entscheidet erst unter den zulässigen Plänen. Seitenzahl und Dehnung optimiert der eigene Notensatz, die Ausgewogenheit ist ein Entwurf. [Stand der Umsetzung](MATHEMATIK.md#kapitel-2-2) Schuberts gedruckte Seite zeigt eine solche Aufteilung. [Seitensatz am Beispiel Schubert](#schuberts-seitensatz)

### Symbolische Spielformel für Hand und Finger

Für eine Zuordnung $a$ von Ereignissen zu Hand und Finger stehen $S$ für Struktur, $K$ für Handkonfigurationen, $U$ für Übergänge und $W$ für Wiederanschläge.

```math
\exists a:\ S(a)\land K(a)\land U(a)\land W(a).
```

#### Graphzeugen der Spielformel

Enthält $E$ alle Paare von Ereignissen $V$, die verschiedene Fingerplätze aus $F$ benötigen, gilt für die Teilaufgabe

```math
a\colon V\to F,\qquad (u,v)\in E\ \Longrightarrow\ a(u)\ne a(v).
```

Für einen spielbaren Fingersatz müssen außer der gleichzeitigen Belegung auch Übergänge, Wiederanschläge und die Fähigkeiten der betreffenden Person bekannt sein.

<a name="herkunft-und-eigenanteil"></a>
<a name="programmnachweise-und-integrität"></a>
<a name="umbruch-audiomodell-und-spielbarkeitskontext"></a>
<a name="speicherplanung-für-den-korpus"></a>

## Quellen

Die ausführliche [Mathematik des Projekts](MATHEMATIK.md) beschreibt die musikalischen Regeln von der Einspielung bis zum Druck. [Forschungsbezüge](https://github.com/Funcry241/EtuSchlopf/blob/a4ed96c401ed2ab133a91806de5996e1332a7bb0/docs/RESEARCH_CONTEXT.md) erläutert den Einsatz von Audiomodellen und die Literatur zur Spielbarkeit.

| Verfahren | Literatur |
| --- | --- |
| Dynamische Programmierung | Richard Bellman, *Dynamic Programming* (1957). [Verlag](https://press.princeton.edu/books/paperback/9780691146683/dynamic-programming) |
| Färbung von Intervallgraphen | Martin Charles Golumbic, *Algorithmic Graph Theory and Perfect Graphs* (1980). [Verlag](https://www.sciencedirect.com/science/book/9780122892608) |
| Energie bei einer ausgewählten Frequenz | Gerald Goertzel, „An Algorithm for the Evaluation of Finite Trigonometric Series“ (1958). [DOI](https://doi.org/10.2307/2310304) |
| Modellierung von Umbrüchen | Donald E. Knuth und Michael F. Plass, „Breaking Paragraphs into Lines“ (1981). [DOI](https://doi.org/10.1002/spe.4380111102) |

<a name="fermate"></a>

<details>
<summary>Ein Takt für den Heimweg</summary>

Eine Viertelnote, zwei Achtelnoten, eine halbe Note. Klopfe die vier Einsätze und zähle dabei gleichmäßig bis vier. Der letzte Ton bekommt die Hälfte des Taktes für sich.

</details>
