//! Optional user filters. No filesystem access on the input or painting path.
use crate::storage::file;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
const TEMPLATE: &str = "# Kite exclusions. Save, then reopen Kite to apply changes.\r\n# One local folder path or executable name per line, for example\r\n# folder=C:\\Private\r\n# app=example.exe\r\n";
const PROTECTED: &[&str] = &[
    "1password",
    "1password-helper",
    "bitwarden",
    "keepass",
    "keepassxc",
    "dashlane",
    "enpass",
    "lastpass",
    "protonpass",
    "proton pass",
    "keeper",
    "nordpass",
    "credentialuibroker",
];
#[derive(Default, Clone, PartialEq, Debug)]
pub struct Exclusions {
    folders: Vec<String>,
    apps: Vec<String>,
}
impl Exclusions {
    pub fn read() -> Self {
        Self::parse(&fs::read_to_string(file("exclusions.txt")).unwrap_or_default())
    }
    fn parse(text: &str) -> Self {
        let mut out = Self::default();
        for line in text.trim_start_matches('\u{feff}').lines() {
            let Some((name, value)) = line.trim().split_once('=') else {
                continue;
            };
            let value = value
                .trim()
                .trim_matches('"')
                .to_lowercase()
                .replace('/', r"\");
            if value.is_empty() {
                continue;
            }
            match name.trim().to_lowercase().as_str() {
                "app" => out.apps.push(value.trim_end_matches(".exe").to_owned()),
                "folder" if Path::new(&value).is_absolute() => {
                    out.folders.push(value.trim_end_matches('\\').into())
                }
                _ => {}
            }
        }
        out
    }
    pub fn blocked_app(&self, exe: &str) -> bool {
        let lower = exe.to_lowercase();
        let name = lower.trim_end_matches(".exe");
        PROTECTED.contains(&name) || self.apps.iter().any(|a| a == name)
    }
    pub fn blocked_path(&self, path: &str) -> bool {
        let lower = path.to_lowercase().replace('/', r"\");
        lower.split('\\').any(|part| {
            matches!(
                part,
                ".git" | "node_modules" | "appdata" | "$recycle.bin" | "system volume information"
            )
        }) || self
            .folders
            .iter()
            .any(|p| lower == *p || lower.strip_prefix(p).is_some_and(|s| s.starts_with('\\')))
    }
    pub fn edit_path() -> io::Result<PathBuf> {
        let p = file("exclusions.txt");
        fs::create_dir_all(p.parent().unwrap())?;
        match fs::File::create_new(&p) {
            Ok(mut f) => f.write_all(TEMPLATE.as_bytes())?,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
        Ok(p)
    }
    pub fn exclude(&mut self, path: &Path) -> io::Result<()> {
        if !path.is_absolute() || path.parent().is_none() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let p = Self::edit_path()?;
        let mut dest = fs::OpenOptions::new().append(true).open(p)?;
        write!(dest, "\r\nfolder={}\r\n", path.display())?;
        *self = Self::read();
        Ok(())
    }
}
#[test]
fn match_whole_folders_and_apps() {
    let f = Exclusions::parse("folder=C:/Notes/\napp=Secure.exe");
    assert!(f.blocked_path(r"c:\Notes\foo.txt"));
    assert!(!f.blocked_path(r"C:\Notes-old\foo.txt"));
    assert!(f.blocked_path(r"C:\src\.git\config"));
    assert!(f.blocked_app("SECURE.exe") && f.blocked_app("KeePassXC.exe"));
    assert!(!f.blocked_app("notepad.exe"));
}
