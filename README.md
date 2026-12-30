# Kite

**Tap Windows. Type a few letters. Press Enter.**

Kite is a native Rust launcher for Windows 11. It is a lightweight **replacement for Raycast, Flow Launcher, PowerToys Run and Command Palette** for everyday keyboard tasks. Launch apps, switch windows, search files, run commands and reuse text.

**[Download Kite.exe for Windows x64](https://github.com/Deepanshu0211/Kite/releases/latest/download/Kite.exe)** · **[Try the interactive demo](https://deepanshu0211.github.io/Kite/)** · [Release notes](https://github.com/Deepanshu0211/Kite/releases/latest) · [Benchmarks](benchmarks/README.md) · [Feature gaps](ROADMAP.md)

**v0.5.1** · 705 KiB · Portable Windows x64 executable · No account required

**[Try the Linux x86-64 preview](https://github.com/Deepanshu0211/Kite/releases/tag/v0.5.1-linux.1)** · [Install and configure](linux/README.md) · [Linux test results](benchmarks/linux/README.md)

[![Kite showing indexed files, sample clipboard history and global shortcut recording](docs/demo.gif)](https://deepanshu0211.github.io/Kite/#demo)

**New in 0.5.1** · Open Kite with an empty search to see pins first, followed by the apps you launch most through Kite. The more recently opened app wins a tie. Search is faster and automatic refreshes can skip rebuilding an unchanged catalog.

Press **Ctrl+W** to switch windows, type `gh rust` to search GitHub or use **Ctrl+S** to insert saved text. **Ctrl+,** opens a separate settings window.

[![Kite settings with shortcut, startup and appearance controls](docs/settings.png)](docs/workflows.md)

[Windows, quicklinks and snippets](docs/workflows.md) · [Hotkeys and aliases](docs/custom-shortcuts.md)

## What you can do

| Task | Try this |
| --- | --- |
| Launch desktop and packaged apps | Search by initials or partial name. **Settings → Search → Learn from launches** controls whether Kite counts successful launches and uses saved counts. |
| Customize app and command shortcuts | Press Ctrl+E to add aliases and a global hotkey. Run **Manage Shortcuts** to edit or remove them. |
| Switch windows | Press Ctrl+W, type part of the title and press Enter. F5 refreshes the list. |
| Use quicklinks | Type `gh rust`, `yt music` or `maps London`. Press Ctrl+L to browse or create your own. |
| Insert saved text | Press Ctrl+S, then Ctrl+N to create a snippet. Type `;sig` in Kite to find a saved signature. |
| Customize Kite | Press Ctrl+, to change startup, app refresh, launcher position, accent color, icons, search and clipboard preferences. Select General → Open Kite to change the launcher key. |
| Find a command | Type `Bluetooth`, `sound`, `screenshot` or `Windows Update`. |
| Find a file | Press Ctrl+F, type at least two characters, and press Enter to open a result. Ctrl+O opens the parent folder. |
| Reuse text | Press Ctrl+H and enable Save copied text. Copy in another app, return to history, search and press Enter to copy the entry. |
| Browse a directory | Type `~\` or `C:\Windows\`. Type to filter the current directory, then press Tab to descend or Enter to open. |
| Act on a result | Use Ctrl+K to pin, copy, open a parent folder, exclude a folder or edit shortcuts where available. |
| Control clipboard privacy | Use Ctrl+Shift+H for retention, exclusions or clearing. Delete removes a single entry. |
| Calculate | Use parentheses, powers, percentages, `pi`, `sqrt`, `abs`, `round`, `ln`, `sin` and `cos`. |
| Open the web | Enter an HTTP(S) URL or choose a web result. Select Google, DuckDuckGo, Bing or Off in Search settings. |
| Refresh the app list | Run **Refresh Applications** or use the tray menu. Kite refreshes every 15 minutes by default. |

[Files and clipboard guide](docs/files-and-clipboard.md) · [Windows-key behavior](docs/shortcuts.md) · [Upcoming features](ROADMAP.md)

## Try it

1. Download `Kite.exe` and put it somewhere permanent. This is a portable, unsigned build. The [release](https://github.com/Deepanshu0211/Kite/releases/latest) includes a SHA-256 checksum.
2. Run it once. Type `vsc` to find Visual Studio Code, `display` to open Display Settings, or `sqrt(81) + 200 * 15%` to get **39**.
3. Press **Enter** to open the selection or copy a result. Press **Esc** to dismiss Kite.

Tap **Windows** by itself to toggle Kite. Hold Windows and press another key for the usual shortcuts such as **Win+E**. **Ctrl+Esc** opens Start. If another launcher already remaps Windows, choose a different hotkey in one of them.

## How fast is it?

On this PC, **v0.5.1 improved all five search medians shared with v0.4.0**. Local ranking went from 14.9 to 6.2 µs, ranking 10,000 entries from 434.2 to 185.3 µs and file lookup from 7.834 to 4.507 ms. An unchanged app catalog took 5.569 ms to check.

Full discovery was slower. Comparing the original locked runs, reopening and the Search Files shortcut also took longer, while editing tied. Some tail latencies rose. [See the six paired runs and the locked-session comparison](benchmarks/README.md#comparing-051-with-040).

<!-- kite-performance:start -->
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

File timings exclude the typing delay. Drawing ends at the GDI flush. Desktop load and app catalogs vary between runs. [All percentiles and raw timings](benchmarks/README.md) · [Download CSV](benchmarks/history.csv)

### Linux preview benchmarks

Synthetic in-memory ranking under QEMU software emulation on Debian x86-64. These timings are separate from native Windows results. [Linux tests, environment and builds](https://github.com/Deepanshu0211/Kite/blob/main/benchmarks/linux/README.md)

| Release | Entries | Median | p95 | p99 |
| --- | ---: | ---: | ---: | ---: |
| [v0.5.1-linux.1](https://github.com/Deepanshu0211/Kite/blob/main/benchmarks/linux/v0.5.1-linux.1/ranking.csv) | 256 | 19.9 µs | 35.0 µs | 124.0 µs |
| [v0.5.1-linux.1](https://github.com/Deepanshu0211/Kite/blob/main/benchmarks/linux/v0.5.1-linux.1/ranking.csv) | 10,000 | 1.379 ms | 3.213 ms | 4.303 ms |
<!-- kite-performance:end -->

### Keyboard reference

| Key | Action |
| --- | --- |
| Windows alone | Show or hide Kite |
| ↑ / ↓ · Page Up / Page Down | Move through results |
| Enter | Open, run or copy the selected answer |
| Tab | Cycle All, Apps, Tools, Files, Windows, Links and Snippets, or enter the selected folder |
| Ctrl+W · Ctrl+L · Ctrl+S | Switch windows · Quicklinks · Snippets |
| Ctrl+N in Links or Snippets | Create a new entry |
| Ctrl+F · Ctrl+O | Find indexed files · Open the selected file’s folder |
| Ctrl+H · Ctrl+Shift+H | Clipboard history · Clipboard settings |
| Delete in history | Remove the selected entry |
| Ctrl+K | Show actions for the selected result |
| Ctrl+E | Edit the selected quicklink, snippet, or app and command shortcuts |
| Ctrl+P | Pin or unpin a catalog result |
| Ctrl+Shift+C | Copy a name, path, URL or snippet |
| Ctrl+Enter | Use the selected web provider when enabled |
| Ctrl+, · Ctrl+/ | Open Kite Settings · Show keyboard help |
| Esc | Go back or dismiss the launcher |

Right-click a result for actions. Right-click the tray icon to open settings, change the hotkey, refresh applications or quit. If the preferred hotkey is unavailable, Kite tries **Ctrl+Alt+Space**, **Ctrl+Shift+Space**, then **Ctrl+Alt+K**. The tray tooltip shows the active binding.

## Is it a fit for your workflow?

Kite covers the app launcher and quick-command part of these tools. If you regularly use any of the features on the right, keep that workflow available while trying Kite.

| If you use | What Kite can replace today | What Kite still lacks |
| --- | --- | --- |
| [Raycast for Windows](https://www.raycast.com/windows) | Apps, files, calculator, text history, window switching, snippets and quicklinks | Window layout management, extensions and AI |
| [Flow Launcher](https://www.flowlauncher.com/) | App lookup, indexed file search, web actions | Themes and a plugin ecosystem |
| [PowerToys Run](https://learn.microsoft.com/en-us/windows/powertoys/run/) | App and file search, calculations and common settings | Configurable plugins |
| [PowerToys Command Palette](https://learn.microsoft.com/en-us/windows/powertoys/command-palette/overview) | Keyboard actions, text history and pinned commands | Extension gallery and a dock |

Kite is independent of these projects. The [roadmap](ROADMAP.md) separates missing features from what ships today.

## Startup, privacy and removal

* **Start at sign-in.** Use **Settings → General → Start at sign-in** to add or remove your per-user Startup shortcut. It launches Kite with `--hidden`. This is optional.
* **Windows-key mode.** A dedicated keyboard callback tracks whether Windows is held and whether another key joined the press. A solo release uses a neutral key event to keep Start closed. Other keyboard combinations pass through. The callback keeps no text or key history. Choosing a different hotkey or quitting removes the callback. Elevated windows and other remappers can affect this behavior. [Implementation and tests](docs/shortcuts.md)
* **Clipboard.** Off by default. With consent, Kite keeps up to 50 text entries in memory for one hour by default. Copying sensitive text may save it unless the source app is excluded. Ctrl+Shift+H changes retention, opens exclusions or clears the list. [Privacy and limits](docs/files-and-clipboard.md)
* **Local data.** `%LOCALAPPDATA%\Kite\applications.tsv` contains the app cache. `preferences.tsv` stores the launcher key, custom shortcuts, aliases, clipboard preferences, pins, launch counts and last-use times for catalog apps and folders. `library.tsv` stores appearance and search preferences, quicklinks and snippets in plain text. Keep secrets out of snippets. The optional `exclusions.txt` contains folder and app rules. Folder browsing reads up to 20,000 entries in the current directory.
* **Snippets.** Selection replaces the Windows clipboard and attempts to paste in the original app. Turn off automatic paste for copy only. The optional global semicolon key opens a visible snippet picker. It is off by default. [Details and limitations](docs/workflows.md)
* **Network.** Local search and calculations work offline. Opening a quicklink or web search sends the URL to your default browser. A web search can be the first result if nothing matches locally. You can turn off the fallback in Search settings.
* **Remove.** Disable Start at sign-in if enabled, quit from the tray, delete the executable and any shortcuts you created, then optionally delete `%LOCALAPPDATA%\Kite` to clear local state.

## Build from source

Use Windows x64, Rust stable with the MSVC toolchain, Visual Studio C++ Build Tools and the Windows SDK.

```powershell
git clone https://github.com/Deepanshu0211/Kite.git
cd Kite
cargo build --release --locked --bin kite
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

The executable is `target\release\kite.exe`. The native UI uses Win32 controls and GDI. Windows app discovery, folder enumeration and icon loading run on workers. The search function scores precomputed keys in memory and selects up to 100 results.

[Report an issue](https://github.com/Deepanshu0211/Kite/issues) with your Windows build, chosen hotkey and the steps to reproduce. Leave private app names, queries and paths out of reports.
