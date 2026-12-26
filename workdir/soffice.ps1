$ErrorActionPreference = 'Stop'
$soffice = Join-Path $env:ProgramFiles 'LibreOffice\program\soffice.com'
& $soffice @args
exit $LASTEXITCODE
