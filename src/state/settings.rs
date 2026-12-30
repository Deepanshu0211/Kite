//! The settings surface is a separate top-level window, allocated on demand.
mod controls;
mod startup;
mod transfer;
use super::*;
use kite::library::{COLORS, Library, REFRESH};

pub const W: i32 = 816;
pub const H: i32 = 552;
pub const TOP: i32 = 86;
pub const STEP: i32 = 66;
pub const PAGE: usize = 6;
pub const TABS: [(&str, &str, &str); 6] = [
    ("\u{e713}", "General", "Choose how Kite starts and looks."),
    (
        "\u{e765}",
        "Shortcuts",
        "Assign hotkeys and aliases to apps and commands.",
    ),
    (
        "\u{e71b}",
        "Quicklinks",
        "Open a site by keyword or search it directly from Kite.",
    ),
    (
        "\u{e8c8}",
        "Snippets",
        "Reuse saved text by typing a semicolon and a keyword in Kite.",
    ),
    (
        "\u{e77f}",
        "Clipboard",
        "Keep copied text in memory for this session only.",
    ),
    ("\u{e721}", "Search", "Choose what appears in your results."),
];
#[derive(Clone, Copy, PartialEq)]
pub enum Hit {
    Tab(usize),
    Row(usize),
    Transfer(bool),
    Save,
    Cancel,
    Delete,
}
pub struct Panel {
    pub hwnd: HWND,
    pub canvas: Canvas,
    pub tab: usize,
    pub start: usize,
    pub selected: usize,
    pub hover: Option<Hit>,
    pub form: Option<Option<usize>>,
    pub fields: [HWND; 3],
    pub status: String,
    pub confirm: bool,
    startup: Option<bool>,
}

pub struct Row {
    pub title: String,
    pub detail: String,
    pub value: String,
    pub toggle: Option<bool>,
}
fn row(title: &str, detail: &str, value: &str) -> Row {
    Row {
        title: title.into(),
        detail: detail.into(),
        value: value.into(),
        toggle: None,
    }
}
fn toggle(title: &str, detail: &str, on: bool) -> Row {
    Row {
        toggle: Some(on),
        ..row(title, detail, "")
    }
}

