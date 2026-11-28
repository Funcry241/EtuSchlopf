# EtuSchlopf r2023 · Diagnoseexport und Halsgruppenprobe

Voraussetzung ist der unter Windows abgenommene Quellstand **0.10.1839 r2022**. Der Take `ZipHalsprobe` hat die Klasse `OutcomeProjection`.

Der Launcher kopiert Dateien beim Schreiben des Quellsnapshots und des Diagnoseexports blockweise. Direkt eingebettete ZIPs unter `source_snapshot/` bleiben außen unkomprimiert. Die Einträge im inneren ZIP behalten ihre Kompression. Die Prüfung bindet das eingebettete Quellarchiv weiterhin per SHA-256. Die Halsgruppenprobe startet separat und verwendet ausschließlich synthetische MusicXML im gewählten Nachweisordner.

## Windows-Abnahme

1. Starte r2022 im Projektordner mit `.\run.cmd --watch --all --assistant-export-pdf`. Sichere `assistant_export_latest.zip` und `target/etuschlopf_logs/etuschlopf.console.txt` vor dem nächsten Lauf unter eigenen Namen. Verwende für beide Messläufe dieselben Eingaben, denselben Renderer und dieselbe Projekt- und Worker-Aufteilung.
2. Lege `EtuSchlopf_v0_10_1839_r2023_ZipHalsprobe_unbuilt_source.zip` in den Projektordner oder in `Downloads`. Installiere über `.\run.cmd --take --watch --all --assistant-export-pdf` und prüfe im Laufergebnis die Annahme von r2023. Der Bootstrap von r2022 packt das Endarchiv beim Installieren erneut.
3. Wiederhole darum die Messung mit einem normalen `.\run.cmd --watch --all --assistant-export-pdf` unter r2023. Sichere wieder Export und Konsolenlog. Vergleiche die Werte `OuterZipMs`, `SourceSnapshotMs` und `AssistantHandoffMs` aus beiden Konsolenlogs, die Archivgrößen sowie den Spitzenarbeitssatz von `etuschlopf_launcher.exe`. Der Packschritt und der vollständige Launcher-Lauf haben unterschiedliche Messgrenzen.

Der bestehende Exportvergleich legt die Abweichungen bei Quellsnapshot, MusicXML und PDF-Raster getrennt ab. Er benötigt für den PDF-Vergleich `pypdfium2` aus `tools/assistant_diagnostics/requirements.txt`.

```powershell
py .\tools\assistant_diagnostics\compare_exports.py .\assistant_export_r2022.zip .\assistant_export_r2023.zip --out "$env:TEMP\EtuSchlopf-Ausgabevergleich-r2023"
```

Erwartet sind 30 bytegleiche MusicXML-Dateien und 58 pixelgleiche PDF-Seiten bei 144 dpi. Der Gesamtstatus `CHANGED` ist wegen der deklarierten Quelländerungen erwartbar. Prüfe dafür die Abschnitte `xml` und `pdf` in `vergleich.json`. Die äußeren ZIP-Bytes dürfen sich durch Kompression und Laufmetadaten unterscheiden.

## Synthetische Halsgruppenprobe

Starte die Probe außerhalb der Exportmessung. Für die PDF-Geometrie benötigt sie die Python-Pakete `PyMuPDF` und `fonttools`. Setze den Pfad zu derselben MuseScore-Installation wie beim normalen Lauf ein. Wähle einen neuen Ausgabeordner.

```powershell
py .\tools\assistant_diagnostics\shadow_stem_group.py --renderer 'C:\Program Files\MuseScore 4\bin\MuseScore4.exe' --out "$env:TEMP\EtuSchlopf-Schattenprobe-r2023"
```

`nachweis.json` hält die gebundenen Quell- und PDF-Prüfsummen fest. Die synthetische Probe prüft Anschlag, Tonhöhe und Dauer, die Zahl der quellengebundenen Hälse und die übrige gemessene PDF-Geometrie. Der fachliche Befund bleibt offen, bis die streng bessere Halsgruppe mit einem vollständigen Satz zulässiger Pläne und den harten Satzbefunden für die reale Passage belegt ist. [Mathe-Seite, Kapitel 6.19](https://github.com/Funcry241/EtuSchlopf/blob/main/docs/MATHEMATIK.md#kapitel-6-19)
