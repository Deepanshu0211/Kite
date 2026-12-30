# Kite for Linux · Preview 1

A native Rust and GTK 4 launcher for x86-64 Linux. It uses the same ranking engine, calculator, alias validation, quicklinks and snippet library as Kite for Windows. This preview has its own Linux interface and storage.

[Linux downloads](https://github.com/Deepanshu0211/Kite/releases/tag/v0.5.1-linux.1) · [Linux tests and measurements](https://github.com/Deepanshu0211/Kite/tree/main/benchmarks/linux) · [Windows stable](https://github.com/Deepanshu0211/Kite/releases/latest)

## Install

Use a graphical Linux desktop with a session D-Bus, GTK 4.8 or newer, GLib 2.74 or newer and glibc 2.34 or newer. The packages are unsigned. Download one package and `SHA256SUMS.txt` to the same folder. Verify the package before opening it.

### Debian 12 x86-64

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt
sudo apt install ./kite-linux-amd64.deb
kite
```

### Portable archive

For a compatible distribution with the runtime libraries above, extract to a new directory.

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt
mkdir kite-preview
tar -xzf kite-linux-x86_64.tar.gz -C kite-preview
./kite-preview/kite
```

To add a launcher shortcut, open your desktop’s keyboard settings and create a custom shortcut that runs `/usr/bin/kite` for the Debian package or the full path to the extracted executable. Choose a free combination, for example **Ctrl+Alt+Space**. Running the same command again toggles the existing launcher over D-Bus. Kite leaves the Super key and the desktop’s other bindings alone.

## Use

| Action | Keys |
| --- | --- |
| Find an installed app | Type a few letters or initials. Use ↑ and ↓ to select, then Enter to launch. |
| Show frequent apps | Start with an empty search. Pins come first. Successful launches through Kite increase an app’s count. Recent use breaks ties. |
| Pin or unpin a result | Ctrl+P |
| Give an app, folder or command an alias | Ctrl+E |
| Cycle between All, Apps, Quicklinks and Snippets | Tab |
| Search the web | Type a URL or select the web result. The chosen browser opens only after you confirm. |
| Use quicklinks | Try `gh rust` or `maps Kyoto`. Press Ctrl+L to browse, Ctrl+N to add or Ctrl+E to edit or delete. |
| Copy reusable text | Ctrl+S opens snippets. Ctrl+N creates one. Type `;sig` after saving a snippet named `sig`. Enter copies the expanded text. Paste with Ctrl+V. |
| Calculate | Try `sqrt(81) + 200 * 15%`. Enter copies the answer. |
| Change learning, icons, web search or search provider | Ctrl+, or click Settings |
| Refresh installed apps | F5 |
| Return to All or hide the launcher | Esc |
| Quit the background app | Ctrl+Q |

Kite reads visible desktop entries through GIO. Your desktop environment controls application visibility. The app catalog stays in memory and refreshes on the next open after a change notification. Searching is local. Web actions send the confirmed query to your browser. Use `kite --search "editor"` to print up to ten results without launching anything.

Launch counts, timestamps, aliases, pins and preferences are stored in `$XDG_CONFIG_HOME/kite` (normally `~/.config/kite`). Snippets are plain text. Keep secrets out of them. Turning learning off stops updating and applying counts while keeping prior counts and pins. Clipboard contents may disappear when the process exits if your desktop has no clipboard manager.

## Preview limits

The Linux build has no global file index, clipboard history, window switcher, automatic snippet paste, direct per-app hotkeys or system tray. Window placement and focus depend on the compositor. X11 was exercised in a Debian VM. Wayland, physical keyboard shortcuts, multiple displays and other distributions still need hands-on testing.

To remove the package, quit with Ctrl+Q, remove your custom shortcut and run `sudo apt remove kite-launcher`. For the portable build, remove the extracted folder instead. Configuration is kept until you remove it.

## Build from the repository root

Use Rust 1.88 or newer, Cargo, pkg-config and GTK 4 development libraries. On Debian install `build-essential pkg-config libgtk-4-dev` first. The Linux crate imports shared Rust sources from the parent repo. Keep the checkout intact.

```sh
cd linux
cargo test --locked --release --lib
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked --release --bin kite
./target/release/kite
```

To build both download formats with Python 3.11+, run `python3 package.py target/release/kite target/packages`. To repeat the synthetic ranking benchmark, run `cargo run --release --locked --bin measure > target/ranking.csv`.
