$ErrorActionPreference = 'Stop'
$python = if ($env:WORKDIR_PYTHON) { $env:WORKDIR_PYTHON } else { 'python' }
$previousPath = $env:PATH
$tesseractDir = Join-Path $env:ProgramFiles 'Tesseract-OCR'
try {
    if (-not (Get-Command tesseract.exe -CommandType Application -ErrorAction SilentlyContinue) -and
        (Test-Path -LiteralPath (Join-Path $tesseractDir 'tesseract.exe') -PathType Leaf)) {
        $env:PATH = "$previousPath;$tesseractDir"
    }
    if (-not (Get-Command magick.exe, identify.exe -CommandType Application -ErrorAction SilentlyContinue)) {
        $imageMagick = @(Get-ChildItem -LiteralPath $env:ProgramFiles -Filter 'ImageMagick*' -Directory |
            Where-Object { Test-Path -LiteralPath (Join-Path $_.FullName 'magick.exe') -PathType Leaf })
        if ($imageMagick.Count -gt 1) {
            throw 'Multiple ImageMagick installations found; add the desired installation to PATH.'
        }
        if ($imageMagick.Count -eq 1) {
            $env:PATH = "$env:PATH;$($imageMagick[0].FullName)"
        }
    }
    & $python "$PSScriptRoot\doc-visuals.py" @args
    $result = $LASTEXITCODE
}
finally {
    $env:PATH = $previousPath
}
exit $result
