param(
    [Parameter(Mandatory = $true)]
    [string]$PreviousRef,

    [Parameter(Mandatory = $true)]
    [string]$CurrentRef
)

$ErrorActionPreference = 'Stop'

git diff --quiet --no-ext-diff --no-renames $PreviousRef $CurrentRef -- `
    src tests .cargo .github/workflows .github/scripts `
    ':(glob)workdir/**/*.py' ':(glob)workdir/**/*.ps1' `
    ':(glob)workdir/**/*.sh' workdir/requirement.txt `
    Cargo.toml Cargo.lock build.rs VERSION privacy-shield.rc `
    privacy-shield.manifest icon.ico ':(exclude,glob)**/*.md'

$gitExitCode = $LASTEXITCODE
switch ($gitExitCode) {
    0 { 'false' }
    1 { 'true' }
    default { throw "Could not compare release changes (git exit code $gitExitCode)." }
}
# Git uses exit code 1 for differences; it is not a failed workflow step.
$global:LASTEXITCODE = 0
