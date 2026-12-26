$ErrorActionPreference = 'Stop'
$python = if ($env:WORKDIR_PYTHON) { $env:WORKDIR_PYTHON } else { 'python' }
& $python "$PSScriptRoot\code-graph.py" @args
exit $LASTEXITCODE
