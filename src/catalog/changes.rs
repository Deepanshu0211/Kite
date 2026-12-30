//! Cheap change detection for automatic refreshes. Explicit refresh always
//! enumerates AppsFolder. If any source can't be checked, take the full path.
use std::{
    env, fs,
    hash::{DefaultHasher, Hash, Hasher},
    os::windows::fs::MetadataExt,
    path::Path,
    ptr::null_mut,
    time::{Duration, SystemTime},
};
use windows_sys::{
    Win32::{Foundation::FILETIME, System::Registry::*},
    core::w,
};

fn shortcuts(dir: &Path, depth: u8, h: &mut DefaultHasher) -> Option<()> {
    if depth > 8 {
        return Some(());
    }
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries {
        let entry = entry.ok()?;
        let meta = entry.metadata().ok()?;
        if meta.is_symlink() {
            continue;
        }
        let name = entry.file_name();
        if meta.is_dir() {
            name.hash(h);
            shortcuts(&entry.path(), depth + 1, h)?;
        } else if Path::new(&name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("lnk") || ext.eq_ignore_ascii_case("url"))
        {
            name.hash(h);
            meta.last_write_time().hash(h);
            meta.file_size().hash(h);
        }
    }
    depth.hash(h);
    Some(())
}

fn packaged(h: &mut DefaultHasher) -> Option<()> {
    // Only read the package registration key's modification time and count.
    // Missing keys on another Windows build simply disable this shortcut.
    unsafe {
        let mut key = null_mut();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!(
                "Software\\Classes\\Local Settings\\Software\\Microsoft\\Windows\\CurrentVersion\\AppModel\\Repository\\Packages"
            ),
            0,
            KEY_QUERY_VALUE,
            &mut key,
        ) != 0
        {
            return None;
        }
        let mut time = FILETIME::default();
        let mut n = 0;
        let result = RegQueryInfoKeyW(
            key,
            null_mut(),
            null_mut(),
            null_mut(),
            &mut n,
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
            &mut time,
        );
        RegCloseKey(key);
        if result != 0 {
            return None;
        }
        n.hash(h);
        time.dwHighDateTime.hash(h);
        time.dwLowDateTime.hash(h);
    }
    Some(())
}
pub fn token() -> Option<u64> {
    let mut h = DefaultHasher::new();
    env!("CARGO_PKG_VERSION").hash(&mut h);
    packaged(&mut h)?;
    for key in ["APPDATA", "ProgramData"] {
        shortcuts(
            &Path::new(&env::var_os(key)?).join(r"Microsoft\Windows\Start Menu\Programs"),
            0,
            &mut h,
        )?;
    }
    Some(h.finish())
}

#[derive(Clone, Copy)]
pub struct Stamp {
    pub token: u64,
    pub saved: SystemTime,
}
impl Stamp {
    pub fn current(self, now: Option<u64>) -> bool {
        now == Some(self.token)
            && self
                .saved
                .elapsed()
                .is_ok_and(|d| d < Duration::from_secs(3600))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shortcut_changes_and_fallbacks() {
        let dir = env::temp_dir().join(format!("kite-refresh-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let check = || {
            let mut h = DefaultHasher::new();
            shortcuts(&dir, 0, &mut h).unwrap();
            h.finish()
        };
        let empty = check();
        fs::write(dir.join("example.lnk"), "placeholder").unwrap();
        let before = check();
        assert_ne!(empty, before);
        assert_eq!(before, check());
        fs::write(dir.join("example.lnk"), "changed target").unwrap();
        assert_ne!(before, check());
        fs::remove_file(dir.join("example.lnk")).unwrap();
        assert_eq!(empty, check());
        fs::remove_dir(dir).unwrap();
        let mut stamp = Stamp {
            token: before,
            saved: SystemTime::now(),
        };
        assert!(stamp.current(Some(before)));
        assert!(!stamp.current(None) && !stamp.current(Some(empty)));
        stamp.saved -= Duration::from_secs(3601);
        assert!(!stamp.current(Some(before)));
    }
}
