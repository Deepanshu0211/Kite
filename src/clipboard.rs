//! Bounded, local, text-only history. The listener is opt-in. Full contents
//! never become a search target, file path, launch command or preferences key.
use crate::{
    exclusions::Exclusions,
    search::{Item, Kind},
};
use std::{
    collections::VecDeque,
    ptr::null_mut,
    time::{Duration, Instant},
};
use windows_sys::{
    Win32::{
        Foundation::*,
        System::{DataExchange::*, Memory::*, Ole::CF_UNICODETEXT, Threading::*},
        UI::WindowsAndMessaging::GetWindowThreadProcessId,
    },
    core::w,
};
pub const LIMIT: usize = 50;
const MAX_UNITS: usize = 8192;
pub const PERIODS: [(&str, Option<u64>); 4] = [
    ("1 hour", Some(3600)),
    ("8 hours", Some(8 * 3600)),
    ("Until quit", None),
    ("15 minutes", Some(900)),
];
struct Entry {
    id: u64,
    text: String,
    folded: Option<Box<str>>,
    preview: Item,
    at: Instant,
}
#[derive(Default)]
pub struct Clips {
    items: VecDeque<Entry>,
    next: u64,
}
impl Clips {
    pub fn clear(&mut self) {
        self.items.clear();
    }
    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    pub fn insert(&mut self, text: String) {
        if text.trim().is_empty() || text.encode_utf16().count() > MAX_UNITS {
            return;
        }
        self.items.retain(|entry| entry.text != text);
        self.next = self.next.wrapping_add(1);
        // Keep derived text in the same expiring entry. Already lowercase clips
        // need only the original buffer, even for a full 8K-unit copy.
        let folded = text.to_lowercase();
        let folded = (folded != text).then(|| folded.into_boxed_str());
        let label: String = text
            .trim()
            .chars()
            .take(150)
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        let preview = Item::new(&label, &self.next.to_string(), Kind::Clip, "");
        self.items.push_front(Entry {
            preview,
            folded,
            id: self.next,
            text,
            at: Instant::now(),
        });
        self.items.truncate(LIMIT);
    }
    pub fn expire(&mut self, period: usize) -> bool {
        let Some(seconds) = PERIODS[period].1 else {
            return false;
        };
        let before = self.len();
        self.items
            .retain(|entry| entry.at.elapsed() < Duration::from_secs(seconds));
        before != self.len()
    }
    pub fn lookup(&self, id: &str) -> Option<&str> {
        let id = id.parse::<u64>().ok()?;
        self.items
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| entry.text.as_str())
    }
    pub fn delete(&mut self, id: &str) {
        if let Ok(id) = id.parse::<u64>() {
            self.items.retain(|entry| entry.id != id);
        }
    }
    pub fn search(&self, q: &str) -> Vec<Item> {
        let needle = q.trim().to_lowercase();
        self.items
            .iter()
            .filter(|entry| {
                needle.is_empty()
                    || entry
                        .folded
                        .as_deref()
                        .unwrap_or(&entry.text)
                        .contains(&needle)
            })
            .map(|entry| entry.preview.clone())
            .collect()
    }
}

/// # Safety
/// The caller must own the live window for the duration of this registration.
pub unsafe fn listen(hwnd: HWND, enable: bool) -> bool {
    unsafe {
        if enable {
            AddClipboardFormatListener(hwnd) != 0
        } else {
            RemoveClipboardFormatListener(hwnd) != 0
        }
    }
}
pub fn sequence() -> u32 {
    unsafe { GetClipboardSequenceNumber() }
}

struct Open;
impl Drop for Open {
    fn drop(&mut self) {
        unsafe {
            CloseClipboard();
        }
    }
}

// Skip sources that cannot be identified rather than risk bypassing a user's
// executable exclusion. No process content is read, only its executable name.
fn source(owner: HWND) -> Option<String> {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(owner, &mut pid);
        if pid == 0 || pid == GetCurrentProcessId() {
            return None;
        }
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if p.is_null() {
            return None;
        }
        let mut buf = [0u16; 2048];
        let mut n = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(p, 0, buf.as_mut_ptr(), &mut n);
        CloseHandle(p);
        if ok == 0 {
            return None;
        }
        let path = String::from_utf16(&buf[..n as usize]).ok()?;
        Some(path.rsplit('\\').next()?.to_owned())
    }
}

