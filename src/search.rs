//! Immutable search keys and bounded top-k retrieval. Searching performs no I/O.
#[cfg(windows)]
use crate::catalog::Apps;
use crate::shortcuts::{Binding, Bindings};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    App,
    Folder,
    File,
    Command,
    Answer,
    Url,
    Web,
    Clip,
    Quicklink,
    Snippet,
    Window,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Self::App => "Application",
            Self::Folder => "Folder",
            Self::File => "File",
            Self::Command => "Command",
            Self::Answer => "Calculator",
            Self::Url => "Website",
            Self::Web => "Web Search",
            Self::Clip => "Clipboard",
            Self::Window => "Window",
            Self::Quicklink => "Quicklink",
            Self::Snippet => "Snippet",
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Scope {
    #[default]
    All,
    Apps,
    Tools,
    Files,
    Clips,
    Windows,
    Links,
    Snippets,
}
impl Scope {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Apps => "Apps",
            Self::Tools => "Tools",
            Self::Files => "Files",
            Self::Clips => "Clips",
            Self::Windows => "Windows",
            Self::Links => "Links",
            Self::Snippets => "Snippets",
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::All => Self::Apps,
            Self::Apps => Self::Tools,
            Self::Tools => Self::Files,
            Self::Files => Self::Windows,
            Self::Windows => Self::Links,
            Self::Links => Self::Snippets,
            Self::Snippets | Self::Clips => Self::All,
        }
    }
}

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Usage {
    pub pinned: bool,
    pub count: u32,
    pub last: u64,
}
pub type History = HashMap<String, Usage>;

#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    pub target: String,
    pub kind: Kind,
    pub usage: Usage,
    pub binding: Option<Arc<Binding>>,
    letters: u64,
    key: String,
    alias: String,
    initials: String,
    default_rank: i32,
}

// Folding bytes into 64 buckets can admit false positives. A missing bit,
// however, rules out every prefix, substring, initials or subsequence hit.
#[inline]
pub(crate) fn letters(s: &str) -> u64 {
    s.bytes()
        .fold(0u64, |bits, b| bits | 1u64.wrapping_shl(b as u32))
}

impl Item {
    pub fn new(name: &str, target: &str, kind: Kind, alias: &str) -> Self {
        let key = name.to_lowercase();
        let defaults = [
            "file explorer",
            "visual studio code",
            "google chrome",
            "terminal",
            "notepad",
            "downloads",
            "settings",
            "calculator",
            "microsoft edge",
            "documents",
            "task manager",
            "paint",
        ];
        let default_rank = defaults
            .iter()
            .position(|&v| v == key)
            .map_or(0, |i| 100 - i as i32);
        let initials = key
            .split(|c: char| !c.is_alphanumeric())
            .filter_map(|s| s.chars().next())
            .collect();
        Self {
            name: name.into(),
            target: target.into(),
            kind,
            usage: Usage::default(),
            binding: None,
            letters: letters(&key) | letters(alias),
            key,
            alias: alias.into(),
            initials,
            default_rank,
        }
    }
    #[cfg(windows)]
    pub(crate) fn normalized_name(&self) -> &str {
        &self.key
    }
    pub fn verb(&self) -> &'static str {
        match self.kind {
            Kind::Answer => "Copy Answer",
            Kind::Clip => "Copy",
            Kind::Window => "Switch Window",
            Kind::Quicklink => "Open Quicklink",
            Kind::Snippet => "Use Snippet",
            Kind::Web => "Search Web",
            Kind::Command => "Run Command",
            Kind::Folder => "Open Folder",
            Kind::Url => "Open URL",
            _ => "Open",
        }
    }
    pub fn pinnable(&self) -> bool {
        matches!(self.kind, Kind::App | Kind::Folder | Kind::Command)
    }
    #[inline]
    fn score(&self, q: &str, mask: u64) -> Option<i32> {
        if let Some(binding) = &self.binding
            && mask & !binding.letters == 0
        {
            let mut prefix = false;
            for alias in &binding.aliases {
                if alias == q {
                    return Some(12000);
                }
                prefix |= alias.starts_with(q);
            }
            if prefix && self.key != q {
                return Some(9000);
            }
        }
        if mask & !self.letters != 0 {
            return None;
        }
        if self.key == q {
            return Some(10000);
        }
        let len = (self.key.len() as i32).min(100);
        if self.key.starts_with(q) {
            return Some(8000 - len);
        }
        if self.initials == q
            || (!self.alias.is_empty() && self.alias.split_ascii_whitespace().any(|s| s == q))
        {
            return Some(8200 - len);
        }
        let pos = if q.len() == 1 {
            self.key
                .as_bytes()
                .iter()
                .position(|&c| c == q.as_bytes()[0])
        } else {
            self.key.find(q)
        };
        if let Some(pos) = pos {
            let boundary = matches!(self.key.as_bytes()[pos - 1], b' ' | b'-' | b'.' | b'_');
            return Some(if boundary { 7300 } else { 6400 } - len - pos as i32);
        }
        if !self.alias.is_empty()
            && self
                .alias
                .split_ascii_whitespace()
                .any(|s| s.starts_with(q))
        {
            return Some(6100 - len);
        }
        if self.initials.starts_with(q) {
            return Some(5700 - len);
        }
        if q.len() == 1 || q.len() > self.key.len() {
            return None;
        }
        // Greedy subsequence with bonuses for adjacency and word starts.
        let mut wanted = q.chars();
        let mut c = wanted.next()?;
        let mut boundary = true;
        let mut adjacent = false;
        let mut score = 3200 - len;
        for h in self.key.chars() {
            if h == c {
                score += if boundary {
                    60
                } else if adjacent {
                    35
                } else {
                    0
                };
                let Some(next) = wanted.next() else {
                    return Some(score.min(5400));
                };
                c = next;
                adjacent = true;
            } else {
                score -= 3;
                adjacent = false;
            }
            boundary = h.is_ascii_whitespace() || h == '-';
        }
        None
    }
}

