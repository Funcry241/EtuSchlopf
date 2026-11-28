# Zugehöriger Cursor bei einer lokalen Zweistimmigkeit

SelectorDerivationContract: causal_class_first_v1
KnownWitnessUsedForFeatureDerivation: no
TargetConditionedFeatureNarrowing: no
ClassDefinitionPrecedesCorpusDistribution: yes
UniquenessIsOutcomeNotGoal: yes
RepairSelectorSeparatedFromErrorClass: yes
CausalFeatureNecessityReview: complete
CorpusDistributionMayRefineClassToKnownWitness: no
MultiplicityInvarianceContract: candidate_duplication_v1
IndependentCandidateDuplicationInvariant: yes
ScorewideMultiplicityAsWriteAuthority: forbidden
GlobalRankingOfIndependentCandidates: forbidden
MultiplicityDecisionScope: local_candidate_or_explicit_conflict_group
CandidateDuplicationProbe: required_before_productive_write
SelectorChange: no
SelectorRole: error_class_definition
CorpusDistributionPurpose: not_yet_measured
ParentErrorClassContract: none
ErrorClassDefinitionIndependentOfKnownWitness: yes
ErrorClassName: existing_written_cursor_conflicts_with_received_two_lane_assignment
NonCausalContextExcluded: Werk, Taktzahl, Instrument, numerisches Stimmlabel, absolute Tonhöhe, Register, Tonart, konkrete Dauer und Auftretenshäufigkeit

CausalFeature: Eine über ursprüngliche Vorkommen und strikten lokalen Rang gebundene zweistimmige Gruppe fordert zwei verschiedene, vom Ausgabeprofil konsumierte Stimmen auf derselben Notenzeile.
CausalFeature: Ein vom Zeitplan bereits erzeugter stiller Cursorträger besitzt einen eigenen Kurs, einen belegten Anfang und ein belegtes Ende. Seine Darstellungsstimme kann beim Tausch der beiden Bahnen mit einer durchklingenden Gegenstimme kollidieren.
CausalFeature: Ein gültiger Übergang erhält Dauer, Intervall, Sichtbarkeit, eigene Pausenpflicht und Quellbindung. Zugleich müssen alle klingenden und geschriebenen Nachbarn und die Belegung der beiden Ausgabespuren gemeinsam zulässig sein.

## Entscheidung vor der Ausgabe

Der Stimmplan bestimmt den lokalen Rang aus der ursprünglichen Überlappung der klingenden Bahnen. Er bindet die tatsächliche Innenpause, ihre zwei Flanken und die Gegenbahn gemäß dem bestehenden Innenpausenvertrag. Die Wahl der Darstellungsspur folgt dieser Rolle. Der endgültige Kanalplan muss dieselben Quellvorkommen und dieselben zwei konsumierten Spuren abdecken.

Prüfe einen schon vorhandenen stillen Cursorträger gesondert, wenn der vollständige Bereich des Trägers in der klingenden Belegung der zu tauschenden Gegenbahn liegt, die bisherige Cursorbelegung mit ihr kollidieren würde und der ursprüngliche Kurs genau eine verträgliche Zielzuordnung erlaubt. Intervalle, Reihenfolge und die Menge der vorhandenen Vorkommen bleiben gebunden. Eine vorbestehende Anfangs- oder Endlücke erhält dadurch keine Innenpausenpflicht. Gemeinsame Stille und unabhängige Kursabschnitte erhalten ihren eigenen Plan.

Eine Erweiterung darf weder ein zeitliches Loch noch eine Überlappung erzeugen. Sie muss die klingenden und geschriebenen Intervalle, feste Akkord-, Balken- und Haltebindungen, die tatsächliche Ausgabekapazität und die Belegung außerhalb der Konfliktgruppe prüfen. Treffen zwei Anforderungen auf dieselbe Wurzel oder auf dieselbe Darstellungsspur, muss derselbe vollständige Beleg beide tragen. Bei fehlender Eindeutigkeit oder einer Kollision gilt die vollständige Ausgangsfassung der betroffenen Gruppe einschließlich ihrer Cursorträger. Die Planung weist den Übergang vor dem ersten produktiven Schreiben nach.

## Synthetische Gegenproben

| Veränderung | Erwartetes Verhalten |
| --- | --- |
| Zwei obere Anschläge mit Innenpause über einem durchgehenden unteren Ton. Der erste obere Ton setzt später ein. | Ein vorhandener Anfangscursor darf seine Spur mitführen, wenn alle Intervalle in beiden Spuren vollständig bleiben. Die Innenpause behält ihren eigenen Ursprung. |
| Der erste obere Ton beginnt gemeinsam mit der Gegenbahn. | Die Innenpause behält ihre Rolle. Die Anfangszuordnung entfällt. |
| Die tiefe Gegenstimme ist in belegte, lückenlos gebundene Haltefragmente aufgeteilt. | Der Rang und das Zeitintervall bleiben gebunden, wenn Ursprung, Tonhöhe und beide inneren Haltemarken die Aufteilung belegen. Lücke, Doppelbelegung oder fehlende Haltemarke öffnen die Gruppe. |
| Ein weiterer geschriebener oder klingender Träger belegt die benötigte Zielspur. | Die ganze gekoppelte Gruppe behält ihren Ausgangsplan. Zeitlich unabhängige Gruppen behalten ihren eigenen Entscheid. |
| Beide Rollen tragen korrekte Namen, der Spurkanal für eine Flanke weicht vom tatsächlich konsumierten Pausenkanal ab. | Der gemeinsame Kanalnachweis scheitert. Die Rolle allein erteilt kein Schreibrecht. |
| Transposition ohne Zeilenwechsel, Umbenennung von Kursen und technischen Labels, äquivalente metrische Verschiebung oder ein unabhängiges Motiv. | Der entsprechende lokale Entscheid bleibt erhalten. |

Die ursprüngliche Rendererquittung weist die Fortsetzung bis zur Schlussausgabe nach. Geteilte klingende Vorkommen können dieselbe Quellwurzel tragen. Für eine Innenpause verlangt der Vertrag weiterhin ihr ungeteiltes ursprüngliches Vorkommen. Ein gleich langer Cursor-Vorschub genügt dem Sichtbarkeitsnachweis nicht.
