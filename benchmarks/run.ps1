# Run from an interactive Windows session. The GUI test shows and hides Kite.
[CmdletBinding()]
param([string] $OutputDirectory = (Join-Path $PSScriptRoot 'local'))
$ErrorActionPreference = 'Stop'
if (Get-Process -Name Kite -ErrorAction SilentlyContinue) {
    throw 'Quit Kite from its tray menu before running the interactive benchmark.'
}
$previous = $env:KITE_BENCH_DIR
$env:KITE_BENCH_DIR = [IO.Path]::GetFullPath($OutputDirectory)
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    cargo run --release --locked --bin latency
    if ($LASTEXITCODE -ne 0) { throw 'Search benchmark failed.' }
    cargo test --release --locked --bin kite ui_latency -- --ignored --nocapture
    if ($LASTEXITCODE -ne 0) { throw 'UI benchmark failed.' }
    Write-Output "Timing CSVs saved to $env:KITE_BENCH_DIR"
} finally {
    Pop-Location
    $env:KITE_BENCH_DIR = $previous
}