#[cfg(windows)]
pub fn catalog(apps: &Apps, history: &History) -> Vec<Item> {
    let mut all = Vec::with_capacity(apps.len() + 32);
    for (name, target) in apps {
        let alias = match name.to_lowercase().as_str() {
            "google chrome" => "browser gc",
            "visual studio code" => "vscode vs code editor",
            "file explorer" => "files explorer folders thispc",
            "terminal" => "wt shell windows",
            "settings" => "preferences configuration",
            "notepad" => "text editor",
            "microsoft edge" => "browser",
            "calculator" => "calc math",
            _ => "",
        };
        all.push(Item::new(name, target, Kind::App, alias));
    }
    for (name, target, alias) in [
        (
            "File Explorer",
            "explorer.exe",
            "files explorer folders thispc",
        ),
        ("Notepad", "notepad.exe", "text editor"),
        ("Calculator", "calc.exe", "calc math"),
        ("Settings", "ms-settings:", "preferences configuration"),
        ("Task Manager", "taskmgr.exe", "processes taskmgr"),
        ("Command Prompt", "cmd.exe", "cmd shell"),
        ("Windows PowerShell", "powershell.exe", "pwsh shell"),
    ] {
        if !all.iter().any(|a| a.name.eq_ignore_ascii_case(name)) {
            all.push(Item::new(name, target, Kind::App, alias));
        }
    }
    for (name, target, alias) in [
        ("Home", "shell:Profile", "user profile"),
        ("Desktop", "shell:Desktop", "files"),
        ("Documents", "shell:Personal", "docs files"),
        ("Downloads", "shell:Downloads", "files"),
        ("Pictures", "shell:My Pictures", "images photos"),
        ("Music", "shell:My Music", "songs"),
        ("Videos", "shell:My Video", "movies"),
        ("Recycle Bin", "shell:RecycleBinFolder", "trash"),
    ] {
        all.push(Item::new(name, target, Kind::Folder, alias));
    }
    for (name, target, alias) in [
        (
            "Search Files",
            ":find",
            "files documents global find indexed",
        ),
        ("Clipboard History", ":clips", "paste clips copied"),
        (
            "Clipboard Settings",
            ":privacy",
            "privacy retention clipboard",
        ),
        (
            "Edit Exclusions",
            ":filters",
            "exclude folders apps clipboard",
        ),
        ("Browse Files", ":browse", "home files folders"),
        ("Bluetooth Settings", "ms-settings:bluetooth", "devices"),
        (
            "Display Settings",
            "ms-settings:display",
            "resolution monitor",
        ),
        (
            "Sound Settings",
            "ms-settings:sound",
            "audio speakers volume",
        ),
        (
            "Wi-Fi Settings",
            "ms-settings:network-wifi",
            "wifi network internet",
        ),
        ("Windows Update", "ms-settings:windowsupdate", "updates"),
        (
            "Installed Apps",
            "ms-settings:appsfeatures",
            "programs uninstall",
        ),
        ("Take a Screenshot", "ms-screenclip:", "snip capture screen"),
        ("Open Startup Folder", "shell:startup", "login"),
        (
            "Switch Windows",
            ":windows",
            "window switcher tasks running alt tab",
        ),
        ("Quicklinks", ":links", "web bookmarks urls providers"),
        (
            "Search Snippets",
            ":snippets",
            "expand text templates abbreviations",
        ),
        (
            "Kite Settings",
            ":settings",
            "preferences customize configure options",
        ),
        ("New Quicklink", ":new-link", "create bookmark search"),
        ("New Snippet", ":new-snippet", "create expansion text"),
        (
            "Refresh Applications",
            ":refresh",
            "reindex rescan apps reload",
        ),
        (
            "Manage Shortcuts",
            ":bindings",
            "aliases hotkeys bindings keybinds",
        ),
        ("Change Hotkey", ":hotkey", "shortcut keybinding settings"),
        ("Kite Shortcuts", ":help", "keyboard shortcuts help"),
        ("Quit Kite", ":quit", "exit close"),
    ] {
        all.push(Item::new(name, target, Kind::Command, alias));
    }
    for item in &mut all {
        if let Some(u) = history.get(&item.target) {
            item.usage = u.clone();
        }
    }
    all
}

