//! Discover packaged and desktop applications using Explorer's own AppsFolder.
use std::{collections::HashSet, fs, path::Path};
use windows::Win32::{System::Com::*, UI::Shell::*};
use windows::core::Result as WinResult;

pub struct Apartment;
impl Apartment {
    pub fn init() -> Option<Self> {
        // This thread owns one matching CoUninitialize for each successful call.
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED)
                .ok()
                .ok()
                .map(|_| Self)
        }
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}

fn name(item: &IShellItem, kind: SIGDN) -> Option<String> {
    unsafe {
        let buffer = item.GetDisplayName(kind).ok()?;
        let name = buffer.to_string().ok();
        CoTaskMemFree(Some(buffer.0.cast()));
        name
    }
}

pub type Apps = Vec<(String, String)>;

fn shell_apps() -> WinResult<Apps> {
    let mut result = vec![];
    unsafe {
        let root: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
        let items: IEnumShellItems = root.BindToHandler(None, &BHID_EnumItems)?;
        loop {
            let mut batch = [None];
            let mut count = 0;
            items.Next(&mut batch, Some(&mut count))?;
            let Some(item) = batch[0].take() else { break };
            if let (Some(title), Some(target)) = (
                name(&item, SIGDN_NORMALDISPLAY),
                name(&item, SIGDN_DESKTOPABSOLUTEPARSING),
            ) {
                let target = if Path::new(&target).is_absolute() || target.starts_with("::") {
                    target
                } else {
                    format!(r"shell:AppsFolder\{target}")
                };
                result.push((title, target));
            }
        }
    }
    Ok(result)
}

fn shortcuts(dir: &Path, out: &mut Apps, depth: u8) {
    if depth > 8 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(ty) = entry.file_type() else { continue };
        if ty.is_dir() {
            shortcuts(&path, out, depth + 1);
        } else if ty.is_file()
            && path
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("lnk") || s.eq_ignore_ascii_case("url"))
            && let Some(stem) = path.file_stem()
        {
            out.push((
                stem.to_string_lossy().into_owned(),
                path.to_string_lossy().into_owned(),
            ));
        }
    }
}

pub fn discover() -> Apps {
    let apt = Apartment::init();
    let mut apps = if apt.is_some() {
        shell_apps().unwrap_or_default()
    } else {
        vec![]
    };
    for key in ["APPDATA", "ProgramData"] {
        if let Some(root) = std::env::var_os(key) {
            shortcuts(
                &Path::new(&root).join(r"Microsoft\Windows\Start Menu\Programs"),
                &mut apps,
                0,
            );
        }
    }
    let mut seen = HashSet::new();
    apps.retain(|(name, target)| {
        let key = name.trim().to_lowercase();
        !key.is_empty()
            && !target.is_empty()
            && !key.starts_with("uninstall")
            && !key.contains(['\t', '\n', '\r'])
            && !target.contains(['\t', '\n', '\r'])
            && seen.insert(key)
    });
    apps.sort_unstable_by_key(|(title, _)| title.to_lowercase());
    apps
}
