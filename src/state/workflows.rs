use super::*;
use crate::desktop::{self, Target, Windows};
use kite::library::Library;

pub(super) const PASTE: usize = 4;

pub(super) struct Workflows {
    pub lib: Library,
    pub windows: Windows,
    pub snippets: Vec<Item>,
    pub links: Vec<Item>,
    pub origin: Target,
    pub prefix: bool,
    pub pending: Option<(Target, u32, u8)>,
}

impl Workflows {
    pub(super) fn new(lib: Library) -> Self {
        Self {
            links: lib.index(false),
            snippets: lib.index(true),
            lib,
            windows: Windows::default(),
            origin: Target::default(),
            prefix: false,
            pending: None,
        }
    }
}

impl App {
    pub fn library(&self) -> &Library {
        &self.flow.lib
    }
    pub fn snippet_mode(&self) -> bool {
        self.scope == Scope::Snippets
            || self.scope == Scope::All && self.query.trim_start().starts_with(';')
    }
    pub fn special(&self) -> bool {
        self.snippet_mode() || matches!(self.scope, Scope::Windows | Scope::Links)
    }
    pub(super) fn prefix_mode(&mut self, on: bool) -> bool {
        if on == self.flow.prefix {
            return true;
        }
        if !desktop::prefix(self.hwnd, on) {
            return false;
        }
        self.flow.prefix = on;
        true
    }
    pub(super) fn prefix_event(&mut self) {
        if !self.flow.prefix {
            return;
        }
        let target = Target::current();
        if !target.external() {
            return;
        }
        self.show();
        self.scope = Scope::Snippets;
        self.set_query(";");
    }
    pub(super) fn enter_workflow(&mut self, next: Scope) {
        if next == Scope::Windows {
            self.flow.windows = Windows::scan(self.library().minimized);
        } else {
            self.flow.windows = Windows::default();
        }
        self.scope = next;
        self.notice.clear();
        self.set_query("");
    }
    pub(super) fn workflow_rows(&mut self) -> bool {
        let q = self.query.trim();
        if self.snippet_mode() {
            self.rows = Library::filter(&self.flow.snippets, q);
        } else if self.scope == Scope::Windows {
            let list = &self.flow.windows.items;
            if q.is_empty() {
                self.rows.extend(list.iter().cloned());
            } else {
                self.rows = search::rank(list, q, Scope::All)
                    .into_iter()
                    .map(|i| list[i].clone())
                    .collect();
            }
        } else if self.scope == Scope::Links {
            self.rows = if let Some(i) = self.library().quick(q) {
                vec![i]
            } else {
                Library::filter(&self.flow.links, q)
            };
        } else if self.scope == Scope::All
            && !q.is_empty()
            && let Some(link) = self.library().quick(q)
        {
            // A custom alias retains priority over a stock quicklink keyword.
            if !q.contains(char::is_whitespace)
                && self
                    .prefs
                    .bindings
                    .values()
                    .any(|b| b.aliases.iter().any(|a| a.eq_ignore_ascii_case(q)))
            {
                return false;
            }
            self.rows.push(link);
        } else {
            return false;
        }
        self.folder = None;
        self.files.clear();
        self.lookup.cancel();
        self.indexed.clear();
        true
    }
    pub(super) fn link_url(&self, key: &str) -> Option<String> {
        let link = self.library().links.iter().find(|l| l.key == key)?;
        let arg = self
            .query
            .trim()
            .split_once(char::is_whitespace)
            .filter(|(word, _)| word.eq_ignore_ascii_case(key))
            .map_or("", |(_, arg)| arg);
        link.link(arg)
    }
    pub(super) fn use_link(&mut self, item: Item, copy_only: bool) {
        if let Some(url) = self.link_url(&item.target) {
            if copy_only {
                self.toast(if copy(self.hwnd, &url) {
                    "Copied URL"
                } else {
                    "Clipboard unavailable"
                });
            } else {
                self.run(Item::new(&item.name, &url, Kind::Url, ""))
            }
        } else {
            self.scope = Scope::Links;
            self.set_query(&format!("{} ", item.target));
            self.toast("Enter a search term");
        }
    }
    pub(super) fn use_window(&mut self, id: &str) {
        let Some(target) = self.flow.windows.target(id) else {
            return;
        };
        if target.activate() {
            self.hide();
        } else {
            self.enter_workflow(Scope::Windows);
            self.toast("Window unavailable. List refreshed.");
        }
    }
    pub(super) fn use_snippet(&mut self, id: &str, copy_only: bool) {
        let Some(entry) = self.library().snippet(id) else {
            return;
        };
        let value = desktop::expand(entry);
        if !copy(self.hwnd, &value) {
            self.toast("Clipboard unavailable");
            return;
        }
        if copy_only || !self.library().paste {
            self.toast("Snippet copied");
            if !copy_only {
                self.hide();
            }
            return;
        }
        let target = self.flow.origin;
        let sequence = kite::clipboard::sequence();
        if !target.external() || !target.activate() {
            self.toast("Copied. Paste manually with Ctrl + V");
            return;
        }
        self.hide();
        self.flow.pending = Some((target, sequence, 0));
        unsafe {
            SetTimer(self.hwnd, PASTE, 15, None);
        }
    }
    pub(super) fn paste_tick(&mut self) {
        if let Some((target, seq, n)) = self.flow.pending.take()
            && !self.visible()
            && Target::current() == target
        {
            if n < 25
                && (desktop::held_modifier() || unsafe { GetAsyncKeyState(VK_RETURN as i32) < 0 })
            {
                self.flow.pending = Some((target, seq, n + 1));
                return;
            }
            target.paste(seq);
        }
        unsafe {
            KillTimer(self.hwnd, PASTE);
        }
    }
}