pub fn attach_bindings(items: &mut [Item], bindings: &Bindings) {
    for item in items {
        item.binding = bindings.get(&item.target).cloned();
    }
}

#[cfg(windows)]
#[test]
fn custom_alias_beats_pinned_exact_name_and_respects_scope() {
    let mut items = catalog(&vec![("Seek".into(), "test".into())], &History::new());
    items[0].usage.pinned = true;
    let bindings = Bindings::from([(
        ":find".into(),
        Binding::parse("seek, Find Docs", None).unwrap().into(),
    )]);
    attach_bindings(&mut items, &bindings);
    for q in ["sEeK", "seE", "Find D", "find docs"] {
        assert_eq!(items[rank(&items, q, Scope::All)[0]].target, ":find");
    }
    assert_eq!(rank(&items, "seek", Scope::Apps)[0], 0);
    attach_bindings(&mut items, &Bindings::new());
    assert_eq!(rank(&items, "seek", Scope::All)[0], 0);
}

pub const LIMIT: usize = 100;

#[inline]
fn allowed(item: &Item, scope: Scope) -> bool {
    match scope {
        Scope::Apps => item.kind == Kind::App,
        Scope::Tools => item.kind != Kind::App,
        _ => true,
    }
}

fn best<K: Ord>(mut hits: Vec<(std::cmp::Reverse<K>, usize)>) -> Vec<usize> {
    if hits.len() > LIMIT {
        hits.select_nth_unstable(LIMIT);
        hits.truncate(LIMIT);
    }
    hits.sort_unstable();
    hits.into_iter().map(|(_, i)| i).collect()
}

pub fn rank(items: &[Item], query: &str, scope: Scope) -> Vec<usize> {
    use std::cmp::Reverse;
    let q = query.trim();
    if q.is_empty() {
        let mut hits = Vec::with_capacity(items.len());
        for (i, item) in items
            .iter()
            .enumerate()
            .filter(|(_, item)| allowed(item, scope))
        {
            let u = &item.usage;
            // Pins stay ahead of every launch count. A recently used folder
            // cannot displace a frequently launched app on the home screen.
            let frequency = if item.kind == Kind::App { u.count } else { 0 };
            let weight = (u.pinned, frequency, u.count > 0, u.last, item.default_rank);
            hits.push((Reverse(weight), i));
        }
        return best(hits);
    }
    let q = q.to_lowercase();
    let mask = letters(&q);
    let mut hits = Vec::with_capacity(128);
    for (i, item) in items.iter().enumerate() {
        if !allowed(item, scope) {
            continue;
        }
        let Some(s) = item.score(&q, mask) else {
            continue;
        };
        let u = &item.usage;
        let score = s + i32::from(u.pinned) * 150 + u.count.min(30) as i32 * 4;
        hits.push((Reverse((score, u.last, item.default_rank)), i));
    }
    best(hits)
}

