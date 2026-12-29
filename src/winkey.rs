//! Match a physical Windows key tap without touching any Win+key chord.
//! The hook stores only a two-bit Windows modifier mask and a tap candidate.
use super::*;
use std::{cell::Cell, sync::mpsc, thread};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;

#[derive(Default, Clone, Copy)]
struct Tap {
    held: u8,
    solo: bool,
}

impl Tap {
    /// Returns true only on the final up event of a lone Windows key.
    fn step(&mut self, mask: u8, down: bool, modified: bool) -> bool {
        if mask == 0 {
            // An intervening press OR release rules out a tap, even if the other
            // key has already gone up by the time the Windows key is released.
            self.solo = false;
            return false;
        }
        if down {
            if self.held & mask == 0 {
                self.solo = self.held == 0 && !modified;
                self.held |= mask;
            }
            return false;
        }
        let tap = self.solo && self.held == mask && !modified;
        self.held &= !mask;
        self.solo = false;
        tap
    }
}

fn side(vk: u16) -> u8 {
    match vk {
        VK_LWIN => 1,
        VK_RWIN => 2,
        _ => 0,
    }
}

thread_local! {
    static TAP:Cell<Tap>=Cell::new(Tap::default());
    static WORKER:Cell<u32>=const{Cell::new(0)};
}

const SIGNAL: u16 = 0xe8; // Unassigned. RegisterHotKey receives only the unmodified pair.
const TAG: usize = 0x4B49_5445;
fn key(vk: u16, scan: u16, flags: u32) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                dwExtraInfo: TAG,
                ..Default::default()
            },
        },
    }
}

// No key-down is ever manufactured for a Windows key. The physical down has
// already reached Explorer. Before releasing it, make the gesture a harmless
// Win + unassigned-key chord. Only the final pair is a registered hotkey.
// One ordered SendInput batch avoids racing a physical key-up on a quick tap.
fn tap_sequence(vk: u16, scan: u16) -> [INPUT; 5] {
    debug_assert!(matches!(vk, VK_LWIN | VK_RWIN));
    [
        key(SIGNAL, 0, 0),
        key(SIGNAL, 0, KEYEVENTF_KEYUP),
        key(vk, scan, KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP),
        key(SIGNAL, 0, 0),
        key(SIGNAL, 0, KEYEVENTF_KEYUP),
    ]
}

#[cfg(test)]
pub(super) fn signal() -> bool {
    let pair = [key(SIGNAL, 0, 0), key(SIGNAL, 0, KEYEVENTF_KEYUP)];
    unsafe { SendInput(2, pair.as_ptr(), size_of::<INPUT>() as i32) == 2 }
}

