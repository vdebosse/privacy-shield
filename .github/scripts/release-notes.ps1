param(
    [Parameter(Mandatory = $true)]
    [AllowEmptyString()]
    [string]$Previous,

    [Parameter(Mandatory = $true)]
    [AllowEmptyString()]
    [string]$Current
)

$ErrorActionPreference = 'Stop'

function Get-UnreleasedEntries {
    param([string]$Changelog)

    $sections = [regex]::Matches(
        $Changelog,
        '(?ms)^##[ \t]+Unreleased[ \t]*(?:\r?\n|\z)(?<body>.*?)(?=^##[ \t]+|\z)'
    )
    if ($sections.Count -ne 1) {
        throw 'Changelog must contain exactly one Unreleased section.'
    }

    $entries = [System.Collections.Generic.List[object]]::new()
    $item = [System.Collections.Generic.List[string]]::new()
    $heading = $null

    function Save-Entry {
        if ($item.Count -gt 0) {
            $entries.Add([PSCustomObject]@{
                Heading = $heading
                Text = ($item -join "`n").TrimEnd()
            })
            $item.Clear()
        }
    }

    foreach ($line in ($sections[0].Groups['body'].Value -split '\r?\n')) {
        if ($line -match '^###[ \t]+\S') {
            Save-Entry
            $heading = $line.TrimEnd()
        } elseif ($line -match '^[-*+][ \t]+\S') {
            if (-not $heading) {
                throw 'A changelog entry is missing its category heading.'
            }
            Save-Entry
            $item.Add($line)
        } elseif ([string]::IsNullOrWhiteSpace($line)) {
            if ($item.Count -gt 0) {
                $item.Add('')
            }
        } elseif ($line -match '^[ \t]+\S' -and $item.Count -gt 0) {
            $item.Add($line)
        } else {
            throw "Unsupported content in Unreleased changelog: $line"
        }
    }
    Save-Entry
    return $entries.ToArray()
}

$previousEntries = @(Get-UnreleasedEntries $Previous)
$currentEntries = @(Get-UnreleasedEntries $Current)
$remaining = [System.Collections.Generic.Dictionary[string, int]]::new(
    [System.StringComparer]::Ordinal
)
foreach ($entry in $previousEntries) {
    $key = $entry.Heading + "`0" + $entry.Text
    if (-not $remaining.ContainsKey($key)) {
        $remaining[$key] = 0
    }
    $remaining[$key]++
}

$notes = [System.Collections.Generic.List[string]]::new()
$lastHeading = $null
foreach ($entry in $currentEntries) {
    $key = $entry.Heading + "`0" + $entry.Text
    if ($remaining.ContainsKey($key) -and $remaining[$key] -gt 0) {
        $remaining[$key]--
        continue
    }
    if ($entry.Heading -cne $lastHeading) {
        if ($notes.Count -gt 0) {
            $notes.Add('')
        }
        $notes.Add($entry.Heading)
        $notes.Add('')
        $lastHeading = $entry.Heading
    }
    $notes.Add($entry.Text)
}

if ($notes.Count -eq 0) {
    'No notable changes since the previous release.'
} else {
    $notes -join "`n"
}
