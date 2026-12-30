# Kite

**Tap Windows. Type a few letters. Press Enter.**

Kite is a native Rust launcher for Windows 11. It is a lightweight **replacement for Raycast, Flow Launcher, PowerToys Run and Command Palette** for opening apps, finding files, reusing copied text, running commands and doing quick calculations.

**[Download Kite.exe for Windows x64](https://github.com/Deepanshu0211/Kite/releases/latest/download/Kite.exe)** · **[Try the interactive demo](https://deepanshu0211.github.io/Kite/)** · [Release notes](https://github.com/Deepanshu0211/Kite/releases/latest) · [Benchmarks](benchmarks/README.md) · [Feature gaps](ROADMAP.md)

**v0.4.0** · 959 KiB · Portable Windows x64 executable · No account required

[![Kite showing indexed files, sample clipboard history and global shortcut recording](docs/demo.gif)](https://deepanshu0211.github.io/Kite/#demo)

**New in 0.4.0** · Select an app or command, press **Ctrl+E** and type an alias. Press **Tab** to record a global shortcut. Press **Enter** to save. [See the shortcut guide](docs/custom-shortcuts.md)

## What you can do

| Task | Try this |
| --- | --- |
| Launch desktop and packaged apps | Search by initials or partial name. Pinned and frequently used items rank higher. |
| Customize app and command shortcuts | Press Ctrl+E to add aliases and a global hotkey. Run **Manage Shortcuts** to edit or remove them. |
| Change the launcher hotkey | Press Ctrl+, to use one of six presets or record a custom combination. |
| Find a command | Type `Bluetooth`, `sound`, `screenshot` or `Windows Update`. |
| Find a file | Press Ctrl+F, type at least two characters, and press Enter to open a result. Ctrl+O opens the parent folder. |
| Reuse text | Press Ctrl+H and enable Save copied text. Copy in another app, return to history, search and press Enter to copy the entry. |
| Browse a directory | Type `~\` or `C:\Windows\`. Type to filter the current directory, then press Tab to descend or Enter to open. |
| Act on a result | Use Ctrl+K to pin, copy, open a parent folder, exclude a folder or edit shortcuts where available. |
| Control clipboard privacy | Use Ctrl+Shift+H for retention, exclusions or clearing. Delete removes a single entry. |
| Calculate | Use parentheses, powers, percentages, `pi`, `sqrt`, `abs`, `round`, `ln`, `sin` and `cos`. |
| Open the web | Enter an HTTP(S) URL or choose the Google search result. Ctrl+Enter opens the web action directly. |
| Refresh the app list | Run **Refresh Applications** or use the tray menu. Kite refreshes automatically every 15 minutes. |

[Files and clipboard guide](docs/files-and-clipboard.md) · [Windows-key behavior](docs/shortcuts.md) · [Upcoming features](ROADMAP.md)

## Try it

1. Download `Kite.exe` and put it somewhere permanent. This is a portable, unsigned build. The [release](https://github.com/Deepanshu0211/Kite/releases/latest) includes a SHA-256 checksum.
2. Run it once. Type `vsc` to find Visual Studio Code, `display` to open Display Settings, or `sqrt(81) + 200 * 15%` to get **39**.
3. Press **Enter** to open the selection or copy a result. Press **Esc** to dismiss Kite.

Tap **Windows** by itself to toggle Kite. Hold Windows and press another key for the usual shortcuts such as **Win+E**. **Ctrl+Esc** opens Start. If another launcher already remaps Windows, choose a different hotkey in one of them.

## How fast is it?

<!-- kite-performance:start -->
Windows x64 release measurements. A dash means the feature was unavailable. The first drawing and indexing times are single observations. Idle memory was sampled five seconds after launch.

| Metric | [v0.4.0](https://github.com/Deepanshu0211/Kite/releases/tag/v0.4.0) | [v0.3.0](https://github.com/Deepanshu0211/Kite/releases/tag/v0.3.0) | [v0.2.0](https://github.com/Deepanshu0211/Kite/releases/tag/v0.2.0) |
| --- | ---: | ---: | ---: |
| Apps / local entries | 209 / 235 | 209 / 234 | 209 / 230 |
| UI session | Interactive | Interactive | Interactive |
| Rank local catalog · median | 14.9 µs | 23.5 µs | 22.1 µs |
| Rank 10,000 entries · median | 0.434 ms | 0.929 ms | 0.836 ms |
| Indexed file lookup · median | 7.834 ms | 16.813 ms | — |
| Filter 50 sample clips · median | 32.6 µs | 68.5 µs | — |
| Rank 1,000 items with 2,000 aliases · median | 39.2 µs | — | — |
| Search Files hotkey to drawing · median | 23.665 ms | — | — |
| Edit to drawing · median | 3.513 ms | 2.254 ms | 3.362 ms |
| Reopen to drawing · median | 24.125 ms | 22.052 ms | 19.300 ms |
| First drawing | 63.130 ms | 57.164 ms | 64.446 ms |
| App discovery and indexing | 313.225 ms | 1,240.052 ms | 771.323 ms |
| Executable | 959.0 KiB | 896.5 KiB | 796.0 KiB |
| Idle private memory | 3.90 MiB | 5.04 MiB | 8.21 MiB |
| Idle working set | 24.32 MiB | 25.34 MiB | 37.24 MiB |

The v0.4.0 UI figures above come from an unlocked rerun. Search, discovery and memory were measured while locked. Full results include both UI runs.

File timings exclude the typing delay. Drawing ends at the GDI flush. Desktop load and app catalogs vary between runs. [All percentiles and raw timings](benchmarks/README.md) · [Download CSV](benchmarks/history.csv)
<!-- kite-performance:end -->

### Keyboard reference

| Key | Action |
| --- | --- |
| Windows alone | Show or hide Kite |
| ↑ / ↓ · Page Up / Page Down | Move through results |
| Enter | Open, run or copy the selected answer |
| Tab | Cycle All, Apps, Tools and Files, or enter the selected folder |
| Ctrl+F · Ctrl+O | Find indexed files · Open the selected file’s folder |
| Ctrl+H · Ctrl+Shift+H | Clipboard history · Clipboard settings |
| Delete in history | Remove the selected entry |
| Ctrl+K | Show actions for the selected result |
| Ctrl+E | Edit aliases and a global hotkey for the selected app, command or catalog folder |
| Ctrl+P | Pin or unpin a catalog result |
| Ctrl+Shift+C | Copy a name, path or URL |
| Ctrl+Enter | Search Google or open an HTTP(S) URL |
| Ctrl+, · Ctrl+/ | Change the shortcut · Show keyboard help |
| Esc | Go back or dismiss the launcher |

Right-click a result for actions. Right-click the tray icon to change the hotkey, refresh applications or quit. If the preferred hotkey is unavailable, Kite tries **Ctrl+Alt+Space**, **Ctrl+Shift+Space**, then **Ctrl+Alt+K**. The tray tooltip shows the active binding.

## Is it a fit for your workflow?

Kite covers the app launcher and quick-command part of these tools. If you regularly use any of the features on the right, keep that workflow available while trying Kite.

| If you use | What Kite can replace today | What Kite still lacks |
| --- | --- | --- |
| [Raycast for Windows](https://www.raycast.com/windows) | Apps, files, calculator, text clipboard history | Snippets, custom quicklinks and AI |
| [Flow Launcher](https://www.flowlauncher.com/) | App lookup, indexed file search, web actions | Themes and a plugin ecosystem |
| [PowerToys Run](https://learn.microsoft.com/en-us/windows/powertoys/run/) | App and file search, calculations and common settings | Configurable plugins |
| [PowerToys Command Palette](https://learn.microsoft.com/en-us/windows/powertoys/command-palette/overview) | Keyboard actions, text history and pinned commands | Extension gallery and a dock |

Kite is independent of these projects. The [roadmap](ROADMAP.md) separates missing features from what ships today.

## Startup, privacy and removal

* **Start at sign-in.** Place a shortcut to the executable in your per-user `shell:startup` folder. Append ` --hidden` to the shortcut target to start in the tray. The portable EXE does not add itself to startup.
* **Windows-key mode.** A dedicated keyboard callback tracks whether Windows is held and whether another key joined the press. A solo release uses a neutral key event to keep Start closed. Other keyboard combinations pass through. The callback keeps no text or key history. Choosing a different hotkey or quitting removes the callback. Elevated windows and other remappers can affect this behavior. [Implementation and tests](docs/shortcuts.md)
* **Clipboard.** Off by default. With consent, Kite keeps up to 50 text entries in memory for one hour by default. Copying sensitive text may save it unless the source app is excluded. Ctrl+Shift+H changes retention, opens exclusions or clears the list. [Privacy and limits](docs/files-and-clipboard.md)
* **Local data.** `%LOCALAPPDATA%\Kite\applications.tsv` contains the app cache. `preferences.tsv` stores the launcher key, custom shortcuts, aliases, clipboard preferences, pins, launch counts and last-use times for catalog apps and folders. The optional `exclusions.txt` contains folder and app rules. Folder browsing reads up to 20,000 entries in the current directory.
* **Network.** Local search and calculations work offline. Choosing Google search sends the query to Google via your browser. If no local matches exist, Google can be the first result. Check the highlighted action before pressing Enter.
* **Remove.** Quit from the tray, delete the executable and any shortcuts you created, then optionally delete `%LOCALAPPDATA%\Kite` to clear local state.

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
