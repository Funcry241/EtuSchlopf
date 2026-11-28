# Stimmbelegung für gebundene Flanken und eine eigene Innenpause

SelectorDerivationContract: causal_class_first_v1
SelectorChange: yes
SelectorRole: repair_scope
KnownWitnessUsedForFeatureDerivation: no
TargetConditionedFeatureNarrowing: no
ClassDefinitionPrecedesCorpusDistribution: yes
UniquenessIsOutcomeNotGoal: yes
RepairSelectorSeparatedFromErrorClass: yes
CausalFeatureNecessityReview: complete
CorpusDistributionPurpose: measurement_only
CorpusDistributionMayRefineClassToKnownWitness: no
MultiplicityInvarianceContract: candidate_duplication_v1
IndependentCandidateDuplicationInvariant: yes
ScorewideMultiplicityAsWriteAuthority: forbidden
GlobalRankingOfIndependentCandidates: forbidden
MultiplicityDecisionScope: local_candidate_or_explicit_conflict_group
CandidateDuplicationProbe: required_before_productive_write
ParentErrorClassContract: docs/selector_derivation_contract_owned_inner_rest_role.md
ScopeNarrowingBasis: authority_or_safety_only
DiscriminativeContextOnlyNarrowing: forbidden
CausalFeature: Eigenständige geschriebene Flanken, eine eigene sichtbare Innenpause und eine vollständig klingende Gegenbahn liefern die örtliche zweistimmige Gruppe.
CausalFeature: Der bestätigte ursprüngliche Schreiber bindet jeden weitergereichten Träger. Beim Balkenschreiber führen die vollständige ursprüngliche Notenkopie und eine reine Layoutkopie der unveränderten direkten Kindknoten die Identität weiter. Jede Innenpause muss der ursprüngliche, ungeteilte Pausenträger bleiben.
CausalFeature: Die tatsächlich benutzten beiden Anzeigestimmen, ihre Cursorintervalle und die schon geplante Zuordnung zum Notensystem müssen zusammenpassen. Eine dritte gekoppelte Bahn entzieht der Gruppe das Schreibrecht.
NonCausalContextExcluded: Werk, Partiturtitel, Nummer des Takts, IDs als Auswahlmerkmal, absolute Tonhöhe, numerische Stimmlabels und Zahl unabhängiger Vorkommen.

Die vorhandene Kurs- und Notationszeitplanung bindet den Rang vor dem ersten MusicXML. Die physische Herkunft bleibt getrennt von metrischen Koordinaten und Darstellungsstimmen. Für bereits vorhandene Cursorträger gilt zusätzlich die im Parent festgelegte Klasse in `docs/selector_derivation_contract_accompanying_written_cursor.md`. Ein Konflikt betrifft auch Flanken, Haltefragmente und gemeinsam benötigte Cursor.

Überlappt eine beteiligte Gegenbahn einen selbständigen stillen Cursor nur teilweise, fehlt die gemeinsame Bindung für dessen Restintervall. Der Eingabeplan behält die gesamte Gruppe einschließlich ihrer Flanken, Haltefortsetzungen und Cursor im Ausgangszustand. Eine Grenzberührung oder ein zeitlich getrennter Träger entsteht dadurch nicht als Konflikt. Die bereits vorhandene Platzierung einer Begleitung auf der anderen Zeile speist dieselbe Konfliktprüfung vor der Stimmenzuordnung und den späteren tatsächlichen Arrangementlauf.

## Rollenbeweis aus notierten Intervallen

Je Notenzeile bilden gleiche notierte Klangintervalle einen Akkordknoten. Zusammenhängende Haltefragmente desselben Tons zählen als ein Intervall. Echte Überlappungen verbinden Knoten. Bei einer Randberührung endet der erste Knoten vor dem Einsatz des nächsten. Bei höchstens zwei gleichzeitig aktiven Knoten ist die Zweifärbung jeder zusammenhängenden Gruppe bis auf Tausch bestimmt. Die Rollen folgen aus der Tonhöhenordnung der Akkorde. Unisono liefert keine Richtung. Widerspruch, ineinandergreifende Tonhöhen, fehlende Überlappung und eine dritte rhythmische Schicht lassen die mathematische Zuordnung offen.

## Zulassung und Bericht

Der erste MusicXML-Schreiber übernimmt die nach r2034 zulässigen Stimmrollen, sofern die gebundenen Noten-, Pausen- und Cursorträger die gemeinsame Darstellung erlauben. Dazu gilt die bisherige Orientierung über die verbundenen Träger einschließlich der Pausenflanken. Der Graph liefert die zusätzliche Aussage über die klingenden Intervalle.

Vor dem ersten MusicXML prüft der Stimmrollen-Owner die Zulassung. Für eine zusätzliche Gruppe fehlt in diesem Stand der Geometrienachweis über alle erlaubten Layoutlagen. In diesem Fall meldet der Owner „kein Nachweis“ und behält die Darstellungsspuren des Ausgangsplans. Bei aktiviertem Bogenmodus mit explizitem Renderer meldet er denselben Grund für sonst zulässige Pausengruppen. Für jede erkannte Pausengruppe erscheint genau ein Ausgang mit Notenzeile, Takt, Pausentick und den zugehörigen Quellen. Der Bericht nennt bei Übernahmen, ob sich eine Stimme gegenüber dem anfänglichen Cursorplan dieses Laufs ändert.

## Messung am Schlussrender

Fortgesetzt gebundene Pausen werden automatisch platziert. Die Schlussmessung bestimmt den konservativ nachgewiesenen Abstand am unveränderten finalen Renderer-Eingang. Markierte und unmarkierte Schattenkopie müssen dieselbe Geometrie haben. Der lokale Linienabstand liefert den Maßstab für die geforderten 0,50 Zwischenräume.

Bei einer Bindung des abgenommenen Ausgangsstands meldet die Messung, ob der Nachweis erbracht werden konnte. Die Geometriebeobachtung greift ausschließlich lesend auf die übernommenen Träger zu. Die späte Höhenwahl für andere Pausen folgt dem Vertrag `selector_derivation_contract_rest_band_independent_evidence.md`.

Die Dauerableitung, das Tempo, die Halsentscheidung, die Balken und die Pausenzerlegung haben ihre jeweiligen Zuständigkeiten.
