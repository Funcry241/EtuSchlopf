# Mathematik in EtuSchlopf · Technische Vertiefung

Wie erkennt man einen sinnvollen Schlüsselwechsel? Wann darf eine Pause näher an die Noten ihrer Stimme rücken? Die Formeln auf dieser Seite beziehen sich auf die Zeichen, die im Notenbild zu sehen sind. Die [Mathematik-Seite](MATHEMATIK.md) erklärt die musikalischen Grundlagen. Die Galerie zeigt den MIDI-Lauf mit r2281 unter Linux.


<a name="klickraster"></a>
### Klickraster und Haltedauern

Nach einer gescheiterten exakten Zeitzuordnung prüft die Klickzeit bei einheitlicher Taktart das Sechzehntel- und das Achtelraster. Die Einsatzphasen sind die Reste der Tickpositionen modulo Rasterweite. Der kürzeste Bogen, der sie enthält, ist das Gegenstück zur größten freien Lücke. Die Lage zu den Zählzeiten und die Abweichung jedes Einsatzes werden zusätzlich geprüft.

Im kontinuierlichen Modell mit $n$ unabhängigen, gleichverteilten Phasen und einem vorgegebenen Bogenanteil $s$ ist die Wahrscheinlichkeit einer solchen Bündelung höchstens $n s^{n-1}$. Jeder der n möglichen Bogenanfänge verlangt, dass die übrigen n−1 Phasen in seinen Bogen fallen. Für die beiden Raster prüft der Code $2 n s^{n-1} \le 10^{-6}$. Dabei zählt $n$ die verschiedenen Einsatzzeitpunkte. Mehrere Töne eines zeitgleichen Akkords ergeben nur einen Zeitpunkt.

**Beispiel.** Liegen acht Einsatzzeitpunkte innerhalb eines Zehntels der Rasterperiode, ergibt sich für diesen Grenzwert $2 \cdot 8 \cdot 0{,}1^7 = 0{,}0000016$. Das überschreitet die Schwelle. Bei neun Zeitpunkten und demselben Anteil sind es $0{,}00000018$. Damit ist diese eine Hürde genommen. Die weiteren Zeitprüfungen bleiben nötig. Die Rechnung beschreibt ein kontinuierliches Zufallsmodell. Auf einem diskreten Tickraster sind selbst exakt gleiche Phasen möglich.

Für die Dauerprüfung sei Q die Anzahl Ticks pro Viertel. Pro Sechzehntel von Q/4 Ticks liegen bei ganzzahliger Rasterweite höchstens drei Tickpositionen im Toleranzbereich von ±1 Tick. Für N Haltedauern prüft der Code (12/Q)^N ≤ 10⁻⁶. Zusätzlich muss jede Dauer höchstens einen Tick von einem positiven Vielfachen der Sechzehntel entfernt sein. Eine einzige Abweichung verwirft den gemeinsamen Dauerbeleg. Das Zufallsmodell setzt unabhängige gleichverteilte Phasen voraus. Mehrere Stimmen können ihre Tasten gemeinsam loslassen. Die Schranke ist daher keine Fehlerwahrscheinlichkeit für reale Aufführungen.