impl Panel {
    fn create(logo: HICON) -> Option<Box<Self>> {
        unsafe {
            let class = w!("Kite.Settings.1");
            let instance = GetModuleHandleW(null());
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(settings_proc),
                hInstance: instance,
                hIcon: logo,
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                lpszClassName: class,
                ..Default::default()
            });
            let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
            let (scale, x, y) = position(W + 16, H + 48, true);
            let canvas = Canvas::new(scale);
            let mut rect = RECT {
                left: 0,
                top: 0,
                right: canvas.px(W),
                bottom: canvas.px(H),
            };
            AdjustWindowRectExForDpi(
                &mut rect,
                style,
                0,
                WS_EX_APPWINDOW,
                (96. * scale).round() as u32,
            );
            let hwnd = CreateWindowExW(
                WS_EX_APPWINDOW,
                class,
                w!("Kite Settings"),
                style,
                x,
                y,
                rect.right - rect.left,
                rect.bottom - rect.top,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            if hwnd.is_null() {
                return None;
            }
            for (attr, value) in [
                (DWMWA_USE_IMMERSIVE_DARK_MODE, 1u32),
                (DWMWA_CAPTION_COLOR, paint::BG),
                (DWMWA_BORDER_COLOR, paint::EDGE),
            ] {
                DwmSetWindowAttribute(hwnd, attr as u32, (&value as *const u32).cast(), 4);
            }
            let mut client = RECT::default();
            GetClientRect(hwnd, &mut client);
            SetWindowPos(
                hwnd,
                null_mut(),
                x,
                y,
                rect.right - rect.left + canvas.px(W) - client.right,
                rect.bottom - rect.top + canvas.px(H) - client.bottom,
                SWP_NOACTIVATE | SWP_NOZORDER,
            );
            Some(Box::new(Self {
                hwnd,
                canvas,
                tab: 0,
                start: 0,
                selected: 0,
                hover: None,
                form: None,
                fields: [null_mut(); 3],
                status: String::new(),
                confirm: false,
                startup: startup::status(),
            }))
        }
    }
    fn reset(&mut self, tab: usize) {
        self.tab = tab;
        self.selected = 0;
        self.start = 0;
        self.hover = None;
        self.status.clear();
        self.confirm = false;
    }
    pub(super) fn invalidate(&self) {
        unsafe {
            InvalidateRect(self.hwnd, null(), 0);
        }
    }
    fn select(&mut self, i: usize) {
        self.selected = i;
        self.start = self.start.min(i).max((i + 1).saturating_sub(PAGE));
    }
    pub fn count(&self, lib: &Library) -> usize {
        match self.tab {
            2 => 1 + lib.links.len(),
            3 => 3 + lib.snippets.len(),
            4 => 5,
            _ => 6,
        }
    }
    fn hit(&self, x: i32, y: i32) -> Option<Hit> {
        if (14..184).contains(&x) && (86..86 + TABS.len() as i32 * 44).contains(&y) {
            return Some(Hit::Tab(((y - 86) / 44) as usize));
        }
        if self.form.is_some() {
            if !(478..518).contains(&y) {
                return None;
            }
            return match x {
                226..=335 if self.form.flatten().is_some() => Some(Hit::Delete),
                562..=663 => Some(Hit::Cancel),
                676..=786 => Some(Hit::Save),
                _ => None,
            };
        }
        if matches!(self.tab, 2 | 3) && (17..48).contains(&y) {
            match x {
                609..=690 => return Some(Hit::Transfer(false)),
                698..=780 => return Some(Hit::Transfer(true)),
                _ => {}
            }
        }
        if (216..796).contains(&x) && (TOP..TOP + STEP * PAGE as i32).contains(&y) {
            return Some(Hit::Row(self.start + ((y - TOP) / STEP) as usize));
        }
        None
    }
}

unsafe extern "system" fn settings_proc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    unsafe {
        if msg == transfer::MESSAGE {
            transfer::choose(hwnd, wp != 0, lp == 3);
            return 0;
        }
        if msg == WM_COMMAND && (wp >> 16) as u32 == EN_CHANGE {
            with_app(|a| {
                if let Some(p) = a.panel.as_mut() {
                    p.status.clear();
                    p.confirm = false;
                    p.invalidate();
                }
                true
            });
            return 0;
        }
        if msg == WM_COMMAND && matches!((wp >> 16) as u32, EN_SETFOCUS | EN_KILLFOCUS) {
            InvalidateRect(hwnd, null(), 0);
            return 0;
        }
        if msg == WM_ERASEBKGND {
            return 1;
        }
        if msg == WM_CTLCOLOREDIT {
            let dc = wp as HDC;
            SetBkColor(dc, paint::BG);
            SetTextColor(dc, paint::TEXT);
            SetDCBrushColor(dc, paint::BG);
            return GetStockObject(DC_BRUSH) as isize;
        }
        if matches!(
            msg,
            WM_PAINT | WM_LBUTTONUP | WM_MOUSEMOVE | WM_MOUSEWHEEL | WM_CLOSE | WM_SETFOCUS
        ) && with_app(|a| a.panel_event(hwnd, msg, wp, lp))
        {
            return 0;
        }
        DefWindowProcW(hwnd, msg, wp, lp)
    }
}