pub const PROVIDERS: [(&str, &str); 3] = [
    ("Google", "https://www.google.com/search?q="),
    ("DuckDuckGo", "https://duckduckgo.com/?q="),
    ("Bing", "https://www.bing.com/search?q="),
];
pub fn web(query: &str, provider: usize) -> Item {
    let q = query.trim();
    let lower = q.to_ascii_lowercase();
    if (lower.starts_with("http://") || lower.starts_with("https://"))
        && !q.contains(char::is_whitespace)
    {
        return Item::new(q, q, Kind::Url, "");
    }
    use std::fmt::Write;
    let (name, base) = PROVIDERS[provider];
    let mut url = base.to_owned();
    for b in q.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            url.push(b as char);
        } else {
            let _ = write!(url, "%{b:02X}");
        }
    }
    Item::new(&format!("Search {name} for “{q}”"), &url, Kind::Web, "")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(windows)]
    #[test]
    fn query_types() {
        let apps = vec![
            ("Visual Studio Code".into(), "code".into()),
            ("Google Chrome".into(), "chrome".into()),
            ("Visual Studio".into(), "vs".into()),
        ];
        let items = catalog(&apps, &History::new());
        for (q, expected) in [
            ("VSC", "Visual Studio Code"),
            ("vscode", "Visual Studio Code"),
            ("chrme", "Google Chrome"),
            ("chr", "Google Chrome"),
            ("down", "Downloads"),
            ("VS", "Visual Studio"),
            ("calc", "Calculator"),
            ("bLuet", "Bluetooth Settings"),
        ] {
            assert_eq!(items[rank(&items, q, Scope::All)[0]].name, expected, "{q}");
        }
        assert!(rank(&items, "downloads", Scope::Apps).is_empty());
        assert!(rank(&items, "chrome", Scope::Tools).is_empty());
    }
    #[cfg(windows)]
    #[test]
    fn home_respects_pins_frequency_recency_and_exact_matches() {
        let apps = vec![
            ("Zen".into(), "zen".into()),
            ("Editor".into(), "editor".into()),
            ("Zen Backup".into(), "backup".into()),
        ];
        let stats = History::from([
            (
                "zen".into(),
                Usage {
                    count: 32,
                    last: 900,
                    pinned: false,
                },
            ),
            (
                "editor".into(),
                Usage {
                    count: 74,
                    last: 200,
                    pinned: false,
                },
            ),
            (
                "backup".into(),
                Usage {
                    count: 74,
                    last: 100,
                    pinned: false,
                },
            ),
            (
                "shell:Downloads".into(),
                Usage {
                    count: 900,
                    last: 5000,
                    pinned: false,
                },
            ),
            (
                ":find".into(),
                Usage {
                    count: 0,
                    last: 0,
                    pinned: true,
                },
            ),
        ]);
        let items = catalog(&apps, &stats);
        let top = |q, scope| {
            rank(&items, q, scope)
                .into_iter()
                .take(4)
                .map(|i| items[i].target.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(top("", Scope::All), [":find", "editor", "backup", "zen"]);
        assert_eq!(&top("  ", Scope::Apps)[..3], ["editor", "backup", "zen"]);
        assert_eq!(top("Zen", Scope::All)[0], "zen");
    }
    #[cfg(windows)]
    #[test]
    fn mask_matches_unfiltered_scoring() {
        let mut items = catalog(
            &vec![
                ("Élan 東京".into(), "tokyo".into()),
                ("Visual Studio Code".into(), "editor".into()),
            ],
            &History::new(),
        );
        items[0].binding = Some(
            Binding::parse("東京 docs, my notes, launch", None)
                .unwrap()
                .into(),
        );
        for item in &items {
            for term in [
                "Él",
                "京",
                "é東",
                "s",
                "d",
                "vsc",
                "my n",
                "tokyo",
                "東京 doc",
                "ç",
                "config",
                "blue",
                "!",
                "unit",
            ]
            .into_iter()
            .chain([item.name.as_str()])
            {
                let q = term.to_lowercase();
                assert_eq!(item.score(&q, letters(&q)), item.score(&q, 0), "{q}");
            }
        }
    }
    #[test]
    fn pin_and_limit() {
        let mut items: Vec<_> = (0..250)
            .map(|i| Item::new(&format!("Tool {i}"), "", Kind::App, ""))
            .collect();
        items[191].usage.pinned = true;
        assert_eq!(rank(&items, "", Scope::All)[0], 191);
        assert_eq!(rank(&items, "tool", Scope::All).len(), LIMIT);
        assert_eq!(rank(&items, "tool 12", Scope::All)[0], 12);
    }
    #[test]
    fn only_navigate_web_schemes() {
        assert_eq!(
            web("Rust 1", 1).target,
            "https://duckduckgo.com/?q=Rust%201"
        );
        assert_eq!(web("https://example.org", 0).kind, Kind::Url);
        assert_eq!(web("javascript:alert(1)", 0).kind, Kind::Web);
        assert!(
            web("C++ & Rust", 0)
                .target
                .ends_with("C%2B%2B%20%26%20Rust")
        );
    }
}
