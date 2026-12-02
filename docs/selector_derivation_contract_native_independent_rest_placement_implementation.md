# Unabhängige native Pausenplatzierung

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
ParentErrorClassContract: docs/selector_derivation_contract_role_bound_rest_band.md
ScopeNarrowingBasis: authority_or_safety_only
DiscriminativeContextOnlyNarrowing: forbidden
CausalFeature: Die gezeichnete Kontur einer an ihre eigene Notenzeile und Zeitposition gebundenen sichtbaren Pause überschreitet das aus dem neutralen Druck ermittelte Zeilenband.
CausalFeature: Eine Bewegung benötigt die vollständig gebundene Druckkontur einschließlich der sichtbaren Punkte und zugehörigen Hilfslinien sowie ein nachgewiesenes örtliches Einsatzfeld. Die notierte Dauer bestimmt die erwartete Glyphe.
CausalFeature: Wechselwirkungen möglicher Lagen und der unveränderten Konturen begrenzen eine Konfliktgruppe. Fremde Formen und unveränderte Pausen bleiben Hindernisse.
CausalFeature: Die gemeinsame Wiederöffnungsprüfung bestätigt die Lage jeder geänderten Pause, die unveränderten Hindernisse und die Druckgeometrie außerhalb der freigegebenen Pausenkonturen.
NonCausalContextExcluded: Werk, Einspielung, Dateiname, Taktnummer, absolute Tonhöhe, technische Stimmnummer, Auffindungsreihenfolge und Häufigkeit im Korpus.

Die eigene Notenzeile ergibt sich aus der gebundenen nativen Satzquelle und
dem neutralen Druck. Das Band reicht auf beiden Seiten einen lokalen
Linienabstand über die äußeren Linien hinaus. Der visuelle Zweck der Pause
und ihre metrische Dauer bleiben erhalten. Manuelle Pausenlagen bleiben
unverändert. Halbe und Ganze gehen erst mit vollständigem Nachweis des
zugehörigen Umrisses in die Platzierung ein.

Bei unverändertem Nachweis für eine bestehende Platzierung bewahrt die
Erweiterung deren Lage. Die bisherige Freigabeklasse dient damit als
Ausgangspunkt für die Regressionssicherung. Eine Pause ohne vollständigen
Beleg oder ohne zulässige Wahl bleibt in ihrer Ausgangslage. Eine unbekannte
Kontur einer zusätzlich betrachteten Pause lässt den bisherigen Beleg
unabhängiger Vorkommen bestehen, soweit die vorhandene unveränderte
Druckgeometrie als Hindernis gebunden werden kann. Entscheidungen für
geometrisch unabhängige Gruppen teilen kein Suchbudget. Zusätzliche
Änderungen benötigen eine gemeinsam bestätigte Wiederöffnung. Bei
ausbleibender Bestätigung kann der vorab bestimmte Plan für die bisherige
Freigabeklasse zum Zug kommen.

Die Gegenproben umfassen einen Konflikt ohne gemeinsame Lage, eine mögliche
Kollision mit dem nativen Umriss einer darin unverändert bleibenden Pause,
eine geometrisch unabhängige Pause und dieselben Vorkommen nach Permutation
sowie Verdopplung eines unabhängigen Falls. `MusicXML` und die musikalischen
Eigenschaften der Pausen bleiben unverändert. Die Veröffentlichung bindet das
PDF an genau die wieder geöffnete MSCX.
