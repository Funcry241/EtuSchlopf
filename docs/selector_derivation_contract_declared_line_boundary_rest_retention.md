# Erhalt vorhandener Randpausen bei ausdrücklich gebundenen Quellstimmen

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
ParentErrorClassContract: docs/selector_derivation_contract_cross_barline_visible_rest_retention.md
ScopeNarrowingBasis: authority_or_safety_only
DiscriminativeContextOnlyNarrowing: forbidden
CausalFeature: Die bereits qualifizierte originale MIDI-Stimmdeklaration bindet beide Quellanschläge und die vollständige Belegung ihrer Linie. Die rohe Ereigniszeit dieser Linie stimmt exakt mit dem gebundenen Notationsplan überein.
CausalFeature: Die physisch unmittelbar angrenzenden Flanken in benachbarten Takten und die bereits geplanten sichtbaren Pausenträger liegen im selben positiv erteilten Kurs. Die vollständige deklarierte Linie schweigt im ganzen Intervall einschließlich ihrer Belegung auf anderen Notenzeilen.
CausalFeature: Die vorhandenen Pausenträger belegen eine lückenlose Folge exakter echter Randabschnitte. Ihre Erzeugungswurzeln binden die bereits festgelegte Sichtbarkeit samt Zeile, Spur und Cursor an den tatsächlichen Ausgabezustand.
NonCausalContextExcluded: Werk, Dateiname, Taktadresse, absolute Tonhöhe, feste technische Stimmen- oder Kanalnummer, Trackreihenfolge, Renderergebnis, Anzahl der Fundstellen und konkrete Korpusnachbarn.

## Zulässige Fälle

Der MIDI-Seed verwendet die bereits zugelassene Qualifikation originaler Stimmdeklarationen. Der Beleg braucht die vollständige Quellzuordnung. Er verwendet die exakten Intervalle aller gewöhnlichen Quellereignisse der betreffenden Stimme über alle Notenzeilen. Das in der Notationszeit gebundene Intervall jedes solchen Ereignisses muss seiner exakt in die Notationszeiteinheit umgerechneten Quellzeit entsprechen. Ein unklarer Zeitbereich, eine fehlende Quellbindung oder eine nicht exakt darstellbare Pause lässt die Gruppe offen.

Beide Flanken und jede bereits geplante Pause gehören zum selben erzeugten Kurs mit autorisierter Deckung. Die direkt angrenzenden klingenden Vorkommen brauchen an beiden Enden jeweils genau eine gebundene Quelle. Eine ganze Taktpause, ein zusätzlicher stummer Takt zwischen den Flanken, mehrere mögliche Flanken oder abweichende Kurszugehörigkeit bleiben offen. Die Bindung erhält sowohl eine einzelne echte Randpause als auch zwei zusammenhängende Randteile einer einzigen Lücke. Sie bewahrt die bestehenden Erzeugungsidentitäten, Abmessungen, sichtbaren Träger, Cursorintervalle und die vorhandene Zeilen- und Spurzuordnung. Sie gibt keinen Auftrag für eine neue Pause, neue Geometrie oder Rollenverteilung.

## Proben

Frei erzeugte mehrspurige MIDI-Eingaben prüfen beide Taktseiten, unterschiedliche Taktarten und Notenzeilen sowie einen in zwei Teilpausen gegliederten Rand. Vertauschte Spurreihenfolge erhält die an der unabhängig erklärten Stimme gebundene Entscheidung. Technische Tracknamen, eine klingende Belegung und ein nicht exakt darstellbarer Randabschnitt bleiben außerhalb der Bindung. Das Rücklesen prüft die tatsächlichen ursprünglichen Wurzeln und den Erhalt derselben Träger bis zu den betroffenen Render-Schreibern.
