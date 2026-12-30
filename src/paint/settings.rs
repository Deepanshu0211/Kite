use super::*;
use crate::state::settings::{H, Hit, PAGE, Panel, STEP, TABS, TOP, W};

impl Canvas {
    pub fn paint_settings(&self, a: &App) {
        self.render(a.panel.as_ref().unwrap().hwnd, W, H, |f| f.panel(a))
    }
}
impl Frame<'_> {
    pub(super) fn panel(&self, a: &App) {
        let p = a.panel.as_ref().unwrap();
        let f = self.f;
        self.fill(0, 0, W, H, 0, BG);
        self.fill(0, 0, 198, H, 0, rgb(0x19191c));
        self.fill(197, 0, 1, H, 0, LINE);
        self.logo(a.logo, 25, 26, 30);
        self.label("Kite", 64, 21, 115, 40, f.input, TEXT, LEFT);
        for (i, (icon, name, _)) in TABS.iter().enumerate() {
            let y = 86 + i as i32 * 44;
            let selected = p.tab == i;
            if selected || p.hover == Some(Hit::Tab(i)) {
                self.fill(14, y, 170, 39, 8, if selected { CHIP } else { HOVER });
            }
            self.label(
                icon,
                25,
                y,
                26,
                39,
                f.glyph,
                if selected { f.accent } else { HINT },
                CENTER,
            );
            self.label(
                name,
                62,
                y,
                120,
                39,
                f.meta,
                if selected { TEXT } else { SUB },
                LEFT,
            );
        }
        self.label(
            concat!("Kite  ", env!("CARGO_PKG_VERSION")),
            29,
            493,
            144,
            38,
            f.small,
            HINT,
            LEFT,
        );
        if let Some(index) = p.form {
            self.form(p, index.is_some());
            return;
        }
        let (_, name, desc) = TABS[p.tab];
        self.label(name, 228, 15, 550, 35, f.input, TEXT, LEFT);
        self.label(desc, 228, 48, 555, 23, f.meta, HINT, LEFT);
        if matches!(p.tab, 2 | 3) {
            for (x, name, export) in [(609, "Import", false), (698, "Export", true)] {
                self.fill(
                    x,
                    17,
                    82,
                    30,
                    6,
                    if p.hover == Some(Hit::Transfer(export)) {
                        EDGE
                    } else {
                        CHIP
                    },
                );
                self.label(name, x, 17, 82, 30, f.small, TEXT, CENTER);
            }
        }
        let rows = a.panel_rows(p);
        let count = p.count(a.library());
        for (offset, row) in rows.iter().take(PAGE).enumerate() {
            let i = p.start + offset;
            let y = TOP + (i - p.start) as i32 * STEP;
            if p.selected == i || p.hover == Some(Hit::Row(i)) {
                self.fill(
                    216,
                    y,
                    580,
                    STEP - 3,
                    9,
                    if p.selected == i { SELECTED } else { HOVER },
                );
            } else if i > p.start && p.selected + 1 != i {
                self.fill(229, y - 2, 551, 1, 0, LINE);
            }
            self.label(&row.title, 231, y + 7, 410, 25, f.normal, TEXT, LEFT);
            self.label(
                &row.detail,
                231,
                y + 32,
                if row.toggle.is_some() { 476 } else { 407 },
                22,
                f.small,
                HINT,
                LEFT,
            );
            if let Some(enabled) = row.toggle {
                self.fill(
                    737,
                    y + 21,
                    39,
                    21,
                    11,
                    if enabled { f.accent } else { EDGE },
                );
                self.fill(
                    if enabled { 758 } else { 740 },
                    y + 24,
                    15,
                    15,
                    8,
                    if enabled { BG } else { SUB },
                );
            } else {
                if p.tab == 0 && i == 2 {
                    self.fill(685, y + 25, 12, 12, 6, f.accent);
                }
                self.label(
                    &row.value,
                    640,
                    y,
                    116,
                    STEP - 3,
                    f.meta,
                    if (i == 0 && matches!(p.tab, 2 | 3)) || p.confirm && p.tab == 4 && i == 3 {
                        f.accent
                    } else {
                        SUB
                    },
                    RIGHT,
                );
                self.label("\u{e76c}", 760, y, 24, STEP - 3, f.mini, HINT, CENTER);
            }
        }
        if count > PAGE {
            let h = PAGE as i32 * STEP;
            let bar = (h * PAGE as i32 / count as i32).max(20);
            let offset = (h - bar) * p.start as i32 / (count - PAGE) as i32;
            self.fill(W - 10, TOP + offset, 3, bar, 2, EDGE);
        }
        self.fill(228, 493, 553, 1, 0, LINE);
        if p.status.is_empty() {
            self.key("Tab", 229, 511, 33);
            self.label("Section", 270, 504, 80, 33, f.small, HINT, LEFT);
            self.key("Enter", 353, 511, 43);
            self.label("Select", 405, 504, 75, 33, f.small, HINT, LEFT);
            self.label(
                "Changes save automatically",
                495,
                504,
                284,
                33,
                f.small,
                HINT,
                RIGHT,
            );
        } else {
            self.label(&p.status, 229, 502, 550, 36, f.meta, f.accent, LEFT);
        }
    }
    fn form(&self, p: &Panel, existing: bool) {
        let f = self.f;
        let snippets = p.tab == 3;
        let title = match (snippets, existing) {
            (true, true) => "Edit snippet",
            (true, false) => "New snippet",
            (false, true) => "Edit quicklink",
            (false, false) => "New quicklink",
        };
        self.label(title, 228, 15, 550, 35, f.input, TEXT, LEFT);
        self.label(
            if snippets {
                "Stored as plain text on this PC. Avoid passwords and secrets."
            } else {
                "Add a direct URL or use {query} to pass a search term."
            },
            228,
            48,
            550,
            23,
            f.meta,
            HINT,
            LEFT,
        );
        for (i, label) in [
            "Name",
            "Keyword",
            if snippets { "Snippet text" } else { "URL" },
        ]
        .iter()
        .enumerate()
        {
            let (x, y, w, h) = p.field_rect(i);
            self.label(label, x - 13, y - 40, w, 27, f.meta, SUB, LEFT);
            let hint = match i {
                1 if snippets => "Example   ;sig",
                1 => "Example   gh",
                2 if snippets => "Variables   {date}   {time}",
                _ => "",
            };
            self.label(hint, 453, y - 40, 327, 27, f.small, HINT, RIGHT);
            let edge = if unsafe { GetFocus() } == p.fields[i] {
                f.accent
            } else {
                EDGE
            };
            self.fill(x - 13, y - 9, w + 25, h + 17, 7, edge);
            self.fill(x - 12, y - 8, w + 23, h + 15, 6, BG);
        }
        if !snippets {
            self.label(
                "https://github.com/search?q={query}",
                229,
                351,
                550,
                25,
                f.meta,
                HINT,
                LEFT,
            );
        }
        self.label(
            if p.status.is_empty() {
                "Ctrl + S   Save     /     Esc   Cancel"
            } else {
                &p.status
            },
            229,
            426,
            553,
            31,
            f.meta,
            if p.status.is_empty() { HINT } else { f.accent },
            LEFT,
        );
        if existing {
            self.label("Delete", 227, 478, 106, 40, f.meta, rgb(0xff9185), LEFT);
        }
        self.fill(
            562,
            478,
            101,
            40,
            8,
            if p.hover == Some(Hit::Cancel) {
                EDGE
            } else {
                CHIP
            },
        );
        self.label("Cancel", 562, 478, 101, 40, f.meta, TEXT, CENTER);
        self.fill(
            676,
            478,
            108,
            40,
            8,
            if p.hover == Some(Hit::Save) {
                TEXT
            } else {
                f.accent
            },
        );
        self.label("Save", 676, 478, 108, 40, f.bold, BG, CENTER);
    }
}
