use super::*;
use kite::clipboard::{self, PERIODS};
use std::path::Path;

impl App {
    pub fn is_clips(&self) -> bool {
        self.scope == Scope::Clips
    }
    pub fn is_files(&self) -> bool {
        self.scope == Scope::Files
    }
    pub fn has_file(&self) -> bool {
        self.current().is_some_and(|i| {
            matches!(i.kind, Kind::File | Kind::Folder) && Path::new(&i.target).is_absolute()
        })
    }
    pub fn in_catalog(&self) -> bool {
        self.folder.is_none()
            && !self.special()
            && !self.is_clips()
            && !self.is_files()
            && !self.has_file()
    }
    pub fn hint(&self) -> *const u16 {
        if self.snippet_mode() {
            return w!("Find a snippet by name or keyword…");
        }
        match self.scope {
            Scope::Windows => w!("Search open windows…"),
            Scope::Links => w!("Choose a quicklink or type gh rust…"),
            Scope::Snippets => w!("Search snippets…"),
            Scope::Files => w!("Search indexed files and folders…"),
            Scope::Clips => w!("Search clipboard history…"),
            Scope::Apps => w!("Search applications…"),
            Scope::Tools => w!("Search commands and folders…"),
            Scope::All => w!("Search apps, files and commands…"),
        }
    }
    pub fn change_scope(&mut self, next: Scope) {
        if matches!(next, Scope::Windows | Scope::Links | Scope::Snippets) {
            self.enter_workflow(next);
            return;
        }
        if self.scope == Scope::Windows {
            self.flow.windows = desktop::Windows::default();
        }
        let clear = self.view != View::Main
            || self.current().is_some_and(|i| i.kind == Kind::Quicklink)
            || self.special()
            || self.is_clips()
            || next == Scope::Clips
            || self.folder.is_some()
            || matches!(self.current(),Some(i) if matches!(i.target.as_str(),":find"|":clips"|":privacy"));
        self.scope = next;
        self.notice.clear();
        if clear {
            self.set_query("");
        } else {
            self.search(false);
        }
        if self.is_clips() && self.reader.is_none() {
            self.page(View::Privacy);
        }
    }
    pub(super) fn reset_search(&mut self) {
        self.lookup.cancel();
        self.indexed.clear();
        self.file_status.clear();
        self.folder = None;
        self.files.clear();
        self.rows.clear();
    }
    pub(super) fn reload_filters(&mut self) {
        let updated = kite::exclusions::Exclusions::read();
        if updated != self.filters {
            self.filters = updated;
            self.clip_epoch = self.clip_epoch.wrapping_add(1);
            self.lookup.cancel();
            self.indexed.clear();
        }
    }
    pub(super) fn edit_filters(&mut self) {
        if let Ok(path) = kite::exclusions::Exclusions::edit_path() {
            self.run(Item::new(
                "Exclusions",
                &path.to_string_lossy(),
                Kind::File,
                "",
            ));
        } else {
            self.toast("Couldn’t open the exclusions file");
        }
    }
    pub(super) fn exclude_folder(&mut self) {
        let Some(i) = self.current().cloned().filter(|_| self.has_file()) else {
            return;
        };
        let path = Path::new(&i.target);
        let parent = if i.kind == Kind::Folder {
            path
        } else {
            path.parent().unwrap_or(path)
        };
        if self.filters.exclude(parent).is_ok() {
            self.search(false);
            self.toast("Folder excluded from indexed results");
        } else {
            self.toast("Couldn’t exclude this folder");
        }
    }
    pub(super) fn open_parent(&mut self) {
        let Some(i) = self.current().filter(|_| self.has_file()) else {
            return;
        };
        if let Some(parent) = Path::new(&i.target).parent() {
            self.run(Item::new(
                "Parent folder",
                &parent.to_string_lossy(),
                Kind::Folder,
                "",
            ));
        }
    }
    pub(super) fn set_listener(&mut self, on: bool) -> bool {
        if on == self.reader.is_some() {
            return true;
        }
        if on {
            if !unsafe { clipboard::listen(self.hwnd, true) } {
                return false;
            }
            self.reader = Some(workers::Reader::start(self.mail.clone()));
            unsafe {
                SetTimer(self.hwnd, EXPIRE, 30_000, None);
            }
        } else {
            unsafe {
                clipboard::listen(self.hwnd, false);
            }
            unsafe {
                KillTimer(self.hwnd, EXPIRE);
            }
            self.reader = None;
            self.forget_clips();
        }
        true
    }
    pub fn privacy_rows(&self) -> [(&'static str, &'static str); 5] {
        [
            (
                "Save copied text",
                if self.reader.is_some() { "On" } else { "Off" },
            ),
            ("Keep entries for", PERIODS[self.prefs.retention].0),
            ("Edit excluded apps and folders", "Open file"),
            (
                "Clear clipboard history",
                if self.confirm_clear {
                    "Enter to confirm"
                } else {
                    "Clear all"
                },
            ),
            ("View clipboard history", "Ctrl  H"),
        ]
    }
    pub(super) fn privacy_action(&mut self) {
        let confirm = std::mem::take(&mut self.confirm_clear);
        match self.selected {
            0 => {
                let enable = self.reader.is_none();
                if !self.set_listener(enable) {
                    self.toast("Clipboard listener unavailable");
                    return;
                }
                self.prefs.clips = enable;
                self.toast(if enable {
                    "History on for new copies"
                } else {
                    "History off and entries cleared"
                });
                self.save();
            }
            1 => {
                self.prefs.retention = (self.prefs.retention + 1) % PERIODS.len();
                self.clips.expire(self.prefs.retention);
                self.save();
            }
            2 => self.edit_filters(),
            3 if !confirm => {
                self.confirm_clear = true;
                self.toast("Press Enter again to clear Kite history");
            }
            3 => {
                self.forget_clips();
                self.toast("Kite history cleared");
            }
            4 if self.reader.is_some() => self.change_scope(Scope::Clips),
            4 => self.toast("Enable Save copied text first"),
            _ => {}
        }
        self.invalidate();
    }
    pub(super) fn forget_clips(&mut self) {
        self.clip_epoch = self.clip_epoch.wrapping_add(1);
        self.clips.clear();
        if self.is_clips() {
            self.rows.clear();
            self.menu = None;
            self.selected = 0;
            self.start = 0;
        }
    }
    pub(super) fn refresh_clips(&mut self) {
        if self.visible() && self.view == View::Main && self.is_clips() {
            self.search(true);
        }
    }
    pub(super) fn remove_clip(&mut self) {
        if let Some(row) = self.current().filter(|i| i.kind == Kind::Clip) {
            let id = row.target.clone();
            self.clips.delete(&id);
            self.search(false);
            self.toast("Entry removed");
        }
    }
    pub(super) fn copy_clip(&mut self) {
        self.clips.expire(self.prefs.retention);
        let Some(value) = self.current().and_then(|i| self.clips.lookup(&i.target)) else {
            self.search(false);
            self.toast("Entry expired");
            return;
        };
        if copy(self.hwnd, value) {
            self.hide();
        } else {
            self.toast("Clipboard unavailable");
        }
    }
    pub(super) fn indexed_results(&mut self, rows: Option<Vec<Item>>) {
        self.lookup.pending = false;
        self.file_status = if rows.is_none() {
            "Windows Search unavailable".into()
        } else {
            String::new()
        };
        self.indexed = rows.unwrap_or_default();
        if self.visible() && self.view == View::Main {
            self.search(true);
        }
    }
}

