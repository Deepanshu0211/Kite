#![windows_subsystem = "windows"]
//! Kite uses a single message-driven UI thread. Posted changes avoid re-entering
//! mutable application state during synchronous Edit control notifications.
mod desktop;
mod native;
mod paint;
#[cfg(test)]
mod samples;
mod state;
#[cfg(test)]
mod ui_test;
mod winkey;

use state::{App, BLUR, CHANGE, OPEN};
use std::{
    cell::Cell,
    cell::RefCell,
    ptr::{null, null_mut},
};
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            HiDpi::*,
            Input::KeyboardAndMouse::*,
            Shell::{DefSubclassProc, SetWindowSubclass},
            WindowsAndMessaging::*,
        },
    },
    core::w,
};
const CLASS: *const u16 = w!("Kite.NativePalette.1");
thread_local! {static HINT_TEXT:Cell<*const u16>=const{Cell::new(w!("Search apps, files and commands…"))};static UI:RefCell<Option<App>>=const {RefCell::new(None)};}

fn with_app(f: impl FnOnce(&mut App) -> bool) -> bool {
    UI.with(|state| {
        state
            .try_borrow_mut()
            .ok()
            .and_then(|mut ui| ui.as_mut().map(f))
            .unwrap_or(false)
    })
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    unsafe {
        match msg {
            WM_ERASEBKGND => return 1,
            WM_CTLCOLOREDIT => {
                let dc = wp as HDC;
                SetBkColor(dc, paint::BG);
                SetTextColor(dc, paint::TEXT);
                SetDCBrushColor(dc, paint::BG);
                return GetStockObject(DC_BRUSH) as isize;
            }
            WM_COMMAND if (wp >> 16) as u32 == EN_CHANGE => {
                PostMessageW(hwnd, CHANGE, 0, 0);
                return 0;
            }
            WM_ACTIVATE if wp as u16 == WA_INACTIVE as u16 => {
                PostMessageW(hwnd, BLUR, 0, 0);
                return 0;
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                return 0;
            }
            WM_QUERYENDSESSION => return 1,
            WM_ENDSESSION if wp != 0 => {
                PostQuitMessage(0);
                return 0;
            }
            _ => {}
        }
        if with_app(|app| app.event(msg, wp, lp)) {
            return 0;
        }
        DefWindowProcW(hwnd, msg, wp, lp)
    }
}

unsafe extern "system" fn edit_proc(
    hwnd: HWND,
    msg: u32,
    wp: usize,
    lp: isize,
    _: usize,
    _: usize,
) -> isize {
    unsafe {
        let result = DefSubclassProc(hwnd, msg, wp, lp);
        if msg == WM_PAINT && GetWindowTextLengthW(hwnd) == 0 {
            // Paint only the hint. The native Edit still supplies IME, selection,
            // caret, undo, keyboard editing and accessibility support.
            let dc = GetDC(hwnd);
            let old = SelectObject(dc, SendMessageW(hwnd, WM_GETFONT, 0, 0) as HFONT);
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, paint::HINT);
            let mut r = RECT::default();
            GetClientRect(hwnd, &mut r);
            r.left += 3;
            DrawTextW(
                dc,
                HINT_TEXT.get(),
                -1,
                &mut r,
                DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS,
            );
            SelectObject(dc, old);
            ReleaseDC(hwnd, dc);
        }
        result
    }
}

fn create() -> Option<HWND> {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let instance = GetModuleHandleW(null());
        let icon = LoadIconW(instance, std::ptr::without_provenance(1));
        let class = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(proc),
            hInstance: instance,
            hIcon: icon,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassW(&class);
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            CLASS,
            w!("Kite"),
            WS_POPUP | WS_CLIPCHILDREN,
            0,
            0,
            paint::WIDTH,
            paint::HEIGHT,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if hwnd.is_null() {
            return None;
        }
        for (attr, value) in [
            (DWMWA_WINDOW_CORNER_PREFERENCE, 2u32),
            (DWMWA_USE_IMMERSIVE_DARK_MODE, 1),
            (DWMWA_BORDER_COLOR, paint::EDGE),
            (DWMWA_TRANSITIONS_FORCEDISABLED, 1),
        ] {
            DwmSetWindowAttribute(hwnd, attr as u32, (&value as *const u32).cast(), 4);
        }
        let edit = CreateWindowExW(
            0,
            w!("EDIT"),
            null(),
            WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL as u32,
            0,
            0,
            1,
            1,
            hwnd,
            1 as HMENU,
            instance,
            null(),
        );
        if edit.is_null() {
            DestroyWindow(hwnd);
            return None;
        }
        SetWindowSubclass(edit, Some(edit_proc), 1, 0);
        UI.with(|state| state.replace(Some(App::new(hwnd, edit, icon))));
        Some(hwnd)
    }
}

fn dispatch(m: &MSG) {
    if matches!(m.message, WM_KEYDOWN | WM_SYSKEYDOWN) && with_app(|a| a.panel_key(m)) {
        return;
    }

    if matches!(m.message, WM_KEYDOWN | WM_SYSKEYDOWN)
        && with_app(|app| {
            if m.hwnd != app.hwnd && m.hwnd != app.edit {
                return false;
            }
            if app.view == state::View::Editor {
                if m.lParam & (1 << 30) != 0
                    && (app.draft.recording
                        || native::key_down(VK_CONTROL)
                        || native::key_down(VK_MENU)
                        || matches!(m.wParam as u16, VK_RETURN | VK_TAB))
                {
                    return true;
                }
                return app.keypress(m.wParam as u16);
            }
            m.message == WM_KEYDOWN && app.keypress(m.wParam as u16)
        })
    {
        return;
    }
    unsafe {
        TranslateMessage(m);
        DispatchMessageW(m);
    }
}

fn main() {
    unsafe {
        let existing = FindWindowW(CLASS, null());
        if !existing.is_null() {
            let mut pid = 0;
            GetWindowThreadProcessId(existing, &mut pid);
            AllowSetForegroundWindow(pid);
            PostMessageW(existing, OPEN, 0, 0);
            return;
        }
        let Some(hwnd) = create() else {
            MessageBoxW(
                null_mut(),
                w!("Kite could not create its window."),
                w!("Kite"),
                MB_ICONERROR,
            );
            return;
        };
        if !std::env::args_os().any(|s| s == "--hidden") {
            with_app(|app| {
                app.show();
                true
            });
            UpdateWindow(hwnd);
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            dispatch(&msg);
        }
        UI.with(|state| state.replace(None));
        DestroyWindow(hwnd);
    }
}
