//! Open the native picker outside the App borrow because it runs a nested message loop.
use super::*;
use std::{fs, io::Read, os::windows::ffi::OsStringExt, path::PathBuf};
use windows_sys::Win32::UI::Controls::Dialogs::*;
pub(super) const MESSAGE: u32 = WM_APP + 12;

pub(super) fn choose(hwnd: HWND, export: bool, snippets: bool) {
    let mut name = if export {
        wide(if snippets {
            "Kite snippets.tsv"
        } else {
            "Kite quicklinks.tsv"
        })
    } else {
        vec![]
    };
    name.resize(32768, 0);
    let mut dialog = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: hwnd,
        lpstrFilter: w!("Kite exports (*.tsv)\0*.tsv\0"),
        lpstrDefExt: w!("tsv"),
        lpstrFile: name.as_mut_ptr(),
        nMaxFile: name.len() as u32,
        Flags: OFN_EXPLORER
            | OFN_NOCHANGEDIR
            | OFN_DONTADDTORECENT
            | OFN_PATHMUSTEXIST
            | if export {
                OFN_OVERWRITEPROMPT
            } else {
                OFN_FILEMUSTEXIST | OFN_HIDEREADONLY
            },
        ..Default::default()
    };
    let ok = unsafe {
        if export {
            GetSaveFileNameW(&mut dialog)
        } else {
            GetOpenFileNameW(&mut dialog)
        }
    };
    if ok == 0 {
        return;
    }
    let Some(end) = name.iter().position(|&c| c == 0) else {
        return;
    };
    let path = PathBuf::from(std::ffi::OsString::from_wide(&name[..end]));
    with_app(|app| {
        if !app
            .panel
            .as_ref()
            .is_some_and(|p| p.hwnd == hwnd && p.form.is_none())
        {
            return false;
        }
        let message = if export {
            if path
                .extension()
                .is_none_or(|s| !s.eq_ignore_ascii_case("tsv"))
            {
                "Choose a .tsv filename.".into()
            } else if fs::write(path, app.library().export(snippets)).is_err() {
                "Could not save the export.".into()
            } else {
                "Exported as plain text.".into()
            }
        } else {
            let mut content = String::new();
            let mut next = app.library().clone();
            let max = 16 * 1024 * 1024;
            match fs::File::open(path)
                .and_then(|file| file.take(max + 1).read_to_string(&mut content))
            {
                Ok(len) if len <= max as usize => match next.import(snippets, &content) {
                    Ok(n) => {
                        if !app.store_library(next) {
                            app.panel.as_ref().unwrap().invalidate();
                            return true;
                        }
                        format!("Imported {n} entries. Existing keywords kept.")
                    }
                    Err(error) => error.into(),
                },
                _ => "Choose a UTF-8 Kite export under 16 MiB.".into(),
            }
        };
        let p = app.panel.as_mut().unwrap();
        p.status = message;
        p.invalidate();
        true
    });
}