// Exercise the new views using fixtures only. Never read, write, or subscribe
// to the desktop clipboard from this test.
#[cfg(test)]
impl App {
    pub(crate) fn check_modes(&mut self) {
        assert!(self.reader.is_none());
        self.change_scope(Scope::Clips);
        assert!(self.view == View::Privacy);
        self.canvas.preview(self, "privacy");
        self.clips.insert("Kite • release checklist".into());
        self.clips
            .insert("Design review on Thursday at 10:30".into());
        self.clips.insert("cargo build --release --locked".into());
        self.clips
            .insert("https://github.com/Deepanshu0211/Kite".into());
        self.clips
            .insert("Confirm the keyboard shortcuts before the demo".into());
        self.set_query("");
        assert_eq!(self.rows.len(), 5);
        self.canvas.preview(self, "clips");
        self.set_query("release");
        assert_eq!(self.rows.len(), 2);
        assert!(self.rows.iter().all(|r| r.kind == Kind::Clip));
        assert!(
            !self
                .actions()
                .iter()
                .any(|a| matches!(a, Action::Web | Action::Pin))
        );
        assert!(!self.lookup.pending);
        self.remove_clip();
        assert_eq!(self.rows.len(), 1);
        self.forget_clips();
        assert!(self.rows.is_empty());
        self.change_scope(Scope::Files);
        assert!(self.query.is_empty());
        self.set_query("project");
        self.lookup.cancel();
        self.indexed_results(Some(vec![
            Item::new(
                "Project notes.md",
                r"C:\Work\Design\Project notes.md",
                Kind::File,
                "",
            ),
            Item::new(
                "Project archive",
                r"D:\Projects\Project archive",
                Kind::Folder,
                "",
            ),
            Item::new(
                "Project notes.md",
                r"C:\Work\Research\Project notes.md",
                Kind::File,
                "",
            ),
            Item::new(
                "Project budget.xlsx",
                r"C:\Work\Planning\Project budget.xlsx",
                Kind::File,
                "",
            ),
            Item::new(
                "Project brief.pdf",
                r"D:\Documents\Project brief.pdf",
                Kind::File,
                "",
            ),
            Item::new(
                "Project timeline.csv",
                r"D:\Projects\Reports\Project timeline.csv",
                Kind::File,
                "",
            ),
        ]));
        assert!(self.has_file());
        assert!(self.actions().iter().any(|a| matches!(a, Action::Parent)));
        self.canvas.preview(self, "files");
        self.set_query("readme");
        self.set_query("no-results-kite-83721");
        assert!(self.lookup.pending && self.rows.is_empty());
        self.change_scope(Scope::Apps);
        assert!(!self.lookup.pending && self.rows.is_empty());
        self.set_query("");
        self.change_scope(Scope::All);
    }
}
