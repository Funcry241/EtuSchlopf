# Windows-Prüfnachweis für EtuSchlopf r2126

Windows nahm **r2126 / 0.10.1839** mit `.\run.cmd --take --all` an.
Der Vollkorpus verwendete 15 Projekte mit MIDI und WAV. Die Galerie enthält
57 PDF-Seiten. Jede Partitur hat eine gebundene Druckquelle und eine Vorschau.

[Notengalerie](../../examples/README.md#notenbilder) ·
[Druckquellentabelle](score-source.tsv) · [SHA-256 der Galeriedateien](score-sha256.txt)

| Prüfung | Ergebnis |
| --- | --- |
| Build, Strict Clippy, Renderer und Korpuslauf | Exitcode 0 |
| Strict-Tests | 3.506 bestanden, 0 fehlgeschlagen, 11 ignoriert |
| Angenommenes Quellpaket | `f78bb73296b704e7cf9222592d0bb9e05cb5ac3cf5e56e26863575726eafb564` |
| Installierter Quellsnapshot | `4e8b64778a56d1c15654359f910b6212aff01c17b538afd66070029dd4f53e66` |
| Windows-Prüfexport | `da2793dcdd8130b4d8b8d4683b7f5fcfbe814340229d54114e9c59ff10cc04bb` |

Die [Release-Metadaten](accepted-release.json) führen zwei SHA-256-Prüfsummen.
`inventory_sha256` gehört zum vollständigen nativ angenommenen Quellbestand.
`build_inventory_sha256` bindet die öffentlichen Engine-, Test- und
Build-Eingaben. Beim Paketbau prüft der Workflow diese Eingaben erneut und
kompiliert direkt aus dem Git-Stand. Die öffentliche EXE hat eigene Startproben.

Die Ergebnisse des gesonderten r2115-Laufs mit MIDI allein stehen in dessen
[Prüfnachweis](https://github.com/Funcry241/EtuSchlopf/blob/a2d04f2ea8bb608a8161f8d2b694e5cf13ef2867/docs/evidence/r2115/README.md#gegenprobe-ohne-wav).

<details>
<summary>Wer blättert um?</summary>

Die Maus hebt schon das Blatt, aber der Dachs hält den letzten Ton noch fest.
Erst als beide die Pause sehen, wendet sie die Seite.

</details>

<a name="fermate"></a>

<details>
<summary>Das Pult mit der zweiten Stimme</summary>

Auf dem Pult liegen zwei Blätter. Der Otter reicht der Maus das untere. „Die Töne
kennst du schon“, sagt er. „Heute spielst du die andere Stimme.“
[Zur Fermate in der Notengalerie](../../examples/README.md#fermate)

</details>
