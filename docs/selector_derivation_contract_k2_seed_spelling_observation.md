# Beobachtung chromatischer Schreibung am gebundenen Seed

SelectorDerivationContract: causal_class_first_v1
SelectorChange: yes
SelectorRole: error_classification
ParentErrorClassContract: docs/selector_derivation_contract_k1_chromatic_seed_spelling.md
KnownWitnessUsedForFeatureDerivation: no
TargetConditionedFeatureNarrowing: no
ClassDefinitionPrecedesCorpusDistribution: yes
UniquenessIsOutcomeNotGoal: yes
RepairSelectorSeparatedFromErrorClass: yes
CausalFeatureNecessityReview: complete
CorpusDistributionPurpose: measurement_only
CorpusDistributionMayRefineClassToKnownWitness: no
ScopeNarrowingBasis: causal_class_only
DiscriminativeContextOnlyNarrowing: forbidden
MultiplicityInvarianceContract: candidate_duplication_v1
IndependentCandidateDuplicationInvariant: yes
ScorewideMultiplicityAsWriteAuthority: forbidden
GlobalRankingOfIndependentCandidates: forbidden
MultiplicityDecisionScope: local_candidate_or_explicit_conflict_group
CandidateDuplicationProbe: required_before_productive_write
CausalFeature: Die gebundene Vorzeichnung bestimmt, welcher Originalanschlag chromatisch ist. Das halboffene gebundene Klangintervall und der geschriebene leitereigene Grundton bestimmen den vollständigen gleichzeitigen Durdreiklang.
CausalFeature: Die gebundene, funktionsgerecht geschriebene Quinte belegt den Klang. Der Terzbuchstabe folgt dem Grundton und die klingende Tonhöhe bleibt gleich.
CausalFeature: Dominantseptakkorde werden gesondert beobachtet. Ein gebrochener Dreiklang wird an den gebundenen Anschlägen desselben metrischen Schlags und Notensystems abgelesen. Stimme, Anschluss und belegte Balkengruppe werden einzeln ausgewiesen.
CausalFeature: Die vollständige gleichzeitige o7-Menge enthält genau vier Tonklassen in Kleinterzabständen. Eine Auflösung erfordert am unmittelbar folgenden Anschlag einen gebundenen Dur- oder Molldreiklang mit dem Zielton einen Halbton oberhalb des Leittons in derselben eindeutig gebundenen Stimme.
CausalFeature: Zwei aufeinanderfolgende gleichgerichtete Halbtöne in derselben eindeutig gebundenen Stimme belegen einen Durchgang. Mehrdeutige Stimmen, ungebundene Anschläge und widersprüchliche Haltefragmente lassen den Stimmbeleg offen.
NonCausalContextExcluded: Werk, Titel, Datei, Taktetikett, absolute Tonhöhe, Register, Zahlenwert einer Stimm- oder Quellenidentität und Häufigkeit im Korpus.

Der Projektbericht liest den bereits versiegelten Seed am vorhandenen
U0-Berichtspunkt. Er verwendet dessen gebundene Notenspannen, die vom
Seed-Owner übernommene Metrik und die erhaltenen Originalanschläge.
Eine fehlende Bindung führt zu einem offenen Befund.

Für die Terzenbeobachtung gilt weiterhin die genauere Ableitung in
`docs/selector_derivation_contract_bound_chromatic_chord_third.md`.

Die Gruppensperre misst die einheitliche Schreibung pro Tonklasse,
geschriebenem Takt und System. Über gebundene Haltefragmente gekoppelte
Gruppen werden gemeinsam betrachtet. Der Bericht weist Konflikte und
Schreiboktavwechsel vor und nach dieser Prüfung aus. Die Ergebnisse von
#66 und der R′-Vergleich sind Vergleichsdaten im Bericht.

