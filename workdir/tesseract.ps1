$ErrorActionPreference = 'Stop'
$tesseract = Join-Path $env:ProgramFiles 'Tesseract-OCR\tesseract.exe'
& $tesseract @args
exit $LASTEXITCODE
