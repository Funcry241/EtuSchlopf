# Sichtbare Pausen einer gebundenen musikalischen Nebenlinie im Takt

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
ErrorClassName: elision_or_disassociation_of_visible_rest_in_bound_local_side_line
CausalFeature: an independently authorized musical side line has a positively sounding original occurrence in the physical measure and a complete source-bound account of sounding time on all staves
CausalFeature: existing visible rests of that line, rooted in the original seed and transferred by their actual lineage, exactly represent a positive metrically writable silent component of that measure
CausalFeature: the observed transition removes positive visible coverage of that interval or assigns its visible representation to a different or unbound line in the established written-voice assignment
NonCausalContextExcluded: project, work, performance, filename, printed measure number, instrument or track name, register, pitches, numeric track and voice labels, specific durations, writer number, corpus multiplicity and frequency

## Taktpflicht und ursprünglicher Träger

Sei $M$ der physische Takt eines Parts mit den Grenzen des gebundenen metrischen Plans. Eine musikalische Nebenlinie $L$ trägt mindestens ein eigenes klingendes Originalvorkommen mit positivem Schnitt mit $M$. Eine bereits autorisierte Linienbindung weist die Zugehörigkeit der klingenden Träger zu $L$ nach. Die technische Spurnummer dient der Darstellung. Die vollständige klingende Belegung umfasst auch verborgene Träger, Haltefortsetzungen und Material derselben Linie auf anderen Notenzeilen. Eine offene Herkunfts-, Belegungs- oder Zeitbindung ergibt „kein Nachweis“.

Wir betrachten eine maximale positive Zusammenhangskomponente $J$ der Taktzeit, die von keinem klingenden Träger von $L$ belegt ist. Dadurch gelten Anfang, Innenlücke und Ende nach derselben Regel. Der metrische Plan muss eine exakte Darstellung von $J$ erlauben. Für diese Erhaltungsklasse ist $J$ bereits in sichtbare Pausen der Linie zerlegt. Ihre ursprünglichen Seed-Vorkommen und die vollständige, überlappungsfreie Deckung von $J$ sind im Ausgangsoperand belegt. In einem Takt ohne klingendes Vorkommen von $L$ entsteht aus dieser Klasse keine Pausenpflicht. Die [Randklasse](selector_derivation_contract_cross_barline_visible_rest_retention.md) hat weiterhin ihren eigenen Anwendungsbereich.

## Verletzung im tatsächlichen Schreibübergang

Für einen über den tatsächlichen Übergang gebundenen Nachzustand sei $V$ die Vereinigung der Intervalle jener sichtbaren Pausenträger, die dieselbe Pflicht innerhalb der nachgewiesenen geschriebenen Stimme von $L$ decken. Die Klasse ist belegt, wenn $J \setminus V$ positive Dauer hat. Ein Forward erhält gegebenenfalls die Cursorzeit. Sichtbare Zeit in einer anderen geschriebenen Stimme deckt die Pflicht von $L$ ebenfalls nicht. Eine gleichwertige sichtbare Zerlegung zählt, soweit Originalbezug, exakte Cursorzeit und gemeinsame Stimmzuordnung erhalten sind.

Eine Änderung der numerischen Stimmbezeichnung durch eine Darstellung wie FinalChord #65 kann dieselbe Linie fortsetzen. Das setzt einen eindeutigen Nachweis der gemeinsamen Ausgabestimme für die klingenden und sichtbaren Pausenträger in den tatsächlichen Operanden voraus. Ändern sich nur die Tonträger, zählt der Pausenträger in der bisherigen Stimme bei belegter abweichender Zuordnung nicht mehr zu $V$. Bei offenem Übergang oder offener Zuordnung bleibt die Gruppe ohne Nachweis. Die Definition erteilt keine neue Linien-, Planungs- oder Schreibbefugnis. Die Produktionslogik für die Fortsetzung ist Gegenstand eines späteren Implementierungsvertrags.

## Synthetische Gegenproben

| Fall | Urteil |
|---|---|
| Eine gebundene Nebenlinie klingt am Anfang des Takts und setzt im Folgetakt fort. Ein Forward ersetzt ihre sichtbare Endpause. | Die sichtbare Deckung fehlt. |
| Die Nebenlinie endet im betrachteten Takt. Im Folgetakt schweigt sie vollständig. | Die sichtbare Endpause gehört zum aktiven Takt. Der Folgetakt erzeugt keine Pflicht. |
| Eine selbständige Linie klingt nur in der Taktmitte. Die beiden Lücken sind metrisch exakt beschreibbar und ursprünglich sichtbar. | Anfang und Ende sind unabhängig prüfbare Pflichten. |
| In einer Lücke klingt ein gleich hoher Ton aus einer anderen gebundenen Linie. | Der Ton gehört der anderen Linie. Die lokale Stille von $L$ bleibt. |
| Ein verborgener klingender Träger oder ein Haltefragment derselben Linie belegt die fragliche Zeit. | Dieses Teilintervall gehört zur klingenden Zeit. |
| Alle Träger einschließlich der Pause erhalten dieselbe neue Stimmbezeichnung. In der Gegenprobe wechseln nur die klingenden Träger. | Die gemeinsame Umbenennung erhält die Zuordnung. Die Gegenprobe verletzt sie bei eindeutig belegtem Wechsel der klingenden Linie. |
| Herkunft, vollständige Belegung oder metrische Zerlegung bleibt offen. | Die betroffene Gruppe bleibt ohne Nachweis. |
| Ein zweiter unabhängiger synthetischer Fall kommt hinzu oder technische Labels werden permutiert. | Die Entscheidung für die erste Gruppe bleibt bei entsprechend transportiertem Beleg gleich. |

Die Generatorfälle sind unabhängig vom Korpus. Korpusbeobachtungen messen nach Annahme der Definition die Abdeckung und liefern Ausgabebelege.
