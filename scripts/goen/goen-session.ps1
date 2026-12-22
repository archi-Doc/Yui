# Reads the hook input from stdin and returns the session with its registered Goen id, or nothing if it is not registered.
param([string]$App)
$ErrorActionPreference = 'Stop'
# Hook input is UTF-8 and contains conversation text; [Console]::In would decode it with the system code page.
$session = ([IO.StreamReader]::new([Console]::OpenStandardInput()).ReadToEnd() | ConvertFrom-Json).session_id
if (!$session) { throw 'the hook input has no session_id' }

Get-ChildItem "$PSScriptRoot\agents" -ErrorAction Ignore |
    Where-Object { (Get-Content $_) -eq "$App $session" } |
    ForEach-Object { [pscustomobject]@{ Id = $_.BaseName; Session = $session } }
