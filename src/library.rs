//! User-defined shortcuts. Text bodies stay out of the launcher index and usage history.
use crate::{
    search::{Item, Kind, Scope, rank},
    storage,
};
use std::{fmt::Write, fs, io};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Entry {
    pub name: String,
    pub key: String,
    pub value: String,
}

impl Entry {
    pub fn link(&self, term: &str) -> Option<String> {
        let term = term.trim();
        if !self.value.contains("{query}") {
            return Some(self.value.clone());
        }
        if term.is_empty() {
            return None;
        }
        let mut escaped = String::with_capacity(term.len());
        for b in term.bytes() {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                escaped.push(b as char)
            } else {
                let _ = write!(escaped, "%{b:02X}");
            }
        }
        Some(self.value.replace("{query}", &escaped))
    }

    pub fn expand(&self, date: &str, time: &str) -> String {
        self.value.replace("{date}", date).replace("{time}", time)
    }

    fn item(&self, snippet: bool) -> Item {
        let kind = if snippet {
            Kind::Snippet
        } else {
            Kind::Quicklink
        };
        Item::new(&self.name, &self.key, kind, &self.key)
    }
}

fn valid_url(url: &str) -> bool {
    let Some(rest) = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
    else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    !host.is_empty()
        && host.bytes().any(|b| b.is_ascii_alphanumeric())
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-:[]".contains(&b))
        && !url.contains(['\\', '"', '<', '>'])
        && !url.chars().any(|c| c.is_control() || c.is_whitespace())
        && !url.replace("{query}", "").contains(['{', '}'])
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Library {
    pub links: Vec<Entry>,
    pub snippets: Vec<Entry>,
    pub files: bool,
    pub web: bool,
    pub provider: usize,
    pub minimized: bool,
    pub paste: bool,
    pub expand: bool,
    pub centered: bool,
    pub icons: bool,
    pub accent: usize,
    pub ranking: bool,
    pub refresh: usize,
}

impl Default for Library {
    fn default() -> Self {
        Self {
            links: [
                ("GitHub", "gh", "https://github.com/search?q={query}"),
                (
                    "YouTube",
                    "yt",
                    "https://www.youtube.com/results?search_query={query}",
                ),
                (
                    "Google Maps",
                    "maps",
                    "https://www.google.com/maps/search/?api=1&query={query}",
                ),
            ]
            .into_iter()
            .map(|(n, k, v)| Entry {
                name: n.into(),
                key: k.into(),
                value: v.into(),
            })
            .collect(),
            snippets: vec![],
            files: true,
            web: true,
            provider: 0,
            minimized: true,
            paste: true,
            expand: false,
            centered: false,
            icons: true,
            accent: 0,
            ranking: true,
            refresh: 1,
        }
    }
}

pub const REFRESH: [u32; 4] = [5, 15, 30, 60];
pub const COLORS: [&str; 5] = ["Coral", "Sky", "Mint", "Lilac", "Gold"];

impl Library {
    pub fn entries(&self, snippets: bool) -> &[Entry] {
        if snippets {
            &self.snippets
        } else {
            &self.links
        }
    }
    pub fn entries_mut(&mut self, snippets: bool) -> &mut Vec<Entry> {
        if snippets {
            &mut self.snippets
        } else {
            &mut self.links
        }
    }
    pub fn update(
        &mut self,
        snippets: bool,
        index: Option<usize>,
        name: &str,
        key: &str,
        value: &str,
    ) -> Result<(), &'static str> {
        let name = name.trim();
        let key = key.trim().trim_start_matches(';').to_ascii_lowercase();
        let value = if snippets { value } else { value.trim() };
        if name.is_empty() || name.chars().count() > 60 || name.chars().any(char::is_control) {
            return Err("Use a name with 1 to 60 characters.");
        }
        if key.is_empty()
            || key.len() > 32
            || !key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        {
            return Err("Use 1 to 32 letters A-Z, digits, dashes or underscores.");
        }
        if value.trim().is_empty()
            || value.contains('\0')
            || value.encode_utf16().count() > if snippets { 8192 } else { 2048 }
        {
            return Err("Enter a shorter, non-empty value.");
        }
        if !snippets && !valid_url(value) {
            return Err("Use an http:// or https:// URL. Put {query} after the host.");
        }
        let list = self.entries_mut(snippets);
        if list
            .iter()
            .enumerate()
            .any(|(i, e)| Some(i) != index && e.key == key)
        {
            return Err("That keyword is already in use.");
        }
        let entry = Entry {
            name: name.to_owned(),
            key,
            value: value.into(),
        };
        if let Some(i) = index {
            *list.get_mut(i).ok_or("Entry no longer available.")? = entry;
        } else {
            list.push(entry)
        }
        Ok(())
    }
    pub fn quick(&self, q: &str) -> Option<Item> {
        let (key, term) = q
            .trim()
            .split_once(char::is_whitespace)
            .unwrap_or((q.trim(), ""));
        let link = self
            .links
            .iter()
            .find(|l| l.key.eq_ignore_ascii_case(key))?;
        if !term.is_empty() && !link.value.contains("{query}") {
            return None;
        }
        let mut item = link.item(false);
        if !term.trim().is_empty() {
            item.name = format!("{}   ·   {}", link.name, term.trim());
        }
        Some(item)
    }
    pub fn snippet(&self, key: &str) -> Option<&Entry> {
        self.snippets
            .iter()
            .find(|s| s.key.eq_ignore_ascii_case(key.trim_start_matches(';')))
    }
    pub fn index(&self, snippets: bool) -> Vec<Item> {
        self.entries(snippets)
            .iter()
            .map(|e| e.item(snippets))
            .collect()
    }
    pub fn filter(items: &[Item], q: &str) -> Vec<Item> {
        let key = q.trim().trim_start_matches(';');
        let mut matches: Vec<_> = rank(items, key, Scope::All)
            .into_iter()
            .map(|i| items[i].clone())
            .collect();
        if let Some(i) = matches
            .iter()
            .position(|m| m.target.eq_ignore_ascii_case(key))
        {
            matches[..=i].rotate_right(1);
        }
        matches
    }
    pub fn load() -> Self {
        fs::read_to_string(storage::file("library.tsv"))
            .map(|data| Self::parse(&data))
            .unwrap_or_default()
    }
    pub fn save(&self) -> io::Result<()> {
        storage::save("library.tsv", self.encode())
    }
    fn encode(&self) -> String {
        let mut s = format!(
            "kite1\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            self.files,
            self.web,
            self.minimized,
            self.paste,
            self.expand,
            self.centered,
            self.icons,
            self.accent,
            self.ranking,
            self.refresh,
            self.provider
        );
        self.add_rows(&mut s, false);
        self.add_rows(&mut s, true);
        s
    }
    pub fn export(&self, snippets: bool) -> String {
        let mut s = if snippets {
            "kite-snippets-v1\n"
        } else {
            "kite-quicklinks-v1\n"
        }
        .to_owned();
        self.add_rows(&mut s, snippets);
        s
    }
    pub fn import(&mut self, snippets: bool, data: &str) -> Result<usize, &'static str> {
        let header = if snippets {
            "kite-snippets-v1"
        } else {
            "kite-quicklinks-v1"
        };
        let mut lines = data.lines();
        if lines.next() != Some(header) {
            return Err("Select a matching Kite export.");
        }
        // Work on a copy so a damaged backup cannot leave partial changes.
        let mut next = self.clone();
        let mut added = 0;
        for row in lines {
            let (is_snippet, key, name, value) =
                Self::decode_row(row).ok_or("Invalid file. No changes made.")?;
            if is_snippet != snippets {
                return Err("Unexpected entry type. No changes made.");
            }
            if next
                .entries(snippets)
                .iter()
                .any(|e| e.key.eq_ignore_ascii_case(key))
            {
                continue;
            }
            if next.entries(snippets).len() >= 5000 {
                return Err("Import is limited to 5,000 entries.");
            }
            next.update(snippets, None, name, key, &value)?;
            added += 1;
        }
        *self = next;
        Ok(added)
    }
    fn add_rows(&self, s: &mut String, snippets: bool) {
        let tag = if snippets { "snippet" } else { "link" };
        let list = self.entries(snippets);

        for e in list {
            let value = e
                .value
                .replace('\\', "\\\\")
                .replace('\t', "\\t")
                .replace('\r', "\\r")
                .replace('\n', "\\n");
            let _ = writeln!(s, "{tag}\t{}\t{}\t{value}", e.key, e.name);
        }
    }
    fn parse(data: &str) -> Self {
        let mut lines = data.lines();
        let Some(head) = lines.next().and_then(|s| s.strip_prefix("kite1\t")) else {
            return Self::default();
        };
        let mut f = head.split('\t');
        let mut out = Self {
            links: vec![],
            snippets: vec![],
            files: f.next() != Some("false"),
            web: f.next() != Some("false"),
            minimized: f.next() != Some("false"),
            paste: f.next() != Some("false"),
            expand: f.next() == Some("true"),
            centered: f.next() == Some("true"),
            icons: f.next() != Some("false"),
            accent: f
                .next()
                .and_then(|x| x.parse::<usize>().ok())
                .filter(|i| *i < COLORS.len())
                .unwrap_or(0),
            ranking: f.next() != Some("false"),
            refresh: f
                .next()
                .and_then(|x| x.parse::<usize>().ok())
                .filter(|i| *i < REFRESH.len())
                .unwrap_or(1),
            provider: f
                .next()
                .and_then(|x| x.parse::<usize>().ok())
                .filter(|i| *i < crate::search::PROVIDERS.len())
                .unwrap_or(0),
        };
        for row in lines {
            if let Some((snippet, key, name, value)) = Self::decode_row(row) {
                let _ = out.update(snippet, None, name, key, &value);
            }
        }
        out
    }
    fn decode_row(row: &str) -> Option<(bool, &str, &str, String)> {
        let mut parts = row.splitn(4, '\t');
        if let (Some(tag @ ("link" | "snippet")), Some(key), Some(name), Some(raw)) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        {
            let mut chars = raw.chars();
            let mut value = String::new();
            while let Some(c) = chars.next() {
                value.push(if c == '\\' {
                    match chars.next() {
                        Some('n') => '\n',
                        Some('r') => '\r',
                        Some('t') => '\t',
                        Some(c) => c,
                        None => '\\',
                    }
                } else {
                    c
                });
            }
            Some((tag == "snippet", key, name, value))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn backup_keeps_the_collections_separate() {
        let mut lib = Library::default();
        lib.update(true, None, "Reply", "ok", "Hi!\r\n{date}\t\\")
            .unwrap();
        let mut other = Library::default();
        let saved = lib.export(true);
        assert!(!saved.contains("github.com"));
        assert!(!lib.export(false).contains("Reply"));
        assert!(other.import(false, &saved).is_err());
        assert!(other.import(true, &format!("{saved}invalid")).is_err());
        assert!(other.snippets.is_empty());
        assert_eq!(other.import(true, &saved), Ok(1));
        assert_eq!(other.import(true, &saved), Ok(0));
        assert_eq!(other, lib);
        let bad = "kite-quicklinks-v1\nlink\tbad\tBad\tfile:///bad";
        assert!(lib.import(false, bad).is_err());
        assert_eq!(lib, other);
    }
    #[test]
    fn quicklink_arguments_are_data() {
        let lib = Library::default();
        assert_eq!(lib.quick(" GH  C++ /# ").unwrap().target, "gh");
        assert_eq!(
            lib.links[0].link("C++ &/雪").unwrap(),
            "https://github.com/search?q=C%2B%2B%20%26%2F%E9%9B%AA"
        );
        assert!(lib.links[0].link(" ").is_none());
        assert!(lib.quick("github").is_none());
        assert!(lib.quick("yt music").is_some());
    }
    #[test]
    fn reject_unsafe_and_duplicate_templates() {
        let mut lib = Library::default();
        for value in [
            "file:///C:/a",
            "cmd.exe",
            "javascript:alert(1)",
            "http:///test",
            "https://{query}/",
            "https://example.com@elsewhere.com/q",
            "https://a/?s={x}",
            "https://a/?s=bad input",
        ] {
            assert!(
                lib.update(false, None, "Bad", "x", value).is_err(),
                "{value}"
            );
        }
        assert!(
            lib.update(false, None, "Duplicate", "GH", "https://a.com")
                .is_err()
        );
        lib.update(false, None, "Inbox", "mail", "https://example.org/")
            .unwrap();
        assert!(lib.quick("mail me").is_none());
        assert_eq!(
            lib.links.last().unwrap().link("").unwrap(),
            "https://example.org/"
        );
    }
    #[test]
    fn roundtrip_multiline_and_removal() {
        let mut lib = Library {
            web: false,
            expand: true,
            accent: 3,
            ..Default::default()
        };
        lib.links.clear();
        lib.update(
            true,
            None,
            "Hello",
            ";Sig",
            "C:\\tmp\t“Hi”\r\n{date} {time}",
        )
        .unwrap();
        let copy = Library::parse(&lib.encode());
        assert_eq!(lib, copy);
        assert_eq!(
            copy.snippet("SIG").unwrap().expand("2026-12-30", "11:42"),
            "C:\\tmp\t“Hi”\r\n2026-12-30 11:42"
        );
        assert!(lib.update(true, None, "Bad", "sig", "test").is_err());
        assert_eq!(Library::filter(&lib.index(true), ";si")[0].target, "sig");
        assert!(Library::parse(&lib.encode()).links.is_empty());
    }
}
