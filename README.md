# Kite

A native Rust launcher for Windows 11. Kite is a lightweight **replacement for Raycast, Flow Launcher, PowerToys Run and Command Palette** for opening apps, finding files, reusing copied text, running commands and doing quick calculations.

**[Download Kite.exe for Windows x64](https://github.com/Deepanshu0211/Kite/releases/latest/download/Kite.exe)** · [Release notes](https://github.com/Deepanshu0211/Kite/releases/latest) · [Benchmarks](benchmarks/README.md) · [Feature gaps](ROADMAP.md)

![Kite showing indexed files and their parent folders using sample data](docs/files.png)

**New in 0.3.0** · Press **Ctrl+F** inside Kite for indexed file search or **Ctrl+H** for opt-in, in-memory clipboard history. [How to use both features](docs/files-and-clipboard.md)

## Try it

1. Download `Kite.exe` and put it somewhere permanent. This is a portable, unsigned build. The [release](https://github.com/Deepanshu0211/Kite/releases/latest) includes a SHA-256 checksum.
2. Run it once. Type `vsc` to find Visual Studio Code, `display` to open Display Settings, or `sqrt(81) + 200 * 15%` to get **39**.
3. Press **Enter** to open the selection or copy a result. Press **Esc** to dismiss Kite.

Tap **Windows** by itself to toggle Kite. Hold Windows and press another key for the usual shortcuts such as **Win+E**. **Ctrl+Esc** opens Start. If another launcher already remaps Windows, choose a different hotkey in one of them.

## How fast is it?

<!-- kite-performance:start -->
Windows x64 release measurements. A dash means the feature was unavailable. The first drawing and indexing times are single observations. Idle memory was sampled five seconds after launch.

| Metric | [v0.3.0](https://github.com/Deepanshu0211/Kite/releases/tag/v0.3.0) | [v0.2.0](https://github.com/Deepanshu0211/Kite/releases/tag/v0.2.0) |
| --- | ---: | ---: |
| Apps / local entries | 209 / 234 | 209 / 230 |
| Rank local catalog · median | 23.5 µs | 22.1 µs |
| Rank 10,000 entries · median | 0.929 ms | 0.836 ms |
| Indexed file lookup · median | 16.813 ms | — |
| Filter 50 sample clips · median | 68.5 µs | — |
| Edit to drawing · median | 2.254 ms | 3.362 ms |
| Reopen to drawing · median | 22.052 ms | 19.300 ms |
| First drawing | 57.164 ms | 64.446 ms |
| App discovery and indexing | 1,240.052 ms | 771.323 ms |
| Executable | 896.5 KiB | 796.0 KiB |
| Idle private memory | 5.04 MiB | 8.21 MiB |
| Idle working set | 25.34 MiB | 37.24 MiB |

File timings exclude the typing delay. Drawing ends at the GDI flush. Desktop load and app catalogs vary between runs. [All percentiles and raw timings](benchmarks/README.md) · [Download CSV](benchmarks/history.csv)
<!-- kite-performance:end -->

## What you can do

| Task | Try this |
| --- | --- |
| Launch desktop and packaged apps | Search by initials or partial name. Pinned and frequently used items rank higher. |
| Find a command | Type `Bluetooth`, `sound`, `screenshot` or `Windows Update`. |
| Find a file | Press Ctrl+F, type at least two characters, and press Enter to open a result. Ctrl+O opens the parent folder. |
| Reuse text | Press Ctrl+H and enable Save copied text. Copy in another app, return to history, search and press Enter to copy the entry. |
| Browse a directory | Type `~\` or `C:\Windows\`. Type to filter the current directory, then press Tab to descend or Enter to open. |
| Calculate | Use parentheses, powers, percentages, `pi`, `sqrt`, `abs`, `round`, `ln`, `sin` and `cos`. |
| Open the web | Enter an HTTP(S) URL or choose the Google search result. Ctrl+Enter opens the web action directly. |
| Refresh the app list | Run **Refresh Applications** or use the tray menu. Kite refreshes automatically every 15 minutes. |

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
* **Local data.** `%LOCALAPPDATA%\Kite\applications.tsv` contains the app cache. `preferences.tsv` stores the hotkey, clipboard preferences, pins, launch counts and last-use times for catalog apps and folders. The optional `exclusions.txt` contains folder and app rules. Folder browsing reads up to 20,000 entries in the current directory.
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
