# Kite benchmarks

The snapshots below measure Kite release builds on Windows x64. No competing launcher was timed. Each raw timing CSV contains a one-based sample number and elapsed nanoseconds in collection order. It contains no application names or user queries.

<!-- kite-performance:start -->
## All versions

Windows x64 release measurements. A dash means the feature was unavailable. The first drawing and indexing times are single observations. Idle memory was sampled five seconds after launch.

| Metric | [v0.5.1](https://github.com/Deepanshu0211/Kite/releases/tag/v0.5.1) | [v0.5.0](https://github.com/Deepanshu0211/Kite/releases/tag/v0.5.0) | [v0.4.0](https://github.com/Deepanshu0211/Kite/releases/tag/v0.4.0) | [v0.3.0](https://github.com/Deepanshu0211/Kite/releases/tag/v0.3.0) | [v0.2.0](https://github.com/Deepanshu0211/Kite/releases/tag/v0.2.0) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Apps / local entries | 209 / 241 | 208 / 240 | 209 / 235 | 209 / 234 | 209 / 230 |
| UI session | Locked | Interactive | Interactive | Interactive | Interactive |
| Rank local catalog · median | 6.2 µs | 23.3 µs | 14.9 µs | 23.5 µs | 22.1 µs |
| Rank 10,000 entries · median | 0.185 ms | 0.781 ms | 0.434 ms | 0.929 ms | 0.836 ms |
| Indexed file lookup · median | 4.507 ms | 10.194 ms | 7.834 ms | 16.813 ms | — |
| Filter 50 sample clips · median | 9.8 µs | 66.3 µs | 32.6 µs | 68.5 µs | — |
| Rank 1,000 items with 2,000 aliases · median | 3.8 µs | 75.3 µs | 39.2 µs | — | — |
| Filter 50 window titles · median | 2.7 µs | 4.7 µs | — | — | — |
| Resolve URL from 100 quicklinks · median | 1.4 µs | 1.4 µs | — | — | — |
| Filter 1,000 snippets · median | 26.8 µs | 93.9 µs | — | — | — |
| Search Files hotkey to drawing · median | 5.375 ms | 15.873 ms | 23.665 ms | — | — |
| Edit to drawing · median | 1.373 ms | 1.974 ms | 3.513 ms | 2.254 ms | 3.362 ms |
| Reopen to drawing · median | 5.365 ms | 15.906 ms | 24.125 ms | 22.052 ms | 19.300 ms |
| First drawing | 34.301 ms | 35.926 ms | 63.130 ms | 57.164 ms | 64.446 ms |
| App discovery and indexing | 644.850 ms | 594.531 ms | 313.225 ms | 1,240.052 ms | 771.323 ms |
| App change check · median | 5.569 ms | — | — | — | — |
| Executable | 705.0 KiB | 688.0 KiB | 959.0 KiB | 896.5 KiB | 796.0 KiB |
| Idle private memory | 3.89 MiB | 3.87 MiB | 3.90 MiB | 5.04 MiB | 8.21 MiB |
| Idle working set | 22.23 MiB | 21.94 MiB | 24.32 MiB | 25.34 MiB | 37.24 MiB |

The v0.4.0 UI figures above come from an unlocked rerun. Search, discovery and memory were measured while locked. Full results include both UI runs.

**v0.5.1 ran while locked.** Its drawing figures exclude foreground delivery. Compare those with the locked v0.4.0 run in the full results.

[Download exact nanoseconds and bytes](history.csv)

### Linux preview benchmarks

Synthetic in-memory ranking under QEMU software emulation on Debian x86-64. These timings are separate from native Windows results. [Linux tests, environment and builds](https://github.com/Deepanshu0211/Kite/blob/main/benchmarks/linux/README.md)

| Release | Entries | Median | p95 | p99 |
| --- | ---: | ---: | ---: | ---: |
| [v0.5.1-linux.1](https://github.com/Deepanshu0211/Kite/blob/main/benchmarks/linux/v0.5.1-linux.1/ranking.csv) | 256 | 19.9 µs | 35.0 µs | 124.0 µs |
| [v0.5.1-linux.1](https://github.com/Deepanshu0211/Kite/blob/main/benchmarks/linux/v0.5.1-linux.1/ranking.csv) | 10,000 | 1.379 ms | 3.213 ms | 4.303 ms |

## Full results

### v0.5.1 · 209 apps, 241 entries

13th Gen Intel(R) Core(TM) i5-13420H · Microsoft Windows 11 Home Single Language 10.0.26300 x64 · 100% scale · Rust 1.98.1

| Measurement | Samples | Median or single value | p95 | p99 |
| --- | ---: | ---: | ---: | ---: |
| [Rank local catalog](v0.5.1/local.csv) | 10,000 | 6.2 µs | 17.3 µs | 18.4 µs |
| [Rank 10,000 entries](v0.5.1/expanded.csv) | 2,000 | 0.185 ms | 0.555 ms | 0.629 ms |
| [Indexed file lookup](v0.5.1/indexed.csv) | 25 | 4.507 ms | 10.977 ms | 16.882 ms |
| [Filter 50 sample clips](v0.5.1/history.csv) | 2,000 | 9.8 µs | 11.4 µs | 12.3 µs |
| [Rank 1,000 items with 2,000 aliases](v0.5.1/aliases.csv) | 2,000 | 3.8 µs | 8.4 µs | 19.7 µs |
| [Filter 50 window titles](v0.5.1/windows.csv) | 2,000 | 2.7 µs | 7.1 µs | 7.4 µs |
| [Resolve URL from 100 quicklinks](v0.5.1/quicklinks.csv) | 2,000 | 1.4 µs | 1.8 µs | 1.9 µs |
| [Filter 1,000 snippets](v0.5.1/snippets.csv) | 2,000 | 26.8 µs | 90.1 µs | 105.1 µs |
| [Search Files hotkey to drawing](v0.5.1/command.csv) | 25 | 5.375 ms | 7.093 ms | 7.932 ms |
| [Edit to drawing](v0.5.1/typing.csv) | 120 | 1.373 ms | 2.808 ms | 4.040 ms |
| [Reopen to drawing](v0.5.1/reopen.csv) | 25 | 5.365 ms | 5.972 ms | 7.363 ms |
| [First drawing](v0.5.1/first_frame.csv) | 1 | 34.301 ms | — | — |
| [App discovery and indexing](v0.5.1/discovery.csv) | 1 | 644.850 ms | — | — |
| [App change check](v0.5.1/validation.csv) | 25 | 5.569 ms | 6.837 ms | 7.232 ms |
| [Executable](v0.5.1/build.json) | 1 | 705.0 KiB | — | — |
| [Idle private memory](v0.5.1/build.json) | 1 | 3.89 MiB | — | — |
| [Idle working set](v0.5.1/build.json) | 1 | 22.23 MiB | — | — |

[Build metadata](v0.5.1/build.json) · SHA-256 `da31515eee143bb4fa53d416d5f69d6395f31bc04a468b8d3f3346bc574a7272`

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

## Comparing 0.5.1 with 0.4.0

**The five shared search medians improved.** The full app scan, reopening and the direct Files command took longer in the saved release runs. Edit time tied. Tail latency also varied. For example, ranking 10,000 items took 502.4 µs at p95 on v0.4.0 and 554.5 µs on v0.5.1.

For a like-for-like UI comparison, these values use the original **locked** samples in [history.csv](history.csv). The main table uses the separate interactive v0.4.0 rerun. Windows was locked for v0.5.1, so this run could not check foreground shortcut delivery or focus.

| From message to drawing, median | v0.4.0 locked | v0.5.1 locked |
| --- | ---: | ---: |
| Reopen | 4.096 ms | 5.365 ms |
| Search Files shortcut | 4.893 ms | 5.375 ms |
| Edit | 1.373 ms | 1.373 ms |

### Six paired runs on the same PC

To check whether background activity alone explained the results, we repeated the non-UI tests in six pairs on the same locked Windows desktop. Each pair ran both release-mode `latency.exe` binaries, alternating which ran first. Each column shows the median of six per-run medians, or six single observations for full discovery. For these six-run summaries the middle two values are averaged. The release snapshots above remain unchanged.

| Workload | v0.4.0 | v0.5.1 |
| --- | ---: | ---: |
| Local ranking | 22.55 µs | 6.15 µs |
| Rank 10,000 | 817.20 µs | 177.30 µs |
| Indexed file lookup | 11.017 ms | 4.462 ms |
| Filter 50 clips | 68.35 µs | 9.95 µs |
| Rank 2,000 aliases | 83.75 µs | 3.50 µs |
| Full discovery and indexing | 602.870 ms | 637.389 ms |

The full scan was about 5.7% slower in this comparison. Shell enumeration depends on installed apps, Windows caches and system load. Each version builds its own catalog. File search was faster in five of the six pairs. These tests leave OS caches intact.

[All 12 observations in nanoseconds](paired-040-051.csv) · [Comparison script](compare.py)

To repeat this comparison, build `cargo build --release --locked --bin latency` in separate checkouts of both tags. Run `python -B benchmarks/compare.py path/to/v040/latency.exe path/to/v051/latency.exe` with the actual paths. The script outputs one row per process and leaves release data alone.

### What changed

- **Automatic refresh.** A background check reads Start Menu shortcut metadata and package registration metadata. Unchanged, recent catalogs can skip a rebuild. Kite falls back to a full scan when metadata changes, is unavailable or the last full scan is at least an hour old at the next check. Use **Refresh Applications** to force a scan after an installation or if an update is missed.
- **Timing the check.** The new validation timer samples the metadata check 25 times after an initial read. All 25 matched the initial value on the release PC. The 5.569 ms median excludes loading the saved catalog and rebuilding it. The discovery timer still calls Windows Shell and builds the in-memory index from scratch.
- **Search.** A precomputed character mask skips impossible matches. Clipboard previews and lowercase text are prepared at capture time. Filtering excludes capture. File results are retrieved in batches, and the typing delay outside the provider timer is now 24 ms in Files and 55 ms in All.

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
2. Review the new version directory, both READMEs, `benchmarks/history.csv` and the website data in `docs/performance.js`. Run `python -B benchmarks/test_report.py` and `python benchmarks/report.py --check`. Commit and push the results with the update. To regenerate the reports from saved data, run `python benchmarks/report.py`.
3. Publish the measured executable and checksum under its matching version tag. Then run `python benchmarks/report.py --publish` to refresh the history in every release description. This checks the public tags, asset sizes and SHA-256 digests against the saved records. It keeps the release text outside the generated sections.

The original v0.2.0 samples retain their `windows-x64` directory to keep existing links working. Later releases use versioned directories. Each version has a `build.json` containing its catalog sizes, machine details, executable hash and byte counts.
