//! Manage only a startup shortcut that targets this installation.
use crate::native::wide;
use std::path::{Path, PathBuf};
use windows::{
    Win32::{System::Com::*, UI::Shell::*},
    core::{Interface, PCWSTR, w},
};

fn path() -> Option<PathBuf> {
    Some(
        PathBuf::from(std::env::var_os("APPDATA")?)
            .join(r"Microsoft\Windows\Start Menu\Programs\Startup\Kite.lnk"),
    )
}
fn shortcut(path: &Path, exe: &Path, create: bool) -> Option<()> {
    let _apt = kite::catalog::Apartment::init()?;
    let file_name = wide(path.to_str()?);
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let file: IPersistFile = link.cast().ok()?;
        if create {
            link.SetPath(PCWSTR(wide(exe.to_str()?).as_ptr())).ok()?;
            link.SetArguments(w!("--hidden")).ok()?;
            link.SetWorkingDirectory(PCWSTR(wide(exe.parent()?.to_str()?).as_ptr()))
                .ok()?;
            file.Save(PCWSTR(file_name.as_ptr()), true).ok()?;
        } else {
            file.Load(PCWSTR(file_name.as_ptr()), STGM_READ).ok()?;
            let mut out = vec![0; 32768];
            link.GetPath(&mut out, std::ptr::null_mut(), 0).ok()?;
            let found = String::from_utf16(&out[..out.iter().position(|&c| c == 0)?]).ok()?;
            if !found.eq_ignore_ascii_case(exe.to_str()?) {
                return None;
            }
        }
    }
    Some(())
}
pub(super) fn status() -> Option<bool> {
    if cfg!(test) {
        return Some(false);
    }
    let file = path()?;
    if file.try_exists().ok()? {
        shortcut(&file, &std::env::current_exe().ok()?, false)?;
        Some(true)
    } else {
        Some(false)
    }
}
pub(super) fn toggle() -> Option<bool> {
    if cfg!(test) {
        return None;
    }
    let file = path()?;
    let on = status()?;
    if on {
        std::fs::remove_file(file).ok()?;
    } else {
        shortcut(&file, &std::env::current_exe().ok()?, true)?;
    }
    Some(!on)
}

#[test]
fn link_roundtrip() {
    let file = std::env::temp_dir().join(format!("kite-link-{}.lnk", std::process::id()));
    let exe = std::env::current_exe().unwrap();
    assert!(!file.exists());
    assert!(shortcut(&file, &exe, true).is_some());
    assert!(shortcut(&file, &exe, false).is_some());
    assert!(shortcut(&file, &exe.with_file_name("Another.exe"), false).is_none());
    std::fs::remove_file(file).unwrap();
}
