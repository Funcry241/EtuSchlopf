# Beleg der gedruckten Anfangstempomarke aus MIDI-Spielzeit

SelectorDerivationContract: causal_class_first_v1
SelectorChange: no
SelectorRole: error_class_definition
KnownWitnessUsedForFeatureDerivation: no
TargetConditionedFeatureNarrowing: no
ClassDefinitionPrecedesCorpusDistribution: yes
UniquenessIsOutcomeNotGoal: yes
RepairSelectorSeparatedFromErrorClass: yes
CausalFeatureNecessityReview: complete
CorpusDistributionPurpose: not_yet_measured
CorpusDistributionMayRefineClassToKnownWitness: no
ParentErrorClassContract: none
ErrorClassDefinitionIndependentOfKnownWitness: yes
MultiplicityInvarianceContract: candidate_duplication_v1
IndependentCandidateDuplicationInvariant: yes
ScorewideMultiplicityAsWriteAuthority: forbidden
GlobalRankingOfIndependentCandidates: forbidden
MultiplicityDecisionScope: local_candidate_or_explicit_conflict_group
CandidateDuplicationProbe: required_before_productive_write
CausalFeature: Eine an MIDI und Partituranfang gebundene ausdrückliche Tempovorgabe belegt die notierte Einheit, Punktierung, Rate und einen gegebenenfalls angegebenen Tempotext.
CausalFeature: Ohne Partiturvorgabe belegen dieselben zwei regulären Quellanschläge die MIDI-Spielzeitspanne und die notierten Viertel. Die Dauer einer Tonaufnahme kann davon unabhängig variieren.
CausalFeature: Bei tickgebundener Notationszeit belegt ein am ersten Anker bereits wirksamer expliziter MIDI-Tempowert die gesamte Messspanne bis vor den letzten Anker. Eine konstante Rate ergibt eine exakte Marke. Eine wechselnde Rate bei vollständigem Tempobeleg oder aus einer Einspielung erschlossene Notationszeit ergibt einen Durchschnitt.
CausalFeature: Die im gebundenen Anfangsmetrum geltende Zählzeit wandelt die Viertelrate in die sichtbare Einheit um. Das Rundungsergebnis dient der Anzeige. Die MusicXML-Wiedergabe verwendet Viertel pro Minute.
NonCausalContextExcluded: Werk, Titel, Datei- und Profilname, Etüden- oder Taktkennzeichen, Tonhöhe, Stimme als Ersatz für Zeitbindung, Reihenfolge gleichzeitiger Töne, WAV-Dauer, Audiostille, Solverrang, Korpuszugehörigkeit, Häufigkeit, Korpuswerte, Rendererbild und feste Geschwindigkeitsschwellen.

## Fehlerklasse und Vorrang

Eine gedruckte Anfangstempomarke verfehlt ihre Herkunft, wenn sie bei gleichen
gebundenen musikalischen Zeiten von der WAV-Dauer, Vor- oder Nachstille oder
einer nachgeschalteten Klemmung abhängt. Eine gültige ausdrückliche
Partiturvorgabe hat Vorrang. Sie behält Notenwert, Punktierung, Schlagzahl und
gegebenenfalls Tempotext. Der bestehende Eingangsvertrag prüft ihre Bindung an
die MIDI und den Partituranfang. Seine Fehlerbehandlung gilt auch für eine
fremde, ungültige oder mehrdeutige Vorgabe.

## Beleg aus dem zugelassenen Zeitplan

Für die errechnete Marke zählen der erste und der letzte gebundene reguläre
Anschlagszeitpunkt. Für beide kommen der MIDI-Tick und die notierte Position
von denselben Quellanschlägen. Vorschläge, reine Wiedergabeereignisse und
ungebundene Ereignisse liefern keine Anker. Gleichzeitige Töne eines Akkords
belegen denselben Zeitpunkt unabhängig von ihrer Anlieferungsreihenfolge.
Fehlen zwei unterschiedliche gebundene Zeitpunkte oder ist eine der Spannen
nicht positiv, bleibt die Marke ohne Partiturvorgabe aus.

Seien $Q$ die notierten Viertel zwischen den beiden Positionen und $S$
die MIDI-Spielzeit in Sekunden zwischen den zugehörigen Quellticks. Die
MIDI-Tempokarte bestimmt $S$ über die innerhalb dieser Spanne wirksamen
Abschnitte, einschließlich des vor dem ersten Anschlag gesetzten Werts.
Die ungerundete Viertelrate ist $60Q/S$. Aufnahmezeit außerhalb der Anker
und WAV-Daten gehen in diese Rechnung nicht ein.

