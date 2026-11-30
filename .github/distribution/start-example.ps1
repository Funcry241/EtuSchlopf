param([Parameter(Mandatory)][string]$Exe, [Parameter(Mandatory)][string]$Output, [string]$Renderer)
$ErrorActionPreference = 'Stop'
$root = Join-Path $env:RUNNER_TEMP 'etuschlopf-start-example'
New-Item -ItemType Directory -Path $root | Out-Null
$previous = Join-Path $root 'EtuSchlopf-Beispiel-r1994.zip'
Invoke-WebRequest 'https://github.com/Funcry241/EtuSchlopf/releases/download/v0.10.1839-r1994-windows-preview/EtuSchlopf-Beispiel-r1994.zip' -OutFile $previous
if ((Get-FileHash $previous -Algorithm SHA256).Hash.ToLowerInvariant() -ne '16c77d20bd5abf8d20b9cea78ceea3df6182fc9319a7fe9e483ccaf2de0aa8a2') { throw 'Public example input archive checksum mismatch' }
Expand-Archive $previous (Join-Path $root 'original')
$midi = @(Get-ChildItem (Join-Path $root 'original') -Recurse -File | Where-Object { $_.Extension -in '.mid', '.midi' })
if ($midi.Count -ne 1) { throw 'Expected one example MIDI' }
$wav = Join-Path $midi[0].DirectoryName ($midi[0].BaseName + '.wav')
if (!(Test-Path -LiteralPath $wav -PathType Leaf)) { throw 'Example WAV missing' }
$input = New-Item -ItemType Directory -Path (Join-Path $root 'input')
$inputMidi = Join-Path $input.FullName 'Beispiel.mid'
$inputWav = Join-Path $input.FullName 'Beispiel.wav'
Copy-Item -LiteralPath $midi[0].FullName -Destination $inputMidi
Copy-Item -LiteralPath $wav -Destination $inputWav
$before = (Get-FileHash $inputMidi,$inputWav).Hash
if (!$Renderer) {
    $Renderer = & (Join-Path $PSScriptRoot 'prepare-musescore.ps1') -Root (Join-Path $root 'musescore')
}
$env:ETUSCHLOPF_PDF_RENDERER = (Resolve-Path -LiteralPath $Renderer).Path
try {
    & $Exe $inputMidi
    if ($LASTEXITCODE -ne 0) { throw "Windows example failed ($LASTEXITCODE)" }
} finally {
    Remove-Item Env:ETUSCHLOPF_PDF_RENDERER
}
if (Compare-Object $before (Get-FileHash $inputMidi,$inputWav).Hash) { throw 'Example inputs changed' }
$pdf = @(Get-ChildItem (Join-Path $input.FullName 'EtuSchlopf-Ergebnisse') -Recurse -Filter 'Beispiel.pdf')
if ($pdf.Count -ne 1 -or $pdf[0].Length -lt 5) { throw 'Fresh example PDF missing' }
if ([Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($pdf[0].FullName), 0, 5) -ne '%PDF-') { throw 'Invalid example PDF' }
Compress-Archive -LiteralPath $inputMidi,$inputWav,$pdf[0].FullName -DestinationPath $Output
