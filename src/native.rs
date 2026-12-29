//! Win32 interop. Window handles belong to the UI thread. Shell work happens
//! on apartment-initialized workers, which send only owned icon handles back.
use std::{
    mem::size_of,
    ptr::{null, null_mut},
};
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{Com::CoTaskMemFree, DataExchange::*, Memory::*, Ole::CF_UNICODETEXT},
        UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
    core::w,
};

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

pub fn text(hwnd: HWND) -> String {
    unsafe {
        let mut s = vec![0; GetWindowTextLengthW(hwnd) as usize + 1];
        let n = GetWindowTextW(hwnd, s.as_mut_ptr(), s.len() as i32);
        String::from_utf16_lossy(&s[..n as usize])
    }
}

pub fn copy(hwnd: HWND, s: &str) -> bool {
    let s = wide(s);
    unsafe {
        let mem = GlobalAlloc(GMEM_MOVEABLE, s.len() * 2);
        if mem.is_null() {
            return false;
        }
        let p = GlobalLock(mem);
        if p.is_null() {
            GlobalFree(mem);
            return false;
        }
        std::ptr::copy_nonoverlapping(s.as_ptr(), p.cast(), s.len());
        GlobalUnlock(mem);
        if OpenClipboard(hwnd) == 0 {
            GlobalFree(mem);
            return false;
        }
        let ok = EmptyClipboard() != 0 && !SetClipboardData(CF_UNICODETEXT as u32, mem).is_null();
        CloseClipboard();
        if !ok {
            GlobalFree(mem);
        }
        ok
    }
}

struct Pidl(*mut Common::ITEMIDLIST);
impl Pidl {
    fn parse(target: &[u16]) -> Option<Self> {
        unsafe {
            let mut pidl = null_mut();
            let hr = SHParseDisplayName(target.as_ptr(), null_mut(), &mut pidl, 0, null_mut());
            if hr < 0 || pidl.is_null() {
                None
            } else {
                Some(Self(pidl))
            }
        }
    }
}
impl Drop for Pidl {
    fn drop(&mut self) {
        unsafe { CoTaskMemFree(self.0.cast()) }
    }
}

pub fn launch(target: &str) -> bool {
    let _com = kite::catalog::Apartment::init();
    let path = wide(target);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_FLAG_NO_UI | SEE_MASK_NOASYNC,
        nShow: SW_SHOWNORMAL,
        ..Default::default()
    };
    let pidl;
    if target.starts_with("shell:") || target.starts_with("::") {
        let Some(parsed) = Pidl::parse(&path) else {
            return false;
        };
        pidl = parsed;
        info.lpIDList = pidl.0.cast();
        info.fMask |= SEE_MASK_IDLIST;
    } else {
        info.lpFile = path.as_ptr();
    }
    unsafe { ShellExecuteExW(&mut info) != 0 }
}

// SHGetFileInfo creates an owned HICON. Its integer representation lets it
// cross the worker channel. The last owner releases it on any thread.
pub struct Icon(usize);
impl Icon {
    pub fn raw(&self) -> HICON {
        self.0 as HICON
    }
    pub fn load(target: &str) -> Option<Self> {
        let path = wide(target);
        let pidl = Pidl::parse(&path)?;
        unsafe {
            let mut info = SHFILEINFOW::default();
            let ok = SHGetFileInfoW(
                pidl.0.cast(),
                0,
                &mut info,
                size_of::<SHFILEINFOW>() as u32,
                SHGFI_ICON | SHGFI_LARGEICON | SHGFI_PIDL,
            );
            if ok == 0 || info.hIcon.is_null() {
                None
            } else {
                Some(Self(info.hIcon as usize))
            }
        }
    }
}
impl Drop for Icon {
    fn drop(&mut self) {
        unsafe {
            DestroyIcon(self.raw());
        }
    }
}

pub const KEYS: [(&str, u32, u32); 6] = [
    ("Windows key", 0, 0),
    ("Ctrl + Alt + Space", MOD_CONTROL | MOD_ALT, VK_SPACE as u32),
    (
        "Ctrl + Shift + Space",
        MOD_CONTROL | MOD_SHIFT,
        VK_SPACE as u32,
    ),
    ("Alt + Space", MOD_ALT, VK_SPACE as u32),
    ("Ctrl + Space", MOD_CONTROL, VK_SPACE as u32),
    ("Ctrl + Alt + K", MOD_CONTROL | MOD_ALT, b'K' as u32),
];
pub fn register(hwnd: HWND, i: usize) -> bool {
    if i == 0 {
        return crate::winkey::enable(hwnd);
    }
    let (_, mods, vk) = KEYS[i];
    unsafe { RegisterHotKey(hwnd, i as i32 + 1, mods | MOD_NOREPEAT, vk) != 0 }
}
pub fn unregister(hwnd: HWND, i: usize) {
    if i == 0 {
        crate::winkey::disable(hwnd);
        return;
    }
    unsafe {
        UnregisterHotKey(hwnd, i as i32 + 1);
    }
}
pub fn key_down(key: u16) -> bool {
    unsafe { GetKeyState(key as i32) < 0 }
}

pub const TRAY_MSG: u32 = WM_APP + 1;
pub fn tray(hwnd: HWND, logo: HICON, op: u32, label: &str) -> bool {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: TRAY_MSG,
        hIcon: logo,
        ..Default::default()
    };
    for (d, c) in data
        .szTip
        .iter_mut()
        .zip(format!("Kite  •  {label}").encode_utf16())
    {
        *d = c;
    }
    unsafe { Shell_NotifyIconW(op, &data) != 0 }
}
pub fn tray_menu(hwnd: HWND, key: &str) -> i32 {
    unsafe {
        let m = CreatePopupMenu();
        AppendMenuW(m, MF_STRING, 1, wide(&format!("Show Kite\t{key}")).as_ptr());
        AppendMenuW(m, MF_STRING, 2, w!("Change hotkey"));
        AppendMenuW(m, MF_STRING, 3, w!("Refresh applications"));
        AppendMenuW(m, MF_SEPARATOR, 0, null());
        AppendMenuW(m, MF_STRING, 4, w!("Quit Kite"));
        let mut pos = POINT::default();
        GetCursorPos(&mut pos);
        SetForegroundWindow(hwnd);
        let id = TrackPopupMenu(
            m,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
            pos.x,
            pos.y,
            0,
            hwnd,
            null(),
        );
        DestroyMenu(m);
        PostMessageW(hwnd, WM_NULL, 0, 0);
        id
    }
}

pub fn position(width: i32, height: i32) -> (f32, i32, i32) {
    unsafe {
        let mut p = POINT::default();
        GetCursorPos(&mut p);
        let mon = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        GetMonitorInfoW(mon, &mut info);
        let mut dx = 96;
        let mut dy = 96;
        use windows_sys::Win32::UI::HiDpi::*;
        GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        let r = info.rcWork;
        let scale = (dx as f32 / 96.)
            .min((r.right - r.left - 16) as f32 / width as f32)
            .min((r.bottom - r.top - 16) as f32 / height as f32)
            .max(0.5);
        let x = r.left + (r.right - r.left - (width as f32 * scale) as i32) / 2;
        let y = r.top + (r.bottom - r.top - (height as f32 * scale) as i32) * 2 / 5;
        (scale, x, y)
    }
}
