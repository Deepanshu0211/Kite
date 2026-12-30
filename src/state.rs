mod bindings;
pub(crate) mod settings;
mod tools;
mod workers;
mod workflows;
const EXPIRE: usize = 3;
use crate::{
    native::*,
    paint::{self, Canvas, ROWS},
    *,
};
use kite::{
    catalog::{self, Apps},
    math,
    search::{self, Item, Kind, Scope},
    shortcuts::{Chord, PRESETS},
    storage::{self, Prefs},
};
use kite::{clipboard::Clips, exclusions::Exclusions};
use std::{
    collections::HashMap,
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::{SystemTime, UNIX_EPOCH},
};
use windows_sys::Win32::UI::{
    Controls::{EM_SETLIMITTEXT, EM_SETSEL},
    Shell::{NIM_ADD, NIM_DELETE, NIM_MODIFY},
};

pub const DATA: u32 = WM_APP + 2;
pub const OPEN: u32 = WM_APP + 3;
pub const BLUR: u32 = WM_APP + 4;
pub const CHANGE: u32 = WM_APP + 5;
const TOAST: usize = 1;
const RESCAN: usize = 2;

#[derive(Clone, Copy, PartialEq, Default)]
pub enum View {
    #[default]
    Main,
    Hotkeys,
    Editor,
    Manage,
    Help,
    Privacy,
}
#[derive(Clone, Copy)]
pub enum Action {
    Open,
    Pin,
    Copy,
    Web,
    Help,
    Hotkey,
    Edit,
    Privacy,
    Remove,
    Parent,
    Exclude,
    Clear,
    Customize,
}
impl Action {
    pub fn label(self, item: Option<&Item>) -> &'static str {
        match self {
            Self::Customize => "Edit in Settings",
            Self::Edit => "Hotkeys & Aliases",
            Self::Privacy => "Clipboard Settings",
            Self::Remove => "Delete Entry",
            Self::Clear => "Clear History…",
            Self::Parent => "Open Parent Folder",
            Self::Exclude => "Exclude Folder",
            Self::Open => item.map_or("Open", Item::verb),
            Self::Pin => {
                if item.is_some_and(|a| a.usage.pinned) {
                    "Unpin"
                } else {
                    "Pin to Top"
                }
            }
            Self::Copy => match item.map(|i| i.kind) {
                Some(Kind::Folder | Kind::File)
                    if item.is_some_and(|i| !i.target.starts_with("shell:")) =>
                {
                    "Copy Path"
                }
                Some(Kind::Quicklink | Kind::Url | Kind::Web) => "Copy URL",
                Some(Kind::Snippet) => "Copy Snippet",
                _ => "Copy Name",
            },
            Self::Web => "Search the Web",
            Self::Help => "Keyboard Shortcuts",
            Self::Hotkey => "Kite Settings",
        }
    }
    pub fn shortcut(self) -> &'static str {
        match self {
            Self::Privacy => "Ctrl  Shift  H",
            Self::Remove => "Delete",
            Self::Clear => "",
            Self::Parent => "Ctrl  O",
            Self::Exclude => "",
            Self::Open => "Enter",
            Self::Pin => "Ctrl  P",
            Self::Copy => "Ctrl  Shift  C",
            Self::Web => "Ctrl  Enter",
            Self::Help => "Ctrl  /",
            Self::Customize => "Ctrl  E",
            Self::Hotkey => "Ctrl  ,",
            Self::Edit => "Ctrl  E",
        }
    }
}
enum Event {
    Apps(Apps, Option<catalog::changes::Stamp>),
    Unchanged,
    RefreshFailed,
    Indexed(u64, Option<Vec<Item>>),
    Copied(u64, String),
    Icon(String, Option<Icon>),
    Files(String, Result<Vec<Item>, String>),
    Launched(Item, bool),
}
#[derive(Clone)]
struct Mail {
    tx: Sender<Event>,
    hwnd: usize,
}
impl Mail {
    fn post(&self, event: Event) {
        if self.tx.send(event).is_ok() {
            unsafe {
                PostMessageW(self.hwnd as HWND, DATA, 0, 0);
            }
        }
    }
}

pub struct App {
    pub hwnd: HWND,
    pub edit: HWND,
    pub logo: HICON,
    pub canvas: Canvas,
    flow: workflows::Workflows,
    pub panel: Option<Box<settings::Panel>>,
    pub icons: HashMap<String, Option<Icon>>,
    pub query: String,
    pub scope: Scope,
    pub view: View,
    pub selected: usize,
    pub start: usize,
    pub rows: Vec<Item>,
    pub notice: String,
    pub menu: Option<usize>,
    pub hover: Option<usize>,
    pub key: Option<Chord>,
    pub draft: bindings::Draft,
    registered: HashMap<usize, usize>,
    #[cfg(test)]
    fail_save: bool,
    pub folder: Option<String>,
    pub file_status: String,
    pub refreshing: bool,
    source: Apps,
    snapshot: Option<catalog::changes::Stamp>,
    pub lookup: workers::Lookup,
    filters: Exclusions,
    indexed: Vec<Item>,
    pub clips: Clips,
    reader: Option<workers::Reader>,
    clip_epoch: u64,
    confirm_clear: bool,
    index: Vec<Item>,
    files: Vec<Item>,
    prefs: Prefs,
    mail: Mail,
    rx: Receiver<Event>,
    icon_tx: Option<Sender<String>>,
    refresh_notice: bool,
    taskbar_created: u32,
}

