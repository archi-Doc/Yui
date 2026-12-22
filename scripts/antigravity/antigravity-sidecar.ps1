# Antigravity sidecar (untested in the app): waits for every registered conversation and messages it on every Notify.
$wait = {
    param($Root, $File)
    while ($true) {
        & "$Root\goen-wait.exe" $File.BaseName
        switch ($LASTEXITCODE) {
            0 { agentapi send-message (-split (Get-Content $File))[1] 'Goen notified you. Check all pending work and handle it; if there is none, stop.' }
            2 { }
            default { return }
        }
    }
}
$jobs = @{}
while ($true) {
    foreach ($file in Get-ChildItem "$PSScriptRoot\agents" -ErrorAction Ignore | Where-Object { (Get-Content $_) -like 'antigravity *' }) {
        if ($jobs[$file.BaseName].State -notin 'NotStarted', 'Running') {
            $jobs[$file.BaseName] = Start-ThreadJob $wait -ArgumentList $PSScriptRoot, $file -ThrottleLimit 100
        }
    }
    Start-Sleep 2
}
