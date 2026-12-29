use crate::{
    catalog::Apps,
    search::{History, Item, Kind, Usage},
};
use std::{
    env,
    fmt::Write,
    fs, io,
    path::{Path, PathBuf},
};

pub(crate) fn file(name: &str) -> PathBuf {
    let root = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir);
    root.join("Kite").join(name)
}

fn save(name: &str, text: String) -> io::Result<()> {
    let path = file(name);
    fs::create_dir_all(path.parent().unwrap())?;
    let temp = path.with_extension("tmp");
    fs::write(&temp, text)?;
    fs::rename(temp, path)
}

pub fn load_apps() -> Apps {
    let cache = fs::read_to_string(file("applications.tsv")).unwrap_or_default();
    cache
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .filter(|(n, t)| {
            !n.is_empty()
                && (t.starts_with(r"shell:AppsFolder\")
                    || t.starts_with("::")
                    || Path::new(t).is_absolute())
        })
        .map(|(n, t)| (n.into(), t.into()))
        .collect()
}
pub fn save_apps(apps: &Apps) {
    let mut text = String::new();
    for (n, t) in apps {
        let _ = writeln!(text, "{n}\t{t}");
    }
    let _ = save("applications.tsv", text);
}

#[derive(Default)]
pub struct Prefs {
    pub hotkey: usize,
    pub clips: bool,
    pub retention: usize,
    pub history: History,
}
impl Prefs {
    pub fn load() -> Self {
        Self::parse(&fs::read_to_string(file("preferences.tsv")).unwrap_or_default())
    }
    fn parse(data: &str) -> Self {
        let mut out = Self::default();
        let mut lines = data.lines();
        out.hotkey = lines.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        for line in lines {
            if let Some(setting) = line.strip_prefix("!clipboard\t") {
                if let Some((enabled, period)) = setting.split_once('\t') {
                    out.clips = enabled == "1";
                    out.retention = period.parse::<usize>().unwrap_or(0).min(3);
                }
                continue;
            }
            let mut parts = line.split('\t');
            let (Some(target), Some(pin), Some(count), Some(last)) =
                (parts.next(), parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            if let (Ok(count), Ok(last)) = (count.parse(), last.parse()) {
                out.history.insert(
                    target.into(),
                    Usage {
                        pinned: pin == "1",
                        count,
                        last,
                    },
                );
            }
        }
        out
    }
    fn encode(&self) -> String {
        let mut data = format!("{}\n", self.hotkey);
        let _ = writeln!(data, "!clipboard\t{}\t{}", self.clips as u8, self.retention);
        for (t, u) in &self.history {
            let _ = writeln!(data, "{t}\t{}\t{}\t{}", u.pinned as u8, u.count, u.last);
        }
        data
    }
    pub fn save(&self) -> io::Result<()> {
        save("preferences.tsv", self.encode())
    }
}

pub fn split_path(q: &str) -> Option<(String, String)> {
    let mut path = q.replace('/', r"\");
    if path == "~" {
        path.push('\\');
    }
    if let Some(tail) = path.strip_prefix(r"~\") {
        path = format!("{}\\{}", env::var("USERPROFILE").ok()?, tail);
    }
    let bytes = path.as_bytes();
    if !bytes.first()?.is_ascii_alphabetic() || !bytes[1..].starts_with(b":\\") {
        return None;
    }
    let n = path.rfind('\\')? + 1;
    Some((path[..n].to_owned(), path[n..].into()))
}

pub fn list_files(folder: &str) -> io::Result<Vec<Item>> {
    let mut out = vec![];
    for entry in fs::read_dir(folder)?.flatten().take(20000) {
        let Ok(meta) = entry.file_type() else {
            continue;
        };
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let kind = if meta.is_dir() {
            Kind::Folder
        } else {
            Kind::File
        };
        out.push(Item::new(&name, &entry.path().to_string_lossy(), kind, ""));
    }
    out.sort_by_cached_key(|i| (i.kind == Kind::File, i.name.to_lowercase()));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prefs_roundtrip() {
        let mut p = Prefs {
            hotkey: 2,
            clips: true,
            retention: 2,
            ..Default::default()
        };
        p.history.insert(
            "C:\\Apps\\é.lnk".into(),
            Usage {
                pinned: true,
                count: 3,
                last: 100,
            },
        );
        let copy = Prefs::parse(&p.encode());
        assert_eq!(copy.hotkey, 2);
        assert!(copy.clips);
        assert_eq!(copy.retention, 2);
        assert!(!Prefs::parse("0\n").clips);
        assert_eq!(copy.history, p.history);
    }
    #[test]
    fn handle_paths() {
        assert_eq!(
            split_path(r"C:\work\abc"),
            Some(("C:\\work\\".into(), "abc".into()))
        );
        assert!(split_path("https://example.org").is_none());
        assert!(split_path(r"\\server\share").is_none());
        assert!(split_path("ç").is_none());
    }
}
