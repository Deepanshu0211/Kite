# Capture a new version on an interactive Windows x64 desktop. No GitHub writes.
[CmdletBinding()]
param([switch] $LockedSession)
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    $workspace = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'Cannot read the Cargo workspace.' }
    $version = ($workspace.packages | Where-Object name -eq 'kite').version
    if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Expected a numeric Kite version.' }
    $destination = Join-Path $PSScriptRoot "v$version"
    if (Test-Path -LiteralPath $destination) {
        throw "Benchmarks for v$version already exist. Use run.ps1 for a local repeat."
    }
    if (Get-Process -Name Kite -ErrorAction SilentlyContinue) {
        throw 'Quit Kite before collecting interactive timings. Quitting clears in-memory clips.'
    }
    $scratch = Join-Path $PSScriptRoot ('local\' + [guid]::NewGuid().ToString('N'))
    $samples = Join-Path $scratch 'samples'
    New-Item -ItemType Directory -Path $samples | Out-Null
    cargo build --release --locked --bin kite
    if ($LASTEXITCODE -ne 0) { throw 'Cannot build the release binary.' }
    $exe = Join-Path $workspace.target_directory 'release\kite.exe'
    $previousMode = $env:KITE_BENCH_LOCKED
    try {
        $env:KITE_BENCH_LOCKED = if ($LockedSession) { '1' } else { $null }
        & (Join-Path $PSScriptRoot 'run.ps1') -OutputDirectory $samples | Tee-Object -Variable log | Out-Host
    } finally {
        $env:KITE_BENCH_LOCKED = $previousMode
    }
    $text = $log -join [Environment]::NewLine
    $appCount = [regex]::Match($text,'Discovered (\d+) apps')
    $entryCount = [regex]::Match($text,'(\d+) entries, 10000 searches')
    $scale = [regex]::Match($text,'scale ([0-9.]+), hotkey')
    if (!$appCount.Success -or !$entryCount.Success -or !$scale.Success) {
        throw 'Missing catalog or display information. Review the benchmark output.'
    }
    # Launch only the measured process with a clean, disposable preferences folder.
    $normal = $env:LOCALAPPDATA
    try {
        $env:LOCALAPPDATA = $scratch
        $process = Start-Process -FilePath $exe -ArgumentList '--hidden' -WindowStyle Hidden -PassThru
    } finally {
        $env:LOCALAPPDATA = $normal
    }
    try {
        Start-Sleep -Seconds 5
        $process.Refresh()
        if ($process.HasExited) { throw 'The benchmark instance exited before the memory sample.' }
        $private = $process.PrivateMemorySize64
        $working = $process.WorkingSet64
    } finally {
        if (!$process.HasExited) { Stop-Process -InputObject $process }
        $process.Dispose()
    }
    $system = Get-CimInstance Win32_OperatingSystem
    $cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
    $compiler = rustc --version
    if ($LASTEXITCODE -ne 0) { throw 'Cannot read the Rust version.' }
    $build = [ordered]@{
        version = $version
        desktop = if ($LockedSession) { "locked" } else { "interactive" }
        cpu = $cpu.Name.Trim()
        os = "$($system.Caption) $($system.Version) x64"
        scale_percent = [int][math]::Round(100 * [double]::Parse($scale.Groups[1].Value, [cultureinfo]::InvariantCulture))
        rust = ($compiler -split ' ')[1]
        apps = [int]$appCount.Groups[1].Value
        entries = [int]$entryCount.Groups[1].Value
        exe_bytes = (Get-Item -LiteralPath $exe).Length
        private_bytes = $private
        working_set_bytes = $working
        sha256 = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
    }
    $build | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $samples 'build.json') -Encoding utf8
    python benchmarks/report.py --record $samples
    if ($LASTEXITCODE -ne 0) { throw 'Incomplete benchmark snapshot. No release should be published.' }
    Write-Output "Recorded v$version. Review the CSVs and generated Markdown before committing."
} finally {
    Pop-Location
}