impl App {
    pub(super) fn apply_display(&mut self) {
        let color = paint::accent(self.library().accent);
        self.canvas.accent = color;
        if let Some(p) = self.panel.as_mut() {
            p.canvas.accent = color;
            p.invalidate();
        }
    }
    pub(super) fn open_settings(&mut self, tab: usize) {
        if self.panel.is_none() {
            self.panel = Panel::create(self.logo);
        }
        if self.panel.is_none() {
            self.show();
            self.toast("Settings window unavailable");
            return;
        }
        self.hide();
        self.prefix_mode(false);
        self.apply_display();
        let p = self.panel.as_mut().unwrap();
        if p.form.is_none() {
            p.reset(tab)
        }
        unsafe {
            ShowWindow(
                p.hwnd,
                if IsIconic(p.hwnd) != 0 {
                    SW_RESTORE
                } else {
                    SW_SHOW
                },
            );
            SetForegroundWindow(p.hwnd);
            SetFocus(if p.form.is_some() {
                p.fields[0]
            } else {
                p.hwnd
            });
        }
        p.invalidate();
    }
    fn close_panel(&mut self) {
        if let Some(p) = self.panel.take() {
            unsafe {
                DestroyWindow(p.hwnd);
            }
        }
        if !self.visible() && self.library().expand {
            self.prefix_mode(true);
        }
    }
    fn store_library(&mut self, next: Library) -> bool {
        if !cfg!(test) && next.save().is_err() {
            self.panel.as_mut().unwrap().status = "Could not save changes.".into();
            return false;
        }
        if self.flow.lib.links != next.links {
            self.flow.links = next.index(false)
        }
        if self.flow.lib.snippets != next.snippets {
            self.flow.snippets = next.index(true)
        }
        if self.flow.lib.refresh != next.refresh {
            unsafe {
                SetTimer(self.hwnd, RESCAN, REFRESH[next.refresh] * 60 * 1000, None);
            }
        }
        if self.flow.lib.ranking != next.ranking {
            self.index = search::catalog(&self.source, &self.prefs.history);
        }
        self.flow.lib = next;
        self.sync_bindings(None);
        self.apply_display();
        if self.visible() && self.view == View::Main {
            self.search(false)
        }
        true
    }
    pub fn panel_rows(&self, p: &Panel) -> Vec<Row> {
        let l = self.library();
        match p.tab {
            0 => vec![
                row(
                    "Open Kite",
                    "Change the global launcher shortcut",
                    &self.key_label(),
                ),
                p.startup.map_or_else(
                    || {
                        row(
                            "Start at sign-in",
                            "Check the Kite link in your Startup folder",
                            "Unavailable",
                        )
                    },
                    |on| toggle("Start at sign-in", "Run quietly in the system tray", on),
                ),
                row(
                    "Accent color",
                    "Highlights, switches and active controls",
                    COLORS[l.accent],
                ),
                row(
                    "Launcher position",
                    "On the display under your pointer",
                    if l.centered { "Center" } else { "Above center" },
                ),
                toggle(
                    "Application icons",
                    "Show app icons alongside results",
                    l.icons,
                ),
                row(
                    "Refresh applications",
                    "Check for new or removed apps",
                    &format!("{} min", REFRESH[l.refresh]),
                ),
            ],
            1 => vec![
                row(
                    "Hotkeys and aliases",
                    "Review or edit existing assignments",
                    &format!("{} saved", self.prefs.bindings.len()),
                ),
                row(
                    "Assign a shortcut",
                    "Select an app or command, then press Ctrl + E",
                    "Search",
                ),
                row(
                    "Switch windows",
                    "Search the titles of open windows",
                    "Ctrl + W",
                ),
                row("Quicklinks", "Browse and run saved URLs", "Ctrl + L"),
                row("Snippets", "Search and insert saved text", "Ctrl + S"),
                row("Keyboard guide", "View shortcuts inside Kite", "Ctrl + /"),
            ],
            2 | 3 => {
                let snippet = p.tab == 3;
                let mut rows = if snippet {
                    vec![
                        row("New snippet", "Give reusable text a short keyword", "Add"),
                        toggle(
                            "Paste on selection",
                            "Turn off to copy without pasting",
                            l.paste,
                        ),
                        toggle(
                            "Use ; outside Kite",
                            "Reserves the ; key while Settings is closed. Type ;; for a literal ;",
                            l.expand,
                        ),
                    ]
                } else {
                    vec![row(
                        "New quicklink",
                        "Add a URL or a template with {query}",
                        "Add",
                    )]
                };
                let skip = p.start.saturating_sub(rows.len());
                rows.drain(..p.start.min(rows.len()));
                for entry in l.entries(snippet).iter().skip(skip).take(PAGE - rows.len()) {
                    let detail = if snippet {
                        format!(";{}", entry.key)
                    } else {
                        format!(
                            "{}   ·   {}",
                            entry.key,
                            entry
                                .value
                                .split('/')
                                .nth(2)
                                .unwrap_or("")
                                .split(['?', '#'])
                                .next()
                                .unwrap_or("")
                        )
                    };
                    rows.push(row(&entry.name, &detail, "Edit"));
                }
                rows
            }
            4 => vec![
                toggle(
                    "Save copied text",
                    "Turning this off clears all entries",
                    self.reader.is_some(),
                ),
                row(
                    "Keep entries for",
                    "Automatically forget older copies",
                    self.privacy_rows()[1].1,
                ),
                row(
                    "Excluded apps and folders",
                    "Edit the local exclusions file",
                    "Edit",
                ),
                row(
                    "Clear history",
                    "Remove all entries from Kite",
                    if p.confirm { "Confirm" } else { "Clear" },
                ),
                row(
                    "Clipboard history",
                    "Search and reuse a recent copy",
                    "Ctrl + H",
                ),
            ],
            _ => vec![
                toggle(
                    "Indexed files",
                    "Show file matches in All. Ctrl + F always works.",
                    l.files,
                ),
                row(
                    "Web search",
                    "Choose a provider or turn off web results",
                    if l.web {
                        search::PROVIDERS[l.provider].0
                    } else {
                        "Off"
                    },
                ),
                toggle(
                    "Minimized windows",
                    "Include minimized apps in the window switcher",
                    l.minimized,
                ),
                toggle(
                    "Learn from launches",
                    "Use local frequency and recency to rank results",
                    l.ranking,
                ),
                row(
                    "Excluded folders",
                    "Edit excluded paths and clipboard apps",
                    "Edit",
                ),
                row(
                    "Refresh applications",
                    "Scan for newly installed apps now",
                    "Refresh",
                ),
            ],
        }
    }
    fn panel_action(&mut self, hit: Hit) {
        let Some(p) = self.panel.as_mut() else { return };
        let confirm = std::mem::take(&mut p.confirm);
        p.status.clear();
        match hit {
            Hit::Transfer(export) => unsafe {
                PostMessageW(p.hwnd, transfer::MESSAGE, export as usize, p.tab as isize);
            },
            Hit::Save => self.save_form(false),
            Hit::Delete if confirm => self.save_form(true),
            Hit::Delete => {
                p.confirm = true;
                p.status = "Select Delete again to confirm.".into();
            }
            Hit::Cancel => p.cancel(),
            Hit::Tab(tab) => {
                if p.form.is_some() {
                    p.status = "Save or cancel the open edit before switching sections.".into();
                } else {
                    p.reset(tab)
                }
            }
            Hit::Row(i) => {
                if i >= p.count(&self.flow.lib) {
                    return;
                }
                p.select(i);
                let mut l = self.flow.lib.clone();
                match (p.tab, i) {
                    (0, 0) => {
                        self.show();
                        self.page(View::Hotkeys);
                    }
                    (0, 1) => {
                        if let Some(on) = startup::toggle() {
                            p.startup = Some(on)
                        } else {
                            p.status = "Could not update the startup shortcut.".into()
                        }
                    }
                    (0, 2) => l.accent = (l.accent + 1) % COLORS.len(),
                    (0, 3) => l.centered = !l.centered,
                    (0, 4) => {
                        l.icons = !l.icons;
                        if !l.icons {
                            self.icons.clear();
                        }
                    }
                    (0, 5) => l.refresh = (l.refresh + 1) % REFRESH.len(),
                    (1, 0) => {
                        self.show();
                        self.manage();
                    }
                    (1, 1) => {
                        self.show();
                        self.toast("Select a result and press Ctrl + E");
                    }
                    (1, 2..=4) => {
                        let target = [":windows", ":links", ":snippets"][i - 2];
                        self.show();
                        self.change_scope(Scope::Tools);
                        if let Some(item) = self
                            .index
                            .iter()
                            .find(|item| item.target == target)
                            .cloned()
                        {
                            self.set_query(&item.name);
                            if let Some(index) = self.rows.iter().position(|v| v.target == target) {
                                self.selected = index;
                                self.edit_binding();
                            }
                        }
                    }
                    (1, 5) => {
                        self.show();
                        self.page(View::Help);
                    }
                    (2 | 3, 0) => p.begin(None, &l),
                    (3, 1) => l.paste = !l.paste,
                    (3, 2) => {
                        if !l.expand {
                            if !desktop::prefix(self.hwnd, true) {
                                p.status =
                                    "The ; key is unavailable on this keyboard or already in use."
                                        .into();
                                p.invalidate();
                                return;
                            }
                            desktop::prefix(self.hwnd, false);
                        }
                        l.expand = !l.expand;
                    }
                    (2, _) => p.begin(Some(i - 1), &l),
                    (3, _) => p.begin(Some(i - 3), &l),
                    (4, 3) if !confirm => {
                        p.confirm = true;
                        p.status = "Select Clear again to confirm.".into();
                    }
                    (4, 4) if self.reader.is_none() => {
                        p.status = "Enable Save copied text first.".into()
                    }
                    (4, 4) => {
                        self.show();
                        self.change_scope(Scope::Clips);
                    }
                    (4, _) => {
                        self.selected = i;
                        self.confirm_clear = confirm;
                        self.notice.clear();
                        self.privacy_action();
                        self.panel.as_mut().unwrap().status = self.notice.clone();
                    }
                    (5, 0) => l.files = !l.files,
                    (5, 1) => {
                        if !l.web {
                            l.provider = 0;
                            l.web = true;
                        } else if l.provider + 1 == search::PROVIDERS.len() {
                            l.web = false
                        } else {
                            l.provider += 1
                        }
                    }
                    (5, 2) => l.minimized = !l.minimized,
                    (5, 3) => l.ranking = !l.ranking,
                    (5, 4) => self.edit_filters(),
                    (5, 5) => {
                        p.status = "Refreshing applications…".into();
                        self.refresh(false);
                    }
                    _ => {}
                }
                if l != self.flow.lib {
                    self.store_library(l);
                }
            }
        }
        if let Some(p) = &self.panel {
            p.invalidate();
        }
    }
}

