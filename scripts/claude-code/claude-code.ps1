# Claude Code asyncRewake hook: exit code 2 wakes the idle session, so goen-wait exit codes are translated.
$ErrorActionPreference = 'Stop'
$agent = & "$PSScriptRoot\goen-session.ps1" claude
if (!$agent) { exit 0 }

do { & "$PSScriptRoot\goen-wait.exe" $agent.Id } while ($LASTEXITCODE -eq 2)
switch ($LASTEXITCODE) {
    0 { [Console]::Error.WriteLine('Goen notified you. Check all pending work and handle it; if there is none, stop.'); exit 2 }
    3 { exit 0 }
    default { exit 1 }
}
