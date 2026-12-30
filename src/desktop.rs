//! On-demand Win32 window switching and explicit snippet insertion.
use super::*;
use kite::{
    library::Entry,
    search::{Item, Kind},
};
use windows_sys::Win32::System::{SystemInformation::GetLocalTime, Threading::GetCurrentProcessId};

#[derive(Clone, Copy, Default, PartialEq)]
pub struct Target {
    hwnd: usize,
    thread: u32,
    process: u32,
}
impl Target {
    pub fn from(hwnd: HWND) -> Self {
        let mut process = 0;
        let thread = unsafe { GetWindowThreadProcessId(hwnd, &mut process) };
        Self {
            hwnd: hwnd as usize,
            thread,
            process,
        }
    }
    pub fn current() -> Self {
        Self::from(unsafe { GetForegroundWindow() })
    }
    pub fn external(self) -> bool {
        self.hwnd != 0 && self.thread != 0 && self.process != unsafe { GetCurrentProcessId() }
    }
    fn live(self) -> bool {
        self.thread != 0 && Self::from(self.hwnd as HWND) == self
    }
    pub fn activate(self) -> bool {
        if !self.live() {
            return false;
        }
        let hwnd = self.hwnd as HWND;
        unsafe {
            if IsIconic(hwnd) != 0 {
                ShowWindowAsync(hwnd, SW_RESTORE);
            }
            SetForegroundWindow(hwnd) != 0 || GetForegroundWindow() == hwnd
        }
    }
    pub fn paste(self, sequence: u32) -> bool {
        if !self.external()
            || Self::current() != self
            || sequence != kite::clipboard::sequence()
            || held_modifier()
        {
            return false;
        }
        let keys = [
            key(VK_CONTROL, 0, 0),
            key(VK_V, 0, 0),
            key(VK_V, 0, KEYEVENTF_KEYUP),
            key(VK_CONTROL, 0, KEYEVENTF_KEYUP),
        ];
        send(&keys)
    }
    pub fn semicolon(self) -> bool {
        if !self.external() || Self::current() != self || held_modifier() {
            return false;
        }
        send(&[
            key(0, 59, KEYEVENTF_UNICODE),
            key(0, 59, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP),
        ])
    }
}

fn key(vk: u16, scan: u16, flags: u32) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                ..Default::default()
            },
        },
    }
}
fn send(keys: &[INPUT]) -> bool {
    unsafe {
        SendInput(keys.len() as u32, keys.as_ptr(), size_of::<INPUT>() as i32) == keys.len() as u32
    }
}
pub fn held_modifier() -> bool {
    [VK_CONTROL, VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN]
        .iter()
        .any(|&vk| unsafe { GetAsyncKeyState(vk as i32) < 0 })
}

pub const PREFIX: usize = 2;
pub fn prefix(hwnd: HWND, enable: bool) -> bool {
    unsafe {
        if !enable {
            return UnregisterHotKey(hwnd, PREFIX as i32) != 0;
        }
        let key = VkKeyScanW(';' as u16);
        // Avoid taking over another symbol or any shifted key on foreign layouts.
        if !(0..=255).contains(&key) || key as u16 != VK_OEM_1 {
            return false;
        }
        RegisterHotKey(hwnd, PREFIX as i32, MOD_NOREPEAT, key as u32) != 0
    }
}

#[derive(Default)]
pub struct Windows {
    pub items: Vec<Item>,
    pub handles: Vec<Target>,
    minimized: bool,
}
impl Windows {
    pub fn scan(minimized: bool) -> Self {
        let mut list = Self {
            minimized,
            ..Default::default()
        };
        unsafe {
            EnumWindows(Some(collect), (&mut list as *mut Self) as LPARAM);
        }
        list
    }
    pub fn target(&self, id: &str) -> Option<Target> {
        self.handles.get(id.parse::<usize>().ok()?).copied()
    }
}
unsafe extern "system" fn collect(hwnd: HWND, param: LPARAM) -> i32 {
    unsafe {
        let list = &mut *(param as *mut Windows);
        if IsWindowVisible(hwnd) == 0 || hwnd == GetShellWindow() || IsWindowEnabled(hwnd) == 0 {
            return 1;
        }
        let style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if style & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) != 0
            || (style & WS_EX_APPWINDOW == 0 && !GetWindow(hwnd, GW_OWNER).is_null())
        {
            return 1;
        }
        let target = Target::from(hwnd);
        if !target.external() {
            return 1;
        }
        let minimized = IsIconic(hwnd) != 0;
        if minimized && !list.minimized {
            return 1;
        }
        let mut cloaked = 0u32;
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED as u32,
            (&mut cloaked as *mut u32).cast(),
            4,
        );
        if cloaked != 0 {
            return 1;
        }
        let mut title = [0u16; 512];
        let n = GetWindowTextW(hwnd, title.as_mut_ptr(), title.len() as i32);
        if n <= 0 {
            return 1;
        }
        let title = String::from_utf16_lossy(&title[..n as usize]);
        if title.trim().is_empty() || title == "Program Manager" {
            return 1;
        }
        let mut item = Item::new(
            title.trim(),
            &list.handles.len().to_string(),
            Kind::Window,
            "",
        );
        // Preserve the OS stacking order for an empty query.
        item.usage.last = u64::MAX - list.handles.len() as u64;
        if minimized {
            item.name.push_str("   ·   Minimized");
        }
        list.items.push(item);
        list.handles.push(target);
        1
    }
}

pub fn expand(e: &Entry) -> String {
    if !e.value.contains("{date}") && !e.value.contains("{time}") {
        return e.value.clone();
    }
    let mut t = SYSTEMTIME::default();
    unsafe {
        GetLocalTime(&mut t);
    }
    e.expand(
        &format!("{:04}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay),
        &format!("{:02}:{:02}", t.wHour, t.wMinute),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stale_handles_and_bad_tokens_are_ignored() {
        let windows = Windows::default();
        assert!(windows.target("0").is_none() && windows.target("cmd.exe").is_none());
        assert!(!Target::default().activate());
        assert!(!Target::default().paste(0));
    }
}
