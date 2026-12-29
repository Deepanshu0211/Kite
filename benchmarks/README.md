# Kite 0.2.0 benchmarks

This snapshot measures one Windows x64 release build of Kite. No competing launcher was timed. Each CSV contains a one-based sample number and elapsed nanoseconds in collection order. It contains no application names or user queries.

## Results

| Measurement | Samples | Median | p95 | p99 | Raw data |
| --- | ---: | ---: | ---: | ---: | --- |
| Rank the local catalog of 230 entries | 10,000 | 22.1 µs | 25.3 µs | 42.3 µs | [local.csv](windows-x64/local.csv) |
| Rank 10,000 entries | 2,000 | 836.3 µs | 1,268.1 µs | 2,608.6 µs | [expanded.csv](windows-x64/expanded.csv) |
| Replace search text through drawing | 120 | 3.362 ms | 5.890 ms | 6.902 ms | [typing.csv](windows-x64/typing.csv) |
| Hotkey message through drawing | 25 | 19.300 ms | 26.303 ms | 28.104 ms | [reopen.csv](windows-x64/reopen.csv) |

| Single observation | Value | Measurement |
| --- | ---: | --- |
| First paint with a populated app cache | 64.446 ms | [Window creation through first GDI flush](windows-x64/first_frame.csv) |
| App discovery and catalog construction | 771.323 ms | [209 apps plus 21 additional entries](windows-x64/discovery.csv) |
| Release executable | 815,104 bytes · 796 KiB | Size of the x64 EXE |
| Hidden process, private bytes | 8,609,792 bytes · 8.21 MiB | PrivateMemorySize64 after five seconds |
| Hidden process, working set | 39,047,168 bytes · 37.24 MiB | WorkingSet64 at the same instant |

Private bytes measure private committed memory. The working set includes resident pages shared with other processes. These numbers describe different aspects of memory use and should not be summed. The first frame and full catalog discovery are independent measurements. In the app, discovery runs in the background.

## Earlier development runs

These are the earlier release-mode observations on the same PC. They predate the CSV exporter. The layouts, focus state and background load varied between runs, so they are useful context for the spread in timings. They are not a controlled before-and-after comparison.

| Build stage | First draw | Edit median / p95 | Reopen median / p95 |
| --- | ---: | ---: | ---: |
| Original eight-row palette | 100.43 ms | 3.30 / 5.01 ms | 43.26 / 54.52 ms |
| Compact seven-row palette | 102.16 ms | 3.08 / 5.53 ms | 8.65 / 10.47 ms |
| 0.2.0 release | 64.45 ms | 3.36 / 5.89 ms | 19.30 / 26.30 ms |

The first ranking benchmark recorded 22.8 µs median and 27.1 µs p95 locally, then 935.3 µs median and 3,636 µs p95 on the expanded catalog. That run spent 1,086.7 ms on discovery and index construction. Use the 0.2.0 snapshot above for the downloadable build.

## Environment

- Windows 11 Home, build 10.0.26300, x64, 100% display scaling
- Intel Core i5-13420H
- Rust 1.98.1, x86_64-pc-windows-msvc, Cargo release profile with thin LTO and one code generation unit
- Release EXE SHA-256 `6703ef4ce08d224be4e2275643859711a088b9e822ae9326f251f712400bfdb0`

## What each timer includes

1. **Ranking** calls [rank](../src/search.rs) with an in-memory catalog and returns up to 100 indices. [The harness](../src/bin/latency.rs) cycles 20 fixed queries and discards 100 warm-up searches per catalog. The larger catalog repeats local names with numeric suffixes and truncates to 10,000 if needed. This models extra candidates. Real result distributions will depend on installed apps. The timer excludes disk access, icon resolution and painting.
2. **Editing** replaces the full native field, processes a change, updates the window and calls `GdiFlush`. The [UI harness](../src/ui_test.rs) cycles 10 strings, including a calculation. This measures synchronous app work after text is supplied.
3. **Reopening** hides the window before each sample. Timing starts just before delivering `WM_HOTKEY` directly to the launcher and ends at `GdiFlush`. The benchmark excludes the physical key press, hook delivery, compositor presentation and monitor refresh. A separate check verifies registered shortcut delivery and edit focus.
4. **First paint** starts immediately before the test process creates the window. Process startup, loading the test executable, waiting for every icon and full app discovery are outside this timer.
5. **Percentiles** use the element at zero-based index `floor(N × p / 100)` after sorting. For even sample counts the median is the upper middle observation. With only 25 samples the reopen p99 is the maximum. Treat tail estimates as approximate.

## Run it yourself

Use a normal interactive Windows session. Quit Kite from its tray menu first. The UI test shows and hides a real window and briefly takes focus. Run from the repository root.

```powershell
cargo build --release --locked --bin kite
.\benchmarks\run.ps1
```

The runner saves CSVs to `benchmarks\local`, which Git ignores. The commands can also run separately.

```powershell
cargo run --release --locked --bin latency
cargo test --release --locked --bin kite ui_latency -- --ignored --nocapture
```

For an idle memory sample, start with no running instance and use the same build.

```powershell
$exe = (Resolve-Path .\target\release\kite.exe).Path
$kite = Start-Process -FilePath $exe -ArgumentList '--hidden' -WindowStyle Hidden -PassThru
Start-Sleep -Seconds 5
$kite.Refresh()
$kite | Select-Object PrivateMemorySize64, WorkingSet64
Get-Item -LiteralPath $exe | Select-Object Length
Get-FileHash -LiteralPath $exe -Algorithm SHA256
```

This leaves Kite running in the tray. The separate `open_calculator` integration test is opt-in because it opens another app.
