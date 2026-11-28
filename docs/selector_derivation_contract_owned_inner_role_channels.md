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

## Experimentelle Freigabe für eine automatische Sechzehntelpause

Der frühe Kursplan kann einen Abstand zur gleichzeitig klingenden Gegenstimme aus deren diatonischer Lage relativ zum geplanten Schlüssel ermitteln. Die Arbeitsprobe verwendet die unskalierten Konturen einer regulären Leland-Sechzehntelpause und eines regulären schwarzen oder halben Notenkopfes. Sie prüft den exakten notierten Dauernanteil und die durchgehend klingende Gegenstimme. Die Pausenkontur soll höchstens einen lokalen Linienabstand über die äußeren Linien hinausragen. Die signierte vertikale Lücke zum Gegenkopf beträgt mindestens einen halben lokalen Linienabstand. Der mögliche und der sichere Bereich müssen auch mit einer Reserve von 1/64 Linienabstand dieselbe einzige Rasterlage liefern. Eine automatische Pause nahe am System kann nur auf eine ganze Zwischenraumweite einrasten. Liegt die einzige geometrische Lösung dazwischen, behält die gesamte Gruppe ihre ursprüngliche Stimme.

Das Labor prüft beide Klavierzeilen, beide Rollen, benachbarte diatonische Lagen und beide Kopfformen. Die weitere Einbaufreigabe verlangt außerdem die tatsächliche Schlüssel- und Zeichenlage, Nachbarzeichen, Halteketten sowie den Vergleich mit der schon erreichten Drucklage des Vorgängers. Ein bestimmter Takt und ein bestimmter Display-Ton können kein Schreibrecht erteilen.

Der erste MusicXML-Schreiber setzt die gemeinsam geplanten Stimmen für klingende Träger, Innenpause und beteiligte Cursor. Die Erzeugungsprüfung bindet die Stimme an das konkrete Notenelement und dessen Intervall. Sie erkennt eine Ruheposition am direkten MusicXML-Kind `rest`, auch wenn dieses eine explizite Anzeigetonhöhe enthält. Die automatische Lage genügt in der hier geprüften Klasse. Bleiben mehrere Lagen möglich, behält die Gruppe ihre ursprüngliche Schreibspur.

Die späte SVG-Höhenwahl nimmt fortgesetzt gebundene Pausen vor der Geometrieprüfung aus ihrer Auswahl. Für andere Pausen gilt weiterhin der eigenständige Nachweis im Vertrag `selector_derivation_contract_rest_band_independent_evidence.md`.
