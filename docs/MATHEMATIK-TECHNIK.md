# Mathematik in EtuSchlopf · Technische Vertiefung

Die Herleitungen, Implementierungsdetails und Messreihen ergänzen die [Mathematik-Seite](MATHEMATIK.md). Die früheren Beispiele und Prüfvergleiche stehen in der [ausführlichen Fassung zu r2070](https://github.com/Funcry241/EtuSchlopf/blob/9aa2440c4ca578684fdb1cd6b7f10c54e1f4a617/docs/MATHEMATIK.md).

## Verfahren im Quellcode

| Verfahren | Zweck | Implementierung und Nachweise |
| --- | --- | --- |
| Präfixsummen und binäre Intervallsuche | Beschleunigen die Auswertung additiver Kosten im Schlüsselplaner bei gleicher Entscheidung. | [Schlüsselplanung](../src/structural_write_authority/rustig_clef_planning.rs) · [Äquivalenzvertrag](selector_derivation_contract_exact_clef_passage_prefix_costs_r1652.md) |
| Indizierte Prüfung von Bogenendpunkten | Prüft, ob ein belegter Bogenendpunkt vorhanden ist. | [Verfahrensnachweis](indexed_slur_endpoint_pairing_r1666.md) |
| Erreichbarkeit im Aufrufgraph, Berechtigungs- und Herkunftsprüfung | Prüft die Zulassung von Quelländerungen mit weiteren Pfad- und Quelltextprüfungen. | [Berechtigungen](../src/build_gate/semantic_capability_diff.rs) · [Änderungskontrolle](../src/take_change_control.rs) |
| Weniger gespeicherte Lösungskandidaten | Hält unter nachgewiesenen Leserabhängigkeiten nur die für dieselben Beobachtungen erforderlichen Daten vor. | [Aufbewahrung von Lösungskandidaten](../src/pipeline_shards/solver_candidate_retention.rs) |
| FNV-1a und SHA-256 | Fingerabdrücke für Integritäts- und Herkunftsprüfungen. Ihr Aussagewert hängt von der jeweiligen Kollisionsannahme und der Bindung an die Quelle ab. | [SHA-256](../src/build_gate/sha256.rs) · [Herkunft](../src/master_state_identity.rs) · [Literaturhinweise](MATHEMATIK.md#beleg-4-verfahren-33) |
| Speicherabschätzung für parallele Korpusprojekte | Plant Projekte und Solver-Worker mit festgelegten Schätzwerten. | [Korpus-Speicherplanung](../src/pipeline_shards/corpus_memory_capacity.rs) · [Literaturhinweis](MATHEMATIK.md#beleg-4-verfahren-38) |

<a name="kapitel-6-14"></a>
<a name="exakte-beschleunigung-ist-keine-neue-musikentscheidung"></a>
<a name="beschleunigung-mit-gleichen-entscheidungen"></a>

## 6.14 Beschleunigung mit gleichen Entscheidungen

Für additive Passagenkosten können Präfixsummen dieselbe Summe liefern:

```math
\sum_{i=a}^{b-1}c_i=P_b-P_a.
```

Die Indizes entstehen aus der exakten halboffenen Zeitbedingung, nicht aus einer geratenen Notennähe. Die Umordnung muss Kosten, Kandidaten und Gleichstandsregeln erhalten.

Die Bogenprüfung verwendet einen anderen Index: Für jede Nummer beantworten erster sichtbarer Anfang und letzter sichtbarer Schluss dieselben Existenzfragen wie die frühere Vollsuche. Das ist kein allgemeines globales Matching aller möglichen Bögen. Eine solche Erweiterung wäre eine eigene musikalische Entscheidung.

EtuSchlopf vergleicht wiederkehrende Phrasen mit dynamischer Programmierung.<a name="beleg-6-14-wiederholungen"></a><sup><a href="MATHEMATIK.md#quelle-smith">[3]</a></sup> Für $n$ Einsatzgruppen hat die Tabelle einschließlich ihres Randes die Breite $m=n+1$. Zwei Bewertungszeilen mit je acht Byte pro Zelle und eine Rückrichtung mit einem Byte pro Zelle benötigen zusammen

```math
B(m)=16m+m^2\quad\text{Byte}.
```

Bei der Metrumsuche berechnet EtuSchlopf feste Sprungkosten einmal pro Phasenmodell. Die Reihenfolge gleichwertiger Kandidaten bleibt erhalten. [Äquivalenzvertrag](selector_derivation_contract_performance_trace_equivalence.md)

<a name="r2022-zeitanalyse"></a>

**Zeitanalyse für Schlüssel- und Oktavkurse.** Seit r2022 verwenden die Notenprüfung und die beiden Grenzplanungen dieselbe erfolgreiche Zeitanalyse für den bytegleichen Part. Der aus einem Kandidaten erzeugte Part erhält eine eigene Analyse. Beide Kurse verwenden ihre jeweiligen Grenzmengen und dieselbe Kostenordnung wie zuvor. Für einen Akkordkopf $h$ ergibt sich das sichtbare Ende als $\max_{n\in S(h)} t_{\mathrm{Ende}}(n)$ über seine sichtbaren Noten $S(h)$. EtuSchlopf berechnet dieses Maximum einmal je Kopf und ruft es bei der Überlappungsprüfung an seiner Quellposition ab. [Vertrag zur Zeitanalyse](selector_derivation_contract_reuse_bound_temporal_clef_observations_r1655.md#r2022-clef-and-octave-course-evaluation) · [Korpusvergleich r2022](MATHEMATIK.md#kapitel-9)

**Weniger Arbeit bei identischer Ausgabe.** Seit r2065 baut die abschließende Pausenprüfung die Metrikkarte bei der ersten tatsächlich benötigten Einfügung auf. Bei einer leeren Änderungsliste bleiben die Beobachtung und die Ergebnisquittung erhalten. Die XML-Politur liest seit r2067 unveränderte Notenfragmente aus ihren Originalspannen und erzeugt neue Zeichenketten beim Bearbeiten. Ein isolierter Vergleich von 28 Aufrufen mit Originaleingaben aus r2064 ergab bytegleiche XML-Ausgaben und Operationsjournale. In der Summe wurden 39.349 Allokationen und 14.048.779 angeforderte Byte eingespart. Die Messgröße erfasst die Summe der Byteanforderungen über die Aufrufe. [Messbedingungen und Vollkorpusprüfung](evidence/r2067/README.md#aufwand-im-export)

<a name="kapitel-6-15"></a>
<a name="speicherplanung-für-den-korpus"></a>

## 6.15 Speicherplanung für den Korpus

Im Automatikmodus schätzt EtuSchlopf die Zahl paralleler Projekte und Solver-Worker. Für $p$ Projekte und den ermittelten verfügbaren Speicher $M$ in MiB lautet die speicherbezogene Worker-Grenze pro Projekt:

```math
w_{\mathrm{Speicher}}(p)=
\left\lfloor
\frac{\max\!\left(\left\lfloor\max(M-512,0)/p\right\rfloor-1536,0\right)}{256}
\right\rfloor.
```

Die Planung probiert die Projektzahl absteigend innerhalb der CPU-Grenze und begrenzt die Worker zusätzlich durch das CPU-Budget. Bei unbekanntem verfügbarem Speicher oder fehlender passender Aufteilung startet sie mit einem Projekt und einem Solver-Worker. Die drei Speichergrößen sind Schätzwerte für Reserve, Projektprozess und zusätzlichen Solver-Worker.<a name="beleg-6-15-speicher"></a><sup><a href="MATHEMATIK.md#quelle-speicher">[48]</a></sup> Der Kandidatenumfang besitzt ein getrenntes Budget. [Speichermodell](../src/pipeline_shards/corpus_memory_capacity.rs) · [Korpusplanung](../src/pipeline_shards/rest_glyph_retention_batch_corpus_tail.rs).

<a name="kapitel-6-16"></a>
<a name="projektion-und-integrität"></a>

## 6.16 Projektion und Integrität

Eine Aufbewahrungsprojektion $\pi$ ist nur dann ausreichend, wenn spätere Beobachtungen tatsächlich durch sie faktorisieren. Präziser als ein bloßer Größenvergleich ist die Bedingung

```math
\pi(D_1)=\pi(D_2)\Rightarrow O_L(D_1)=O_L(D_2)
```

für die betroffenen erreichbaren Leser $L$ und ihre Beobachtung $O_L$, einschließlich der relevanten Fortsetzungen. Eine identische aktuelle Ausgabe allein genügt nicht für künftige Mutationen. Die ausführbare Aufbewahrungspolitik bleibt der konkrete Nachweis.

Für die Quelltext-Prüfsummen verarbeitet FNV-1a die Bytes $b_i$ nacheinander. Die 64-Bit-Variante kombiniert den vorigen Zustand und das Byte mit bitweisem XOR und multipliziert anschließend mit der FNV-Primzahl

```math
h_{i+1}=((h_i\mathbin{\mathrm{XOR}}b_i)\cdot1099511628211)\bmod 2^{64}.
```

Die Take-Prüfung vergleicht die so deklarierten Dateiänderungen mit dem tatsächlichen Paket. Kryptografische Bindungen des Pakets und seiner Herkunft verwenden gesondert SHA-256.<a name="beleg-6-16-hash"></a><sup><a href="MATHEMATIK.md#quelle-fnv">[21]</a> <a href="MATHEMATIK.md#quelle-nist">[22]</a></sup> [Prüfung des Paketdiffs](../src/take_change_control.rs)

Hashes sind davon getrennt: Sie binden Bytes unter ihren jeweiligen Kollisionsannahmen. FNV-1a ist kein kryptografischer Beweis; auch SHA-256 ist mathematisch nicht injektiv über beliebig lange Eingaben. Provenienz, tatsächlich mitgeführte Ereignisidentität und bytebezogene Integritätsprüfung erfüllen verschiedene Aufgaben.

## Herleitung der SchlopfKopfFormel

Die SchlopfKopfFormel beschreibt die **geplante Auswahlregel** für fachlich begründete Änderungen. Ihr erster Anwendungsfall sind Notenhälse. Für deren Vorschaufassung liegt ein [geometrischer Audit-Beleg](MATHEMATIK.md#kapitel-6-18) vor.

**Kontext und Entsprechung.** Für eine Regel $r$ ist $\pi_r(s)$ der für die Entscheidung relevante Kontext im Notationszustand $s$. Erhält eine Bijektion $\psi$ zwischen zwei Situationen alle deklarierten Merkmale und Beziehungen, überträgt sie auch die Anweisung auf die entsprechenden Elemente.

```math
D_r(s)=d_r\bigl(\pi_r(s)\bigr),\qquad D_r(t)=\psi_*\bigl(D_r(s)\bigr).
```

Jede Regel legt vorab offen, welche Merkmale, Beziehungen, Kontextgrenzen und Schwellenwerte sie für die Entscheidung braucht. Sie begründet diese Angaben aus dem Notensatz. Das gilt für die Erzeugung der Vorschläge, ihre Auswahl und die fachliche Übernahmeprüfung. Stückname, Dateiname und absolute Taktnummer bleiben ausgeschlossen, ebenso indirekte musikalische Fingerabdrücke wie eigens auf eine Fundstelle zugeschnittene Tonfolgen, Rhythmen, Stimmenlagen oder deren Kombinationen. Synthetische Proben prüfen die gleiche Entscheidung in verschieden gebauten Situationen und einen möglichst gleichen Gegenfall ohne den Auslöser.

**Befund und Schwere.** Ein Befund $k=(r,E)$ bezeichnet eine Regel an bestimmten Notationselementen $E$. Zwischen Vor- und Nachzustand werden dieselben Elemente über ihre Provenienz gebunden. Diese Bindung bildet den tatsächlichen Übergang ab. Die strukturelle Entsprechung $\psi$ vergleicht dagegen verschiedene Situationen. Bei fehlender Bindung bleibt die Elementidentität unklar.

Für jeden Befund hat die Regel eine vorab festgelegte Schwereskala. Null bedeutet erfüllt, ein positiver Wert bezeichnet einen Verstoß. Für einen Befund mit genau zwei entscheidbaren Zuständen genügt die Skala $\{0,1\}$. Das Zeichen $?$ steht für einen unklaren Befund. Zwei solche Befunde brauchen einen eigenen Erhaltungsnachweis. Eine Minderung wie $5\to4$ zählt als Erhalt eines weiterhin vorhandenen Verstoßes. Ein belegter Zielverstoß ist erst bei Schwere null beseitigt.

| Vorher | Nachher | Wirkung |
|---|---|---|
| Verletzt | Erfüllt | Belegte Beseitigung |
| Erfüllt | Erfüllt | Erfüllt geblieben |
| Verletzt | Dieselbe oder eine geringere positive Schwere | Zulässiger Erhalt oder Minderung |
| Erfüllt oder verletzt | Höhere Schwere | Neuer oder verschärfter Verstoß. Der Vorschlag scheidet aus. |
| Erfüllt oder verletzt | Unklar | Der Vorschlag scheidet aus. |
| Unklar | Unklar | Zulässig mit eigenem Beleg der Nichtverschlechterung, etwa bei nachweislich unveränderter Geometrie. |
| Unklar | Erfüllt | Bei eindeutiger Bindung zulässig, ohne belegte Beseitigung. |
| Unklar | Verletzt | Der Vorschlag scheidet aus. |

**Betroffene Befunde.** Für eine Konfliktgruppe $G$ sei $M_G$ die Menge ihrer gebundenen Zeichen. $\Delta$ umfasst alle Zeichen und Segmente, die sich im Übergang für die Prüfung ändern. Dazu zählen Auftreten und Wegfall, Seitenwechsel, Geometrie, Prüfrolle und Anschlusszugehörigkeit. $B(k)$ bezeichnet die gebundenen Elemente, von denen ein Befund $k$ nach seiner Regel abhängt. Das umfasst auch Elemente, aus denen sich die Rolle oder der erlaubte Anschluss ergibt. Zeichenabhängige harte Befunde gehören zur Prüfung, wenn $B(k)\cap(M_G\cup\Delta)\ne\emptyset$. Änderungen von übergreifenden Prüfbedingungen wie Maßstab oder Sichtbarkeit werden im jeweils betroffenen Bereich berücksichtigt.

Sei $H$ die Menge dieser betroffenen harten Befunde und $Z$ die Menge der Zielbefunde aus der festgelegten Fehlerklasse. Für die erste Halsregel gelangt ein Vorschlag nur dann in die Auswahl, wenn er die Erhaltungsbedingungen erfüllt und der folgende Nachweis gelingt.

```math
\bigl(\forall k\in H:\ \mathrm{Nichtverschlechterung}(k;x_0,x)\bigr)
\land
\bigl(\exists k\in Z:\ \sigma_{x_0}(k)>0\ \land\ \sigma_x(k)=0\bigr).
```

$\sigma_x(k)$ bezeichnet die Schwere in Fassung $x$. Die beiden Werte eines beseitigten Zielbefunds müssen am tatsächlichen Vor- und Nachzustand belegt sein. Bei der Halsregel wird die Richtung jedes geänderten Halses im Schlussrender bestätigt. Mindestens ein Zielhals muss zuvor nachweislich falsch ausgerichtet gewesen sein. Die Übergangstabelle verlangt die Nichtverschlechterung jedes betroffenen harten Befunds für sich. Für die erste Halsregel gibt es keine weichen Abwägungen. Bei anderen Regeln braucht jede weiche Abwägung eine vorab festgelegte Begründung für die zulässige Kombination und Priorität der Kosten.

**Auswahl je Konfliktgruppe.** Die Knoten des Kopplungsgraphen sind die geplanten Änderungsgruppen. Eine Kante verbindet Gruppen mit gemeinsamer Planungsabhängigkeit oder möglichem gemeinsamem Einfluss auf einen Befund, etwa über ein Zeichenpaar, einen Anschluss oder eine Layoutverschiebung. Das kann auch ein Zeichen außerhalb beider Gruppen betreffen. Unsichere mögliche Wechselwirkungen zählen als Kanten. Die Zusammenhangskomponenten werden jeweils gemeinsam entschieden.

Für getrennte Entscheidungen braucht es einen eigenen Nachweis, dass Kandidaten und Befunde einer Komponente bei Hinzunahme oder Weglassen der übrigen zulässigen Komponenten gleich bleiben. Der Schlussrender bestätigt den tatsächlich gewählten Übergang. Eine synthetische Gegenprobe prüft den Fall, dass zwei gegenläufige Bewegungen sich im Gesamtvorschlag aufheben und erst in einer Teilfassung sichtbar werden.

Gibt es mehrere zulässige Vorschläge, kann nur ein Vorschlag gewinnen, der mindestens dieselben Zielbefunde beseitigt wie jeder andere. Bei gleicher Menge entscheiden die vorab erlaubten weichen Abwägungen, danach die Zahl der geänderten Notationseinheiten. Bei der Halsregel sind das die rhythmischen Einheiten mit geänderter Halsrichtung. Bleibt ein Gleichstand oder sind die Vorschläge fachlich unvergleichbar, gilt die Ausgangsfassung.

**Drei Nachweise für die Übernahme.** Für die tatsächlich ausgegebene Fassung $x$ gilt gegenüber der Ausgangsfassung $x_0$

```math
\mathrm{Freigabe}_r(x_0,x)
=\mathrm{Wahl}_r(x_0,x)\land\mathrm{Beleg}(x_0,x)\land\mathrm{Render}(x_0,x).
```

Die Wahl begründet die Fehlerbehebung. Wird eine Teilmenge $S$ der Gruppen übernommen, gilt der Gesamtbeleg für den exakten Übergang $x_0\to x_S$ und erfasst die gemeinsame Wirkung. $A(e)$ prüft die Einstufung eines gebundenen Einzelbelegs nach Kapitel 2.1. Der Gesamtbeleg umfasst alle Erhaltungs- und Herkunftsbedingungen für die tatsächlich ausgegebene Teilfassung. [Übergangsnachweis](MATHEMATIK.md#kapitel-2-1)

<a name="abstandserhalt"></a>

**Abstandserhalt.** Für jedes gebundene Zeichenpaar der Klasse $c$ liefern die Messung und ihre Reserve ein vergleichbares Intervall $[L,U]$ für den Abstand. Maßstab und musikalisch begründeter Mindestabstand $m_c$ werden je Paarklasse vor der Auswertung festgelegt. Der Mindestabstand ist bei $L\ge m_c$ erfüllt und bei $U<m_c$ verletzt. Im übrigen Bereich bleibt der Befund unklar. Bei unklarer Zeichenbindung bleibt auch die Abstandsaussage offen.

Für den bekannten Abstandsbereich ist das Defizit $s_c(d)=\max(0,m_c-d)$. Eine robuste Abschätzung der Nichtverschlechterung vergleicht das größtmögliche neue mit dem kleinstmöglichen alten Defizit:

```math
\max(0,m_c-L_{\mathrm{neu}})\le\max(0,m_c-U_{\mathrm{alt}})
\quad\Longleftrightarrow\quad
L_{\mathrm{neu}}\ge\min(m_c,U_{\mathrm{alt}}).
```

Die Übergangstabelle gilt zusätzlich. Sie verweigert den Übergang von belegt verletzt zu unklar auch bei belegt größerem Abstand. Der übliche Abstand der Zeichenflächen ist bei Berührung und Überdeckung null. Wenn beide Fassungen eine Überdeckung zulassen, verlangt der Erhalt nachgewiesen unveränderte gebundene Konturen oder einen gesondert qualifizierten Schwerevergleich.

<a name="vollstaendigkeit-paarermittlung"></a>

**Vollständigkeit der Paarermittlung.** Je Fassung braucht der Nachweis ein vollständiges Inventar der sichtbaren Zeichen und Segmente auf den betroffenen Seiten. Dazu gehören die Ursprungs- und Zielseite eines verschobenen Zeichens. Ein möglicherweise relevantes Segment ohne sichere Zuordnung macht die Prüfung der betroffenen Gruppe unklar. Der Nachweis erfasst auch ungeplante Geometrie-, Rollen- und Anschlussänderungen.

$Q_0$ und $Q_1$ enthalten je Fassung alle Paare verschiedener Zeichen auf derselben Seite, wenn mindestens eines der Zeichen zu $M_G$ oder $\Delta$ gehört. Die gebundenen Paaridentitäten werden über beide Zustände vereinigt. Für die ermittelte Prüfmenge $\widehat P\subseteq Q$ mit $Q=Q_0\cup Q_1$ gilt

```math
\text{Vollständig}(x_0,x)=
\text{Inventare belegt}(x_0,x)
\land\text{Änderungen erfasst}(x_0,x)
\land\bigl[\forall q\in Q\setminus\widehat P:\ \text{Ausschluss belegt}(q)\bigr].
```

Ein Ausschluss muss in jeder relevanten Fassung tragen. Er kann auf einem deklarierten Rollenpaar ohne Prüfpflicht, einem für den betrachteten Kontakt belegten erlaubten Anschluss oder einer konservativen Abstandsschranke beruhen. Enthält diese Schranke bereits die Messreserve, genügt $L_{\text{Hülle}}\ge m_c$. Eine leere Prüfmenge ist zulässig, wenn die Inventare und alle Ausschlüsse belegt sind. Eine unabhängige erschöpfende Suche über vollständige synthetische Inventare prüft die Paarermittlung. Die Vollständigkeit des Inventars bleibt ein eigener Nachweis.

**Schlussrender.** Die Ausgangsfassung und der gemeinsame Vorschlag liefern die erste geometrische Prüfung. Das regulär ausgegebene PDF durchläuft dieselbe Zeichenbindung und Paarprüfung für die tatsächlich gewählte Fassung, auch bei einer Teilfassung. Der Renderbeleg setzt die nachgewiesene Vollständigkeit voraus. Fehlt dem gewählten Übergang ein Nachweis, dient die bereits für die Ausgabe belegte Ausgangsfassung als Rückfall. Die Prüfung beendet die Auswahl.

**Idempotenz.** Sei $T_r$ die Übernahmefunktion für Regel $r$. Bei gleichem Kontext und Renderprofil soll $T_r(T_r(x_0))=T_r(x_0)$ für den gebundenen Notationszustand und die normalisierte Rendergeometrie gelten. Angenommene Ketten dürfen beim zweiten Lauf keinen weiteren Korrekturvorschlag auslösen. Eine Probe mit zuvor abgewiesenen Gruppen prüft, ob die gesamte ausgegebene Fassung ein Fixpunkt bleibt.

**Stand des Halsnachweises.** Der Audit r2020 prüft den eigenen Halsanschluss, den Abstand zu fremden Zeichen und den Änderungsumfang am gemeinsamen Vorschau-PDF. Damit ist der geometrische Teil für den in Kapitel 6.18 beschriebenen Übergang belegt. Für die produktive Anwendung der Übernahmeformel stehen der Beleg aus dem tatsächlichen Windows-Ausgabelauf mit gebundener Quelle, der Fixpunkttest der ausgegebenen Fassung und die gemeinsame Übernahme von MusicXML und PDF aus. [Geometrischer Nachweis](MATHEMATIK.md#kapitel-6-18) · [Reparaturbereich für Haltebogenketten](final_stem_tie_chain_repair_scope.md)

## Geometrische Vorarbeiten zur Pausenlage

**Abgenommen in r2005.** Bei einer kurzen sichtbaren Basspause bestimmt EtuSchlopf die Zielhöhe aus den gezeichneten Notenköpfen unmittelbar davor und danach. Beide Noten müssen zu derselben Stimme gehören, zeitlich an die Pause anschließen und bis auf die Rundungstoleranz dieselbe Höhe aufweisen. Aus den Höhen $y_{-}$ und $y_{+}$ bildet EtuSchlopf die Zielhöhe $y_* = (y_{-} + y_{+})/2$.

EtuSchlopf prüft bis zu fünf nahe vertikale Versuchslagen. Unter den gerenderten Lagen, die den Abstandstest bestehen und die Pause der Zielhöhe nachweislich näher bringen, minimiert es zuerst $|y-y_*|$ und dann die Verschiebung $|y-y_0|$ gegenüber der Ausgangshöhe $y_0$. Die horizontale Position bleibt bis auf die Rundungstoleranz erhalten.

### Konservative Abstandsmessung

Umschließen $B(P)$ und $B(H)$ die gezeichnete Pause $P$ und ein Nachbarzeichen $H$ vollständig, liefert der Abstand der Rechtecke eine Untergrenze für den Abstand der Zeichen. Mit dem Notenlinienabstand $s$ und der Reserve $\varepsilon$ je Zeichen lautet die Bedingung

```math
d\bigl(B(P),B(H)\bigr) \le d(P,H),\qquad \min_H \frac{\max\bigl(0,d(B(P),B(H))-2\varepsilon\bigr)}{s} \ge 0{,}50.
```

Die Nachbarzeichen schließen weitere Pausen ein. Notenlinien dienen als Führungsgeometrie und dürfen die Pause kreuzen. Ein gemeinsamer Render prüft alle vorgesehenen Bewegungen, ihren Abstand zu den übrigen Zeichen und die Stabilität der übrigen Geometrie. Bei fehlendem Nachweis bleibt die bisherige Lage erhalten.

Im Windows-Vollkorpus änderten sich zwölf Pausenpositionen in drei Partituren. Alle Master-MusicXML-Dateien sind bytegleich. Im Vergleich mit r2002 blieben 55 von 59 PDF-Seiten bei 144 dpi pixelgleich. [Windows-Prüfbeleg](evidence/r2005/README.md) · [Platzierungsregel](../src/structural_write_authority/rest_svg_placement.rs) · [Abstandsmessung](../src/structural_write_authority/rest_svg_geometry.rs)

**Konturabstand seit r2064.** Überlappende Begrenzungsrechtecke können bei gekrümmten Glyphen einen freien Zwischenraum überdecken. Für die verankerte Basspause kann nach einem zu kleinen Rechteckabstand der Konturtest die geforderten 0,50 Notenlinienabstände bestätigen. Er setzt voraus, dass die Pause mit ausreichender Reserve im System ihrer Flankennoten und innerhalb der horizontalen Notenzeilengrenzen liegt. Der Test berücksichtigt die gezeichneten Nachbarzeichen einschließlich Hilfslinien sowie die Reserven für Rundung und Konturannäherung. EtuSchlopf verwendet den Konturtest für unterstützte SVG-Pfade. In Chopin p02 erlaubt dieser Nachweis, die Sechzehntelpause in Takt 12 näher an ihre Zielhöhe bei den flankierenden Bassnoten zu rücken. [Implementierung](../src/structural_write_authority/rest_svg_geometry.rs) · [Prüfbefund zu Takt 12](evidence/r2067/README.md#chopin-p02-takt-12)

### Automatische Pausen und zulässige Layoutlagen

Für bereits gebundene automatische Pausen beobachtet r2036 die endgültige Druckquelle. Der Prüfer ordnet die Pause in einer markierten und einer unmarkierten Vorschau eindeutig zu und gleicht deren Geometrie ab. Der lokale Notenlinienabstand liefert den Maßstab für die geforderten 0,50 Zwischenräume. Eine Untergrenze von mindestens 0,50 bestätigt die Freiheit. Eine kleinere Untergrenze lässt offen, ob der wirkliche Abstand genügt. Die Messung protokolliert diesen Befund. [Schlussmessung](../src/structural_write_authority/rest_svg_owned_clearance.rs) · [Abstandsberechnung](../src/structural_write_authority/rest_svg_geometry.rs)

**Band B für kurze Innenpausen.** Die in r2037 angenommene Fehlerklassendefinition gilt für eine gebundene kurze Innenpause außerhalb einer Balkengruppe mit regulärer Glyphe und klingender Gegenbahn auf derselben Notenzeile. In lokalen Linienabständen mit der Mittellinie bei null sei $A=[-3,3]$. Aus den belegten Extrema $r_{\min}$ und $r_{\max}$ der vollständigen sichtbaren Pausenkontur in ihrer Standardlage folgt

```math
B=[\min(-3,r_{\min}),\ \max(3,r_{\max})].
```

Für eine Kontur mit Extrema $c_{\min}$ und $c_{\max}$ und ein Band $[l,u]$ beträgt der Überstand $\max(0,l-c_{\min},c_{\max}-u)$. Ein Extremwert genau auf der Bandkante ist zulässig. Referenz und Kandidat verwenden für jedes Ausgabeformat den jeweils gebundenen Maßstab und die jeweilige Kontur. Im SVG gelten die gezeichneten Pfade. Im PDF liefert dieselbe eingebettete Glyphe die Extrema für Referenz und Kandidat. [Fehlerklassendefinition für Band B](selector_derivation_contract_owned_inner_rest_role_native_v1_6.md)

Der Vorabbericht in r2058 erfasst für zusätzliche Gruppen mit offenem Geometrienachweis die Pausen beider Seed-Notenzeilen im betroffenen Takt und die gewählten Stimmzuordnungen vor der ersten MusicXML-Ausgabe. Die nativen Importspuren und Abstände bleiben in diesem Bericht offen. [Frühe Nachbarinventur](../src/midi_seed/interior_rest_role/early_neighbors.rs)

Für bereits gebundene Pausen prüft der lesende Bindungsbericht an der tatsächlich gewählten Druckquelle getrennt, ob das ursprüngliche Pausenvorkommen fortgeführt wurde und ob alle Druckeingaben des eingefrorenen Zusammenhangs über die Schreibübergaben hinweg unverändert belegt sind. [Bindungsbericht für native Innenpausen](selector_derivation_contract_native_inner_rest_binding_report.md)

Für neue Bindungen fehlt noch ein Geometrienachweis, den die zuständige Regel vor dem Schreiben verwenden kann. Dazu braucht sie eine Untergrenze von 0,50 Zwischenräumen über alle erlaubten Layoutlagen. Eine einzelne Messung bestätigt nur die konkret geprüfte Fassung. [Zulassung der Stimmrolle](MATHEMATIK.md#kapitel-6-19)

### Erhalt weiterer Pausenträger

**Offene Alternative A′ für Pausenträger.** Im ersten Windows-Lauf r2063 stellt die Pausenarithmetik nach einer zwischenzeitlichen Ersetzung durch neutrale Cursorzeit 58 Pausenträger wieder her. Ihre XML-Felder stimmen mit denen der jeweiligen Ausgangspause überein. Am Ende sind 21 davon mit denselben Stimmkoordinaten sichtbar belegt. Die Alternative würde geeignete Pausenträger direkt bewahren. Dafür fehlt die bis zum tatsächlichen Eingriff fortgesetzte Bindung an das ursprüngliche Vorkommen und seine Rolle im gewählten Render-Zustand. Für die Abnahme steht zudem ein direkter Windows-Vergleich aus, der dieselben späteren Entscheidungen und das gleiche finale Notenbild bestätigt. A′ bleibt auch in r2067 offen. [Windows-Prüfstand](evidence/r2063/README.md#pausenträger-zwischen-ir16-und-ir17) · [Erhalt gebundener Pausen](MATHEMATIK.md#kapitel-6-20)

<a name="fermate"></a>

<details>
<summary>Ein Beweis für zwei Hände</summary>

Spiele auf dem Klavier mit der linken Hand C–E–G und gleichzeitig mit der rechten dasselbe eine Oktave höher. Beide Hände legen erst vier, dann drei Halbtöne zurück. Die rechte hat den ganzen Weg über zwölf Halbtöne Vorsprung.

</details>
