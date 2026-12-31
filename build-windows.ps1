$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    cargo build --locked --release
    if ($LASTEXITCODE) {throw 'Build failed'}
    $target = if ($env:CARGO_TARGET_DIR) {$env:CARGO_TARGET_DIR} else {'target'}
    New-Item -ItemType Directory -Force dist | Out-Null
    Copy-Item (Join-Path $target 'release/flux-game.exe') 'dist/Flux.exe'
} finally { Pop-Location }
