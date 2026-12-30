# Files and clipboard history

Open Kite with the Windows key, then use **Ctrl+F** for indexed search or **Ctrl+H** for clipboard history. Both shortcuts work inside Kite. Neither creates another system-wide key binding.

## Find a file by name

![File search with sample documents and their parent folders](files.png)

- **All** starts searching indexed files after three characters. Up to five file matches join the app results. Calculations and direct HTTP(S) links skip the file query.
- **Ctrl+F** switches to **Files**. Search from two characters, or enter a folder path to browse directly. This view has no web fallback.
- **Enter** opens the selected item. **Ctrl+O** opens its parent folder. **Ctrl+Shift+C** copies its path. **Tab** enters a selected folder.
- **Ctrl+K → Exclude Folder** removes the selected folder or the selected file’s parent from indexed results. Type **Edit Exclusions** to undo an exclusion.

Search uses the local Windows Search index. Locations outside that index, hidden and system entries, and paths under `AppData`, `.git`, `node_modules`, `$Recycle.Bin` and `System Volume Information` do not appear in indexed results. Search checks names, not file contents. For ordinary words the first pass tries indexed word prefixes. If no usable result remains, or the query includes punctuation, it tries a literal substring. Each pass requests up to 128 candidates and returns at most 60 after filtering. Common queries may omit matches.

File lookup runs on a background worker. It waits 40 ms in Files or 90 ms in All after the last edit. A new query invalidates earlier work. A provider call already in progress may finish, but its stale results are discarded. After 15 seconds of inactivity Kite releases the search connection. If Windows Search is unavailable, use `~\` or an absolute path like `C:\Windows\` to browse a directory.

## Clipboard history

![Clipboard history with generated example text](clips.png)

1. Open **Ctrl+H**. On first use the settings page opens with **Save copied text** turned off. Press **Enter** on that row to opt in. The setting is remembered after you quit.
2. Copy text in another app. Open Kite and press **Ctrl+H** again. Type to filter the full text of each entry.
3. Press **Enter** to copy the selection back to the Windows clipboard. Paste with **Ctrl+V** in the destination app. Clipboard history only copies. [Snippets](workflows.md) have a separate automatic paste option.
4. Use **Delete** to remove one entry. Open **Ctrl+Shift+H** to adjust retention, turn capture off, or select **Clear clipboard history** and confirm with Enter.

![Clipboard settings showing history turned off](privacy.png)

### What Kite keeps

Kite starts listening only after opt-in and only collects new text. It keeps at most 50 distinct entries in memory. Recopying the same text brings it to the top. The default retention is one hour. Other choices are 15 minutes, eight hours or until quit. Expired entries are removed on access and during a periodic cleanup. Turning history off or quitting clears the list. Clearing Kite history leaves the current Windows clipboard and Windows’ own clipboard history alone.

Kite skips blank text, images, text above 8,192 UTF-16 code units, its own copies, unknown owners, several common password manager executables and copies marked as excluded from history through [Windows clipboard formats](https://learn.microsoft.com/en-us/windows/win32/dataxchg/clipboard-formats). Apps do not always mark sensitive data. An unmarked password, token or private message could be collected. Exclude sensitive apps or turn capture off before copying secrets.

Clipboard entries and clipboard search queries stay out of the app launcher, file lookup, Google actions, preferences and benchmark data. Kite writes no clipboard database. The screenshots on this page use sample files and invented text.

## Edit exclusions

Run **Edit Exclusions** in Kite to open `%LOCALAPPDATA%\Kite\exclusions.txt`. Save the file and reopen the launcher to reload the rules. Add one executable name or absolute local folder per line.

```text
app=example.exe
folder=C:\Private
folder=D:\Work\Archive
```

Application exclusions affect future clipboard captures. Clear existing history separately if needed. Folder exclusions affect indexed results. They leave Windows indexing settings and explicit path browsing unchanged.
