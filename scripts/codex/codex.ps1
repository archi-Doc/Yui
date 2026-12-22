# Codex async Stop hook: keeps waiting after the turn and wakes the session with "codex queue" on every Notify.
$ErrorActionPreference = 'Stop'
$agent = & "$PSScriptRoot\goen-session.ps1" codex
if (!$agent) { exit 0 }

# Use the Codex that runs this hook: the desktop app bundles its own version, which is not on PATH.
$codex = Get-Process -Id $PID
while ($codex -and $codex.Name -ne 'codex') { $codex = $codex.Parent }
if (!$codex) { exit 1 }

while ($true) {
    & "$PSScriptRoot\goen-wait.exe" $agent.Id
    switch ($LASTEXITCODE) {
        0 { & $codex.Path queue --thread $agent.Session --message 'Goen notified you. Check all pending work and handle it; if there is none, stop.' | Out-Null }
        2 { }
        3 { exit 0 }
        default { exit 1 }
    }
}
