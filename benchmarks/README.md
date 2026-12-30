# Kite benchmarks

The snapshots below measure Kite release builds on Windows x64. No competing launcher was timed. Each raw timing CSV contains a one-based sample number and elapsed nanoseconds in collection order. It contains no application names or user queries.

<!-- kite-performance:start -->
## All versions

Windows x64 release measurements. A dash means the feature was unavailable. The first drawing and indexing times are single observations. Idle memory was sampled five seconds after launch.

| Metric | [v0.5.0](https://github.com/Deepanshu0211/Kite/releases/tag/v0.5.0) | [v0.4.0](https://github.com/Deepanshu0211/Kite/releases/tag/v0.4.0) | [v0.3.0](https://github.com/Deepanshu0211/Kite/releases/tag/v0.3.0) | [v0.2.0](https://github.com/Deepanshu0211/Kite/releases/tag/v0.2.0) |
| --- | ---: | ---: | ---: | ---: |
| Apps / local entries | 208 / 240 | 209 / 235 | 209 / 234 | 209 / 230 |
| UI session | Interactive | Interactive | Interactive | Interactive |
| Rank local catalog · median | 23.3 µs | 14.9 µs | 23.5 µs | 22.1 µs |
| Rank 10,000 entries · median | 0.781 ms | 0.434 ms | 0.929 ms | 0.836 ms |
| Indexed file lookup · median | 10.194 ms | 7.834 ms | 16.813 ms | — |
| Filter 50 sample clips · median | 66.3 µs | 32.6 µs | 68.5 µs | — |
| Rank 1,000 items with 2,000 aliases · median | 75.3 µs | 39.2 µs | — | — |
| Filter 50 window titles · median | 4.7 µs | — | — | — |
| Resolve URL from 100 quicklinks · median | 1.4 µs | — | — | — |
| Filter 1,000 snippets · median | 93.9 µs | — | — | — |
| Search Files hotkey to drawing · median | 15.873 ms | 23.665 ms | — | — |
| Edit to drawing · median | 1.974 ms | 3.513 ms | 2.254 ms | 3.362 ms |
| Reopen to drawing · median | 15.906 ms | 24.125 ms | 22.052 ms | 19.300 ms |
| First drawing | 35.926 ms | 63.130 ms | 57.164 ms | 64.446 ms |
| App discovery and indexing | 594.531 ms | 313.225 ms | 1,240.052 ms | 771.323 ms |
| Executable | 688.0 KiB | 959.0 KiB | 896.5 KiB | 796.0 KiB |
| Idle private memory | 3.87 MiB | 3.90 MiB | 5.04 MiB | 8.21 MiB |
| Idle working set | 21.94 MiB | 24.32 MiB | 25.34 MiB | 37.24 MiB |

The v0.4.0 UI figures above come from an unlocked rerun. Search, discovery and memory were measured while locked. Full results include both UI runs.

[Download exact nanoseconds and bytes](history.csv)

## Full results

### v0.5.0 · 208 apps, 240 entries

13th Gen Intel(R) Core(TM) i5-13420H · Microsoft Windows 11 Home Single Language 10.0.26300 x64 · 100% scale · Rust 1.98.1

| Measurement | Samples | Median or single value | p95 | p99 |
| --- | ---: | ---: | ---: | ---: |
| [Rank local catalog](v0.5.0/local.csv) | 10,000 | 23.3 µs | 26.5 µs | 31.6 µs |
| [Rank 10,000 entries](v0.5.0/expanded.csv) | 2,000 | 0.781 ms | 0.871 ms | 0.965 ms |
| [Indexed file lookup](v0.5.0/indexed.csv) | 25 | 10.194 ms | 28.236 ms | 41.990 ms |
| [Filter 50 sample clips](v0.5.0/history.csv) | 2,000 | 66.3 µs | 75.8 µs | 85.2 µs |
| [Rank 1,000 items with 2,000 aliases](v0.5.0/aliases.csv) | 2,000 | 75.3 µs | 82.8 µs | 106.9 µs |
| [Filter 50 window titles](v0.5.0/windows.csv) | 2,000 | 4.7 µs | 6.4 µs | 7.1 µs |
| [Resolve URL from 100 quicklinks](v0.5.0/quicklinks.csv) | 2,000 | 1.4 µs | 1.8 µs | 1.9 µs |
| [Filter 1,000 snippets](v0.5.0/snippets.csv) | 2,000 | 93.9 µs | 102.4 µs | 137.0 µs |
| [Search Files hotkey to drawing](v0.5.0/command.csv) | 25 | 15.873 ms | 18.147 ms | 18.957 ms |
| [Edit to drawing](v0.5.0/typing.csv) | 120 | 1.974 ms | 3.101 ms | 4.038 ms |
| [Reopen to drawing](v0.5.0/reopen.csv) | 25 | 15.906 ms | 19.798 ms | 19.862 ms |
| [First drawing](v0.5.0/first_frame.csv) | 1 | 35.926 ms | — | — |
| [App discovery and indexing](v0.5.0/discovery.csv) | 1 | 594.531 ms | — | — |
| [Executable](v0.5.0/build.json) | 1 | 688.0 KiB | — | — |
| [Idle private memory](v0.5.0/build.json) | 1 | 3.87 MiB | — | — |
| [Idle working set](v0.5.0/build.json) | 1 | 21.94 MiB | — | — |

[Build metadata](v0.5.0/build.json) · SHA-256 `9306960963979c2bdabf446a7baf64e8088e5d001e47fc0a64712eb902d70967`

### v0.4.0 · 209 apps, 235 entries

13th Gen Intel(R) Core(TM) i5-13420H · Microsoft Windows 11 Home Single Language 10.0.26300 x64 · 100% scale · Rust 1.98.1

| Measurement | Samples | Median or single value | p95 | p99 |
| --- | ---: | ---: | ---: | ---: |
| [Rank local catalog](v0.4.0/local.csv) | 10,000 | 14.9 µs | 17.1 µs | 20.1 µs |
| [Rank 10,000 entries](v0.4.0/expanded.csv) | 2,000 | 0.434 ms | 0.502 ms | 0.666 ms |
| [Indexed file lookup](v0.4.0/indexed.csv) | 25 | 7.834 ms | 20.253 ms | 20.286 ms |
| [Filter 50 sample clips](v0.4.0/history.csv) | 2,000 | 32.6 µs | 37.1 µs | 46.6 µs |
| [Rank 1,000 items with 2,000 aliases](v0.4.0/aliases.csv) | 2,000 | 39.2 µs | 43.4 µs | 61.3 µs |
| [Search Files hotkey to drawing (interactive)](v0.4.0/foreground/command.csv) | 25 | 23.665 ms | 27.571 ms | 30.483 ms |
| [Search Files hotkey to drawing (locked)](v0.4.0/command.csv) | 25 | 4.893 ms | 6.211 ms | 8.611 ms |
| [Edit to drawing (interactive)](v0.4.0/foreground/typing.csv) | 120 | 3.513 ms | 7.994 ms | 9.981 ms |
| [Edit to drawing (locked)](v0.4.0/typing.csv) | 120 | 1.373 ms | 2.945 ms | 3.438 ms |
| [Reopen to drawing (interactive)](v0.4.0/foreground/reopen.csv) | 25 | 24.125 ms | 33.713 ms | 35.275 ms |
| [Reopen to drawing (locked)](v0.4.0/reopen.csv) | 25 | 4.096 ms | 5.647 ms | 6.479 ms |
| [First drawing (interactive)](v0.4.0/foreground/first_frame.csv) | 1 | 63.130 ms | — | — |
| [First drawing (locked)](v0.4.0/first_frame.csv) | 1 | 36.765 ms | — | — |
| [App discovery and indexing](v0.4.0/discovery.csv) | 1 | 313.225 ms | — | — |
| [Executable](v0.4.0/build.json) | 1 | 959.0 KiB | — | — |
| [Idle private memory](v0.4.0/build.json) | 1 | 3.90 MiB | — | — |
| [Idle working set](v0.4.0/build.json) | 1 | 24.32 MiB | — | — |

[Build metadata](v0.4.0/build.json) · SHA-256 `bc6228812865a7927db59a05a54e196acb0adaab812f92a3936d00dec8d041a5`

### v0.3.0 · 209 apps, 234 entries

Intel Core i5-13420H · Windows 11 Home 10.0.26300 x64 · 100% scale · Rust 1.98.1

| Measurement | Samples | Median or single value | p95 | p99 |
| --- | ---: | ---: | ---: | ---: |
| [Rank local catalog](v0.3.0/local.csv) | 10,000 | 23.5 µs | 27.1 µs | 92.9 µs |
| [Rank 10,000 entries](v0.3.0/expanded.csv) | 2,000 | 0.929 ms | 5.366 ms | 9.824 ms |
| [Indexed file lookup](v0.3.0/indexed.csv) | 25 | 16.813 ms | 56.526 ms | 58.802 ms |
| [Filter 50 sample clips](v0.3.0/history.csv) | 2,000 | 68.5 µs | 98.6 µs | 692.3 µs |
| [Edit to drawing](v0.3.0/typing.csv) | 120 | 2.254 ms | 3.645 ms | 5.390 ms |
| [Reopen to drawing](v0.3.0/reopen.csv) | 25 | 22.052 ms | 27.966 ms | 28.224 ms |
| [First drawing](v0.3.0/first_frame.csv) | 1 | 57.164 ms | — | — |
| [App discovery and indexing](v0.3.0/discovery.csv) | 1 | 1,240.052 ms | — | — |
| [Executable](v0.3.0/build.json) | 1 | 896.5 KiB | — | — |
| [Idle private memory](v0.3.0/build.json) | 1 | 5.04 MiB | — | — |
| [Idle working set](v0.3.0/build.json) | 1 | 25.34 MiB | — | — |

[Build metadata](v0.3.0/build.json) · SHA-256 `99eb95dcb1044d76bdf5ad9ee94d9a56d30247d2bbf1230440be703f7924bb30`

### v0.2.0 · 209 apps, 230 entries

Intel Core i5-13420H · Windows 11 Home 10.0.26300 x64 · 100% scale · Rust 1.98.1

| Measurement | Samples | Median or single value | p95 | p99 |
| --- | ---: | ---: | ---: | ---: |
| [Rank local catalog](windows-x64/local.csv) | 10,000 | 22.1 µs | 25.3 µs | 42.3 µs |
| [Rank 10,000 entries](windows-x64/expanded.csv) | 2,000 | 0.836 ms | 1.268 ms | 2.609 ms |
| [Edit to drawing](windows-x64/typing.csv) | 120 | 3.362 ms | 5.890 ms | 6.902 ms |
| [Reopen to drawing](windows-x64/reopen.csv) | 25 | 19.300 ms | 26.303 ms | 28.104 ms |
| [First drawing](windows-x64/first_frame.csv) | 1 | 64.446 ms | — | — |
| [App discovery and indexing](windows-x64/discovery.csv) | 1 | 771.323 ms | — | — |
| [Executable](windows-x64/build.json) | 1 | 796.0 KiB | — | — |
| [Idle private memory](windows-x64/build.json) | 1 | 8.21 MiB | — | — |
| [Idle working set](windows-x64/build.json) | 1 | 37.24 MiB | — | — |

[Build metadata](windows-x64/build.json) · SHA-256 `6703ef4ce08d224be4e2275643859711a088b9e822ae9326f251f712400bfdb0`
<!-- kite-performance:end -->

## Interpreting the 0.3.0 run

The window reopened 2.75 ms later at the median than in the 0.2.0 sample. The median time from edit to drawing fell by 1.11 ms. The 10,000-entry ranking run had slower tail latencies. These are single runs on a shared desktop, so the differences cannot be attributed solely to the new features.

- **File lookup** queries an already-open local Windows Search connection, checks exclusions, and sorts results. The fixed inputs are readme, report, kite, notes and project, repeated five times. The timer excludes opening the connection, drawing and the 40 ms Files or 90 ms All delay. It depends on the machine’s indexed locations. The initial substring-only development pass measured 111.4 ms median. Version 0.3.0 tries indexed word prefixes first.
- **Clipboard filtering** uses 50 generated strings of about 240 characters each, five fixed queries and 100 warm-up searches. It includes preparing previews and excludes capture and painting. No real clipboard data is collected during testing.
- **Editing** measures immediate results. The asynchronous file lookup runs separately. The shared UI benchmark and percentile conventions are described below.

Private bytes measure private committed memory. The working set includes resident pages shared with other processes. These numbers describe different aspects of memory use and should not be summed. The first frame and full catalog discovery are independent measurements. In the app, discovery runs in the background.

## Earlier development runs

These are the earlier release-mode observations on the same PC. They predate the CSV exporter. The layouts, focus state and background load varied between runs, so they are useful context for the spread in timings. They are not a controlled before-and-after comparison.

| Build stage | First draw | Edit median / p95 | Reopen median / p95 |
| --- | ---: | ---: | ---: |
| Original eight-row palette | 100.43 ms | 3.30 / 5.01 ms | 43.26 / 54.52 ms |
| Compact seven-row palette | 102.16 ms | 3.08 / 5.53 ms | 8.65 / 10.47 ms |
| 0.2.0 release | 64.45 ms | 3.36 / 5.89 ms | 19.30 / 26.30 ms |

The first ranking benchmark recorded 22.8 µs median and 27.1 µs p95 locally, then 935.3 µs median and 3,636 µs p95 on the expanded catalog. That run spent 1,086.7 ms on discovery and index construction. The release tables above contain the corresponding raw samples.

## Environment

Each version lists the CPU, OS and display scale used for that run. Builds target x86_64-pc-windows-msvc with the Cargo release profile, thin LTO and one code generation unit.

## What each timer includes

1. **Ranking** calls [rank](../src/search.rs) with an in-memory catalog and returns up to 100 indices. [The harness](../src/bin/latency.rs) cycles 20 fixed queries and discards 100 warm-up searches per catalog. The larger catalog repeats local names with numeric suffixes and truncates to 10,000 if needed. This models extra candidates. Real result distributions will depend on installed apps. The timer excludes disk access, icon resolution and painting.
2. **Editing** replaces the full native field, processes a change, updates the window and calls `GdiFlush`. The [UI harness](../src/ui_test.rs) cycles 10 strings, including a calculation. This measures synchronous app work after text is supplied.
3. **Reopening** hides the window before each sample. Timing starts just before delivering `WM_HOTKEY` directly to the launcher and ends at `GdiFlush`. The benchmark excludes the physical key press, hook delivery, compositor presentation and monitor refresh. A separate check verifies registered shortcut delivery and edit focus.
4. **First paint** starts immediately before the test process creates the window. Process startup, loading the test executable, waiting for every icon and full app discovery are outside this timer.
5. **Alias ranking** uses 1,000 synthetic app entries with two unique aliases each. The second alias of each item is queried in rotation. After 100 warm-ups, all 2,000 timed lookups verify the top result. Query construction and verification are outside the timer.
6. **Direct command** delivers a registered Search Files shortcut ID using `WM_HOTKEY` to hidden Kite and measures through `GdiFlush`. It includes opening the Files view. It excludes physical key delivery and querying the file index.
7. **Window search** ranks 50 synthetic titles and clones matching rows. Queries cover title fragments, subsequences and misses. Enumeration, restoring a minimized window, painting and focus transfer are outside the timer.
8. **Quicklinks** looks up a rotating keyword among 100 templates, builds its result and resolves an encoded URL for `Rust & C++`. Browser startup and network access are outside the timer.
9. **Snippet search** filters the in-memory index of 1,000 synthetic snippets by a rotating `;replyN` keyword. It includes ranking and matching rows. It excludes file loading, clipboard writes and pasting. The three new v0.5.0 series each discard 100 warm-ups and keep 2,000 samples.
10. **Percentiles** use the element at zero-based index `floor(N × p / 100)` after sorting. For even sample counts the median is the upper middle observation. With only 25 samples the reopen p99 is the maximum. Treat tail estimates as approximate.

## Run it yourself

The 0.4.0 release measurements used the same Windows session while locked. A development run before locking verified registered launcher delivery, foreground and input focus. Windows blocked the separate foreground test once the PC locked. The recorded run used `record.ps1 -LockedSession`, which skips that input check and labels the session in build metadata. Session state affects drawing and memory. The observed differences cannot be attributed solely to code changes.

After unlocking, the release UI test passed again with foreground delivery and edit focus. The comparison uses this second run for all four drawing measurements. The first run remains in the original CSV files. The supplemental CSVs are under [v0.4.0/foreground](v0.4.0/foreground), with the prefix `interactive_` in the consolidated history.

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

## Keeping release history current

The release tools use PowerShell, Python 3.10 or later with the standard library, and the GitHub CLI. The interactive Windows measurements run on the release machine. The reporting scripts add no code to the launcher.

1. After bumping the app version, run `./benchmarks/record.ps1` from a PowerShell prompt with Kite closed. This builds and measures Kite, captures an idle memory sample and generates the reports. It refuses to replace an existing version. Use `run.ps1` for experiments.
2. Review the new version directory, both READMEs and `benchmarks/history.csv`. Run `python -B benchmarks/test_report.py` and `python benchmarks/report.py --check`. Commit and push the results with the update. To regenerate the reports from saved data, run `python benchmarks/report.py`.
3. Publish the measured executable and checksum under its matching version tag. Then run `python benchmarks/report.py --publish` to refresh the history in every release description. This checks the public tags, asset sizes and SHA-256 digests against the saved records. It keeps the release text outside the generated sections.

The original v0.2.0 samples retain their `windows-x64` directory to keep existing links working. Later releases use versioned directories. Each version has a `build.json` containing its catalog sizes, machine details, executable hash and byte counts.
