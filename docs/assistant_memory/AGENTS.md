# Einstieg in EtuSchlopf

Für eine Aufgabe zuerst die passende Zeile unten lesen, dann die genannte Funktion und den zugehörigen Vertrag öffnen. Historische Berichte sind nur bei einer konkreten Rückfrage zur Vorgeschichte nötig.

## Lesereihenfolge

1. **Eingabe und Zeit** – MIDI-Quellereignisse, Raster und Aufführungsdauer.
2. **Seed** – erste geschriebene Dauern, Pausen, Schlüssel, Stimmen und Tonhöhenschreibung.
3. **Arrangement und Master** – Stimmen, Balken und Halsrichtungen konkretisieren.
4. **FinalChord und Render** – belegte Fortsetzungen in die letzte MusicXML-Fassung überführen.
5. **Druck** – Nullvergleich, native Druckprojektion und anschließende Ausgabeprüfung.

## Owner-Landkarte

Die Nummern rechts verweisen auf die [Schreiberpopulation](../../src/build_gate/destructive_transformation_population_v1.tsv). Sie benennen die zugeordneten Übergänge; bei einer Querschnittszeile bleibt die konkrete Wirkung in der TSV beschrieben. Die Quittungsspalte bezeichnet die Bindung an der genannten ersten Schreibphase.

| Entscheidung | Erster Schreiber | Eingabe | Ausgabe | Schreibphase | Quittung | Spätere Schreiber laut TSV |
|---|---|---|---|---|---|---|
| Dauer | `src/midi_seed.rs::resolve_open_performance_durations` | Getaktete Quellangriffe und offene Dauern | Geschriebene Dauern | Seed | keine | 17, 52 |
| Haltewert und Pausen | `src/midi_seed/performance_release.rs::reconcile_inferred_seed_intervals` | Quellangriff, Messdauer und belegte Fortsetzung | Haltewert und geschriebene Lücke | Seed | SeedRhythmicOccurrence | 15, 16, 21, 24, 30, 31, 32, 33, 34, 35, 36, 37, 39, 41, 43, 44, 45, 46, 47, 48, 51, 54, 55, 56, 63, 67, 69 |
| Stimme und Akkord | `src/arrangement.rs::arrange_piano_musicxml_with_profile` | Seed-Fassung und Arrangementprofil | Arrangierte Stimmen und Akkorde | Arrangement | keine | 1, 3, 4, 7, 9, 10, 13, 14, 23, 25, 26, 27, 40, 62, 64, 65 |
| Hals | `src/notation_final_stems.rs::plan_master_stem_directions` | Stimmen, Akkorde und Balkenzusammenhang | Halsschreibplan für den Master | Master | keine | keine |
| Balken | `src/arrangement.rs::arrange_piano_musicxml_with_profile` | Metrum und Stimmen der Seed-Fassung | Erste Balkenstruktur | Arrangement | keine | 53 |
| Enharmonik | `src/midi_seed.rs::midi_to_musicxml_seed_with_profile_and_hotspots` | MIDI-Tonhöhen und Seed-Tonalität | Erste Tonhöhenschreibung | Seed | SeedSpellingObservation | 8, 60, 66 |
| Schlüssel und Oktave | `src/midi_seed.rs::midi_to_musicxml_seed_with_profile_and_hotspots` | Register und Systeme der Quellnoten | Anfangsschlüssel und Grundschreibung | Seed | keine | 49, 50, 61 |
| Sichtbarkeit, Artikulation und Layout | `src/pipeline_shards/notation_endpoint_layout_core.rs::plan_visual_layout_pressure_decisions` | Geschriebene Noten und Layoutanforderungen | Plan für den Drucksatz | Layout | keine | 2, 5, 6, 11, 12, 18, 19, 20, 22, 28, 29, 38, 42, 57, 58, 59, 68 |

## Gebundene Dokumente

- [Essenz und Arbeitsregeln](020_architecture_essence_v0.md)
- [Quellinventar ESI-3](source_inventory_contract_v3.json)
- [Architekturklassifikation ARCH-4](architecture_classification_contract_v4.json)
- [Schreiberpopulation und Signaturen](../../src/build_gate/destructive_transformation_population_v1.tsv)

<details>
<summary>Fundstück</summary>

Der Siebenschläfer sucht zuerst die Stelle, die schreibt.

</details>
