$ErrorActionPreference = 'Stop'
$python = if ($env:WORKDIR_PYTHON) { $env:WORKDIR_PYTHON } else { 'python' }
& $python "$PSScriptRoot\md2docx.py" @args
exit $LASTEXITCODE