impl App {
    pub fn new(hwnd: HWND, edit: HWND, logo: HICON) -> Self {
        let (tx, rx) = mpsc::channel();
        let mail = Mail {
            tx,
            hwnd: hwnd as usize,
        };
        let prefs = if cfg!(test) {
            Prefs::default()
        } else {
            Prefs::load()
        };
        let lib = if cfg!(test) {
            kite::library::Library::default()
        } else {
            kite::library::Library::load()
        };
        let (source, snapshot) = storage::load_apps();
        let index = search::catalog(&source, &prefs.history);
        let key = [prefs.hotkey, PRESETS[1], PRESETS[2], PRESETS[5]]
            .into_iter()
            .find(|&i| !prefs.bindings.values().any(|b| b.chord == Some(i)) && register(hwnd, i));
        let taskbar_created = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) };
        let mut app = Self {
            hwnd,
            edit,
            logo,
            canvas: Canvas::new(1.0),
            flow: workflows::Workflows::new(lib),
            panel: None,
            icons: HashMap::new(),
            query: String::new(),
            view: View::Main,
            scope: Scope::All,
            selected: 0,
            start: 0,
            rows: vec![],
            notice: String::new(),
            menu: None,
            hover: None,
            key,
            draft: bindings::Draft::default(),
            registered: HashMap::new(),
            #[cfg(test)]
            fail_save: false,
            folder: None,
            file_status: String::new(),
            refreshing: false,
            source,
            snapshot,
            lookup: workers::Lookup::default(),
            filters: Exclusions::read(),
            indexed: vec![],
            clips: Clips::default(),
            reader: None,
            clip_epoch: 0,
            confirm_clear: false,
            index,
            files: vec![],
            prefs,
            mail,
            rx,
            icon_tx: None,
            refresh_notice: false,
            taskbar_created,
        };
        unsafe {
            SendMessageW(edit, EM_SETLIMITTEXT, 1024, 0);
            SetTimer(
                hwnd,
                RESCAN,
                kite::library::REFRESH[app.library().refresh] * 60 * 1000,
                None,
            );
        }
        if app.prefs.clips && !cfg!(test) && !app.set_listener(true) {
            app.prefs.clips = false;
        }
        app.apply_display();
        app.sync_bindings(None);
        app.prefix_mode(app.library().expand);
        app.notify(NIM_ADD);
        app.refresh(false);
        app
    }
    pub fn key_label(&self) -> String {
        self.key
            .map(|k| k.to_string())
            .unwrap_or_else(|| "No hotkey".into())
    }
    pub fn key_row(&self) -> usize {
        self.key.map_or(0, |k| {
            PRESETS
                .iter()
                .position(|&p| p == k)
                .unwrap_or(PRESETS.len())
        })
    }
    fn notify(&self, op: u32) {
        tray(self.hwnd, self.logo, op, &self.key_label());
    }
    fn refresh(&mut self, manual: bool) {
        self.refresh_notice |= manual;
        if manual {
            self.toast("Refreshing applications…");
        }
        if self.refreshing {
            return;
        }
        self.refreshing = true;
        let mail = self.mail.clone();
        let snapshot = self.snapshot;
        let has_previous = !self.source.is_empty();
        thread::spawn(move || {
            let token = catalog::changes::token();
            if !manual && snapshot.is_some_and(|s| s.current(token)) {
                mail.post(Event::Unchanged);
                return;
            }
            let (apps, complete) = catalog::scan();
            if !complete && has_previous {
                mail.post(Event::RefreshFailed);
                return;
            }
            let token = token.filter(|_| complete);
            if !apps.is_empty() {
                storage::save_apps(&apps, token);
            }
            mail.post(Event::Apps(
                apps,
                token.map(|token| catalog::changes::Stamp {
                    token,
                    saved: SystemTime::now(),
                }),
            ));
        });
    }
    fn receive(&mut self) {
        while let Ok(event) = self.rx.try_recv() {
            match event {
                Event::Indexed(id, rows) if self.lookup.current(id) => self.indexed_results(rows),
                Event::Copied(id, text) if self.reader.is_some() && id == self.clip_epoch => {
                    self.clips.insert(text);
                    self.refresh_clips();
                }
                Event::Indexed(..) | Event::Copied(..) => {}
                Event::RefreshFailed => {
                    self.refreshing = false;
                    self.snapshot = None;
                    if self.refresh_notice {
                        self.toast("Refresh failed. Kept the last app list.");
                    }
                    self.refresh_notice = false;
                    if let Some(p) = self.panel.as_mut() {
                        p.status = "Refresh failed. Kept the last app list.".into();
                        p.invalidate();
                    }
                }
                Event::Unchanged => {
                    self.refreshing = false;
                    if self.refresh_notice {
                        self.refresh(true)
                    }
                }
                Event::Apps(apps, snapshot) => {
                    self.refreshing = false;
                    if let Some(p) = self.panel.as_mut() {
                        if p.status.starts_with("Refreshing") {
                            p.status = format!("Found {} applications.", apps.len());
                        }
                        p.invalidate();
                    }
                    if !apps.is_empty() {
                        self.snapshot = snapshot;
                        if apps != self.source {
                            self.source = apps;
                            self.index = search::catalog(&self.source, &self.prefs.history);
                            self.sync_bindings(None);
                        }
                        if self.refresh_notice {
                            self.toast(&format!("{} applications found", self.source.len()));
                        }
                    } else {
                        self.toast("Couldn’t refresh applications");
                    }
                    self.refresh_notice = false;
                    if self.visible()
                        && self.view == View::Main
                        && self.folder.is_none()
                        && !self.is_clips()
                    {
                        self.search(true);
                    }
                }
                Event::Icon(target, icon) => {
                    if self.library().icons {
                        self.icons.insert(target, icon);
                    }
                }
                Event::Files(path, files) if self.folder.as_ref() == Some(&path) => {
                    match files {
                        Ok(items) => {
                            self.files = items;
                            self.file_status.clear();
                        }
                        Err(e) => {
                            self.files.clear();
                            self.file_status = e;
                        }
                    }
                    if self.view == View::Main {
                        self.search(false);
                    }
                }
                Event::Files(_, _) => {}
                Event::Launched(item, true) => {
                    if self.flow.lib.ranking
                        && item.pinnable()
                        && let Some(found) = self.index.iter_mut().find(|a| a.target == item.target)
                    {
                        let usage = self.prefs.history.entry(item.target.clone()).or_default();
                        usage.count = usage.count.saturating_add(1);
                        usage.last = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_millis() as u64;
                        found.usage = usage.clone();
                        self.save();
                        if self.visible()
                            && self.view == View::Main
                            && self.query.is_empty()
                            && matches!(self.scope, Scope::All | Scope::Apps)
                        {
                            self.search(true);
                        }
                    }
                }
                Event::Launched(item, false) => {
                    self.show();
                    self.toast(&format!("Couldn’t open {}", item.name));
                }
            }
        }
        self.invalidate();
    }
    fn save(&mut self) {
        if !cfg!(test) && self.prefs.save().is_err() {
            self.toast("Couldn’t save preferences");
        }
    }
    fn toast(&mut self, s: &str) {
        self.notice = s.into();
        unsafe {
            SetTimer(self.hwnd, TOAST, 2600, None);
        }
        self.invalidate();
    }
    pub fn invalidate(&self) {
        unsafe {
            InvalidateRect(self.hwnd, null(), 0);
        }
    }
    pub fn visible(&self) -> bool {
        unsafe { IsWindowVisible(self.hwnd) != 0 }
    }
    fn place_edit(&self, aliases: bool) {
        let c = &self.canvas;
        let (x, y, width) = if aliases {
            (38, 121, paint::WIDTH - 76)
        } else {
            (54, 19, paint::WIDTH - 203)
        };
        unsafe {
            SendMessageW(self.edit, WM_SETFONT, c.input as usize, 0);
            SetWindowPos(
                self.edit,
                null_mut(),
                c.px(x),
                c.px(y),
                c.px(width),
                c.px(29),
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
    pub fn show(&mut self) {
        let origin = desktop::Target::current();
        if origin.external() || !self.visible() {
            self.flow.origin = origin;
        }
        self.flow.pending = None;
        self.prefix_mode(false);
        let (scale, x, y) = position(paint::WIDTH, paint::HEIGHT, self.library().centered);
        if self.canvas.scale != scale {
            self.canvas = Canvas::new(scale);
            self.apply_display();
        }
        let c = &self.canvas;
        unsafe {
            let mut current = RECT::default();
            GetWindowRect(self.hwnd, &mut current);
            if current.left != x
                || current.top != y
                || current.right != x + c.px(paint::WIDTH)
                || current.bottom != y + c.px(paint::HEIGHT)
            {
                SetWindowPos(
                    self.hwnd,
                    HWND_TOPMOST,
                    x,
                    y,
                    c.px(paint::WIDTH),
                    c.px(paint::HEIGHT),
                    SWP_NOACTIVATE,
                );
                self.place_edit(false);
            }
        }
        self.notice.clear();
        self.reload_filters();
        self.scope = Scope::All;
        self.set_query("");
        if self.key != Some(self.prefs.hotkey) {
            self.toast("Hotkey unavailable. Press Ctrl + ,");
        } else if self
            .prefs
            .bindings
            .values()
            .filter(|b| b.chord.is_some())
            .count()
            != self.registered.len()
        {
            self.toast("Check Manage Shortcuts for inactive keys");
        }
        unsafe {
            ShowWindow(self.hwnd, SW_SHOW);
            SetForegroundWindow(self.hwnd);
            SetFocus(self.edit);
        }
    }
    fn hide(&mut self) {
        if let Some(p) = &self.panel {
            p.invalidate();
        }
        unsafe {
            ShowWindow(self.hwnd, SW_HIDE);
        }
        self.menu = None;
        self.hover = None;
        self.draft = bindings::Draft::default();
        self.reset_search();
        self.flow.windows = desktop::Windows::default();
        if self.library().expand && self.panel.is_none() {
            self.prefix_mode(true);
        }
        if self.is_clips() || self.special() {
            self.query.clear();
            unsafe {
                SetWindowTextW(self.edit, w!(""));
            }
            self.scope = Scope::All;
        }
    }
    fn toggle(&mut self) {
        if self.visible() && unsafe { GetForegroundWindow() == self.hwnd } {
            self.hide();
        } else {
            self.show();
        }
    }
    fn set_query(&mut self, q: &str) {
        if self.view == View::Editor {
            self.place_edit(false);
            self.draft = bindings::Draft::default();
        }
        self.view = View::Main;
        self.query = q.into();
        unsafe {
            if GetWindowLongW(self.edit, GWL_STYLE) as u32 & WS_VISIBLE == 0 {
                ShowWindow(self.edit, SW_SHOW);
            }
            if !q.is_empty() || GetWindowTextLengthW(self.edit) != 0 {
                SetWindowTextW(self.edit, wide(q).as_ptr());
            }
            SendMessageW(self.edit, EM_SETSEL, q.encode_utf16().count(), -1);
            if self.visible() {
                SetFocus(self.edit);
            }
        }
        self.search(false);
    }
    fn page(&mut self, view: View) {
        self.menu = None;
        self.hover = None;
        self.confirm_clear = false;
        if self.view == View::Editor {
            self.place_edit(false);
            HINT_TEXT.set(self.hint());
            unsafe {
                SetWindowTextW(self.edit, wide(&self.query).as_ptr());
            }
        }
        self.view = view;
        if view == View::Main && self.is_clips() && self.reader.is_none() {
            self.scope = Scope::All;
            self.query.clear();
            unsafe {
                SetWindowTextW(self.edit, w!(""));
            }
        }
        self.selected = if view == View::Hotkeys {
            self.key_row()
        } else {
            0
        };
        self.start = 0;
        unsafe {
            if view == View::Main {
                ShowWindow(self.edit, SW_SHOW);
                SetFocus(self.edit);
                self.search(false);
            } else {
                SetFocus(self.hwnd);
                ShowWindow(self.edit, SW_HIDE);
            }
        }
        self.invalidate();
    }
    fn search(&mut self, keep: bool) {
        let old = if keep && (self.selected != 0 || self.menu.is_some() || self.is_clips()) {
            self.current().map(|i| i.target.clone())
        } else {
            None
        };
        if !keep {
            self.lookup.cancel();
            self.indexed.clear();
            self.menu = None;
            self.start = 0;
            if self.folder.is_none() {
                self.file_status.clear();
            }
        }
        let hint = self.hint();
        if crate::HINT_TEXT.replace(hint) != hint {
            unsafe {
                InvalidateRect(self.edit, null(), 0);
            }
        }
        self.rows.clear();
        let custom = self.workflow_rows();
        let q = self.query.trim();
        if custom {
            // A scoped lookup never falls through to web or file search.
        } else if self.is_clips() {
            self.folder = None;
            self.files.clear();
            self.clips.expire(self.prefs.retention);
            self.rows = self.clips.search(q);
        } else if let Some((path, tail)) = storage::split_path(self.query.trim_start()) {
            if self.folder.as_ref() != Some(&path) {
                self.folder = Some(path.clone());
                self.files.clear();
                self.file_status = "Reading folder…".into();
                let mail = self.mail.clone();
                thread::spawn(move || {
                    let result =
                        storage::list_files(&path).map_err(|_| "Can’t read this folder".into());
                    mail.post(Event::Files(path, result));
                });
            }
            for i in search::rank(&self.files, &tail, Scope::All) {
                self.rows.push(self.files[i].clone());
            }
        } else {
            if self.folder.take().is_some() {
                self.file_status.clear();
            }
            self.files.clear();
            let files_only = self.is_files();
            if !files_only {
                if self.scope != Scope::Apps
                    && let Some(answer) = math::evaluate(q)
                {
                    self.rows
                        .push(Item::new(&answer, &answer, Kind::Answer, ""));
                }
                for i in search::rank(&self.index, q, self.scope) {
                    self.rows.push(self.index[i].clone());
                }
            }
            let web = (self.scope == Scope::All && !q.is_empty())
                .then(|| search::web(q, self.library().provider));
            let url = web.as_ref().is_some_and(|i| i.kind == Kind::Url);
            let web = web.filter(|_| url || self.library().web);
            if !keep
                && ((self.scope == Scope::All && self.library().files) || files_only)
                && !url
                && !self.rows.first().is_some_and(|i| i.kind == Kind::Answer)
                && q.chars().count() >= if files_only { 2 } else { 3 }
                && q.chars().any(char::is_alphanumeric)
            {
                self.lookup.start(&self.mail, q, &self.filters, files_only);
            }
            if files_only {
                self.rows.clone_from(&self.indexed);
            } else if self.scope == Scope::All {
                let insert = self.rows.len().min(4);
                self.rows
                    .splice(insert..insert, self.indexed.iter().take(5).cloned());
            }
            if let Some(web) = web {
                if url {
                    self.rows.insert(0, web);
                } else if !self.lookup.pending || !self.rows.is_empty() {
                    self.rows.push(web);
                }
            }
        }
        self.selected = old
            .as_ref()
            .and_then(|t| self.rows.iter().position(|i| &i.target == t))
            .unwrap_or(0);
        if keep && self.menu.is_some() && self.current().map(|i| &i.target) != old.as_ref() {
            self.menu = None;
        }
        self.hover = None;
        self.reveal();
    }
    fn reveal(&mut self) {
        self.start = self
            .start
            .min(self.selected)
            .min(self.rows.len().saturating_sub(ROWS));
        if self.selected >= self.start + ROWS {
            self.start = self.selected + 1 - ROWS;
        }
        for item in self.rows.iter().skip(self.start).take(ROWS) {
            if self.flow.lib.icons
                && item.kind == Kind::App
                && !self.icons.contains_key(&item.target)
            {
                self.icons.insert(item.target.clone(), None);
                let tx = self.icon_tx.get_or_insert_with(|| {
                    let (tx, requests) = mpsc::channel::<String>();
                    let worker = self.mail.clone();
                    thread::spawn(move || {
                        let _apt = catalog::Apartment::init();
                        while let Ok(t) = requests.recv() {
                            let icon = Icon::load(&t);
                            worker.post(Event::Icon(t, icon));
                        }
                    });
                    tx
                });
                let _ = tx.send(item.target.clone());
            }
        }
        self.invalidate();
    }
    pub fn current(&self) -> Option<&Item> {
        self.rows.get(self.selected)
    }
    pub fn actions(&self) -> Vec<Action> {
        let mut out = Vec::new();
        if let Some(i) = self.current() {
            out.push(Action::Open);
            if matches!(i.kind, Kind::Snippet | Kind::Quicklink) {
                out.extend([Action::Copy, Action::Customize]);
            } else if self.is_clips() {
                out.push(Action::Remove);
            } else {
                if i.pinnable() && self.in_catalog() {
                    out.push(Action::Pin);
                    out.push(Action::Edit);
                }
                if i.kind != Kind::Answer {
                    out.push(Action::Copy);
                }
                if self.has_file() {
                    out.push(Action::Parent);
                    if self.folder.is_none() {
                        out.push(Action::Exclude);
                    }
                } else if self.in_catalog()
                    && self.library().web
                    && !self.query.trim().is_empty()
                    && !matches!(i.kind, Kind::Web | Kind::Url)
                {
                    out.push(Action::Web);
                }
            }
        }
        if self.is_clips() {
            out.push(Action::Privacy);
            if !self.clips.is_empty() {
                out.push(Action::Clear);
            }
        }
        out.extend([Action::Help, Action::Hotkey]);
        out
    }
    fn act(&mut self, a: Action) {
        self.menu = None;
        self.invalidate();
        let item = self.current().cloned();
        match a {
            Action::Edit => self.edit_binding(),
            Action::Parent => self.open_parent(),
            Action::Exclude => self.exclude_folder(),
            Action::Privacy => self.page(View::Privacy),
            Action::Clear => {
                self.page(View::Privacy);
                self.selected = 3;
            }
            Action::Remove => self.remove_clip(),
            Action::Hotkey => self.open_settings(0),
            Action::Customize => self.customize_entry(),
            Action::Help => self.page(View::Help),
            Action::Web
                if self.library().web
                    && !self.current().is_some_and(|i| i.kind == Kind::Quicklink)
                    && !self.special()
                    && !self.is_files()
                    && !self.is_clips()
                    && self.folder.is_none()
                    && !self.query.trim().is_empty() =>
            {
                self.run(search::web(&self.query, self.library().provider))
            }
            Action::Pin if self.in_catalog() => {
                let Some(i) = item.filter(Item::pinnable) else {
                    return;
                };
                let u = self.prefs.history.entry(i.target.clone()).or_default();
                u.pinned = !u.pinned;
                let pinned = u.pinned;
                if let Some(found) = self.index.iter_mut().find(|a| a.target == i.target) {
                    found.usage.pinned = pinned;
                }
                self.save();
                self.search(true);
                self.toast(if pinned { "Pinned to top" } else { "Unpinned" });
            }
            Action::Copy if item.as_ref().is_some_and(|i| i.kind == Kind::Snippet) => {
                self.use_snippet(&item.unwrap().target, true)
            }
            Action::Copy if item.as_ref().is_some_and(|i| i.kind == Kind::Quicklink) => {
                self.use_link(item.unwrap(), true)
            }
            Action::Copy if self.is_clips() => self.copy_clip(),
            Action::Copy => {
                let Some(i) = item else { return };
                let s = if matches!(i.kind, Kind::File | Kind::Url | Kind::Web)
                    || (i.kind == Kind::Folder && !i.target.starts_with("shell:"))
                {
                    &i.target
                } else {
                    &i.name
                };
                if copy(self.hwnd, s) {
                    self.toast("Copied to clipboard");
                } else {
                    self.toast("Clipboard unavailable");
                }
            }
            Action::Open => {
                if let Some(i) = item {
                    self.run(i);
                }
            }
            _ => {}
        }
    }
    fn run(&mut self, item: Item) {
        if item.kind == Kind::Clip {
            self.copy_clip();
            return;
        }
        match item.kind {
            Kind::Window => return self.use_window(&item.target),
            Kind::Snippet => return self.use_snippet(&item.target, false),
            Kind::Quicklink => return self.use_link(item, false),
            _ => {}
        }
        match item.target.as_str() {
            ":settings" => self.open_settings(0),
            ":new-link" => self.new_entry(false),
            ":new-snippet" => self.new_entry(true),
            ":windows" => self.enter_workflow(Scope::Windows),
            ":links" => self.enter_workflow(Scope::Links),
            ":snippets" => self.enter_workflow(Scope::Snippets),
            ":find" => self.change_scope(Scope::Files),
            ":clips" => self.change_scope(Scope::Clips),
            ":privacy" => {
                self.scope = Scope::Clips;
                self.set_query("");
                self.page(View::Privacy);
            }
            ":filters" => self.edit_filters(),
            ":refresh" => self.refresh(true),
            ":browse" => self.set_query(r"~\"),
            ":bindings" => self.manage(),
            ":help" => self.page(View::Help),
            ":hotkey" => self.page(View::Hotkeys),
            ":quit" => unsafe { PostQuitMessage(0) },
            _ if item.kind == Kind::Answer => {
                if copy(self.hwnd, &item.target) {
                    self.hide();
                } else {
                    self.toast("Clipboard unavailable");
                }
            }
            _ => {
                self.hide();
                let mail = self.mail.clone();
                thread::spawn(move || {
                    let ok = launch(&item.target);
                    mail.post(Event::Launched(item, ok));
                });
            }
        }
    }
    fn activate(&mut self) {
        if let Some(n) = self.menu {
            if let Some(&action) = self.actions().get(n) {
                self.act(action);
            }
            return;
        }
        match self.view {
            View::Main => self.act(Action::Open),
            View::Help => self.page(View::Main),
            View::Privacy => self.privacy_action(),
            View::Hotkeys => self.launcher_choice(),
            View::Editor => self.save_editor(),
            View::Manage => self.edit_binding(),
        }
    }
    fn move_by(&mut self, delta: isize, wrap: bool) {
        fn step(i: usize, delta: isize, n: usize, wrap: bool) -> usize {
            if n == 0 {
                return 0;
            }
            let next = i as isize + delta;
            if wrap {
                next.rem_euclid(n as isize) as usize
            } else {
                next.clamp(0, n as isize - 1) as usize
            }
        }
        self.hover = None;
        if let Some(m) = self.menu {
            self.menu = Some(step(m, delta, self.actions().len(), wrap));
        } else if matches!(self.view, View::Main | View::Manage) {
            self.selected = step(self.selected, delta, self.rows.len(), wrap);
            self.reveal();
        } else if self.view == View::Privacy {
            self.confirm_clear = false;
            self.selected = step(self.selected, delta, self.privacy_rows().len(), wrap);
        } else if self.view == View::Hotkeys {
            self.selected = step(self.selected, delta, PRESETS.len() + 1, wrap);
        }
        self.invalidate();
    }
    fn tab(&mut self) {
        if self.view != View::Main {
            return;
        }
        if self.folder.is_some()
            || (self.has_file() && self.current().is_some_and(|i| i.kind == Kind::Folder))
        {
            if let Some(i) = self.current().filter(|i| i.kind == Kind::Folder) {
                self.set_query(&format!("{}\\", i.target));
            }
        } else {
            self.change_scope(self.scope.next());
        }
    }
    fn actions_toggle(&mut self) {
        self.menu = if self.menu.is_some() { None } else { Some(0) };
        self.invalidate();
    }
    pub fn keypress(&mut self, vk: u16) -> bool {
        if self.view == View::Editor {
            return self.editor_key(vk);
        }
        let ctrl = key_down(VK_CONTROL);
        let shift = key_down(VK_SHIFT);
        if vk == VK_ESCAPE {
            if self.menu.take().is_some() {
                self.invalidate();
            } else if self.view != View::Main {
                self.page(View::Main);
            } else {
                self.hide();
            }
            return true;
        }
        match vk {
            VK_W if ctrl => self.enter_workflow(Scope::Windows),
            VK_S if ctrl => self.enter_workflow(Scope::Snippets),
            VK_L if ctrl => self.enter_workflow(Scope::Links),
            VK_F5 if self.scope == Scope::Windows => {
                self.flow.windows = desktop::Windows::scan(self.library().minimized);
                self.search(false);
            }
            VK_N if ctrl && (self.snippet_mode() || self.scope == Scope::Links) => {
                self.new_entry(self.snippet_mode())
            }
            0x48 if ctrl && shift => self.page(View::Privacy),
            0x48 if ctrl => self.change_scope(Scope::Clips),
            0x46 if ctrl => self.change_scope(Scope::Files),
            VK_DELETE if self.is_clips() && self.view == View::Main && self.menu.is_none() => {
                self.remove_clip()
            }
            0x4f if ctrl && self.view == View::Main => self.open_parent(),
            VK_UP => self.move_by(-1, true),
            VK_DOWN => self.move_by(1, true),
            VK_PRIOR => self.move_by(-(ROWS as isize), false),
            VK_NEXT => self.move_by(ROWS as isize, false),
            VK_RETURN
                if ctrl
                    && self.view == View::Main
                    && self.current().is_some_and(|i| i.kind == Kind::Quicklink) =>
            {
                self.activate()
            }
            VK_RETURN if ctrl && self.view == View::Main => self.act(Action::Web),
            VK_RETURN => self.activate(),
            VK_TAB => self.tab(),
            VK_OEM_COMMA if ctrl => self.open_settings(0),
            VK_OEM_2 if ctrl => self.page(View::Help),
            _ if self.view != View::Main => return false,
            VK_E if ctrl
                && self
                    .current()
                    .is_some_and(|i| matches!(i.kind, Kind::Snippet | Kind::Quicklink)) =>
            {
                self.act(Action::Customize)
            }
            VK_E if ctrl => self.act(Action::Edit),
            0x4b if ctrl => self.actions_toggle(),
            0x50 if ctrl => self.act(Action::Pin),
            0x43 if ctrl && shift => self.act(Action::Copy),
            0x41 if ctrl => unsafe {
                SendMessageW(self.edit, EM_SETSEL, 0, -1);
            },
            VK_BACK if ctrl => {
                self.set_query("");
            }
            _ => return false,
        }
        true
    }
    fn mouse(&mut self, msg: u32, lp: isize) {
        let x = ((lp as i16) as f32 / self.canvas.scale) as i32;
        let y = (((lp >> 16) as i16) as f32 / self.canvas.scale) as i32;
        let click = msg == WM_LBUTTONUP || msg == WM_RBUTTONUP;
        if self.view == View::Editor {
            if msg == WM_LBUTTONUP {
                self.editor_click(x, y);
            }
            return;
        }
        if self.menu.is_some() {
            let n = self.actions().len();
            let top = paint::TOP;
            let on = (10..paint::WIDTH - 10).contains(&x)
                && (top..top + n as i32 * paint::ROW).contains(&y);
            if on {
                self.menu = Some(((y - top) / paint::ROW) as usize);
                if click {
                    self.activate();
                }
            } else if click {
                self.menu = None;
            }
            self.invalidate();
            return;
        }
        if self.view != View::Main && click && !(65..paint::FOOT).contains(&y) {
            self.page(View::Main);
            return;
        }
        if self.view == View::Help {
            return;
        }
        let idx = self.start + ((y - paint::TOP).max(0) / paint::ROW) as usize;
        let len = if self.view == View::Privacy {
            self.privacy_rows().len()
        } else if self.view == View::Hotkeys {
            PRESETS.len() + 1
        } else {
            self.rows.len()
        };
        let hit = (paint::TOP..paint::TOP + paint::ROW * ROWS as i32).contains(&y) && idx < len;
        if click {
            if hit {
                self.selected = idx;
                if msg == WM_RBUTTONUP && self.view == View::Main {
                    self.actions_toggle();
                } else {
                    self.activate();
                }
            } else if y < 65 && x >= paint::WIDTH - 146 {
                self.tab();
            } else if y < 65 {
                unsafe {
                    SetFocus(self.edit);
                }
            } else if y >= paint::FOOT {
                if x > paint::WIDTH - 154 {
                    self.actions_toggle();
                } else if x > paint::WIDTH - 322 {
                    self.activate();
                } else if x < 200 {
                    self.page(View::Help);
                }
            }
        } else {
            let next = if hit { Some(idx) } else { None };
            if self.hover != next {
                self.hover = next;
                self.invalidate();
            }
        }
    }
    pub fn event(&mut self, msg: u32, wp: usize, lp: isize) -> bool {
        match msg {
            WM_CLIPBOARDUPDATE => {
                if let Some(reader) = &self.reader {
                    reader.update(self.clip_epoch, &self.filters);
                }
            }
            WM_TIMER if wp == EXPIRE => {
                if self.clips.expire(self.prefs.retention) {
                    self.refresh_clips();
                }
            }
            WM_HOTKEY if wp == desktop::PREFIX => self.prefix_event(),
            WM_HOTKEY => self.hotkey(wp),
            WM_TIMER if wp == workflows::PASTE => self.paste_tick(),
            OPEN => self.show(),
            BLUR => {
                if self.visible() && unsafe { GetForegroundWindow() != self.hwnd } {
                    self.hide();
                }
            }
            CHANGE if self.view == View::Main => {
                let q = text(self.edit);
                if q == ";;"
                    && self.scope == Scope::Snippets
                    && self.library().expand
                    && self.flow.origin.external()
                {
                    let target = self.flow.origin;
                    if target.activate() {
                        self.hide();
                        target.semicolon();
                    }
                    return true;
                }
                if q != self.query {
                    self.query = q;
                    self.notice.clear();
                    self.search(false);
                }
            }
            DATA => self.receive(),
            WM_PAINT => self.canvas.paint(self),
            WM_TIMER if wp == TOAST => {
                self.confirm_clear = false;
                self.notice.clear();
                unsafe {
                    KillTimer(self.hwnd, TOAST);
                }
                self.invalidate();
            }
            WM_TIMER if wp == RESCAN => self.refresh(false),
            WM_MOUSEMOVE | WM_LBUTTONUP | WM_RBUTTONUP => self.mouse(msg, lp),
            WM_MOUSEWHEEL => {
                let amount = (wp >> 16) as i16;
                self.move_by(if amount > 0 { -1 } else { 1 }, false);
            }
            WM_CLOSE => self.hide(),
            TRAY_MSG => match lp as u32 {
                WM_LBUTTONUP => self.show(),
                WM_RBUTTONUP => match tray_menu(self.hwnd, &self.key_label()) {
                    1 => self.show(),
                    2 => {
                        self.show();
                        self.page(View::Hotkeys);
                    }
                    3 => {
                        self.show();
                        self.refresh(true);
                    }
                    4 => unsafe { PostQuitMessage(0) },
                    5 => self.open_settings(0),
                    _ => {}
                },
                _ => {}
            },
            m if m == self.taskbar_created && m != 0 => self.notify(NIM_ADD),
            _ => return false,
        }
        true
    }
}
impl Drop for App {
    fn drop(&mut self) {
        self.lookup.cancel();
        self.prefix_mode(false);
        self.set_listener(false);
        if let Some(i) = self.key {
            unregister(self.hwnd, i);
        }
        for &id in self.registered.keys() {
            unregister_id(self.hwnd, id);
        }
        self.notify(NIM_DELETE);
    }
}

#[cfg(test)]
impl App {
    pub(crate) fn check_most_used(&mut self) {
        self.scope = Scope::All;
        let first = Item::new("Orbit", "test:orbit", Kind::App, "");
        let second = Item::new("Sketch", "test:sketch", Kind::App, "");
        self.index.push(first.clone());
        self.index.push(second.clone());
        self.set_query("");
        for item in [first.clone(), first.clone(), second.clone()] {
            self.mail.tx.send(Event::Launched(item, true)).ok().unwrap();
        }
        self.receive();
        assert_eq!(self.current().unwrap().target, first.target);
        self.hide();
        self.show();
        assert_eq!(self.current().unwrap().target, first.target);
        assert_eq!(self.prefs.history[&first.target].count, 2);
        self.set_query("Sketch");
        assert_eq!(self.current().unwrap().target, second.target);
        self.flow.lib.ranking = false;
        self.mail
            .tx
            .send(Event::Launched(second.clone(), true))
            .ok()
            .unwrap();
        self.receive();
        assert_eq!(self.prefs.history[&second.target].count, 1);
        self.flow.lib.ranking = true;
        self.index.truncate(self.index.len() - 2);
        self.prefs.history.remove(&first.target);
        self.prefs.history.remove(&second.target);
        self.set_query("");
        println!("Successful launches, most-used ordering, reopen and opt-out passed");
    }
}
