# Hotkeys and aliases

Kite 0.4.0 adds global shortcuts and up to eight aliases for each app, built-in command and catalog folder. A global shortcut runs the selection while Kite is hidden. An alias is a search term you type in Kite.

![Kite's shortcut editor with two aliases and a global hotkey for Search Files](shortcuts.png)

## Set up your first shortcut

1. Open Kite and search for **Search Files**. Select the command and press **Ctrl+E**. You can also right-click it and choose **Hotkeys & Aliases**.
2. Type `seek, docs` to add two aliases. Leave this field empty if you only want a hotkey.
3. Press **Tab** or click the hotkey field. Press a combination such as **Ctrl+Alt+D**. The field shows the captured keys.
4. Press **Enter** to save. Open Kite, type `seek` and press Enter. Or use your new combination directly from another app.

To change the launcher itself, press **Ctrl+,**, select **General → Open Kite** and choose **Record a shortcut**. Press the combination and then Enter. Choose **Windows key** again to restore [Windows-tap mode](shortcuts.md). While that mode is active, **Ctrl+Esc** opens Start.

## Change or remove shortcuts

Run **Manage Shortcuts** to review all assignments, including unavailable apps. Select a row and press Enter. Delete an alias in the text field or remove a hotkey with **Tab** then **Backspace**. Click **Clear hotkey** for the same result. Clear both fields and press Enter to remove the assignment. **Esc** leaves recording, then cancels the editor without saving.

## Matching and conflicts

- Aliases are case-insensitive. Commas separate them. Each can include spaces, must contain a letter and can be up to 40 characters. Leave paths and URLs for the normal search field. Exact aliases outrank ordinary names and pins in the current app or command scope.
- Choose Ctrl or Alt, optionally with Shift, and a letter, number, Space or function key. Kite reserves the Windows key for Windows shortcuts and its solo-key preset. It also excludes F12, Alt+F4 and common editing and Kite commands. Some combinations may be intercepted by Windows or other software before they reach the recorder.
- A global binding can override another app's local shortcut. Avoid combinations you need for typing, including Ctrl+Alt combinations that act as AltGr on some keyboard layouts.
- A duplicate alias or shortcut shows the existing owner. If Windows rejects a key or the settings cannot be saved, the previous assignment remains active. If a key is unavailable at startup, change it or free the key and save again.
- Settings live in `%LOCALAPPDATA%\Kite\preferences.tsv`. Only live catalog entries can run. An app that changes its launch target may require reassignment. Individual file results, clipboard entries and arbitrary shell scripts cannot be bound.

## How it stays responsive

Kite builds lowercase alias lists when it loads or edits preferences. Matching has no file reads. Global keys use Windows hotkey messages with key repeat suppressed. Changing an assignment reserves its replacement before releasing the old one. The launcher keeps the existing [Windows-tap handler](../src/winkey.rs).

[Implementation](../src/state/bindings.rs) · [Measurement details](../benchmarks/README.md) · [Roadmap](../ROADMAP.md)
