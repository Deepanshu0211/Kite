# Windows key behavior

Tap and release either Windows key to toggle Kite. **Ctrl+Esc** remains available for Start. The tray menu lets you choose a conventional shortcut instead. No registry setting disables Start or the Windows shortcut system.

## How it works

The [keyboard callback](../src/winkey.rs) runs on a dedicated thread only when the Windows-key preset is selected.

1. The original Windows key-down passes through to Windows. The callback tracks the left and right Windows modifiers and whether the gesture can still be a tap.
2. Another key joining the gesture cancels the tap. Windows receives normal events for the combination, including the original Windows key-up. Releasing the other key first does not turn the gesture back into a tap.
3. Only a solo release triggers a single ordered input batch. A neutral key masks Start, a matching release lets go of the original modifier, and an unmodified neutral key triggers the registered launcher hotkey.
4. Kite suppresses the original release only when Windows accepted the replacement release. If Windows blocks the batch, the original release passes through. This avoids trapping a held modifier.

The callback records no keystrokes or text. It ignores its own injected events. Conventional shortcuts use RegisterHotKey without this callback. The Windows APIs are documented in [LowLevelKeyboardProc](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc), [SendInput](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput) and [RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey).

## Verification for 0.2.0

| Check | Evidence |
| --- | --- |
| A solo Windows tap opens Kite and leaves Start closed | Confirmed on a physical keyboard on Windows 11 |
| Win+E opens Explorer | Confirmed on the same physical keyboard |
| Both Windows keys, repeat events, overlapping modifiers and consecutive taps | Automated state tests |
| 252 other virtual-key values, both Windows keys and both release orders | 1,008 simulated state sequences, each followed by a clean tap |
| Start masking and the matching key-up precede the launcher signal | Automated input-batch inspection |
| Registered hotkey opens Kite with foreground focus in the search field | Interactive Windows integration test |

The state tests exercise the decision to pass a gesture through. They do not launch every Windows shortcut. Elevated programs can restrict synthetic input. Remote sessions, accessibility tools and other remappers can also affect delivery.

## Manual checks for another machine

- Tap Windows twice. Only Kite should show and hide.
- Try Win+E, Win+D, Win+I, Win+R, Win+Tab, Win+Shift+S and a window snapping shortcut. Repeat with the other Windows key if available.
- Release Windows first, then the other key, and try the reverse order. Kite should stay closed in both cases.
- Use Ctrl+comma → General → Open Kite to change the shortcut or quit from the tray. Tapping Windows should open Start again.
- If another program already binds the same key, choose a conventional shortcut and check the tray tooltip for the active choice.