#[cfg(test)]
impl App {
    pub(crate) fn check_workflows(&mut self) {
        self.change_scope(Scope::All);
        self.set_query("gh Rust & Windows");
        assert!(!self.lookup.pending && self.current().unwrap().kind == Kind::Quicklink);
        assert!(
            self.link_url("gh")
                .unwrap()
                .ends_with("Rust%20%26%20Windows")
        );
        self.enter_workflow(Scope::Links);
        self.canvas.preview(self, "quicklinks");
        self.set_query("gh");
        self.activate();
        assert_eq!(self.query, "gh ");
        self.enter_workflow(Scope::Windows);
        assert!(
            self.rows.iter().all(|i| i.kind == Kind::Window
                && self.flow.windows.target(&i.target).unwrap().external())
        );
        if let Ok(name) = std::env::var("KITE_TEST_WINDOW") {
            let fixture = self
                .rows
                .iter()
                .find(|r| r.name == name)
                .expect("external test window");
            let id = fixture.target.clone();
            let target = self.flow.windows.target(&id).unwrap();
            self.use_window(&id);
            assert!(!self.visible());
            for _ in 0..50 {
                if desktop::Target::current() == target {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            assert!(desktop::Target::current() == target);
            self.show();
            assert!(self.flow.origin == target);
            self.enter_workflow(Scope::Windows);
            println!("External test window activated and original target detected");
        }
        // Only fictitious titles are permitted in previews.
        self.flow.windows.items = [
            "Kite - Visual Studio Code",
            "Release checklist - Notepad",
            "Documents - File Explorer",
            "Rust documentation - Microsoft Edge",
            "Weekly planning - Calendar",
        ]
        .iter()
        .enumerate()
        .map(|(i, t)| Item::new(t, &i.to_string(), Kind::Window, ""))
        .collect();
        self.set_query("");
        self.canvas.preview(self, "switcher");
        self.set_query("notepad");
        assert_eq!(self.rows.len(), 1);
        assert!(!self.lookup.pending);
        self.open_settings(0);
        let p = self.panel.as_ref().unwrap();
        let hwnd = p.hwnd;
        assert_ne!(hwnd, self.hwnd);
        assert!(!self.visible() && unsafe { IsWindowVisible(hwnd) } != 0);
        p.canvas.preview(self, "settings");
        self.panel_action(Hit::Row(2));
        assert_eq!(self.canvas.accent, paint::accent(1));
        self.panel_action(Hit::Tab(5));
        for _ in search::PROVIDERS {
            self.panel_action(Hit::Row(1));
        }
        self.panel_action(Hit::Row(0));
        self.show();
        self.set_query("kite-no-such-item");
        assert!(!self.lookup.pending && self.rows.is_empty());
        self.new_entry(true);
        let fields = self.panel.as_ref().unwrap().fields;
        assert!(fields.iter().all(|f| !f.is_null()));
        self.panel_action(Hit::Save);
        assert!(!self.panel.as_ref().unwrap().status.is_empty());
        self.panel_action(Hit::Cancel);
        self.panel_action(Hit::Row(0));
        let fields = self.panel.as_ref().unwrap().fields;
        for (hwnd, value) in fields.into_iter().zip([
            "Email signature",
            "sig",
            "Thanks,\r\nAlex\r\nProduct Design  |  {date}",
        ]) {
            unsafe {
                SetWindowTextW(hwnd, wide(value).as_ptr());
            }
        }
        let p = self.panel.as_ref().unwrap();
        p.canvas.preview(self, "settings-snippet");
        self.panel_action(Hit::Save);
        assert_eq!(self.library().snippets.len(), 1);
        self.show();
        self.set_query(";sig");
        assert_eq!(self.current().unwrap().name, "Email signature");
        assert!(!self.lookup.pending);
        self.canvas.preview(self, "snippets");
        self.customize_entry();
        assert_eq!(self.panel.as_ref().unwrap().form, Some(Some(0)));
        self.panel_action(Hit::Delete);
        assert_eq!(self.library().snippets.len(), 1);
        self.panel_action(Hit::Delete);
        assert!(self.library().snippets.is_empty());
        self.new_entry(false);
        self.panel_action(Hit::Cancel);
        self.panel
            .as_ref()
            .unwrap()
            .canvas
            .preview(self, "settings-links");
        self.panel_action(Hit::Row(1));
        self.panel_action(Hit::Save);
        assert_eq!(self.library().links.len(), 3);
        self.panel_action(Hit::Tab(1));
        self.panel_action(Hit::Row(2));
        assert!(self.view == View::Editor && self.draft.target.as_deref() == Some(":windows"));
        self.hide();
        self.close_panel();
        assert!(self.panel.is_none() && unsafe { IsWindow(hwnd) } == 0);
    }
}
