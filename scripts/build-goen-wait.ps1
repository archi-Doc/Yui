# Builds goen-wait.exe in release mode and copies it to artifacts/.
$ErrorActionPreference = 'Stop'

$root = Split-Path $PSScriptRoot
$project = Join-Path $root 'src/goen-wait'
$target = Join-Path $project 'target'
$artifacts = Join-Path $root 'artifacts'

cargo build --release --locked --manifest-path "$project/Cargo.toml" --target-dir $target
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

New-Item -ItemType Directory -Force $artifacts | Out-Null
Copy-Item "$target/release/goen-wait.exe" $artifacts -Force
Get-Item "$artifacts/goen-wait.exe"
