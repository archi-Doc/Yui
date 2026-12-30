# Commands

Run from the repository root, on Windows. Rust (MSVC toolchain, with rustfmt and Clippy) and PowerShell 7 are required.

```powershell
# Build: creates artifacts/goen-wait.exe
./scripts/build-goen-wait.ps1

# Verify before landing on main: format, lint, all tests and the release build (about a minute)
./scripts/test-landing.ps1

# Test (a few seconds, without the timeout test)
cargo test --locked --manifest-path src/goen-wait/Cargo.toml

# Test (all; about a minute, because one test waits for the timeout)
cargo test --locked --manifest-path src/goen-wait/Cargo.toml -- --include-ignored

# Test (one)
cargo test --locked --manifest-path src/goen-wait/Cargo.toml -- notify_while_waiting

# Format
cargo fmt --manifest-path src/goen-wait/Cargo.toml
```

- `artifacts/` is ignored by Git; use it for temporary output.
- `C:\Tools\goen` and the settings of the applications in the user profile are the installed copies that the owner's agents use. Changing a file in this repository does not change them. Do not modify them unless the owner asks.
- `goen-start.ps1` registers the session that runs it. Do not run it unless the owner asks.

# Structure

| Path | Contents |
| --- | --- |
| `src/goen-wait` | Goen-wait (Rust, no external crates). The program is `src/main.rs`; the tests are in `tests`. |
| `scripts` | `build-goen-wait.ps1` (build) and `test-landing.ps1` (verification before landing). |
| `scripts/goen` | Registration of a session (`goen-start.ps1`) and its lookup by the hooks (`goen-session.ps1`). |
| `scripts/claude-code`, `scripts/codex`, `scripts/antigravity` | The hook or sidecar of each application, with its settings. |
| `docs` | This guide, the [specification](SPEC.md) with links to the design documents, the [backlog](BACKLOG.md) of known issues, and the [resolved items](BACKLOG-DONE.md). |
| `Directory.Build.props`, `global.json`, `.editorconfig` | Settings for C# projects. There is no C# project yet; [Goen](Goen.md) will be the first. |

When you add the first C# project, also add StyleCop (`StyleCop.Analyzers` and `stylecop.json`), and add its build and tests to `test-landing.ps1` and to this guide.

# Tests

- `src/goen-wait/tests/goen_wait.rs` starts the real program and checks its exit code. Each test uses its own id, so the tests run at the same time and do not affect agents that are waiting.
- The PowerShell scripts, the hooks and the sidecar have no automated tests. Check them as described in [Goen-wait-hooks.md](Goen-wait-hooks.md#検証結果), and report which applications were checked.
