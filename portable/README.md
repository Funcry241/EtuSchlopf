# Portabler Windows-Bau

Der [Windows-Lauf](https://github.com/Funcry241/EtuSchlopf/actions/runs/51666554570) baute die Engine aus 1c66fda51cbe45eccc651942bc28d67b6c962619 und den Starter aus dem damaligen r2272-Stand. Der Starter entpackt die Engine für einen Aufruf im temporären Verzeichnis und arbeitet mit Kopien der Eingaben.

Für den Bau unter Windows x64 aus dem Stammverzeichnis mit Python 3, Rust 1.98.0 und MSVC in PowerShell ausführen.

```powershell
$env:RUNNER_TEMP = (New-Item -ItemType Directory -Path (Join-Path $env:TEMP ([guid]::NewGuid().ToString()))).FullName
$env:RUSTFLAGS = '-C target-feature=+crt-static'
$env:RUSTUP_TOOLCHAIN = '1.98.0-x86_64-pc-windows-msvc'
python -B portable/build.py
```

Der Bau legt die EXE unter `dist` ab. Der private Prüfablauf in `check.py` setzt ein separates Archiv mit den 16 Original-MIDIs voraus. Die Dateien gehören nicht zum Download. [Prüfergebnisse](../docs/evidence/r2272/README.md)

## r2281

Der [Windows-Workflow](../.github/workflows/windows-download.yml) startet manuell auf main. Er liest die Revision aus ZIP_KIND.txt. Ohne Korpusprüfung entsteht nur ein Bauartefakt. Für die vollständige Prüfung muss die getrennte Übertragung der Testdaten vorab freigegeben und vorbereitet sein. Mit check_corpus prüft der Starter die 16 Eingaben gegen [die Referenz](reference.json). Nur nach erfolgreicher Prüfung werden EXE, ZIP, Lizenzarchiv, Prüfbericht und SHA256SUMS.txt als gemeinsames Artefakt abgelegt. Der Workflow erstellt keinen Release.

[Quellstand und Prüfgrenzen](../docs/evidence/r2281/README.md)
