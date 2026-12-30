use crate::search::{History, Usage};
use crate::shortcuts::{Binding, Bindings};
use std::{
    fs,
    io::{self, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::{Path, PathBuf},
};

pub fn file(name: &str) -> PathBuf {
    gtk::glib::user_config_dir().join("kite").join(name)
}

pub fn save(name: &str, data: String) -> io::Result<()> {
    replace(&file(name), data.as_bytes())
}

fn replace(path: &Path, data: &[u8]) -> io::Result<()> {
    let dir = path.parent().unwrap();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut stream = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)?;
    let result = stream.write_all(data).and_then(|_| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

#[derive(Default)]
pub struct Preferences {
    pub history: History,
    pub bindings: Bindings,
}

impl Preferences {
    pub fn load() -> Self {
        Self::parse(&fs::read_to_string(file("preferences.tsv")).unwrap_or_default())
    }

    fn parse(text: &str) -> Self {
        let mut prefs = Self::default();
        for line in text.lines() {
            let fields = line.split('\t').collect::<Vec<_>>();
            match fields.as_slice() {
                ["used", id, pin, count, last] if !id.is_empty() => {
                    if let (Ok(count), Ok(last)) = (count.parse(), last.parse()) {
                        prefs.history.insert(
                            (*id).into(),
                            Usage {
                                pinned: *pin == "1",
                                count,
                                last,
                            },
                        );
                    }
                }
                ["alias", id, names] if !id.is_empty() => {
                    if let Ok(b) = Binding::parse(names, None)
                        && !b.empty()
                        && b.conflict(&prefs.bindings, id).is_none()
                    {
                        prefs.bindings.insert((*id).into(), b.into());
                    }
                }
                _ => {}
            }
        }
        prefs
    }

    fn encode(&self) -> String {
        use std::fmt::Write;
        let mut out = String::new();
        for (id, u) in &self.history {
            if !id.chars().any(char::is_control) && (u.pinned || u.count > 0) {
                let _ = writeln!(
                    out,
                    "used\t{id}\t{}\t{}\t{}",
                    u.pinned as u8, u.count, u.last
                );
            }
        }
        for (id, b) in &self.bindings {
            if !id.chars().any(char::is_control) {
                let _ = writeln!(out, "alias\t{id}\t{}", b.aliases.join(","));
            }
        }
        out
    }
    pub fn save(&self) -> io::Result<()> {
        save("preferences.tsv", self.encode())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_and_malformed_rows() {
        let p = Preferences::parse(
            "used\tdev.test.desktop\t1\t23\t900\nalias\tdev.test.desktop\ted,code\nused\tbad\t1\tno\t42\nalias\tduplicate\tcode",
        );
        let saved = Preferences::parse(&p.encode());
        assert_eq!(saved.history.len(), 1);
        assert_eq!(
            saved.history["dev.test.desktop"],
            Usage {
                pinned: true,
                count: 23,
                last: 900
            }
        );
        assert_eq!(saved.bindings.len(), 1);
        assert_eq!(saved.bindings["dev.test.desktop"].aliases, ["ed", "code"]);
    }

    #[test]
    fn settings_stay_private() {
        use std::os::unix::fs::PermissionsExt;
        let base = std::env::temp_dir().join(format!("kite-test-{}", std::process::id()));
        let path = base.join("test.tsv");
        replace(&path, b"one").unwrap();
        replace(&path, b"two").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"two");
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        fs::remove_file(path).unwrap();
        fs::remove_dir(base).unwrap();
    }
}
