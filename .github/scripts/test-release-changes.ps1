$ErrorActionPreference = 'Stop'
$script = Join-Path $PSScriptRoot 'has-release-changes.ps1'

function Assert-ReleaseChanges {
    param([string]$Previous, [string]$Current, [string]$Expected)
    $actual = & $script -PreviousRef $Previous -CurrentRef $Current
    if ($actual -cne $Expected) {
        throw "Expected $Previous..$Current to return $Expected, got $actual."
    }
    if ($LASTEXITCODE -ne 0) {
        throw 'A successful comparison left a failing native exit code.'
    }
}

Assert-ReleaseChanges 'v1.0.15' 'v1.0.16' 'false'
Assert-ReleaseChanges 'v1.0.16' 'v1.0.18' 'true'
Assert-ReleaseChanges 'v1.0.18' 'v1.0.20' 'true'
Assert-ReleaseChanges 'v1.0.22' 'v1.0.24' 'true'
Assert-ReleaseChanges 'v1.0.24' 'v1.0.24' 'false'

$failed = $false
try {
    & $script -PreviousRef 'refs/tags/privacy-shield-nonexistent' -CurrentRef 'v1.0.24' 2>$null
} catch {
    $failed = $true
}
if (-not $failed) {
    throw 'An invalid comparison must fail instead of skipping the release.'
}

$global:LASTEXITCODE = 0
Write-Output 'Release eligibility tests passed.'
