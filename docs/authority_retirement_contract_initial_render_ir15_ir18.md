# Rückzug von IR15 und IR18 aus der initialen Render-Transaktion

AuthorityRetirementContract: authority_retirement_v1
AuthorityChange: retirement_only
ParentAuthoritySurface: src/pipeline_shards/pipeline_orchestrator_initial_render_stage.rs::run_initial_render_transaction_stage
RetirementScopePaths: src/pipeline_shards/pipeline_orchestrator_initial_render_stage.rs
CandidateClassChange: forbidden
SelectorRelationChange: forbidden
TargetSelectionChange: forbidden
MultiplicityDecisionChange: forbidden
NewPositiveWriteDecision: forbidden
ReplacementWriter: forbidden
WriterCapabilityDirection: decrease_only
CalibrationThresholdChange: forbidden
ProductDeltaScope: removal_of_parent_writes_only
CausalClassFirstBypass: forbidden
CandidateDuplicationBypass: forbidden

IR15 endet an `StrictStaffReleaseTrial`. IR18 endet an
`ExternalNotationFeedbackAudit`. Beide Kanten von
`run_initial_render_transaction_stage` werden entfernt. Die bestehenden
Implementierungen und ihre Auswahlregeln bleiben als historische Testzeugen
erhalten. Die initiale Render-Transaktion ruft sie nicht mehr auf. Die beiden
Berichtswerte tragen den Status `zurückgezogen` und keine Schreibzusage.

Die vorhandene Freigabeprüfung der sichtbaren Zeilen bleibt maßgeblich. Der
Rückzug entfernt auch die Fehlerpfade aus der Vorbereitung und Übernahme
dieser beiden Versuche. Die benachbarten IR14-, IR16- und IR17-Aufrufe und die
IR9-Probe bleiben im bestehenden Satzpfad.

C setzt einen vollständigen Windows-Lauf des akzeptierten Vorgängers mit
Writer-Trace voraus. Bericht und Writer-Trace belegen je Projekt, dass beide
Schreibpfade leer blieben. Für aufgerufene Versuche meldet der Bericht bei IR15
`adopted 0` und bei IR18 `geschrieben nein`. Ein Schreibbeleg stoppt C. Die
Ausgabeprüfung umfasst den Einzelvergleich von p01 und die Bestätigung im
zweiten Vollkorpus.
