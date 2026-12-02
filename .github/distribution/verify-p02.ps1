[CmdletBinding(DefaultParameterSetName = 'Binary')]
param(
    [Parameter(Mandatory, ParameterSetName = 'Binary')][string]$Exe,
    [Parameter(Mandatory)][string]$Renderer,
    [string]$MusicFonts,
    [Parameter(Mandatory, ParameterSetName = 'Binary')][string]$Proof,
    [Parameter(Mandatory, ParameterSetName = 'Render')][switch]$RendererOnly,
    [Parameter(Mandatory, ParameterSetName = 'Gallery')][switch]$GalleryOnly
)

function Export-ReferencePdf {
    param([string]$Source, [string]$Pdf)

    $arguments = '-o', ('"' + $Pdf + '"'), ('"' + $Source + '"')
    $process = Start-Process -FilePath $rendererPath -ArgumentList $arguments -WorkingDirectory $root -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw "MuseScore reference render failed ($($process.ExitCode))" }
}

$ErrorActionPreference = 'Stop'
$rendererPath = (Resolve-Path -LiteralPath $Renderer).Path
$gallery = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../../docs/examples')).Path
$verifier = Join-Path $PSScriptRoot 'verify-p02.py'
$root = Join-Path ([IO.Path]::GetTempPath()) ('etuschlopf-p02-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $root | Out-Null
$settingsFile = $null
$savedSettings = $null

try {
    if ($MusicFonts) {
        $musicFontsPath = (Resolve-Path -LiteralPath $MusicFonts).Path.Replace('\', '/')
        # MuseScore's Windows QSettings path uses the roaming known folder.
        $settingsDirectory = Join-Path ([Environment]::GetFolderPath('ApplicationData')) 'MuseScore'
        $profile = Join-Path $settingsDirectory 'MuseScore4.ini'
        if (Test-Path -LiteralPath $profile -PathType Leaf) {
            $savedSettings = [IO.File]::ReadAllBytes($profile)
        }
        New-Item -ItemType Directory -Force -Path $settingsDirectory | Out-Null
        $settingsFile = $profile
        @('[application]', "paths\myMusicFonts=$musicFontsPath") | Set-Content -LiteralPath $settingsFile -Encoding utf8
    }

    if (!$RendererOnly -and !$GalleryOnly) {
        $exePath = (Resolve-Path -LiteralPath $Exe).Path
        $proofPath = [IO.Path]::GetFullPath($Proof)
        if (Test-Path -LiteralPath $proofPath) { throw 'A previous p02 result already exists' }
        python $verifier prepare $root
        if ($LASTEXITCODE -ne 0) { throw 'Chopin p02 fixture preparation failed' }
    }

    $rendererEnvironment = @{
        ETUSCHLOPF_PDF_RENDERER = $rendererPath
        APPDATA = (Join-Path $root 'AppData/Roaming')
        LOCALAPPDATA = (Join-Path $root 'AppData/Local')
        TEMP = (Join-Path $root 'Temp')
        TMP = (Join-Path $root 'Temp')
    }
    $originalEnvironment = @{}
    foreach ($name in $rendererEnvironment.Keys) {
        $originalEnvironment[$name] = [Environment]::GetEnvironmentVariable($name, 'Process')
        if ($name -ne 'ETUSCHLOPF_PDF_RENDERER') {
            New-Item -ItemType Directory -Force -Path ($rendererEnvironment[$name]) | Out-Null
        }
    }
    try {
        foreach ($name in $rendererEnvironment.Keys) {
            [Environment]::SetEnvironmentVariable($name, $rendererEnvironment[$name], 'Process')
        }
        if ($RendererOnly) {
            $renderXml = Join-Path $gallery 'chopin-op10-no3-p02-r2067.render.musicxml'
            $candidatePdf = Join-Path $root 'p02-r2067-renderer-check.pdf'
            Export-ReferencePdf -Source $renderXml -Pdf $candidatePdf
            $referenceNative = Join-Path $gallery 'chopin-op10-no3-p02-r2070.mscx'
            $nativeReferencePdf = Join-Path $root 'p02-r2070-renderer-check.pdf'
            Export-ReferencePdf -Source $referenceNative -Pdf $nativeReferencePdf
        } elseif ($GalleryOnly) {
            $sources = Join-Path $PSScriptRoot '../../docs/evidence/r2067/score-source.tsv'
            $rows = @(Import-Csv -LiteralPath $sources -Delimiter "`t")
            if ($rows.Count -ne 15) { throw 'Expected 15 r2067 gallery sources' }
            foreach ($row in $rows) {
                $name = $row.Galeriedatei
                if ($name -notmatch '^[a-z0-9-]+-r2067(?:\.render)?\.musicxml$') { throw 'Unexpected gallery source name' }
                $renderXml = Join-Path $gallery $name
                if ((Get-FileHash $renderXml -Algorithm SHA256).Hash.ToLowerInvariant() -ne $row.'SHA-256') {
                    throw "Gallery source checksum mismatch for $name"
                }
                $candidatePdf = Join-Path $root ($name -replace '(?:\.render)?\.musicxml$', '.pdf')
                Export-ReferencePdf -Source $renderXml -Pdf $candidatePdf
            }
        } else {
            & $exePath (Join-Path $root 'Chopin_op10_no3_p02.mid') *> (Join-Path $root 'p02-run.log')
            if ($LASTEXITCODE -ne 0) { throw "Packaged EXE failed the Chopin p02 start probe ($LASTEXITCODE)" }
            $runs = @(Get-ChildItem -LiteralPath (Join-Path $root 'EtuSchlopf-Ergebnisse') -Directory -Filter 'Lauf-*')
            if ($runs.Count -ne 1) { throw 'Expected one new Chopin p02 result directory' }
            $native = Join-Path $runs[0].FullName 'Chopin_op10_no3_p02.mscx'
            $null = Get-Item -LiteralPath $native
            $reopenedPdf = Join-Path $root 'p02-reopened-mscx.pdf'
            Export-ReferencePdf -Source $native -Pdf $reopenedPdf
        }
    } finally {
        foreach ($name in $originalEnvironment.Keys) {
            [Environment]::SetEnvironmentVariable($name, $originalEnvironment[$name], 'Process')
        }
    }

    if ($RendererOnly) {
        python $verifier pdf $candidatePdf (Join-Path $gallery 'chopin-op10-no3-p02-r2067.pdf')
        if ($LASTEXITCODE -ne 0) { throw 'r2067 renderer reference verification failed' }
        python $verifier pdf $nativeReferencePdf (Join-Path $gallery 'chopin-op10-no3-p02-r2070.pdf')
    } elseif ($GalleryOnly) {
        python $verifier gallery $root $gallery
    } else {
        python $verifier verify $root $gallery $proofPath $reopenedPdf
    }
    if ($LASTEXITCODE -ne 0) { throw 'Chopin p02 result verification failed' }
} finally {
    try {
        if ($settingsFile) {
            if ($null -ne $savedSettings) {
                [IO.File]::WriteAllBytes($settingsFile, $savedSettings)
            } elseif (Test-Path -LiteralPath $settingsFile) {
                Remove-Item -LiteralPath $settingsFile -Force
            }
        }
    } finally {
        Remove-Item -LiteralPath $root -Recurse -Force
    }
}
