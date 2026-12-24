# Regel M im terminalen Druckplan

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
ParentErrorClassContract: docs/selector_derivation_contract_joint_register_reading_context.md
ScopeNarrowingBasis: authority_or_safety_only
DiscriminativeContextOnlyNarrowing: forbidden
MultiplicityInvarianceContract: candidate_duplication_v1
IndependentCandidateDuplicationInvariant: yes
ScorewideMultiplicityAsWriteAuthority: forbidden
GlobalRankingOfIndependentCandidates: forbidden
MultiplicityDecisionScope: local_candidate_or_explicit_conflict_group
CandidateDuplicationProbe: required_before_productive_write
WriterTopologyContract: existing_writer_root_only_v1

CausalFeature: Die Richtung einer Oktavlinie widerspricht dem wirksamen Schlüssel oder nur ein Anschlag trägt die Linie. Beide Notenzeilen werden über ganze betroffene Takte gemeinsam geplant. Der zeitliche Umfang, die Schlüssel an den Rändern, die Vorzeichen der klingenden Töne und zusammenhängende Bindungen bestimmen die zulässigen Varianten.
NonCausalContextExcluded: Stück, Dateiname, Taktzahl, Seite, Tonfolge als Erkennungsmerkmal, Korpusgröße, absolute Zeit und Identifikatoren.

Die Richtung wird am Anfang der Linie geprüft. Ein späterer Schlüsselwechsel in einer sonst mehrteiligen Linie begründet allein keine Änderung. Für die Höhe jedes Kopfes gilt der Schlüssel an seinem tatsächlichen Einsatz. Alle Zeilenwechsel erhalten die klingende Schreibweise und die Bindekette. Die Oktavspanne dient als konservativer Schutz kompakter Akkorde. Eine einzelne Hand lässt sich aus den Eingabedaten nicht beweisen.

Die dynamische Programmierung wertet in dieser Reihenfolge aus
1. Zahl der Anschläge je Zeile mit mehr als drei Hilfslinien
2. Schlüsselwechsel mit doppeltem Gewicht innerhalb der Zählzeit und Anschläge mit Zeilenwechsel
3. geteilte Akkorde und verkürzte Nachbarlinien
4. benötigte Hilfslinien je Anschlag, Zeile und Seite
5. versetzte Köpfe einschließlich gebundener Fortsetzungen

Die frühere Registerstufe behält ihre strikte Balkenprüfung. Erst im folgenden Schritt können maximal zusammenhängende Teile einer belegten Gruppe neu gesetzt werden. Jede Kante muss auf derselben Ebene im Original unmittelbar benachbart sein. Pausen und Zeitvorschübe werden nicht überbrückt. Einzelnoten erhalten Fähnchen nach Notenwert. Die Zuordnung zum Quellton bleibt unverändert. Pausen folgen der bestehenden Stimme. Ein über beide Zeilen durchgezogener Balken ist nicht Teil dieser Regel.

Jedes Fenster wird vollständig gesetzt und unabhängig nachgerechnet, bevor der Druckplan übernommen wird. Bei fehlender Zulassung bleibt das Fenster unverändert. Das Protokoll nennt den Grund. Die Arbeitskopie des Druck-XML ist vom veröffentlichten Render-XML getrennt.

Zusätzliche Prüfungen
- Zwei überlappende Rückwechsel in derselben Taktzeile eröffnen eine reine Schlüsselprüfung. Die Planung fasst angrenzende betroffene Takte zusammen und belässt Akkorde, Notenzeilen und Oktavlinien. Nur eine echte Verringerung der Wechsel wird angenommen.
- Der vorgelagerte Gruppentransfer prüft vorab, ob er einen Balken mit derselben Halsrichtung in einen anderen legen würde. Bei fehlendem Richtungsnachweis entfällt die Verlegung.
- Die Fortsetzung der Oktavlinie liegt außerhalb der Notenzeile. Der gewöhnliche Anfangsabstand genügt, solange kein Endhaken unmittelbar am Taktanfang den Text begrenzt. In diesem Fall liefert die wirkliche Beschriftungsbreite den Platzbedarf. Die geometrische Prüfung bleibt aktiv.
