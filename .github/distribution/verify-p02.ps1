[CmdletBinding(DefaultParameterSetName = 'Binary')]
param(
    [Parameter(Mandatory, ParameterSetName = 'Binary')][string]$Exe,
    [Parameter(Mandatory)][string]$Renderer,
    [string]$MusicFonts,
    [ValidateSet('r2128')][string]$Revision = 'r2128',
    [Parameter(Mandatory, ParameterSetName = 'Binary')][string]$Proof,
    [Parameter(ParameterSetName = 'Binary')][string]$PublicProof,
    [Parameter(ParameterSetName = 'Binary')][switch]$MidiOnly,
    [Parameter(Mandatory, ParameterSetName = 'Render')][switch]$RendererOnly,
    [Parameter(Mandatory, ParameterSetName = 'Gallery')][switch]$GalleryOnly,
    [Parameter(ParameterSetName = 'Gallery')][string]$GalleryProof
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
$evidence = Join-Path $PSScriptRoot "../../docs/evidence/$Revision"
$metadata = Get-Content -LiteralPath (Join-Path $evidence 'accepted-release.json') -Raw | ConvertFrom-Json
if ($metadata.revision -ne $Revision) { throw 'Unexpected gallery revision' }
if ($metadata.gallery_revision -ne 'r2127') { throw 'Unexpected gallery filename edition' }
$modeArguments = @()
if ($MidiOnly) { $modeArguments += '--midi-only' }
if ($GalleryProof -and (Test-Path -LiteralPath $GalleryProof)) { throw 'A previous gallery proof already exists' }
$root = Join-Path ([IO.Path]::GetTempPath()) ('etuschlopf-p02-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $root | Out-Null
$settingsFile = $null
$savedSettings = $null
$publicProjects = @()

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
        python $verifier prepare $root @modeArguments
        if ($LASTEXITCODE -ne 0) { throw 'Chopin p02 fixture preparation failed' }
        if ($PublicProof) {
            if (Test-Path -LiteralPath $PublicProof) {
                throw 'Expected a fresh public input proof for this release'
            }
            $publicProjects = @('Chopin_op10_no3_p01', 'Mozart_K331_1st-mov_p01')
            foreach ($project in $publicProjects) {
                $fixture = Join-Path $root $project
                New-Item -ItemType Directory -Path $fixture | Out-Null
                python $verifier prepare $fixture --project $project @modeArguments
                if ($LASTEXITCODE -ne 0) { throw "Public fixture preparation failed ($project)" }
            }
        }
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
            # Exercise both print formats with sources and PDFs from the accepted gallery.
            foreach ($project in @('BWV847_Fuge', 'Chopin_op10_no3_p02')) {
                $reference = $metadata.score_artifacts.$project
                $source = Join-Path $gallery $reference.print_source
                $referencePdf = Join-Path $gallery $reference.pdf
                if ((Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash -ne $reference.print_source_sha256 -or
                    (Get-FileHash -LiteralPath $referencePdf -Algorithm SHA256).Hash -ne $reference.pdf_sha256) {
                    throw "Accepted renderer reference differs for $project"
                }
                $candidatePdf = Join-Path $root $reference.pdf
                Export-ReferencePdf -Source $source -Pdf $candidatePdf
                python $verifier pdf $candidatePdf $referencePdf --all-pages
                if ($LASTEXITCODE -ne 0) { throw "Renderer reference verification failed for $project" }
            }
        } elseif ($GalleryOnly) {
            $sources = Join-Path $evidence 'score-source.tsv'
            $sourceHash = (Get-FileHash -LiteralPath $sources -Algorithm SHA256).Hash.ToLowerInvariant()
            if ($sourceHash -ne $metadata.score_source_manifest_sha256) {
                throw 'Gallery source inventory differs from the accepted manifest'
            }
            $rows = @(Import-Csv -LiteralPath $sources -Delimiter "`t")
            if ($rows.Count -ne 15 -or @($rows.Galeriedatei | Sort-Object -Unique).Count -ne 15) {
                throw "Expected 15 distinct $Revision gallery sources"
            }
            $suffixByRole = @{ Master = '.musicxml'; Render = '.render.musicxml'; MSCX = '.mscx' }
            $nativeCount = @($rows | Where-Object Typ -eq 'MSCX').Count
            $expectedNative = @($metadata.score_artifacts.PSObject.Properties | Where-Object { $_.Value.print_source_role -eq 'MSCX' }).Count
            if ($nativeCount -ne $expectedNative) { throw 'Unexpected count of accepted native gallery sources' }
            foreach ($row in $rows) {
                $name = $row.Galeriedatei
                if (!$suffixByRole.ContainsKey($row.Typ)) { throw 'Unknown gallery source role' }
                $suffix = [regex]::Escape($suffixByRole[$row.Typ])
                $namePattern = '^[a-z0-9-]+-{0}{1}$' -f $metadata.gallery_revision, $suffix
                if ($name -cnotmatch $namePattern) { throw 'Unexpected gallery source name' }
                $renderXml = Join-Path $gallery $name
                if ((Get-FileHash -LiteralPath $renderXml -Algorithm SHA256).Hash.ToLowerInvariant() -ne $row.'SHA-256') {
                    throw "Gallery source checksum mismatch for $name"
                }
                $candidatePdf = Join-Path $root ($name -replace '(?:(?:\.render)?\.musicxml|\.mscx)$', '.pdf')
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
            foreach ($project in $publicProjects) {
                $fixture = Join-Path $root $project
                & $exePath (Join-Path $fixture "$project.mid") *> (Join-Path $fixture 'run.log')
                if ($LASTEXITCODE -ne 0) { throw "Packaged EXE failed the public input probe ($project, $LASTEXITCODE)" }
            }
        }
    } finally {
        foreach ($name in $originalEnvironment.Keys) {
            [Environment]::SetEnvironmentVariable($name, $originalEnvironment[$name], 'Process')
        }
    }

    if ($GalleryOnly) {
        $galleryResult = python $verifier gallery $root $gallery --revision $Revision
        if ($LASTEXITCODE -ne 0) { throw 'Gallery result verification failed' }
        if ($GalleryProof) { $galleryResult | Set-Content -LiteralPath $GalleryProof -Encoding utf8 }
        $galleryResult
    } elseif (!$RendererOnly) {
        python $verifier verify $root $gallery $proofPath $reopenedPdf --revision $Revision @modeArguments
        if ($LASTEXITCODE -ne 0) { throw 'Chopin p02 result verification failed' }
        if ($PublicProof) {
            $publicResults = foreach ($project in $publicProjects) {
                $fixture = Join-Path $root $project
                $result = python $verifier verify-public-xml $fixture $project --revision $Revision --gallery $gallery @modeArguments
                if ($LASTEXITCODE -ne 0) { throw "Public MusicXML verification failed ($project)" }
                $result | ConvertFrom-Json
            }
            ConvertTo-Json -InputObject @($publicResults) -Depth 4 | Set-Content -LiteralPath $PublicProof -Encoding utf8
        }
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
