#[path = "../../src/library.rs"]
pub mod library;
#[path = "../../src/math.rs"]
pub mod math;
#[path = "../../src/search.rs"]
pub mod search;
pub mod shortcuts;
pub mod storage;

use gtk::{gio, glib, prelude::*};
use library::Library;
use search::{Item, Kind, Scope, Usage};
use std::{
    collections::HashMap,
    time::{SystemTime, UNIX_EPOCH},
};
use storage::Preferences;

pub const APP_ID: &str = "io.github.Deepanshu0211.Kite";
pub struct Catalog {
    pub items: Vec<Item>,
    pub apps: HashMap<String, gio::AppInfo>,
}

impl Catalog {
    pub fn discover() -> Self {
        let mut items = vec![];
        let mut apps = HashMap::new();
        for app in gio::AppInfo::all() {
            let Some(id) = app.id() else { continue };
            if !app.should_show()
                || id == "io.github.Deepanshu0211.Kite.desktop"
                || id.chars().any(char::is_control)
            {
                continue;
            }
            let name = app.display_name();
            let keywords = app
                .downcast_ref::<gio::DesktopAppInfo>()
                .map(|d| d.keywords().join(" "))
                .unwrap_or_default();
            let alias = format!("{} {keywords}", id.trim_end_matches(".desktop")).to_lowercase();
            items.push(Item::new(&name, &id, Kind::App, &alias));
            apps.insert(id.to_string(), app);
        }
        items.sort_by_cached_key(|i| (i.name.to_lowercase(), i.target.clone()));
        items.push(Item::new(
            "Home",
            "home",
            Kind::Folder,
            "files directory folder",
        ));
        for (dir, name) in [
            (glib::UserDirectory::Downloads, "Downloads"),
            (glib::UserDirectory::Documents, "Documents"),
            (glib::UserDirectory::Pictures, "Pictures"),
            (glib::UserDirectory::Desktop, "Desktop"),
        ] {
            if let Some(path) = glib::user_special_dir(dir)
                && path != glib::home_dir()
                && path.is_dir()
                && let Some(target) = path.to_str()
            {
                items.push(Item::new(name, target, Kind::Folder, "files folder"));
            }
        }
        for (name, id, terms) in [
            (
                "Kite Settings",
                ":settings",
                "options preferences appearance learning",
            ),
            ("Quicklinks", ":links", "bookmarks links keywords"),
            ("Snippets", ":snippets", "text templates saved replies"),
            ("Refresh Applications", ":refresh", "scan reload desktop"),
            ("Quit Kite", ":quit", "exit close"),
        ] {
            items.push(Item::new(name, id, Kind::Command, terms));
        }
        Self { items, apps }
    }
    pub fn sync(&mut self, prefs: &Preferences, learn: bool) {
        for item in &mut self.items {
            item.usage = prefs.history.get(&item.target).cloned().unwrap_or_default();
            if !learn {
                item.usage = Usage {
                    pinned: item.usage.pinned,
                    ..Default::default()
                };
            }
        }
        search::attach_bindings(&mut self.items, &prefs.bindings);
    }
}

pub fn record_launch(prefs: &mut Preferences, item: &Item, learn: bool) {
    if item.kind == Kind::App && learn {
        let u = prefs.history.entry(item.target.clone()).or_default();
        u.count = u.count.saturating_add(1);
        u.last = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
    }
}

pub fn results(items: &[Item], lib: &Library, q: &str, scope: Scope) -> Vec<Item> {
    let q = q.trim();
    if scope == Scope::Snippets || (scope == Scope::All && q.starts_with(';')) {
        return Library::filter(&lib.index(true), q);
    }
    if scope == Scope::Links {
        if let Some(quick) = lib.quick(q)
            && q.contains(char::is_whitespace)
        {
            return vec![quick];
        }
        return Library::filter(&lib.index(false), q);
    }
    let mut out = Vec::new();
    if scope == Scope::All && !q.is_empty() {
        if let Some(answer) = math::evaluate(q) {
            out.push(Item::new(&answer, &answer, Kind::Answer, ""));
        }
        let alias = items.iter().any(|i| {
            i.binding
                .as_ref()
                .is_some_and(|b| b.aliases.iter().any(|a| a.eq_ignore_ascii_case(q)))
        });
        if !alias && let Some(link) = lib.quick(q) {
            out.push(link);
        }
    }
    out.extend(
        search::rank(items, q, scope)
            .into_iter()
            .map(|i| items[i].clone()),
    );
    if scope == Scope::All && !q.is_empty() {
        let web = search::web(q, lib.provider);
        if web.kind == Kind::Url {
            out.insert(0, web);
        } else if lib.web {
            out.push(web);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use shortcuts::Binding;
    fn fixture() -> Catalog {
        Catalog {
            items: vec![
                Item::new("Music", "music.desktop", Kind::App, "audio"),
                Item::new("Document Editor", "edit.desktop", Kind::App, "office"),
                Item::new("Settings", ":settings", Kind::Command, "preferences"),
            ],
            apps: HashMap::new(),
        }
    }
    #[test]
    fn pins_frequency_and_opt_out() {
        let mut c = fixture();
        let mut p = Preferences::default();
        record_launch(&mut p, &c.items[0], true);
        for _ in 0..3 {
            record_launch(&mut p, &c.items[1], true);
        }
        record_launch(&mut p, &c.items[1], false);
        assert_eq!(p.history["edit.desktop"].count, 3);
        p.history.entry(":settings".into()).or_default().pinned = true;
        c.sync(&p, true);
        let r = results(&c.items, &Library::default(), "", Scope::All);
        assert_eq!(
            (&r[0].name, &r[1].name),
            (&c.items[2].name, &c.items[1].name)
        );
        c.sync(&p, false);
        assert!(c.items[2].usage.pinned);
        assert_eq!(c.items[1].usage.count, 0);
    }
    #[test]
    fn queries_and_aliases() {
        let mut c = fixture();
        let mut p = Preferences::default();
        p.bindings.insert(
            "edit.desktop".into(),
            Binding::parse("gh", None).unwrap().into(),
        );
        c.sync(&p, true);
        let mut lib = Library::default();
        lib.update(true, None, "Signature", "sig", "Thanks")
            .unwrap();
        for (q, kind, target) in [
            ("gh", Kind::App, "edit.desktop"),
            ("gh rust", Kind::Quicklink, "gh"),
            ("de", Kind::App, "edit.desktop"),
            ("42*8", Kind::Answer, "336"),
            (";sig", Kind::Snippet, "sig"),
            ("https://example.org", Kind::Url, "https://example.org"),
        ] {
            let r = results(&c.items, &lib, q, Scope::All);
            assert_eq!((r[0].kind, r[0].target.as_str()), (kind, target), "{q}");
        }
        lib.web = false;
        assert!(results(&c.items, &lib, "unknown-phrase", Scope::All).is_empty());
    }
}
