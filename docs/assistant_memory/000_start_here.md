# Einstieg für Assistenten

[Kurzübergabe und Druckvergleich](UEBERGABE.md) · aktueller Arbeitsstand und offene Prüfstellen.

Diese Datei zuerst lesen. Für die meisten Aufgaben genügen danach drei Schritte:

1. [050_aktueller_stand.md](050_aktueller_stand.md) nennt die Stelle, an der Revision, Annahme und Laufergebnis stehen.
2. [AGENTS.md](AGENTS.md) führt von der Aufgabe zum zuständigen Owner. Danach dessen Funktion und Vertrag öffnen.
3. Vor einem Patch in der [Essenz](020_architecture_essence_v0.md) nur die Abschnitte „Kurzform“ und „Verbindliche Vor-Patch-Denkfolge“ lesen. Einzelregeln über ihre Überschrift `# E00 –` bis `# E32 –` nachschlagen. Die Datei nicht vollständig laden.

## Sparsam arbeiten

- Bei einem Export zuerst den Annahmebeleg `accepted-*.txt`, dann `assistant_delta.json`. Einzelberichte nur gezielt mit `tools/assistant_diagnostics/kurz.py` abfragen, siehe [Kurzdiagnose](../kurzdiagnose_r2236.md).
- Große Dateien lokal auswerten. Quelltext gezielt einmal lesen, bei unverändertem Stand wiederverwenden.
- Messungen und Korpusläufe unter Linux mit dem Cargo-Profil `strict` und dem vorhandenen passenden Build. Keine doppelten Builds, keine parallelen Läufe im selben Zielverzeichnis. Rekonstruktionen getrennt von Windows-Originalen ausweisen.
- Alle Qualitäts- und Sicherheitsprüfungen bleiben verpflichtend.

## Autoritätsgrenze

Die Essenz ist **advisory only**. Sie lenkt die Suche, erteilt aber keine Erlaubnis. Maßgeblich sind die zuständigen kanonischen Contracts, Authorities und Gates aus dem aktuellen Source-Baum sowie frische Laufbelege. Ein vollständiger Source-Snapshot ist nicht automatisch ein gültiger Take-Baum.

## Nur bei passender Aufgabe

| Aufgabe | Lesen |
| --- | --- |
| Neue Selektor- oder Fehlerklassenlogik | E09, E15, E24. Die Fehlerklasse zuerst ohne selektorwirksamen Code als `error_class_definition` einfrieren. Klassifikations- und Reparaturcode darf erst in einem späteren Take auf diesen unveränderten Vertrag des angenommenen Parents verweisen. |
| Neue oder geänderte Tests | E32: synthetisch und unabhängig vom Korpus |
| Maschinenlesbarer Regelindex | `docs/assistant_memory/architecture_essence_bootstrap_v0.json`, zusammen mit `docs/assistant_memory/020_architecture_essence_v0.md` |
| Native `--inventory`-Ausgabe | `docs/assistant_memory/source_inventory_contract_v3.json`, `docs/assistant_memory/architecture_classification_contract_v4.json`, `docs/assistant_memory/inventory_xlsx_contract_v3.json` |
| Inventur durch einen Assistenten | `docs/assistant_memory/architecture_inventory_contract_v1.json`, dann `docs/assistant_memory/architecture_inventory_assistant_fast_path_v1.json` |
| Vergleich mit früheren Fehlerbildern | `docs/assistant_memory/010_known_failure_patterns.md`, `docs/assistant_external_memory.md` |
| Enharmonik | `docs/enharmonic_occurrence_identity_contract_v1.md` |

Die Auflösbarkeit dieses Einstiegs prüft `tests/architecture_essence_cold_start_readback.rs`.
