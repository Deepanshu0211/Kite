# Windows, quicklinks and snippets

Press **Ctrl+,** in Kite or choose **Kite Settings** from the tray. The settings window stays open while you try your changes in the launcher. Use Tab or the left and right arrows for sections, up and down for rows, and Enter to select. Use Esc to cancel an edit or close Settings.

![Kite Settings with the General section selected](settings.png)

## Most-used apps

Open Kite without typing. Pins stay at the top. Kite then orders apps by successful launches through the launcher, including custom app hotkeys. When counts match, the app opened most recently appears first. Launches from outside Kite do not add to these counts.

Kite stores the counts and last-use times locally across restarts. Turn off **Settings → Search → Learn from launches** to stop updating and applying those counts. This keeps your pins and previously saved counts. Type a query to rank results by how well they match.

## Switch to another window

Press **Ctrl+W** in Kite, type part of a title and press Enter. The switcher restores minimized windows. Use **F5** to refresh the list, or disable minimized windows under **Search**. Kite reads window titles when you enter the switcher or refresh it. It drops the list when you leave. Hidden, cloaked and utility windows are filtered out. Windows may block focus changes across privilege levels.

To open this view directly from other apps, go to **Settings → Shortcuts → Switch windows**. Press Tab to record your own combination and Enter to save. The same shortcut editor works for Quicklinks and Snippets.

![Window switcher with sample titles](switcher.png)

## Open a quicklink

Try `gh rust`, `yt music` or `maps Kyoto` in All. Press Enter to open the result in your browser. Use **Ctrl+Shift+C** to copy the resolved URL. An existing app alias wins if you type the alias alone. **Ctrl+L** takes you directly to the quicklink list.

1. Press **Ctrl+L**, then **Ctrl+N**.
2. Name the entry **Rust documentation**, use the keyword `rs`, and enter `https://docs.rs/releases/search?query={query}`.
3. Press **Ctrl+S**. Open Kite and type `rs tokio`. Press Enter.

Kite encodes the search term as UTF-8 URL data. A fixed HTTP or HTTPS address also works. Templates accept `{query}` after the host. A keyword without a required term prompts for one. Web fallback is a separate setting under **Search**. Select Google, DuckDuckGo, Bing or Off. Explicit links continue to work when fallback is off.

![Quicklink editor list with built-in options](settings-links.png)

## Reuse a snippet

1. Press **Ctrl+S** in the launcher, then **Ctrl+N**. Enter a name, a keyword such as `sig`, and some text. Enter inserts a line break in the text field. Use `{date}` for the local date in YYYY-MM-DD format or `{time}` for 24-hour HH:MM.
2. Save with **Ctrl+S**. Return to a text editor, open Kite and type `;sig`.
3. Press **Enter** to copy the text to the Windows clipboard and attempt to paste into the previous window. Kite checks that the original window still has focus and the clipboard sequence hasn't changed. Some apps and elevated windows may require a manual paste.

For copy only, press **Ctrl+Shift+C** or turn off **Paste on selection** in Snippets. Both modes replace your Windows clipboard. They work with Kite clipboard history disabled.

![Snippet editor with an example signature and date placeholder](settings-snippet.png)

### Optional semicolon shortcut

**Use ; outside Kite** is off by default. Enabling it reserves the unmodified semicolon key while the launcher is hidden and Settings is closed. It requires a keyboard layout with a dedicated semicolon key. A visible picker opens so you can type the keyword and press Enter. Type `;;` to send a literal semicolon, or press Esc to cancel. If you often type semicolons, assign a different global hotkey to **Search Snippets** instead.

### Edit, move or remove entries

Select a snippet or quicklink and press **Ctrl+E** to edit. Use **Delete** in the editor and confirm to remove it. Keywords accept 1–32 ASCII letters, digits, underscores and dashes. A snippet can hold 8,192 UTF-16 units and a URL can hold 2,048.

Use **Export** or **Ctrl+E** on the Quicklinks or Snippets settings list to save that collection. Use **Import** or **Ctrl+I** there to merge a matching Kite TSV export. Existing keywords are kept. Imports are limited to 16 MiB and 5,000 entries per collection. Review links before opening them.

Kite saves entries locally in plain text in `%LOCALAPPDATA%\Kite\library.tsv`. Export files also contain plain text. Keep passwords and secrets out of snippets. Only open links you trust. Browser history and other clipboard managers can keep copies independently of Kite.
