use crate::{
    catalog::{Apps, changes::Stamp},
    search::{History, Item, Kind, Usage},
    shortcuts::{Binding, Bindings, Chord, PRESETS},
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

pub(crate) fn save(name: &str, text: String) -> io::Result<()> {
    let path = file(name);
    fs::create_dir_all(path.parent().unwrap())?;
    let temp = path.with_extension("tmp");
    fs::write(&temp, text)?;
    fs::rename(temp, path)
}

pub fn load_apps() -> (Apps, Option<Stamp>) {
    let path = file("applications.tsv");
    let cache = fs::read_to_string(&path).unwrap_or_default();
    let saved = fs::metadata(path).and_then(|m| m.modified()).ok();
    decode_apps(&cache, saved)
}
fn decode_apps(cache: &str, saved: Option<std::time::SystemTime>) -> (Apps, Option<Stamp>) {
    let rows: Apps = cache
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .filter(|(n, t)| {
            !n.is_empty()
                && (t.starts_with(r"shell:AppsFolder\")
                    || t.starts_with("::")
                    || Path::new(t).is_absolute())
        })
        .map(|(n, t)| (n.into(), t.into()))
        .collect();
    let stamp = saved.and_then(|saved| {
        let (token, n) = cache
            .lines()
            .next()?
            .strip_prefix("#catalog ")?
            .split_once(' ')?;
        if n.parse::<usize>().ok()? != rows.len() || rows.is_empty() {
            return None;
        }
        Some(Stamp {
            token: token.parse().ok()?,
            saved,
        })
    });
    (rows, stamp)
}
pub fn save_apps(apps: &Apps, token: Option<u64>) {
    let mut text = String::new();
    if let Some(token) = token {
        let _ = writeln!(text, "#catalog {token} {}", apps.len());
    }
    for (n, t) in apps {
        let _ = writeln!(text, "{n}\t{t}");
    }
    let _ = save("applications.tsv", text);
}

#[derive(Default)]
pub struct Prefs {
    pub hotkey: Chord,
    pub bindings: Bindings,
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
        out.hotkey = lines
            .next()
            .and_then(|s| {
                if let Some(id) = s.strip_prefix("!custom\t") {
                    Chord::decode(id)
                } else {
                    PRESETS.get(s.parse::<usize>().ok()?).copied()
                }
            })
            .unwrap_or_default();
        for line in lines {
            if let Some(entry) = line.strip_prefix("!bind\t") {
                let mut parts = entry.splitn(3, '\t');
                if let (Some(target), Some(id), Some(raw)) =
                    (parts.next(), parts.next(), parts.next())
                    && !target.is_empty()
                    && !out.bindings.contains_key(target)
                    && let Ok(binding) = Binding::parse(raw, Chord::decode(id))
                    && !binding.empty()
                    && binding.chord != Some(out.hotkey)
                    && binding.conflict(&out.bindings, target).is_none()
                {
                    out.bindings.insert(target.into(), binding.into());
                }
                continue;
            }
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
        let mut data = match PRESETS.iter().position(|&key| key == self.hotkey) {
            Some(i) => format!("{i}\n"),
            None => format!("!custom\t{}\n", self.hotkey.id()),
        };
        for (target, binding) in &self.bindings {
            let _ = writeln!(
                data,
                "!bind\t{target}\t{}\t{}",
                binding.chord.map_or(0, Chord::id),
                binding.aliases.join(",")
            );
        }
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
    fn only_complete_snapshots_can_skip_rediscovery() {
        let now = Some(std::time::SystemTime::now());
        let row = "Editor\tshell:AppsFolder\\Editor\n";
        assert_eq!(decode_apps(row, now).0.len(), 1);
        assert!(decode_apps(row, now).1.is_none());
        assert!(
            decode_apps(&format!("#catalog 1 2\n{row}"), now)
                .1
                .is_none()
        );
        assert!(
            decode_apps(&format!("#catalog 1 1\n{row}"), now)
                .1
                .unwrap()
                .current(Some(1))
        );
    }
    #[test]
    fn prefs_roundtrip() {
        let mut p = Prefs {
            hotkey: PRESETS[2],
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
        assert_eq!(copy.hotkey, PRESETS[2]);
        assert!(copy.clips);
        assert_eq!(copy.retention, 2);
        assert!(!Prefs::parse("0\n").clips);
        assert_eq!(copy.history, p.history);
        let apps = vec![
            ("Alpha".into(), "alpha".into()),
            ("Zulu".into(), "zulu".into()),
        ];
        p.history.insert(
            "zulu".into(),
            Usage {
                count: 11,
                last: 1,
                ..Default::default()
            },
        );
        p.history.insert(
            "alpha".into(),
            Usage {
                count: 3,
                last: 300,
                ..Default::default()
            },
        );
        let restored = Prefs::parse(&p.encode());
        let items = crate::search::catalog(&apps, &restored.history);
        let ranked = crate::search::rank(&items, "", crate::search::Scope::Apps);
        assert_eq!(items[ranked[0]].name, "Zulu");
    }
    #[test]
    fn shortcut_preferences_survive_upgrade_and_invalid_lines() {
        let mut prefs = Prefs::parse("5\n!clipboard\t1\t1\n:find\t1\t8\t123\n");
        assert_eq!(prefs.hotkey, PRESETS[5]);
        prefs.hotkey = Chord::decode("833").unwrap();
        prefs.bindings.insert(
            ":find".into(),
            Binding::parse("seek, 搜索", Some(PRESETS[1]))
                .unwrap()
                .into(),
        );
        prefs.bindings.insert(
            "editor".into(),
            Binding::parse("write", None).unwrap().into(),
        );
        let copy = Prefs::parse(&(prefs.encode() + "!bind\t:quit\t1\tSeEk\n!bind\tbad\t44\t\n"));
        assert_eq!(copy.history, prefs.history);
        assert_eq!(copy.bindings, prefs.bindings);
        assert_eq!(copy.hotkey, prefs.hotkey);
        assert!(copy.clips);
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