unsafe extern "system" fn callback(code: i32, wp: usize, lp: isize) -> isize {
    unsafe {
        if code == HC_ACTION as i32 {
            let k = &*(lp as *const KBDLLHOOKSTRUCT);
            let injected = k.flags & LLKHF_INJECTED != 0;
            if !injected || k.dwExtraInfo != TAG {
                let vk = k.vkCode as u16;
                let mask = side(vk);
                let mut state = TAP.get();
                if mask != 0 || state.held != 0 {
                    // Third-party injected gestures can cancel a tap but never
                    // initiate one. No key identities are retained.
                    let modified = injected
                        || (mask != 0
                            && [
                                VK_CONTROL, VK_SHIFT, VK_MENU, VK_LBUTTON, VK_RBUTTON, VK_MBUTTON,
                            ]
                            .iter()
                            .any(|&v| GetAsyncKeyState(v as i32) < 0));
                    let tap = state.step(mask, k.flags & LLKHF_UP == 0, modified);
                    TAP.set(state);
                    if tap {
                        let sequence = tap_sequence(vk, k.scanCode as u16);
                        let sent = SendInput(
                            sequence.len() as u32,
                            sequence.as_ptr(),
                            size_of::<INPUT>() as i32,
                        );
                        // Suppress the hardware up ONLY if its replacement was
                        // accepted. If Windows blocks input, let go normally.
                        if sent >= 3 {
                            return 1;
                        }
                    }
                }
            }
        }
        CallNextHookEx(null_mut(), code, wp, lp)
    }
}
// Keep the system callback off the painting thread. Install only when the
// single-key shortcut is selected, and stop it on preference changes or quit.
pub fn enable(hwnd: HWND) -> bool {
    if unsafe { RegisterHotKey(hwnd, 1, MOD_NOREPEAT, SIGNAL as u32) } == 0 {
        return false;
    }
    let (tx, rx) = mpsc::sync_channel(1);

    let result = thread::Builder::new()
        .name("Kite hotkey".into())
        .spawn(move || unsafe {
            let mut msg = MSG::default();
            PeekMessageW(&mut msg, null_mut(), 0, 0, PM_NOREMOVE);
            let hook =
                SetWindowsHookExW(WH_KEYBOARD_LL, Some(callback), GetModuleHandleW(null()), 0);
            if hook.is_null() {
                return;
            }
            if tx.send(GetCurrentThreadId()).is_ok() {
                while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                    DispatchMessageW(&msg);
                }
            }
            UnhookWindowsHookEx(hook);
        });
    if result.is_ok()
        && let Ok(id) = rx.recv()
    {
        WORKER.set(id);
        true
    } else {
        unsafe {
            UnregisterHotKey(hwnd, 1);
        }
        false
    }
}
pub fn disable(hwnd: HWND) {
    unsafe {
        UnregisterHotKey(hwnd, 1);
    }
    let id = WORKER.replace(0);
    if id != 0 {
        unsafe {
            PostThreadMessageW(id, WM_QUIT, 0, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn single_tap_commits_only_on_release() {
        for win in [VK_LWIN, VK_RWIN] {
            let mut t = Tap::default();
            for _ in 0..10 {
                for _ in 0..4 {
                    assert!(!t.step(side(win), true, false));
                }
                assert!(t.step(side(win), false, false));
                assert!(!t.step(side(win), false, false));
            }
        }
    }
    #[test]
    fn every_non_win_chord_passes_both_release_orders() {
        for win in [VK_LWIN, VK_RWIN] {
            let w = side(win);
            for vk in 1u16..=254 {
                if side(vk) != 0 {
                    continue;
                }
                for win_first in [true, false] {
                    let mut t = Tap::default();
                    let (up1, up2) = if win_first {
                        (w, side(vk))
                    } else {
                        (side(vk), w)
                    };
                    for (mask, down) in [
                        (w, true),
                        (side(vk), true),
                        (w, true),
                        (up1, false),
                        (up2, false),
                    ] {
                        assert!(
                            !t.step(mask, down, false),
                            "win {win}, vk {vk}, win first {win_first}"
                        );
                    }
                    assert!(!t.step(w, true, false));
                    assert!(t.step(w, false, false));
                }
            }
        }
    }
    #[test]
    fn multiple_keys_or_preexisting_modifiers_cancel_tap() {
        for w in [1, 2] {
            let mut t = Tap::default();
            assert!(!t.step(w, true, true));
            assert!(!t.step(w, false, false));
            assert!(!t.step(w, true, false));
            assert!(!t.step(w, false, true));
            for (mask, down) in [
                (w, true),
                (0, true),
                (0, true),
                (0, false),
                (0, false),
                (w, false),
                (w, true),
                (3 - w, true),
                (w, false),
                (3 - w, false),
                (w, false),
            ] {
                assert!(!t.step(mask, down, false));
            }
        }
    }
    #[test]
    fn start_mask_precedes_matching_release_then_launcher_signal() {
        for (vk, scan) in [(VK_LWIN, 0x5b), (VK_RWIN, 0x5c)] {
            let events = tap_sequence(vk, scan);
            let keys = events.map(|e| unsafe { e.Anonymous.ki });
            assert_eq!(keys.map(|k| k.wVk), [SIGNAL, SIGNAL, vk, SIGNAL, SIGNAL]);
            assert_eq!(keys[2].wScan, scan);
            assert_eq!(
                keys.map(|k| k.dwFlags),
                [
                    0,
                    KEYEVENTF_KEYUP,
                    KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP,
                    0,
                    KEYEVENTF_KEYUP
                ]
            );
            assert!(keys.iter().all(|k| k.dwExtraInfo == TAG));
        }
    }
}