Bei tickgebundener Notationszeit muss am ersten Anker bereits ein
explizites MIDI-Tempo gelten. Damit ist das halboffene Messintervall vom
ersten bis vor den letzten Anker vollständig belegt. Ein erstes Tempoereignis
nach dem ersten Anker ergibt in diesem Pfad keine Marke. Ein Wechsel genau
am letzten Anker verändert die Messung nicht. Bei vollständig belegter
konstanter Rate ist die Angabe exakt. Wechselnde Rate bei vollständigem
Beleg oder erschlossene Notationszeit einer freien Einspielung ergibt einen
Durchschnitt mit „ca.“. Bei freier Einspielung kann auch die technische
MIDI-Vorgabe die Spielzeit bestimmen.

## Darstellung am bestehenden Schreibweg

Für eine errechnete Marke bestimmt die gebundene Eröffnungstaktart die
sichtbare Zählzeit. Bei den zusammengesetzten Takten mit Zähler 6, 9 oder 12
und Nenner 8 oder 16 umfasst sie drei Nennernoten. Das ergibt etwa die
punktierte Viertel in 6/8 und 9/8 und die punktierte Achtel in 12/16. In den
übrigen vereinbarten Fällen gilt die Nennernote, etwa die Halbe in 2/2 oder
die Achtel in 3/8. Die sichtbare Rate wird unmittelbar aus der ungerundeten
Viertelrate umgerechnet und dann einmal gerundet. Für den MusicXML-Soundwert
gilt die Viertelrate des gleichen Belegs. Eine Rundung der sichtbaren Rate
bestimmt den Soundwert nicht. Die ausdrückliche Partiturvorgabe bleibt von
dieser Darstellungsvorschrift für errechnete Marken ausgenommen.

Die Entscheidung gehört an den bestehenden Tempo-Owner. Der additive
E036-Schreiber übernimmt den gebundenen Wert und die sichtbare Angabe am
Partituranfang. Für eine passende vollständige Angabe bleibt der zweite Aufruf
ohne zusätzliche Tempodirection. Bei nur sichtbarer Angabe oder nur vorhandenem
Wiedergabewert prüft derselbe Schreibweg jeweils die fehlende Hälfte. Widersprüche
brauchen die bereits geltende Prüfung vor einem Eingriff. Es gibt keine
nachgeschaltete Korrektur oder Bereinigung.

## Gegenproben und Folgevertrag

Synthetische Eingaben belegen konstantes explizites Tempo, einen Wechsel
zwischen den Ankern und einen Wechsel genau am letzten Anker. Bei
tickgebundener Notationszeit prüfen sie das erste Tempoereignis vor, auf und
nach dem ersten Anker. Weitere Proben prüfen freie Einspielung ohne
Tempoereignis, Vorrang der Partiturvorgabe, fehlende oder zeitgleiche Anker
und ein gültiges Ergebnis unter 40. Vor- und Nachstille, Umbenennen,
Verschieben der Taktetiketten und die Reihenfolge der Töne eines Ankerakkords
lassen gleiche gebundene Zeiten gleich entscheiden. 62,4 Viertel pro Minute
ergeben in 6/8 nach einmaliger Rundung 42 punktierte Viertel. Die drei
Schreibproben verwenden ein bereits passendes vollständiges Paar, nur eine
sichtbare Angabe und nur einen Wiedergabewert. Wiederholung erzeugt keine
weitere Angabe. Ein zusätzlicher unabhängiger Prüffall verändert die
Entscheidung eines bestehenden Falls nicht.

Ein späterer Take muss diese angenommene Fehlerklasse unverändert als
Elternvertrag referenzieren und die synthetischen Fälle vor dem produktiven
Schreiben nachweisen. Der Korpusvergleich dient der Abnahme. Dieser Take
fixiert die Fehlerklasse und definiert keinen produktiven Selektor.

[Grundsatz #1042](https://potschlopf.alpinesong8.chatgpt.site/beitrag/1042#beitrag-1042) ·
[Anker und Gegenproben #1044](https://potschlopf.alpinesong8.chatgpt.site/beitrag/1044#beitrag-1044) ·
[Zählzeit #1048](https://potschlopf.alpinesong8.chatgpt.site/beitrag/1048#beitrag-1048) ·
[Schreiberproben #1049](https://potschlopf.alpinesong8.chatgpt.site/beitrag/1049#beitrag-1049) ·
[Abnahmegrenzen #1052](https://potschlopf.alpinesong8.chatgpt.site/beitrag/1052#beitrag-1052) ·
[Explizites Tempo am ersten Anker #1064](https://potschlopf.alpinesong8.chatgpt.site/beitrag/1064#beitrag-1064)
