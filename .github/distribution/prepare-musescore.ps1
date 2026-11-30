param([Parameter(Mandatory)][string]$Root)

$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Path $Root | Out-Null
$msi = Join-Path $Root 'MuseScore.msi'
Invoke-WebRequest 'https://github.com/musescore/MuseScore/releases/download/v4.7.5/MuseScore-Studio-4.7.5.260831071-x86_64.msi' -OutFile $msi
if ((Get-FileHash $msi -Algorithm SHA256).Hash.ToLowerInvariant() -ne '07b0f3292612e2df4c7e0632deb790add51b218f0ee33f7fecaa6111dd279ec6') { throw 'MuseScore MSI checksum mismatch' }
$rendererRoot = Join-Path $Root 'renderer'
$extract = Start-Process msiexec.exe -ArgumentList "/a `"$msi`" /qn TARGETDIR=`"$rendererRoot`"" -Wait -PassThru
if ($extract.ExitCode -ne 0) { throw "MuseScore extraction failed ($($extract.ExitCode))" }
$renderers = @(Get-ChildItem $rendererRoot -Recurse -File | Where-Object { $_.Name -in 'MuseScore4.exe','MuseScore.exe','MuseScore Studio.exe','MuseScore Studio 4.exe' })
if ($renderers.Count -ne 1) { throw 'Expected one MuseScore executable' }
$renderers[0].FullName