[Einsatzphasen](../src/free_performance_timing.rs#L1899-L1924) · [Dauerbeleg](../src/free_performance_timing.rs#L2030-L2044) · [Metrum und Eingaben](../src/free_performance_timing.rs#L2046-L2067). Die zwei Prüfungen verwenden dieselbe Schranke MAX_CHANCE_GRID.
<a name="druck-r2281"></a>

## Drei Entscheidungen auf der fertigen Seite · r2281

[Messwerte je Stück](MATHEMATIK-VOLLKORPUS.md#messung-r2281) · [Reihenfolge im Programm](../src/satz_einsatzpause.rs#L249-L272)

### 1 · Wann lässt sich ein Einsatz ohne Pause zählen?

Eine Stimme beginnt mit einer Pause von $a$ bis $b$. Die erste Note folgt unmittelbar bei $b$. Eine andere Stimme derselben Zeile setzt in der Spalte $a$ ein und klingt über $b$ hinaus. Reicht das, um die Pause im PDF wegzulassen? Der lange Ton allein sagt noch nicht, wo $b$ liegt.

Die [Prüfung der Gegenstimme](../src/satz_einsatzpause.rs#L44-L149) sucht in der anderen Notenzeile eine lückenlose Folge ab Taktbeginn. Für benachbarte Ereignisse mit Einsatz $t_i$ und Dauer $d_i$ gilt

$$
d_i>0,\qquad t_{i+1}=t_i+d_i.
$$

Die Folge darf bis einschließlich des Zielanschlags weder Pausen noch eine MusicXML-Zeitmodifikation enthalten. Die Anschläge bei $a$ und $b$ müssen im selben Klaviersystem genau unter oder über den zugehörigen Ankern stehen. Das ganze Teilstück von $a$ bis einschließlich $b$ muss in einer Balkengruppe unmittelbar aufeinanderfolgen.

Die Zeitrechnung allein genügt also nicht. Überlappt ein Kopf eines anderen Zeitpunkts waagerecht die Zielspalte, bleibt die Pause. Beginnt auf derselben Zeile gleichzeitig eine weitere mindestens ebenso lange Pause, bleibt sie ebenfalls. Das Programm schützt außerdem angehängte Zeichen und gemeinsam verwendete Konturen. Eine zweite Pause darf die erste nie begründen. [Gegenproben](../src/satz_einsatzpause.rs#L379-L485)

<a name="pause-r2281"></a>

### 2 · Wann darf eine Pausenreihe nach innen?

Für einfache Achtel- und Sechzehntelpausen am äußeren Rand prüft der Setzer nach der musikalischen Zuordnung eine Verschiebung um einen Linienabstand zur Mitte. Für zwei umschließende Rechtecke $A,B$ mit horizontalen Grenzen $l,r$ und vertikalen Grenzen $t,b$ verwendet er

$$
g(A,B)=\max(l_A-r_B,\ l_B-r_A,\ t_A-b_B,\ t_B-b_A).
$$

Das ist die größte Lücke entlang einer der beiden Achsen. Ein diagonaler Abstand von je 0,4 genügt deshalb nicht, obwohl die euklidische Entfernung der Ecken größer als 0,5 ist.

Im Normalfall verlangt der [Abstandstest](../src/satz_pausenlage.rs#L6-L16) mehr als einen halben Linienabstand. Genau ein halber reicht gegenüber der Kontur einer angebundenen Fortsetzung mit eindeutigem Eigentümer. Die Rechentoleranz beträgt $10^{-8}$. Die eigenen Notenlinien dürfen das Pausenzeichen kreuzen. Ist ein Ziel innerhalb der Gruppe blockiert, bleibt die Gruppe stehen. Die abschließende Prüfung vergleicht auch die geplanten Ziele untereinander. [Auswahl und Verschiebung](../src/satz_pausenlage.rs#L157-L235)

<a name="kopf-r2281"></a>

### 3 · Wie weit darf ein Kopf nach rechts?

Eine einzelne Achtelnote steht links neben einem gleichzeitig angeschlagenen, gebalkten Akkord einer anderen Stimme. Ihre Tonhöhe liegt zwischen zwei Akkordtönen. Nur wenn auch die [weiteren Bedingungen](../src/satz_z3_kopfversatz.rs#L224-L287) erfüllt sind, wandern Kopf, abwärts gerichteter Hals und Fähnchen gemeinsam auf den feststehenden Akkord zu. Beim Vergleich zweier waagerechter Konturstreifen seien $p$ der verlangte Abstand und $d$ die vertikale Lücke. Für $0\le d<p$ bleibt waagerecht mindestens

$$
h=\sqrt{p^2-d^2}
$$

frei. Ist $d\ge p$, schränkt dieses Streifenpaar die Bewegung nicht ein. Bei $p=0{,}5$ und $d=0{,}3$ fehlen waagerecht noch $0{,}4$. Der erste Kontakt auf dem Weg begrenzt die Verschiebung. Ein freier Platz hinter einem Hindernis ist damit ausgeschlossen.

Die [Suche](../src/satz_z3_kopfversatz.rs#L139-L213) prüft Halsverlängerungen in Schritten von 0,125 Linienabständen bis zur Längengrenze 5. Der horizontale Gewinn muss mindestens 0,25 betragen und bei einer Verlängerung größer als deren Hälfte sein. Das sind Setzregeln. Der Satz des Pythagoras begründet nur die Abstandsrechnung. [Konturvergleich](../src/satz_z3_kopfversatz.rs#L19-L42)

## Verfahren im Quellcode

| Musikalische Frage | Größen, die darüber entscheiden | Umsetzung |
| --- | --- | --- |
| Welcher Schlüssel passt zu einer Passage? | Einsatz, Ende und Kosten der Noten im betreffenden Zeitintervall | [Schlüsselplanung](../src/structural_write_authority/rustig_clef_planning.rs) |
| Wo liegt die Zielhöhe einer Basspause? | Gezeichnete Notenköpfe derselben Stimme vor und nach der Pause | [Pausenplatzierung](../src/structural_write_authority/rest_svg_placement.rs) |
| Wie prüft der Rust-Druck den Abstand benachbarter Zeichen? | Die Endprüfung vergleicht Zeichen auf derselben Seite. Der Mindestabstand hängt unter anderem von Zeichenart und gemeinsamer Zugehörigkeit ab. | [Endprüfung](../src/satz_z3.rs) und [Konturhüllen](../src/satz_z3_ink.rs) |

<a name="kapitel-6-14"></a>

## 6.14 Passagenkosten und Phrasenvergleich

Eine Schlüsselpassage umfasst die Einsätze im halboffenen Zeitintervall $[a,b)$. Ein Einsatz am rechten Rand gehört zur folgenden Passage. Liegen die Einzelkosten $c_i$ der eingeschlossenen Einsätze an den Positionen $j$ bis $k-1$, gilt mit $P_j=\sum_{i<j}c_i$

```math
C([a,b))=\sum_{i=j}^{k-1} c_i=P_k-P_j .
```

<a name="r2022-zeitanalyse"></a>

Ein Akkord kann sichtbare Noten verschiedener Dauer enthalten. Bei der Überlappungsprüfung reicht der Kopf $h$ bis zum spätesten Ende einer seiner sichtbaren Noten $S(h)$.

```math
t_{\mathrm{Ende}}(h)=\max_{n\in S(h)} t_{\mathrm{Ende}}(n).
```

<a name="beleg-6-14-wiederholungen"></a>

Beim Vergleich zweier Phrasen zählen die Reihenfolge der Einsatzgruppen und ihre Übereinstimmungen. Dynamische Programmierung erlaubt, auch ein gemeinsames Teilstück zu erkennen. Sie liefert einen Anhaltspunkt für musikalische Wiederholung. [Grundlage des Phrasenvergleichs](MATHEMATIK.md#quelle-smith)

<a name="kapitel-6-15"></a>
<a name="speicherplanung-für-den-korpus"></a>
<a name="beleg-6-15-speicher"></a>
<a name="615-speicherplanung-für-den-korpus"></a>

## 6.15 Metrum und Seitensatz in den Notenbeispielen

**Mozart, Sonate KV 331.** Über dem ersten System steht im 6/8-Takt die punktierte Viertel mit der Angabe „ca. 43“. Der Metronomschlag umfasst drei Achtel. Für einen Takt ergeben sich zwei solche Schläge. [Mozarts Notenbild](examples/mozart-k331-p01-r2281.pdf)

**Messung r2272 · Schubert, Deutscher Tanz D 783 Nr. 15.** Die Partitur steht auf einer Seite mit sechs Klaviersystemen. Im Abstandsnachweis beträgt die kleinste gemessene Reserve 4,418 Notenlinienabstände zwischen aufeinanderfolgenden Systemen und 2,147 zwischen den Notenzeilen der beiden Hände. [Schuberts Notenbild](examples/schubert-d783-no15-p18-r2272.pdf) · [Abstandsnachweis](https://github.com/Funcry241/EtuSchlopf/blob/074046df10ff480c31b79bede2eab86890762f52/docs/MATHEMATIK-VOLLKORPUS.md#notenbeispiele) · [Planung der Seitenaufteilung](MATHEMATIK.md#kapitel-2-2)

<a name="kapitel-6-16"></a>
<a name="projektion-und-integrität"></a>

## 6.16 Projektion und Integrität

Für eine Halsregel zählen etwa Stimme, Balkengruppe und benachbarte Zeichen. Sei $D$ ein Notationszustand, $\pi(D)$ sein für eine bestimmte Beobachtung relevanter Ausschnitt und $O(D)$ diese Beobachtung. Die Auswahl der Merkmale ist für $O$ ausreichend, wenn

```math
\pi(D_1)=\pi(D_2)\quad\Longrightarrow\quad O(D_1)=O(D_2).
```

<a name="beleg-6-16-hash"></a>

Eine Dateiprüfsumme beantwortet eine andere Frage. Sie bezieht sich auf die Bytes einer bestimmten Quelle. Für Bytes $b_i$ lautet der Rechenschritt von FNV-1a mit 64 Bit

```math
h_{i+1}=\bigl((h_i\mathbin{\mathrm{XOR}} b_i)\cdot1099511628211\bigr)\bmod 2^{64}.
```

Der [Galerienachweis](evidence/r2281/README.md) nennt die gewählte Druckquelle jeder Partitur und verzeichnet die SHA-256-Prüfsummen der zugehörigen Dateien. Die musikalische Bedeutung eines Zeichens wird aus der Partitur bestimmt. [FNV-1a](MATHEMATIK.md#quelle-fnv) · [SHA-256](MATHEMATIK.md#quelle-nist)

## Herleitung der SchlopfKopfFormel

Die SchlopfKopfFormel beschreibt die Auswahlregel für einen Korrekturvorschlag. Am Beispiel eines Notenhalses sind drei Fragen zu beantworten.

1. **Warum soll gerade dieser Hals anders stehen?** Die Regel $r$ legt fest, welche musikalischen Merkmale und Beziehungen sie in einem Zustand $s$ benötigt. Aus diesen Merkmalen $\pi_r(s)$ ergibt sich die Entscheidung $D_r$. Bildet $\psi$ zwei gleichartige Situationen samt ihren Beziehungen aufeinander ab, muss auch die Entscheidung auf die entsprechenden Zeichen übergehen.

   ```math
   D_r(s)=d_r\bigl(\pi_r(s)\bigr),\qquad D_r(t)=\psi_*\bigl(D_r(s)\bigr).
   ```

2. **Woran erkennt man die Korrektur?** Die Ausgangsfassung $x_0$ und der Vorschlag $x$ müssen dieselben betroffenen Noten, Hälse und Anschlüsse eindeutig zuordnen. Für einen prüfbaren Befund $k$ bedeutet $\sigma_x(k)=0$ erfüllt und $\sigma_x(k)>0$ verletzt. Unter den Zielbefunden $Z$ muss mindestens eine zuvor falsche Halsrichtung nachweislich behoben sein. Für jeden betroffenen harten Befund $k\in H$ ist einzeln zu zeigen, dass er sich nicht verschlechtert.

   ```math
   \bigl(\forall k\in H:\ \mathrm{Nichtverschlechterung}(k;x_0,x)\bigr)
   \land\bigl(\exists k\in Z:\ \sigma_{x_0}(k)>0\land\sigma_x(k)=0\bigr).
   ```

   Eine Verringerung von positiver Schwere auf eine kleinere positive Schwere zählt als Minderung. Ein unklarer Ausgangsbefund zählt nicht als belegte Korrektur. Hälse mit gemeinsamem Balken, Anschluss oder möglicher gegenseitiger Wirkung müssen gemeinsam beurteilt werden.

3. **Kommt die Korrektur im Druck an?** Für die gewählte Fassung müssen die Auswahl, die Bindung der betroffenen Zeichen und das tatsächliche Druckbild übereinstimmen.

   ```math
   \mathrm{Freigabe}_r(x_0,x)=
   \mathrm{Wahl}_r(x_0,x)\land\mathrm{Beleg}(x_0,x)\land\mathrm{Render}(x_0,x).
   ```

   Erfüllen mehrere Vorschläge die Bedingungen, zählt zuerst die Menge der beseitigten Zielbefunde, bei gleicher Menge und gleicher zulässiger Abwägung dann die Zahl geänderter Notationseinheiten. Ein unaufgelöster Gleichstand lässt die Ausgangsfassung bestehen. Für dieselbe musikalische Situation und dasselbe Druckprofil ist ein Fixpunkt gefordert, also $T_r(T_r(x_0))=T_r(x_0)$. [Halsrichtung und Anschluss](MATHEMATIK.md#kapitel-6-18) · [Zeichenbindung](MATHEMATIK.md#kapitel-2-1)

<a name="abstandserhalt"></a>

**Abstandserhalt.** Für ein Paar gezeichneter Zeichen bezeichnet $[L,U]$ das Intervall, in dem sein Abstand liegt. Der Mindestabstand $m_c$ gehört zur jeweiligen Paarklasse. Bei $L\ge m_c$ ist er belegt, bei $U<m_c$ unterschritten. Schneidet das Intervall den Grenzwert, ist die Entscheidung offen. Für das Abstandsdefizit $s_c(d)=\max(0,m_c-d)$ gilt

```math
\max(0,m_c-L_{\mathrm{neu}})\le\max(0,m_c-U_{\mathrm{alt}})
\quad\Longleftrightarrow\quad
L_{\mathrm{neu}}\ge\min(m_c,U_{\mathrm{alt}}).
```

Bei einer Überdeckung ist der Abstand der gezeichneten Flächen bereits null. Ihr Ausmaß erfordert dann einen Konturvergleich.

<a name="vollstaendigkeit-paarermittlung"></a>

**Welche Zeichenpaare zählen?** Zur Prüfung gehören auch Zeichen außerhalb der gewählten Gruppe, denen sich ein bewegter Hals nähern kann. $Q$ enthält die betreffenden Paare auf der Ausgangs- und Zielseite. Für jedes nicht einzeln untersuchte Paar muss ein begründeter Ausschluss vorliegen, etwa ein erlaubter Anschluss oder ein nachweislich ausreichender Abstand. Mit der tatsächlich untersuchten Menge $\widehat P\subseteq Q$ lautet die Bedingung

```math
\mathrm{vollständig} =
\mathrm{Zeicheninventare\ belegt}\land\mathrm{Änderungen\ erfasst}
\land\bigl(\forall q\in Q\setminus\widehat P:\ \mathrm{Ausschluss\ belegt}(q)\bigr).
```

## Herleitungen zum eigenen Notensatz

<a name="pareto-umbruch"></a>

### Warum wenige Zwischenstände für den besten Umbruch genügen

Ein Zwischenstand an einer Taktgrenze ist $(p,h,c)$ mit Seitennummer, belegter Höhe auf dieser Seite und bisherigen Kosten. Für zwei Stände an derselben Grenze gelte

```math
p\le p',\qquad h\le h',\qquad c\le c'.
```

Jede Folge weiterer Systeme, die ab dem zweiten Stand auf die Seiten passt, passt auch ab dem ersten. Auf der laufenden Seite ist mindestens so viel Platz, alle folgenden Seiten beginnen gleich. Seitenzahl und Kosten am Ende sind höchstens so groß wie beim zweiten Stand. Der zweite kann also entfallen, ohne dass die beste Lösung verloren geht. Übrig bleibt je Taktgrenze eine Pareto-Front. Haben Seiten verschieden hohe Kopfzeilen, vergleicht das Programm nur Stände mit gleicher Seitennummer. [Umbruch](MATHEMATIK.md#kapitel-6-13)

<a name="balkenachse"></a>

### Warum ein Durchgang die nächste freie Balkenachse findet

Die Sperrintervalle $(u_1,v_1),\dots,(u_n,v_n)$ sind nach $u_i$ geordnet. Die Achse beginnt bei $a_0$ und springt auf $v_i$, wenn $u_i\lt a\lt v_i$. Springt sie, kann ihr früherer Platz und alles bis $v_i$ nicht frei sein. Sie überspringt daher keine freie Lage. Für jedes frühere Intervall $j\lt i$ gilt nach dem Sprung $a=v_i\gt u_i\ge u_j$. Vor dem Sprung lag $a$ ebenfalls über $u_j$ und zugleich außerhalb von $(u_j,v_j)$, also bei mindestens $v_j$. Kein früheres Intervall wird erneut getroffen. Am Ende ist $a$ die kleinste freie Lage ab $a_0$. [Balkenachse](MATHEMATIK.md#kapitel-6-24)

### Warum die Zwischenlage einer Zeile zulässig bleibt

Erfüllen $x^{\delta}$ und $x^{\omega}$ dieselbe Bedingung $x_k-x_j\ge d_{jk}$, dann gilt für $0\le\lambda\le1$

```math
(1-\lambda)(x^{\delta}_k-x^{\delta}_j)+\lambda(x^{\omega}_k-x^{\omega}_j)\ge(1-\lambda)d_{jk}+\lambda d_{jk}=d_{jk}.
```

Rundungen beim Rechnen mit Gleitkommazahlen gleicht das Programm danach nach außen aus. [Waagerechte Abstände](MATHEMATIK.md#kapitel-6-22)

## Geometrische Vorarbeiten zur Pausenlage

Die folgenden Vorarbeiten beschreiben frühere Verfahren. Die abschließende Verschiebung ganzer Pausenreihen in r2281 verwendet den [Rechteckvergleich](#pause-r2281). Die Pausenlage des eigenen Notensatzes steht in [Kapitel 6.21](MATHEMATIK.md#kapitel-6-21).

Für eine kurze Basspause seien $y_-$ und $y_+$ die Höhen der benachbarten Notenköpfe. Gehören beide Töne zur selben Stimme, schließen unmittelbar an die Pause an und liegen innerhalb der Rundungstoleranz auf gleicher Höhe, gilt für die Zielhöhe $y_{\star}=(y_-+y_+)/2$. Unter den zulässigen Lagen erhält diejenige mit dem kleinsten Abstand zu $y_{\star}$ Vorrang. Bei gleicher Entfernung zählt die kleinere Verschiebung von der Ausgangslage.

### Konservative Abstandsmessung

Für die Pause $P$ und ein Nachbarzeichen $H$ seien $B(P)$ und $B(H)$ Rechtecke, die ihre gezeichneten Flächen vollständig umschließen. Ihr Abstand liefert eine Untergrenze für den tatsächlichen Abstand. Mit dem örtlichen Notenlinienabstand $s$ und einer Reserve $\varepsilon$ je Zeichen ist der geforderte halbe Linienabstand belegt, wenn

```math
d(B(P),B(H))\le d(P,H),\qquad
\min_H\frac{\max(0,d(B(P),B(H))-2\varepsilon)}{s}\ge 0{,}50 .
```

Bei geschwungenen Zeichen können sich die Rechtecke überschneiden, obwohl zwischen den gezeichneten Konturen Luft bleibt. Im früheren Druck r2272 von Chopins Einspielung p02, Takt 12, liegt die Sechzehntelpause dadurch näher an den flankierenden Bassnoten. Ihre Kontur lässt den erforderlichen Abstand zu den Nachbarzeichen einschließlich der Hilfslinien. Notenlinien bilden die Führung für die Lage und dürfen die Pause kreuzen. [Notengalerie](examples/README.md#notenbilder) · [Aktuelle Druckquellen und Notennachweise](evidence/r2281/README.md)

### Automatische Pausen und zulässige Layoutlagen

Für eine kurze Innenpause außerhalb einer Balkengruppe mit klingender Gegenstimme auf derselben Notenzeile zählt die gesamte sichtbare Pausenglyphe. Liegt die Mittellinie bei null und liegen die Konturextrema der üblichen Position bei $r_{\min}$ und $r_{\max}$, umfasst ihr zulässiges Band

```math
B=[\min(-3,r_{\min}),\ \max(3,r_{\max})]
```

in örtlichen Linienabständen. Für eine Kontur $[c_{\min},c_{\max}]$ im Band $[l,u]$ beträgt der Überstand $\max(0,l-c_{\min},c_{\max}-u)$. Die Bandgrenze selbst ist zulässig. Die Messung am fertigen Notenbild belegt den Abstand für diese konkrete Lage. Eine Aussage über alle weiteren erlaubten Lagen erfordert eine Untergrenze, die für jede davon gilt. [Stimmrolle der Innenpause](MATHEMATIK.md#kapitel-6-19)

### Erhalt weiterer Pausenträger

Eine geschriebene Pause hat eine bestimmte Dauer und eine Stimme. Zwei Pausen mit gleichen XML-Feldern können unterschiedliche Stellen derselben Stimme bezeichnen. Für den Erhalt müssen das ursprüngliche Vorkommen, die Stimmzuordnung und das endgültig sichtbare Zeichen zusammengehören. [Erhalt gebundener Pausen](MATHEMATIK.md#kapitel-6-20)

<a name="fermate"></a>

<details>
<summary>Ein Beweis für zwei Hände</summary>

Spiele auf dem Klavier mit der linken Hand C–E–G und gleichzeitig mit der rechten dasselbe eine Oktave höher. Beide Hände legen erst vier, dann drei Halbtöne zurück. Die rechte hat den ganzen Weg über zwölf Halbtöne Vorsprung.

</details>
