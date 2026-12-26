$ErrorActionPreference = 'Stop'
$python = if ($env:WORKDIR_PYTHON) { $env:WORKDIR_PYTHON } else { 'python' }
$previousPath = $env:PATH
$officeDir = Join-Path $env:ProgramFiles 'LibreOffice\program'
try {
    if (-not (Get-Command soffice.exe -CommandType Application -ErrorAction SilentlyContinue) -and
        (Test-Path -LiteralPath (Join-Path $officeDir 'soffice.exe') -PathType Leaf)) {
        $env:PATH = "$previousPath;$officeDir"
    }
    & $python "$PSScriptRoot\docx2pdf.py" @args
    $result = $LASTEXITCODE
}
finally {
    $env:PATH = $previousPath
}
exit $result
