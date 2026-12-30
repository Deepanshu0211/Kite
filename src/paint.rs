//! Immediate-mode GDI drawing over a double buffer. Layout is in 96-DPI units.
mod settings;
use super::*;
use crate::{native::wide, state::View};
use kite::{search::Kind, shortcuts::PRESETS};

pub const WIDTH: i32 = 656;
pub const HEIGHT: i32 = 456;
pub const ROWS: usize = 7;
pub const TOP: i32 = 96;
pub const ROW: i32 = 44;
pub const FOOT: i32 = 410;
const fn rgb(hex: u32) -> u32 {
    ((hex & 0xff) << 16) | (hex & 0xff00) | ((hex >> 16) & 0xff)
}
pub const BG: u32 = rgb(0x121214);
pub const TEXT: u32 = rgb(0xf4f4f6);
pub const HINT: u32 = rgb(0x97979f);
pub const EDGE: u32 = rgb(0x404044);
const SUB: u32 = rgb(0xb1b1ba);
const LINE: u32 = rgb(0x29292c);
const SELECTED: u32 = rgb(0x2b2b2e);
const HOVER: u32 = rgb(0x202023);
const CHIP: u32 = rgb(0x303034);
const ACCENT: u32 = rgb(0xff8977);
const FONT: &str = "Segoe UI Variable Text";
const ICON: &str = "Segoe Fluent Icons";

