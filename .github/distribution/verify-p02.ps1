param(
    [Parameter(Mandatory)][string]$Exe,
    [Parameter(Mandatory)][string]$Renderer,
    [Parameter(Mandatory)][string]$Proof
)

$ErrorActionPreference = 'Stop'
$exePath = (Resolve-Path -LiteralPath $Exe).Path
$rendererPath = (Resolve-Path -LiteralPath $Renderer).Path
$proofPath = [IO.Path]::GetFullPath($Proof)
if (Test-Path -LiteralPath $proofPath) { throw 'A previous p02 result already exists' }
$gallery = Join-Path $PSScriptRoot '../../docs/examples'
$verifier = Join-Path $PSScriptRoot 'verify-p02.py'
$root = Join-Path ([IO.Path]::GetTempPath()) ('etuschlopf-r2063-p02-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $root | Out-Null

try {
    python $verifier prepare $root
    if ($LASTEXITCODE -ne 0) { throw 'Chopin p02 fixture preparation failed' }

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
        & $exePath (Join-Path $root 'Chopin_op10_no3_p02.mid') *> (Join-Path $root 'p02-run.log')
        if ($LASTEXITCODE -ne 0) { throw "Packaged EXE failed the Chopin p02 start probe ($LASTEXITCODE)" }
    } finally {
        foreach ($name in $originalEnvironment.Keys) {
            [Environment]::SetEnvironmentVariable($name, $originalEnvironment[$name], 'Process')
        }
    }

    python $verifier verify $root $gallery $proofPath
    if ($LASTEXITCODE -ne 0) { throw 'Chopin p02 result verification failed' }
} finally {
    Remove-Item -LiteralPath $root -Recurse -Force
}