fn permitted() -> bool {
    unsafe {
        let block = RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing"));
        let allow = RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory"));
        if block == 0 || allow == 0 || IsClipboardFormatAvailable(block) != 0 {
            return false;
        }
        if IsClipboardFormatAvailable(allow) == 0 {
            return true;
        }
        let h = GetClipboardData(allow);
        if h.is_null() || GlobalSize(h) < 4 {
            return false;
        }
        let p = GlobalLock(h);
        if p.is_null() {
            return false;
        }
        let value = p.cast::<u32>().read_unaligned();
        GlobalUnlock(h);
        value == 1
    }
}
fn decode(units: &[u16]) -> Option<String> {
    let end = units.iter().position(|&c| c == 0)?;
    if end == 0 || end > MAX_UNITS {
        return None;
    }
    String::from_utf16(&units[..end]).ok()
}
/// Called only for new events after opt-in, on a worker so that delayed
/// clipboard rendering and temporary contention never block the palette.
pub fn capture(expected: u32, exclusions: &Exclusions) -> Option<String> {
    unsafe {
        for _ in 0..4 {
            if sequence() != expected {
                return None;
            }
            if OpenClipboard(null_mut()) == 0 {
                std::thread::sleep(Duration::from_millis(12));
                continue;
            }
            let _open = Open;
            if sequence() != expected || IsClipboardFormatAvailable(CF_UNICODETEXT as u32) == 0 {
                return None;
            }
            let owner = GetClipboardOwner();
            if owner.is_null() || exclusions.blocked_app(&source(owner)?) || !permitted() {
                return None;
            }
            let h = GetClipboardData(CF_UNICODETEXT as u32);
            if h.is_null() {
                return None;
            }
            let n = (GlobalSize(h) / 2).min(MAX_UNITS + 1);
            if n == 0 {
                return None;
            }
            let p = GlobalLock(h);
            if p.is_null() {
                return None;
            }
            let result = decode(std::slice::from_raw_parts(p.cast::<u16>(), n));
            GlobalUnlock(h);
            return result;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_sorted_and_removable() {
        let mut c = Clips::default();
        for i in 0..80 {
            c.insert(format!("test {i}"));
        }
        c.insert("test 42".into());
        assert_eq!(c.len(), LIMIT);
        let rows = c.search("TeSt");
        assert_eq!(rows[0].name, "test 42");
        assert_eq!(rows[1].name, "test 79");
        assert_eq!(c.lookup(&rows[0].target), Some("test 42"));
        c.delete(&rows[0].target);
        assert!(c.search("42").is_empty());
        c.clear();
        assert!(c.is_empty());
    }
    #[test]
    fn short_previews_never_truncate_restored_text_or_become_actions() {
        let mut c = Clips::default();
        c.insert(":quit".into());
        let text = format!("  {}\r\n後ろ  ", "🙂".repeat(180));
        c.insert(text.clone());
        let rows = c.search("後ろ");
        assert_eq!(c.lookup(&rows[0].target), Some(text.as_str()));
        assert!(rows[0].name.chars().count() <= 150);
        assert_ne!(c.search(":quit")[0].target, ":quit");
    }
    #[test]
    fn cached_search_matches_case_and_full_text() {
        let mut clips = Clips::default();
        clips.insert(format!("{} École TOMORROW", "🙂".repeat(180)));
        clips.insert("test\r\nentry".into());
        assert_eq!(clips.search("écoLE").len(), 1);
        assert_eq!(clips.search("tomorrow").len(), 1);
        assert_eq!(clips.search("TEST")[0].name, "test  entry");
        clips.delete(&clips.search("tomorrow")[0].target);
        assert!(clips.search("école").is_empty());
    }
    #[test]
    fn retention_and_limits() {
        let mut c = Clips::default();
        c.insert("  ".into());
        c.insert("x".repeat(MAX_UNITS + 1));
        assert!(c.is_empty());
        c.insert("temporary".to_string());
        c.items[0].at -= Duration::from_secs(3601);
        assert!(!c.expire(2));
        assert!(c.expire(0));
        assert!(c.is_empty());
        assert!(decode(&[65, 66]).is_none());
        assert!(decode(&[0xd800, 0]).is_none());
        assert_eq!(decode(&[65, 0, 66]).as_deref(), Some("A"));
    }
}
