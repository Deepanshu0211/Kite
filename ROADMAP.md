# Feature gaps and roadmap

## Linux preview 1

The [Linux build](linux/README.md) supports desktop apps, most-used ordering, pins, aliases, quicklinks, snippets, calculations and settings. [Tests and results](benchmarks/linux/README.md) cover Debian x86-64 under X11.

Next priorities for Linux are native Wayland and hardware testing, indexed files, optional clipboard history, window switching, direct app hotkeys and a tray menu.

## Delivered in 0.5.1

- [x] **Most-used apps** below pins when opening Kite. Counts stay on this PC and ties favor the most recent launch.
- [x] **Faster search** for apps, aliases, clipboard entries and indexed files.
- [x] **Background refresh** skips Windows app enumeration when the cached catalog is recent and the change check succeeds. Manual refresh always scans.

[Release comparison and remaining performance gaps](benchmarks/README.md#comparing-051-with-040) · [Interactive benchmarks](https://deepanshu0211.github.io/Kite/#speed)

## Delivered in 0.5.0

- [x] **Window switcher** with on-demand title search, focus, restore and a minimized-window filter.
- [x] **Quicklinks** with named URL templates, editable keywords and selectable web fallback, including Off.
- [x] **Snippets** with multiline text, date and time variables, copy or paste, an optional semicolon picker and local import and export.
- [x] **Separate settings window** for launch behavior, startup, appearance, shortcuts, collections, clipboard privacy and search.

[Usage and screenshots](docs/workflows.md) · [Benchmark results](benchmarks/README.md)

## Delivered in 0.4.0

- [x] **Custom hotkeys** for the launcher and individual apps, commands and catalog folders.
- [x] **Search aliases** with exact and prefix matches, conflict checks and a shortcut manager.

[Set up a shortcut](docs/custom-shortcuts.md) · [Benchmark results](benchmarks/README.md)

## Delivered in 0.3.0

- [x] **Global file search** using the Windows Search index, with folder exclusions, stale-result cancellation and an open-parent action.
- [x] **Clipboard history** for text, with explicit opt-in, in-memory retention, excluded apps, single-entry removal and clear-all controls.

[Usage, screenshots and limits](docs/files-and-clipboard.md) · [Benchmark results](benchmarks/README.md)

## First priorities

| Area | Missing today | What a complete version should do |
| --- | --- | --- |
| Accessibility | Search uses a native edit control. Result rows are custom drawn. | Expose names, roles, selected rows and actions to UI Automation and test high contrast and keyboard-only operation. |
| Installation and updates | Portable unsigned EXE with opt-in startup. | Offer signed builds, opt-in updates, an uninstall path and reliable rollback. |
| Regression coverage | Local tests and Windows 11 x64 measurements. | Add Windows CI, repeatable performance checks and a wider physical-keyboard matrix across layouts, displays and remappers. |

## Next workflows

- [ ] **File search refinements** including a folder exclusion picker and more control over ranking.
- [ ] **Clipboard refinements** including an app exclusion picker, entry pinning and optional image support.
- [ ] **Snippet refinements** including editable fields at insertion time and app-specific rules.
- [ ] **Quicklink refinements** including multiple parameters and browser selection.
- [ ] **Window management** with snapping, saved layouts and monitor controls.
- [ ] **Richer calculations** including units, dates, time zones and better error messages.
- [ ] **Per-result actions** including select the file in Explorer, copy resolved application paths and open with a chosen app.

## Longer-term decisions

- [ ] Define a versioned extension API with permission boundaries, timeouts and crash isolation before supporting third-party commands.
- [ ] Evaluate light and high-contrast themes, custom icons and a compact results layout.
- [ ] Evaluate optional settings sync and AI integrations separately. Keep local launch and calculation usable without an account or network.

[Open an issue](https://github.com/Deepanshu0211/Kite/issues) describing the exact query or shortcut you use and what you want to happen next. This helps prioritize by workflow.
