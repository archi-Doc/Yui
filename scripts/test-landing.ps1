#Requires -Version 7
<#
.SYNOPSIS
Verifies the current checkout before it lands on main.

.DESCRIPTION
Checks the format, lints with warnings as errors, runs all tests and builds the release version.
The steps run at the same time. It takes about a minute, because one test waits for the timeout of goen-wait.

Exit codes:
0: every step passed, and everything is committed. The commit may land.
1: a step failed. Its output is shown.
2: every step passed, but there are uncommitted changes, so the commit itself is not verified.

.EXAMPLE
./scripts/test-landing.ps1
#>
$ErrorActionPreference = 'Stop'

$root = Split-Path $PSScriptRoot
$manifest = Join-Path $root 'src/goen-wait/Cargo.toml'
$steps = @(
    @{ Name = 'format'; Command = 'cargo', 'fmt', '--check', '--manifest-path', $manifest }
    @{ Name = 'lint'; Command = 'cargo', 'clippy', '--locked', '--all-targets', '--manifest-path', $manifest, '--', '-D', 'warnings' }
    @{ Name = 'test'; Command = 'cargo', 'test', '--locked', '--manifest-path', $manifest, '--', '--include-ignored' }
    @{ Name = 'build'; Command = 'pwsh', '-NoProfile', '-File', (Join-Path $PSScriptRoot 'build-goen-wait.ps1') }
)

$commit = git -C $root rev-parse --short HEAD
if ($LASTEXITCODE -ne 0) { throw 'Could not get the commit.' }
$changes = @(git -C $root status --porcelain)
if ($LASTEXITCODE -ne 0) { throw 'Could not get the uncommitted changes.' }

$passed = 0
$steps | ForEach-Object -TimeoutSeconds 300 -Parallel {
    $program, $arguments = $_.Command
    $output = & $program @arguments 2>&1 | Out-String
    [pscustomobject]@{ Name = $_.Name; ExitCode = $LASTEXITCODE; Output = $output }
} | ForEach-Object {
    if ($_.ExitCode -eq 0) {
        $passed++
        Write-Host "$($_.Name): passed"
    }
    else {
        Write-Host $_.Output
        Write-Host "$($_.Name): FAILED" -ForegroundColor Red
    }
}

if ($passed -ne $steps.Count) { # A step that did not end in time has no result.
    Write-Host "Only $passed of $($steps.Count) steps passed." -ForegroundColor Red
    exit 1
}
if ($changes) {
    Write-Host "All steps passed, but $commit is not verified: $($changes.Count) uncommitted change(s). Commit them, and run this again before landing." -ForegroundColor Yellow
    exit 2
}

Write-Host "Passed: $commit" -ForegroundColor Green
exit 0