K3-0 betrachtet jeden chromatischen Originalanschlag mit einem b-Vorzeichen
in einer Kreuztonart oder einem Kreuzvorzeichen in einer b-Tonart. Die
Vorzeichnung liefert den Schriftkontext. Die Auflösung kann auch zu einem
Dreiklang außerhalb der Vorzeichnung führen. Die gleichzeitige Menge wird
am Anschlag aus halboffenen Notationsintervallen gelesen. Die Tonklassen der
mit dem geschriebenen Schlag überlappenden Anschläge stehen in einem
eigenen Feld. Für die vollständige gleichzeitige Menge nennt der Bericht
alle vier Leitton- und Zieltonklassen. Die eindeutige Auflösung enthält die
beiden Quellanschläge und die aus der Zielschreibung gelesene Leittonschreibung.
Der Stimmbeleg verlangt eine übereinstimmende gebundene Stimme und ein
eindeutiges aktives Notationsfragment dieser Stimme an den beteiligten Anschlägen.

Der Bericht gibt je Originalanschlag eine Klasse in folgender Rangfolge
aus.

1. K2a gesperrt
2. K2b
3. o7 belegt
4. Durchgang
5. offen

Die einzelnen Belege und #66 stehen in eigenen Feldern. Je Stück gibt es
einen Zähler pro Klasse und eine Zeile für Köpfe mit mehreren Belegen.
Diese Zeile enthält die Gesamtzahl und die Verteilung nach Paaren. Die
Rangfolge dient der Berichtszählung. Sie erteilt keine Schreibbefugnis.
Synthetische Proben decken die vier o7-Lesarten, Schlag-Union,
Auflösungsrichtung, mehrdeutige und fehlende Stimm- oder Klangbelege,
Durchgänge, Klassenüberschneidungen, Transposition und unabhängige
Duplikation ab.

Die Abnahme prüft für den Elternstand und den Take dieselben MusicXML-
Ausgaben, dieselben MSCX nach Normalisierung generierter IDs und die
PDF-Seiten bei gleicher Rasterung. Der Bericht schreibt keine Notation.

## Weitere Prüf- und Berichtswege des Abschluss-Takes

Die gemeinsame WAV-Zulassung verwendet die vorhandenen Bedingungen aus
`docs/selector_derivation_contract_optional_wav_time_admission_implementation.md`.
Der Stapel zählt die vorhandenen Zulassungsbefunde vor seiner Ausgabe.
Bei einer unlesbaren Aufnahme überträgt der Decoder den konkreten
Lese- oder Formatfehler. Eine neue Prüfung liest dieselben Eingabepfade
erneut ein. Die Regeln für Notationszeit und WAV-Abgleich bleiben die
Regeln des bestehenden Owners.

Die Render-Berichtsspur verwendet die Zuordnung aus der gebundenen
FinalLayout-Schreibentscheidung. Sie zählt genau die Originalköpfe im
zugehörigen Render-Dokument. Ein bloß ähnliches oder später ohne passenden
Beleg geändertes Dokument liefert einen unbekannten Befund. Diese
Zuordnung ist eine Leseprojektion des bereits angenommenen Schreibbelegs.

Die Pausenketten-Zählung verwendet die bestehende, an den Eingang des
E022-Owners gebundene Kandidatenbeobachtung aus
`docs/selector_derivation_contract_fragmented_rest_observation_reuse.md`.
Sie zählt die zugelassenen Pausenketten-Kandidaten, deren erste sichtbare
Pause im selben gebundenen Dokument einen verborgenen Akkordton trägt.
Ein fehlender Eingang wird als nicht auswertbar ausgewiesen. Null zählt
als Befund dieses Laufs, ohne eine Aussage zur Erreichbarkeit zu treffen.
Eine unabhängige Duplikation erhöht nur den zugehörigen Berichtszähler.
Die Zählung beeinflusst weder die Zulassung noch die Reihenfolge der
Kandidaten oder die Schreibentscheidung.