pub fn accent(index: usize) -> u32 {
    [
        ACCENT,
        rgb(0x80c5ff),
        rgb(0x7ce4bc),
        rgb(0xc8aaff),
        rgb(0xf6ca70),
    ][index]
}
pub struct Canvas {
    pub accent: u32,
    pub scale: f32,
    pub input: HFONT,
    pub normal: HFONT,
    bold: HFONT,
    meta: HFONT,
    small: HFONT,
    key: HFONT,
    glyph: HFONT,
    mini: HFONT,
}
impl Canvas {
    pub fn new(scale: f32) -> Self {
        let font = |name: &str, size: i32, weight: i32| unsafe {
            CreateFontW(
                -((size as f32 * scale).round() as i32),
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                DEFAULT_CHARSET as u32,
                0,
                0,
                ANTIALIASED_QUALITY as u32,
                0,
                wide(name).as_ptr(),
            )
        };
        Self {
            scale,
            accent: ACCENT,
            input: font(FONT, 19, 400),
            normal: font(FONT, 16, 400),
            bold: font(FONT, 16, 600),
            meta: font(FONT, 14, 400),
            small: font(FONT, 13, 500),
            key: font(FONT, 12, 500),
            glyph: font(ICON, 19, 400),
            mini: font(ICON, 13, 400),
        }
    }
    pub fn px(&self, v: i32) -> i32 {
        (v as f32 * self.scale).round() as i32
    }
    #[cfg(test)]
    pub fn preview(&self, app: &App, name: &str) {
        let Some(folder) = std::env::var_os("KITE_PREVIEW_DIR") else {
            return;
        };
        unsafe {
            let panel = name.starts_with("settings");
            let (w, h) = if panel {
                (self.px(state::settings::W), self.px(state::settings::H))
            } else {
                (self.px(WIDTH), self.px(HEIGHT))
            };
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: 40,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut pixels = null_mut();
            let dc = CreateCompatibleDC(null_mut());
            let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut pixels, null_mut(), 0);
            assert!(!bmp.is_null());
            let old = SelectObject(dc, bmp);
            SetBkMode(dc, TRANSPARENT as i32);
            SelectObject(dc, GetStockObject(NULL_PEN));
            SelectObject(dc, GetStockObject(DC_BRUSH));
            let frame = Frame { f: self, dc };
            if panel {
                frame.panel(app);
                let p = app.panel.as_ref().unwrap();
                if p.form.is_some() {
                    for (i, &field) in p.fields.iter().enumerate() {
                        let (x, y, _, _) = p.field_rect(i);
                        SetViewportOrgEx(dc, self.px(x), self.px(y), null_mut());
                        SendMessageW(field, WM_PRINTCLIENT, dc as usize, PRF_CLIENT as isize);
                    }
                }
            } else {
                frame.draw(app);
            }
            if !panel
                && (app.view == View::Main
                    || app.view == View::Editor && app.draft.target.is_some())
            {
                let (x, y) = if app.view == View::Editor {
                    (38, 121)
                } else {
                    (54, 19)
                };
                SetViewportOrgEx(dc, self.px(x), self.px(y), null_mut());
                SendMessageW(app.edit, WM_PRINTCLIENT, dc as usize, PRF_CLIENT as isize);
                if GetWindowTextLengthW(app.edit) == 0 {
                    SelectObject(dc, self.input);
                    SetTextColor(dc, HINT);
                    let mut rect = RECT {
                        left: 3,
                        top: 0,
                        right: self.px(WIDTH - 185),
                        bottom: self.px(29),
                    };
                    DrawTextW(
                        dc,
                        crate::HINT_TEXT.get(),
                        -1,
                        &mut rect,
                        DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS,
                    );
                }
            }
            GdiFlush();
            let mut data = Vec::new();
            data.extend_from_slice(&w.to_le_bytes());
            data.extend_from_slice(&h.to_le_bytes());
            data.extend_from_slice(std::slice::from_raw_parts(
                pixels.cast::<u8>(),
                (w * h * 4) as usize,
            ));
            std::fs::write(
                std::path::Path::new(&folder).join(format!("{name}.bgra")),
                data,
            )
            .unwrap();
            SelectObject(dc, old);
            DeleteObject(bmp);
            DeleteDC(dc);
        }
    }
    pub fn paint(&self, app: &App) {
        self.render(app.hwnd, WIDTH, HEIGHT, |frame| frame.draw(app));
    }
    fn render(&self, hwnd: HWND, width: i32, height: i32, draw: impl FnOnce(&Frame)) {
        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let dst = BeginPaint(hwnd, &mut ps);
            let dc = CreateCompatibleDC(dst);
            let (w, h) = (self.px(width), self.px(height));
            let bmp = CreateCompatibleBitmap(dst, w, h);
            let old = SelectObject(dc, bmp);
            SetBkMode(dc, TRANSPARENT as i32);
            SelectObject(dc, GetStockObject(NULL_PEN));
            SelectObject(dc, GetStockObject(DC_BRUSH));
            let frame = Frame { f: self, dc };
            draw(&frame);
            BitBlt(dst, 0, 0, w, h, dc, 0, 0, SRCCOPY);
            SelectObject(dc, old);
            DeleteObject(bmp);
            DeleteDC(dc);
            EndPaint(hwnd, &ps);
        }
    }
}
impl Drop for Canvas {
    fn drop(&mut self) {
        for f in [
            self.input,
            self.normal,
            self.bold,
            self.meta,
            self.small,
            self.key,
            self.glyph,
            self.mini,
        ] {
            unsafe {
                DeleteObject(f);
            }
        }
    }
}
struct Frame<'a> {
    f: &'a Canvas,
    dc: HDC,
}
const LEFT: u32 = DT_LEFT;
const RIGHT: u32 = DT_RIGHT;
const CENTER: u32 = DT_CENTER;
impl Frame<'_> {
    fn px(&self, v: i32) -> i32 {
        self.f.px(v)
    }
    fn fill(&self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u32) {
        let rect = RECT {
            left: self.px(x),
            top: self.px(y),
            right: self.px(x + w),
            bottom: self.px(y + h),
        };
        unsafe {
            SetDCBrushColor(self.dc, c);
            if r > 0 {
                RoundRect(
                    self.dc,
                    rect.left,
                    rect.top,
                    rect.right + 1,
                    rect.bottom + 1,
                    self.px(2 * r),
                    self.px(2 * r),
                );
            } else {
                FillRect(self.dc, &rect, GetStockObject(DC_BRUSH));
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn label(&self, s: &str, x: i32, y: i32, w: i32, h: i32, font: HFONT, c: u32, align: u32) {
        let mut rect = RECT {
            left: self.px(x),
            top: self.px(y),
            right: self.px(x + w),
            bottom: self.px(y + h),
        };
        let s = wide(s);
        unsafe {
            SelectObject(self.dc, font);
            SetTextColor(self.dc, c);
            DrawTextW(
                self.dc,
                s.as_ptr(),
                -1,
                &mut rect,
                align
                    | DT_SINGLELINE
                    | DT_VCENTER
                    | DT_NOPREFIX
                    | if align & DT_PATH_ELLIPSIS == 0 {
                        DT_END_ELLIPSIS
                    } else {
                        0
                    },
            );
        }
    }
    fn key(&self, s: &str, x: i32, y: i32, w: i32) {
        self.fill(x, y, w, 21, 5, CHIP);
        self.label(s, x, y - 1, w, 21, self.f.key, rgb(0xdddde2), CENTER);
    }
    fn logo(&self, h: HICON, x: i32, y: i32, size: i32) {
        unsafe {
            DrawIconEx(
                self.dc,
                self.px(x),
                self.px(y),
                h,
                self.px(size),
                self.px(size),
                0,
                null_mut(),
                DI_NORMAL,
            );
        }
    }
    fn draw(&self, a: &App) {
        let f = self.f;
        self.fill(0, 0, WIDTH, HEIGHT, 0, BG);
        self.fill(0, 61, WIDTH, 1, 0, LINE);
        self.fill(0, FOOT, WIDTH, HEIGHT - FOOT, 0, rgb(0x18181a));
        self.fill(0, FOOT, WIDTH, 1, 0, LINE);
        if a.view != View::Main {
            self.page(a);
            return;
        }
        self.label("\u{e721}", 19, 0, 27, 62, f.glyph, SUB, CENTER);
        if let Some(selected) = a.menu {
            let title = a.current().map_or("Kite", |item| item.name.as_str());
            self.label(
                &format!("Actions for {title}"),
                22,
                61,
                WIDTH - 50,
                35,
                f.small,
                SUB,
                LEFT,
            );
            self.key("Esc", WIDTH - 53, 21, 33);
            for (i, action) in a.actions().iter().enumerate() {
                let y = TOP + ROW * i as i32;
                if i == selected {
                    self.fill(10, y, WIDTH - 20, ROW - 1, 8, SELECTED);
                }
                let mark = match action {
                    state::Action::Privacy => "\u{e713}",
                    state::Action::Clear | state::Action::Remove => "\u{e74d}",
                    state::Action::Exclude => "\u{e711}",
                    state::Action::Parent => "\u{e8b7}",
                    state::Action::Open => "\u{e8a7}",
                    state::Action::Copy => "\u{e8c8}",
                    state::Action::Web => "\u{e774}",
                    state::Action::Help => "\u{e897}",
                    state::Action::Hotkey => "\u{e765}",
                    state::Action::Customize | state::Action::Edit => "\u{e70f}",
                    state::Action::Pin => "\u{e718}",
                };
                self.label(mark, 19, y, 30, ROW, f.glyph, SUB, CENTER);
                self.label(
                    action.label(a.current()),
                    61,
                    y,
                    330,
                    ROW,
                    f.normal,
                    TEXT,
                    LEFT,
                );
                self.label(
                    action.shortcut(),
                    WIDTH - 201,
                    y,
                    175,
                    ROW,
                    f.meta,
                    SUB,
                    RIGHT,
                );
            }
            self.logo(a.logo, 20, FOOT + 12, 22);
            self.label("Kite", 50, FOOT, 140, 46, f.meta, TEXT, LEFT);
            self.label("Back", WIDTH - 121, FOOT, 54, 46, f.meta, TEXT, RIGHT);
            self.key("Esc", WIDTH - 53, FOOT + 13, 33);
            self.border();
            return;
        }
        self.label(
            if a.folder.is_some() {
                "Files"
            } else {
                if a.snippet_mode() {
                    "Snippets"
                } else {
                    a.scope.label()
                }
            },
            WIDTH - 146,
            0,
            86,
            62,
            f.meta,
            SUB,
            RIGHT,
        );
        self.key("Tab", WIDTH - 52, 21, 32);
        let heading = if a.snippet_mode() {
            "Saved snippets"
        } else if a.scope == kite::search::Scope::Windows {
            "Open windows"
        } else if a.scope == kite::search::Scope::Links
            || a.current().is_some_and(|i| i.kind == Kind::Quicklink)
        {
            "Quicklinks"
        } else if a.is_clips() {
            "Clipboard history"
        } else if a.is_files() && a.folder.is_none() {
            "Indexed files and folders"
        } else if a.folder.is_some() {
            "Files and folders"
        } else if !a.query.trim().is_empty() {
            "Results"
        } else if a.rows.first().is_some_and(|i| i.usage.pinned) {
            "Pinned and suggested"
        } else if a
            .rows
            .first()
            .is_some_and(|i| i.kind == Kind::App && i.usage.count > 0)
        {
            "Most used"
        } else {
            "Suggestions"
        };
        self.label(heading, 23, 61, 330, 35, f.small, HINT, LEFT);
        if a.folder.is_some() {
            self.label(
                "Tab to browse a folder",
                WIDTH - 221,
                66,
                196,
                36,
                f.meta,
                HINT,
                RIGHT,
            );
        }
        if a.special() || a.current().is_some_and(|i| i.kind == Kind::Quicklink) {
            let tip = if a.scope == kite::search::Scope::Windows {
                "Refresh   F5"
            } else if a.scope == kite::search::Scope::All && !a.snippet_mode() {
                "Edit   Ctrl + E"
            } else {
                "New   Ctrl + N     Edit   Ctrl + E"
            };
            self.label(tip, WIDTH - 278, 61, 253, 35, f.small, HINT, RIGHT);
        } else if a.is_clips() {
            self.label(
                "Settings   Ctrl + Shift + H",
                WIDTH - 235,
                61,
                210,
                35,
                f.small,
                HINT,
                RIGHT,
            );
        } else if a.folder.is_none() && a.lookup.pending && !a.rows.is_empty() {
            self.label(
                "Searching files…",
                WIDTH - 205,
                61,
                180,
                35,
                f.small,
                HINT,
                RIGHT,
            );
        } else if a.has_file() {
            self.label(
                "Open folder   Ctrl + O",
                WIDTH - 220,
                61,
                195,
                35,
                f.small,
                HINT,
                RIGHT,
            );
        }
        if a.rows.is_empty() {
            let (icon, msg, tip) = if a.snippet_mode() {
                (
                    "\u{e8c8}",
                    "No snippets found",
                    "Press Ctrl + N to create a snippet",
                )
            } else if a.scope == kite::search::Scope::Windows {
                (
                    "\u{e737}",
                    "No matching windows",
                    "Try a different title or press F5 to refresh",
                )
            } else if a.scope == kite::search::Scope::Links {
                (
                    "\u{e71b}",
                    "No quicklinks found",
                    "Press Ctrl + N to create a quicklink",
                )
            } else if a.is_clips() && a.clips.is_empty() {
                (
                    "\u{e77f}",
                    "No copied text yet",
                    "New text you copy will appear here for this session",
                )
            } else if a.is_clips() {
                (
                    "\u{e721}",
                    "No matching clips",
                    "Try another word or clear your search",
                )
            } else if a.lookup.pending {
                (
                    "\u{e721}",
                    "Searching files…",
                    "Using the Windows Search index",
                )
            } else if a.is_files() && a.folder.is_none() && a.query.trim().chars().count() < 2 {
                (
                    "\u{e8b7}",
                    "Find a file anywhere in the index",
                    "Type at least two characters, or enter a folder path",
                )
            } else if !a.file_status.is_empty() {
                (
                    "\u{e8b7}",
                    a.file_status.as_str(),
                    r"Type ~\ to browse your home folder",
                )
            } else if a.is_files() || a.folder.is_some() {
                (
                    "\u{e721}",
                    "No matching files",
                    "Try a shorter name or enter a folder path",
                )
            } else {
                (
                    "\u{e721}",
                    "No results found",
                    "Try a different search or press Tab to change filters",
                )
            };
            self.label(icon, 0, 200, WIDTH, 34, f.glyph, HINT, CENTER);
            self.label(msg, 16, 236, WIDTH - 32, 30, f.bold, SUB, CENTER);
            self.label(tip, 16, 266, WIDTH - 32, 26, f.meta, HINT, CENTER);
        }
        for (i, item) in a.rows.iter().enumerate().skip(a.start).take(ROWS) {
            let y = TOP + (i - a.start) as i32 * ROW;
            self.highlight(a, i, y);
            if let Some(Some(icon)) = a.icons.get(&item.target) {
                self.logo(icon.raw(), 23, y + 10, 24);
            } else {
                let (mark, color) = match item.kind {
                    Kind::Window => ("\u{e737}", 0x87bfff),
                    Kind::Quicklink => ("\u{e71b}", 0x90ddcd),
                    Kind::Snippet => ("\u{e8c8}", 0xd1b0ff),
                    Kind::Clip => ("\u{e77f}", 0xb7bbc3),
                    Kind::App => ("\u{e71d}", 0xb4b4b4),
                    Kind::Folder => ("\u{e8b7}", 0xffc75c),
                    Kind::File => ("\u{e8a5}", 0xb1becd),
                    Kind::Command => match item.target.as_str() {
                        ":hotkey" | ":help" | ":bindings" => ("\u{e765}", 0xf2ac82),
                        ":refresh" => ("\u{e72c}", 0x68ceab),
                        ":quit" => ("\u{e7e8}", 0xff8977),
                        ":clips" | ":privacy" => ("\u{e77f}", 0xb7bbc3),
                        ":find" => ("\u{e721}", 0xb7bbc3),
                        ":browse" => ("\u{e838}", 0xfec75f),
                        "ms-screenclip:" => ("\u{e8c8}", 0xf4a1ad),
                        _ => ("\u{e713}", 0xc4c4c8),
                    },
                    Kind::Answer => ("\u{e8ef}", 0x79ddae),
                    Kind::Web | Kind::Url => ("\u{e774}", 0xb4b4b4),
                };
                self.label(mark, 21, y, 30, ROW, f.glyph, rgb(color), CENTER);
            }
            if matches!(item.kind, Kind::File | Kind::Folder)
                && std::path::Path::new(&item.target).is_absolute()
            {
                self.label(&item.name, 62, y + 1, WIDTH - 110, 22, f.normal, TEXT, LEFT);
                let parent = std::path::Path::new(&item.target)
                    .parent()
                    .and_then(|p| p.to_str())
                    .unwrap_or("");
                self.label(
                    parent,
                    62,
                    y + 22,
                    WIDTH - 100,
                    18,
                    f.key,
                    if i == a.selected { SUB } else { HINT },
                    LEFT | DT_PATH_ELLIPSIS,
                );
                continue;
            }
            if item.kind == Kind::Clip {
                self.label(
                    &item.name,
                    62,
                    y - 1,
                    WIDTH - 100,
                    ROW,
                    f.normal,
                    TEXT,
                    LEFT,
                );
                continue;
            }
            let bound = item.binding.as_ref();
            let offset = if bound.is_some() { 64 } else { 0 };
            self.label(
                &item.name,
                62,
                y - 1,
                WIDTH - 216 - offset,
                ROW,
                if item.kind == Kind::Answer {
                    f.bold
                } else {
                    f.normal
                },
                if item.kind == Kind::Answer {
                    rgb(0x85e1bb)
                } else {
                    TEXT
                },
                LEFT,
            );
            if item.usage.pinned {
                self.label(
                    "\u{e718}",
                    WIDTH - 154 - offset,
                    y,
                    22,
                    ROW,
                    f.mini,
                    self.f.accent,
                    CENTER,
                );
            }
            if matches!(item.kind, Kind::Snippet | Kind::Quicklink) {
                let key = if item.kind == Kind::Snippet {
                    format!(";{}", item.target)
                } else {
                    item.target.clone()
                };
                self.label(
                    &key,
                    WIDTH - 153,
                    y - 1,
                    127,
                    ROW,
                    f.meta,
                    self.f.accent,
                    RIGHT,
                );
            } else if bound.is_some() || i == a.selected || item.kind != Kind::App {
                self.label(
                    if a.unavailable(item) {
                        "Hotkey inactive"
                    } else {
                        bound.map_or(item.kind.label(), |b| &b.label)
                    },
                    WIDTH - 132 - offset,
                    y - 1,
                    106 + offset,
                    ROW,
                    f.meta,
                    if i == a.selected { SUB } else { HINT },
                    RIGHT,
                );
            }
        }
        if a.rows.len() > ROWS && a.start > 0 {
            let size = ROW * ROWS as i32 - 6;
            let bar = (size * ROWS as i32 / a.rows.len() as i32).max(22);
            let off = (size - bar) * a.start as i32 / (a.rows.len() - ROWS) as i32;
            self.fill(WIDTH - 6, TOP + 3 + off, 3, bar, 2, EDGE);
        }
        self.logo(a.logo, 20, FOOT + 12, 22);
        if !a.notice.is_empty() {
            self.label(&a.notice, 51, FOOT, 315, 46, f.meta, self.f.accent, LEFT);
        } else {
            self.label("Kite", 49, FOOT, 43, 46, f.meta, SUB, LEFT);
        }
        if let Some(item) = a.current() {
            self.label(
                if item.kind == Kind::Snippet {
                    if a.library().paste {
                        "Paste Snippet"
                    } else {
                        "Copy Snippet"
                    }
                } else {
                    item.verb()
                },
                WIDTH - 325,
                FOOT,
                130,
                46,
                f.small,
                TEXT,
                RIGHT,
            );
            self.fill(WIDTH - 185, FOOT + 13, 26, 21, 5, CHIP);
            self.label(
                "\u{e751}",
                WIDTH - 185,
                FOOT + 13,
                26,
                21,
                f.mini,
                TEXT,
                CENTER,
            );
        }
        self.fill(WIDTH - 146, FOOT + 14, 1, 19, 0, EDGE);
        self.label("Actions", WIDTH - 137, FOOT, 57, 46, f.small, SUB, CENTER);
        self.key("Ctrl", WIDTH - 76, FOOT + 13, 32);
        self.key("K", WIDTH - 40, FOOT + 13, 21);
        self.border();
    }
    fn highlight(&self, a: &App, i: usize, y: i32) {
        if i == a.selected || a.hover == Some(i) {
            self.fill(
                10,
                y,
                WIDTH - 20,
                ROW - 1,
                8,
                if i == a.selected { SELECTED } else { HOVER },
            );
        }
    }
    fn border(&self) {
        self.fill(0, 0, WIDTH, 1, 0, EDGE);
        self.fill(0, HEIGHT - 1, WIDTH, 1, 0, EDGE);
        self.fill(0, 0, 1, HEIGHT, 0, EDGE);
        self.fill(WIDTH - 1, 0, 1, HEIGHT, 0, EDGE);
    }

    fn editor(&self, a: &App) {
        let f = self.f;
        let draft = &a.draft;
        let aliases = draft.target.is_some();
        self.label("\u{e72b}", 17, 0, 31, 62, f.glyph, SUB, CENTER);
        self.label(&draft.name, 56, 0, WIDTH - 155, 62, f.input, TEXT, LEFT);
        self.key("Esc", WIDTH - 53, 21, 33);
        if aliases {
            self.label("Aliases", 24, 69, 180, 37, f.bold, TEXT, LEFT);
            self.label(
                "Separate with commas",
                WIDTH - 245,
                69,
                220,
                37,
                f.small,
                HINT,
                RIGHT,
            );
            self.fill(
                22,
                108,
                WIDTH - 44,
                52,
                9,
                if draft.recording { EDGE } else { self.f.accent },
            );
            self.fill(23, 109, WIDTH - 46, 50, 8, BG);
        } else {
            self.label("\u{e765}", 0, 83, WIDTH, 44, f.glyph, self.f.accent, CENTER);
            self.label(
                "Choose how to open Kite",
                0,
                123,
                WIDTH,
                34,
                f.bold,
                TEXT,
                CENTER,
            );
        }
        self.label("Global hotkey", 24, 177, 260, 36, f.bold, TEXT, LEFT);
        self.label(
            if draft.recording {
                "Stop recording"
            } else {
                "Record"
            },
            WIDTH - 230,
            177,
            164,
            36,
            f.small,
            SUB,
            RIGHT,
        );
        self.key("Tab", WIDTH - 56, 185, 33);
        self.fill(
            22,
            216,
            WIDTH - 44,
            55,
            9,
            if draft.recording { self.f.accent } else { LINE },
        );
        self.fill(
            23,
            217,
            WIDTH - 46,
            53,
            8,
            if draft.recording {
                rgb(0x30211f)
            } else {
                HOVER
            },
        );
        self.label(
            "\u{e765}",
            34,
            216,
            28,
            55,
            f.glyph,
            if draft.recording { self.f.accent } else { SUB },
            CENTER,
        );
        let label = if draft.recording {
            "Press a shortcut…".into()
        } else {
            draft
                .chord
                .map(|k| k.to_string())
                .unwrap_or_else(|| "Click to record a shortcut".into())
        };
        self.label(
            &label,
            76,
            216,
            WIDTH - 120,
            55,
            f.normal,
            if draft.recording {
                self.f.accent
            } else if draft.chord.is_some() {
                TEXT
            } else {
                HINT
            },
            LEFT,
        );
        let can_clear = aliases && draft.chord.is_some();
        let tip = if draft.recording {
            "Hold Ctrl or Alt, then press a letter, number, Space or F-key."
        } else if can_clear {
            "Works even when Kite is hidden."
        } else if aliases {
            "You can save aliases and hotkeys separately."
        } else {
            "Choose Windows key in Change Hotkey to switch back."
        };
        self.label(tip, 24, 273, WIDTH - 152, 37, f.small, HINT, LEFT);
        if can_clear {
            self.label(
                "Clear hotkey",
                WIDTH - 144,
                273,
                119,
                37,
                f.meta,
                SUB,
                RIGHT,
            );
        }
        if !draft.error.is_empty() {
            self.label(
                &draft.error,
                24,
                327,
                WIDTH - 48,
                44,
                f.meta,
                self.f.accent,
                LEFT,
            );
        } else if draft.recording && aliases && draft.chord.is_some() {
            self.label(
                "Backspace removes the hotkey",
                24,
                327,
                WIDTH - 48,
                44,
                f.meta,
                SUB,
                LEFT,
            );
        }
        self.label("Cancel", 23, FOOT, 85, 46, f.meta, SUB, LEFT);
        self.label(
            if draft.recording {
                "Stop recording"
            } else {
                "Save"
            },
            WIDTH - 270,
            FOOT,
            179,
            46,
            f.meta,
            TEXT,
            RIGHT,
        );
        self.key(
            if draft.recording { "Tab" } else { "Enter" },
            WIDTH - 76,
            FOOT + 13,
            52,
        );
        self.border();
    }

    fn manager(&self, a: &App) {
        let f = self.f;
        if a.rows.is_empty() {
            self.label(
                "\u{e765}",
                0,
                193,
                WIDTH,
                36,
                f.glyph,
                self.f.accent,
                CENTER,
            );
            self.label("No shortcuts yet", 0, 230, WIDTH, 34, f.bold, TEXT, CENTER);
            self.label(
                "Select an app or command and press Ctrl + E",
                0,
                264,
                WIDTH,
                27,
                f.meta,
                HINT,
                CENTER,
            );
        }
        for (i, item) in a.rows.iter().enumerate().skip(a.start).take(ROWS) {
            let y = TOP + ROW * (i - a.start) as i32;
            self.highlight(a, i, y);
            self.label(&item.name, 25, y, 242, ROW, f.normal, TEXT, LEFT);
            if let Some(b) = &item.binding {
                self.label(&b.aliases.join(", "), 277, y, 177, ROW, f.meta, SUB, LEFT);
                let inactive = a.unavailable(item);
                let label = if inactive {
                    "Inactive"
                } else if b.chord.is_some() {
                    &b.label
                } else {
                    ""
                };
                self.label(
                    label,
                    WIDTH - 194,
                    y,
                    168,
                    ROW,
                    f.meta,
                    if inactive { self.f.accent } else { SUB },
                    RIGHT,
                );
            }
        }
    }

    fn page(&self, a: &App) {
        if a.view == View::Editor {
            self.editor(a);
            return;
        }
        let manage = a.view == View::Manage;

        let f = self.f;
        self.label("\u{e72b}", 17, 0, 31, 66, f.glyph, SUB, CENTER);
        let keys = a.view == View::Hotkeys;
        let privacy = a.view == View::Privacy;
        self.label(
            if manage {
                "Manage Shortcuts"
            } else if privacy {
                "Clipboard Settings"
            } else if keys {
                "Change Hotkey"
            } else {
                "Keyboard Shortcuts"
            },
            56,
            0,
            500,
            65,
            f.input,
            TEXT,
            LEFT,
        );
        self.key("Esc", WIDTH - 53, 22, 33);
        self.label(
            if manage {
                "Select an item and press Enter to edit its aliases and hotkey"
            } else if privacy {
                "Text only  ·  Up to 50 entries  ·  Cleared when Kite quits"
            } else if keys {
                "Choose a shortcut to show or hide Kite"
            } else {
                "Using Kite"
            },
            24,
            66,
            WIDTH - 48,
            36,
            f.small,
            HINT,
            LEFT,
        );
        if manage {
            self.manager(a);
        } else if privacy {
            for (i, (key, value)) in a.privacy_rows().iter().enumerate() {
                let y = TOP + ROW * i as i32;
                self.highlight(a, i, y);
                self.label(key, 26, y, 355, ROW, f.normal, TEXT, LEFT);
                self.label(
                    value,
                    WIDTH - 228,
                    y,
                    202,
                    ROW,
                    f.meta,
                    if *value == "On" {
                        rgb(0x85e1bb)
                    } else if *value == "Enter to confirm" {
                        self.f.accent
                    } else {
                        SUB
                    },
                    RIGHT,
                );
            }
            self.label(
                "History is kept in memory. Copied text may include sensitive information.",
                26,
                333,
                WIDTH - 52,
                24,
                f.meta,
                SUB,
                LEFT,
            );
            self.label(
                "Turning history off clears all entries. Excluded apps are skipped.",
                26,
                359,
                WIDTH - 52,
                24,
                f.meta,
                HINT,
                LEFT,
            );
        } else if keys {
            for (i, key) in PRESETS.iter().enumerate() {
                let y = TOP + ROW * i as i32;
                self.highlight(a, i, y);
                self.label(&key.to_string(), 26, y, 300, ROW, f.normal, TEXT, LEFT);
                if a.key == Some(*key) {
                    self.label(
                        "Active",
                        WIDTH - 114,
                        y,
                        88,
                        ROW,
                        f.meta,
                        self.f.accent,
                        RIGHT,
                    );
                }
            }
            let y = TOP + ROW * PRESETS.len() as i32;
            self.highlight(a, PRESETS.len(), y);
            self.label("Record a shortcut…", 26, y, 300, ROW, f.normal, TEXT, LEFT);
            if a.key_row() == PRESETS.len() {
                self.label(
                    &a.key_label(),
                    WIDTH - 280,
                    y,
                    254,
                    ROW,
                    f.meta,
                    self.f.accent,
                    RIGHT,
                );
            }
        } else {
            for (i, (title, key)) in [
                ("Show or hide Kite", a.key_label().as_str()),
                (
                    "Windows  /  Quicklinks  /  Snippets",
                    "Ctrl + W  /  L  /  S",
                ),
                ("Files  /  Clipboard history", "Ctrl + F  /  Ctrl + H"),
                (
                    "Edit selection  /  New link or snippet",
                    "Ctrl + E  /  Ctrl + N",
                ),
                ("Filters or browse a folder", "Tab"),
                ("Pin or unpin the selected result", "Ctrl + P"),
                ("Actions  /  Settings", "Ctrl + K  /  Ctrl + ,"),
            ]
            .iter()
            .enumerate()
            {
                let y = TOP + ROW * i as i32;
                self.label(title, 24, y, 462, ROW, f.normal, TEXT, LEFT);
                self.label(key, WIDTH - 211, y, 186, ROW, f.meta, SUB, RIGHT);
            }
        }
        self.logo(a.logo, 20, FOOT + 12, 22);
        self.label(
            if a.notice.is_empty() {
                "Kite"
            } else {
                &a.notice
            },
            50,
            FOOT,
            400,
            46,
            f.meta,
            self.f.accent,
            LEFT,
        );
        self.label("Back", WIDTH - 121, FOOT, 54, 46, f.meta, TEXT, RIGHT);
        self.key("Esc", WIDTH - 53, FOOT + 13, 33);
        self.border();
    }
}
