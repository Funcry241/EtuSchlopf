# Stimm- und Einsatzbindung bei der nativen Pausenplatzierung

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
CausalFeature: Die gezeichnete Kontur einer an ihre Zeile und Zeitposition gebundenen sichtbaren Pause überschreitet das im neutralen Druck ermittelte Zeilenband. Diese bereits akzeptierte Fehlerklasse bleibt Maßstab der Platzierungsprüfung.
CausalFeature: Bei gleichzeitig gezeichneten Ereignissen muss sich der Pausenkörper nach einer Bewegung weiterhin derselben belegten Einsatzspalte zuordnen lassen. Der Träger ist im Layout und im selben Zeitsegment nachgewiesen.
CausalFeature: Eine Bewegung muss die belegte Stimmseite relativ zum zugehörigen gezeichneten Gegenpart auf derselben Zeile bewahren. Die Relation wird aus den gebundenen Trägern und der neutralen Lage bestimmt.
CausalFeature: Zulassung und Wiederöffnung prüfen dieselbe Bindung. Punktierungen bleiben Teil der Kollisionsprüfung. Bei erforderlicher, aber mehrdeutiger Trägerbindung oder ohne zulässige Position bleibt die native Kontur als Hindernis wirksam.
NonCausalContextExcluded: Werk, Einspielung, Dateiname, Taktnummer, absolute Tonhöhe, technische Stimmnummer als Stellvertreter einer musikalischen Rolle, Auffindungsreihenfolge und Häufigkeit im Korpus.

Die aus dem Renderer gebundene Rhythmuszelle und die Kollisionsfreiheit sind
weiterhin erforderlich. Bei einem geteilten Einsatz legt der tatsächlich
gezeichnete Träger fest, woran die horizontale Zuordnung gemessen wird.
Die gezeichnete Hauptkontur der Pause trägt diese Zuordnung, während die
Punktierung zusätzlich auf Freiraum geprüft wird. Für die Stimmseite ist
die vertikale Relation zur belegten anderen Linie in derselben Anzeigezeile
maßgeblich. Eine Stimme darf auch dann mehrdeutig sein, wenn die technische
Stimmnummer bekannt ist.

Die geometrische Zulassung entscheidet vor der Wahl einer Position. Der
Wiederöffnungsbeleg prüft die wirklichen gezeichneten Umrisse und die
dazugehörigen Träger. Die Position eines unabhängigen Vorkommens darf sich
bei Permutation oder Verdopplung eines fremden Falls nicht ändern. Die
geprüfte MSCX bleibt die gebundene Quelle der nativen PDF-Ausgabe.
