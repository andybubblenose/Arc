param([ValidateSet('run','build','test','check','fmt','clippy')][string]$Action = 'run')
. "$PSScriptRoot/environment.ps1"
switch ($Action) {
    'run' { & cargo run --locked -p arc-app }
    'build' { & cargo build --locked --workspace }
    'test' { & cargo test --locked --workspace }
    'fmt' { & cargo fmt --check }
    'clippy' { & cargo clippy --locked --workspace --all-targets -- -D warnings }
    'check' { & cargo check --locked --workspace }
}
if ($LASTEXITCODE -ne 0) { throw "cargo $Action failed with exit code $LASTEXITCODE" }
