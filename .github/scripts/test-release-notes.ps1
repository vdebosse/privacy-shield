$ErrorActionPreference = 'Stop'
$script = Join-Path $PSScriptRoot 'release-notes.ps1'

function Assert-Equal {
    param([string]$Actual, [string]$Expected)
    $Actual = $Actual.Replace("`r`n", "`n")
    $Expected = $Expected.Replace("`r`n", "`n")
    if ($Actual -cne $Expected) {
        throw "Expected:`n$Expected`nActual:`n$Actual"
    }
}

$previous = @'
# Changelog
## Unreleased
### Added

- Existing entry.
- Multiline entry
  with details.
### Fixed
- Old fix.
## [1.0.0]
### Added
- Archived entry.
'@

$current = @'
# Changelog
## Unreleased
### Added
- New entry.
- Existing entry.
- Multiline entry
  with details.
### Fixed
- New fix.
- Old fix.
## [1.0.1]
### Added
- Another archived entry.
'@

$expected = @'
### Added

- New entry.

### Fixed

- New fix.
'@
Assert-Equal (& $script -Previous $previous -Current $current) $expected
Assert-Equal (& $script -Previous $current -Current $current) 'No notable changes since the previous release.'
Assert-Equal (& $script -Previous "## Unreleased`n" -Current "## Unreleased`n") 'No notable changes since the previous release.'
Assert-Equal (& $script -Previous '## Unreleased' -Current '## Unreleased') 'No notable changes since the previous release.'

$multiline = $current.Replace('- New entry.', "- New entry.`n  with more details.")
Assert-Equal (& $script -Previous $current -Current $multiline) "### Added`n`n- New entry.`n  with more details."

$duplicate = $current.Replace('- Existing entry.', "- Existing entry.`n- Existing entry.")
Assert-Equal (& $script -Previous $current -Current $duplicate) "### Added`n`n- Existing entry."

$unicode = "## Unreleased`r`n### Added`r`n- caf$([char]0x00e9).`r`n"
Assert-Equal (& $script -Previous "## Unreleased`n" -Current $unicode) "### Added`n`n- caf$([char]0x00e9)."

foreach ($invalid in @(
    '# No unreleased section',
    "## Unreleased`nUnstructured text",
    "## Unreleased`n- Missing heading",
    "## Unreleased`n## Unreleased"
)) {
    $failed = $false
    try {
        & $script -Previous $current -Current $invalid
    } catch {
        $failed = $true
    }
    if (-not $failed) {
        throw 'Invalid changelog must fail rather than produce incomplete notes.'
    }
}

$failed = $false
try {
    & $script -Previous '# Missing previous section' -Current $current
} catch {
    $failed = $true
}
if (-not $failed) {
    throw 'Missing previous changelog must fail.'
}

Write-Output 'Release-note tests passed.'
