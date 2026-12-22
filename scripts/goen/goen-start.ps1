# Run once by the agent: registers this session under a Goen id. The app's hook or sidecar then keeps goen-wait running.
# agents/<id>.txt holds "<app> <session>", so an id belongs to one session and the last registration wins.
param([string]$Id)
$ErrorActionPreference = 'Stop'
if ($Id -cnotmatch '^[a-z0-9-]+$') { throw 'usage: goen-start.ps1 <id>  (a-z, 0-9 and - only)' }

$sessions = @(
    if ($env:CLAUDE_CODE_SESSION_ID) { "claude $env:CLAUDE_CODE_SESSION_ID" }
    if ($env:CODEX_THREAD_ID) { "codex $env:CODEX_THREAD_ID" }
    if ($env:ANTIGRAVITY_CONVERSATION_ID) { "antigravity $env:ANTIGRAVITY_CONVERSATION_ID" }
)
if ($sessions.Count -ne 1) { throw "expected one agent session, found $($sessions.Count)" }

$agents = New-Item -ItemType Directory -Force "$PSScriptRoot\agents"
Get-ChildItem $agents | Where-Object { (Get-Content $_) -eq $sessions[0] } | Remove-Item
Set-Content "$agents\$Id.txt" $sessions[0]
"Registered as '$Id'. Goen will wake this session after the turn ends. Do not run goen-wait yourself."
