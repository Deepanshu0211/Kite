use super::*;

impl Panel {
    pub fn field_rect(&self, i: usize) -> (i32, i32, i32, i32) {
        [
            (242, 144, 529, 25),
            (242, 224, 529, 25),
            (242, 304, 529, if self.tab == 3 { 99 } else { 25 }),
        ][i]
    }
    fn clear_fields(&mut self) {
        for field in &mut self.fields {
            if !field.is_null() {
                unsafe {
                    DestroyWindow(*field);
                }
                *field = null_mut();
            }
        }
        self.form = None;
        self.confirm = false;
    }
    pub(super) fn cancel(&mut self) {
        self.clear_fields();
        self.status.clear();
        self.hover = None;
        unsafe {
            SetFocus(self.hwnd);
        }
        self.invalidate();
    }
    pub(super) fn begin(&mut self, index: Option<usize>, lib: &Library) {
        let snippet = self.tab == 3;
        let item = index.and_then(|i| lib.entries(snippet).get(i));
        let values = item.map_or(["", "", ""], |e| {
            [e.name.as_str(), e.key.as_str(), e.value.as_str()]
        });
        self.form = Some(index);
        self.hover = None;
        self.confirm = false;
        unsafe {
            for (i, value) in values.iter().enumerate() {
                let (x, y, w, h) = self.field_rect(i);
                let c = &self.canvas;
                let style = if i == 2 && snippet {
                    ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN | WS_VSCROLL as i32
                } else {
                    ES_AUTOHSCROLL
                };
                let field = CreateWindowExW(
                    0,
                    w!("EDIT"),
                    null(),
                    WS_VISIBLE | WS_CHILD | WS_TABSTOP | style as u32,
                    c.px(x),
                    c.px(y),
                    c.px(w),
                    c.px(h),
                    self.hwnd,
                    null_mut(),
                    GetModuleHandleW(null()),
                    null(),
                );
                if field.is_null() {
                    self.cancel();
                    self.status = "Unable to open the editor.".into();
                    return;
                }
                self.fields[i] = field;
                SendMessageW(field, WM_SETFONT, c.normal as usize, 0);
                // Allow validation to reject oversized pasted values instead of silently clipping at the save limit.
                SendMessageW(field, EM_SETLIMITTEXT, 32768, 0);
                SetWindowTextW(field, wide(value).as_ptr());
            }
            SetFocus(self.fields[0]);
            SendMessageW(self.fields[0], EM_SETSEL, 0, -1);
        }
        self.invalidate();
    }
}

impl App {
    pub(in crate::state) fn new_entry(&mut self, snippet: bool) {
        self.edit_entry(snippet, None)
    }
    pub(in crate::state) fn customize_entry(&mut self) {
        let Some(item) = self.current() else { return };
        let snippet = item.kind == Kind::Snippet;
        let index = self
            .library()
            .entries(snippet)
            .iter()
            .position(|e| e.key == item.target);
        if index.is_some() {
            self.edit_entry(snippet, index)
        }
    }
    fn edit_entry(&mut self, snippet: bool, index: Option<usize>) {
        self.open_settings(if snippet { 3 } else { 2 });
        if let Some(p) = self.panel.as_mut() {
            if p.form.is_some() {
                p.status = "Finish your open edit first.".into();
                p.invalidate();
                return;
            }
            p.begin(index, &self.flow.lib);
        }
    }
    pub(super) fn save_form(&mut self, delete: bool) {
        let Some(p) = self.panel.as_mut() else { return };
        let Some(index) = p.form else { return };
        let snippet = p.tab == 3;
        let mut l = self.flow.lib.clone();
        if delete {
            let Some(i) = index else { return };
            l.entries_mut(snippet).remove(i);
        } else {
            let [name, key, value] = p.fields.map(text);
            if let Err(err) = l.update(snippet, index, &name, &key, &value) {
                p.status = err.into();
                p.invalidate();
                return;
            }
        }
        if !self.store_library(l) {
            return;
        }
        let p = self.panel.as_mut().unwrap();
        p.cancel();
        let last = p.count(&self.flow.lib) - 1;
        p.start = p.start.min((last + 1).saturating_sub(PAGE));
        p.select(index.map_or(last, |i| last.min(i + if snippet { 3 } else { 1 })));
        p.status = if delete { "Deleted" } else { "Saved" }.into();
    }
    fn move_panel(&mut self, delta: isize) {
        let Some(p) = self.panel.as_mut() else { return };
        let n = p.count(&self.flow.lib);
        p.select(p.selected.saturating_add_signed(delta).min(n - 1));
        p.hover = None;
        p.confirm = false;
        p.status.clear();
        p.invalidate();
    }
    pub(super) fn panel_event(&mut self, hwnd: HWND, msg: u32, wp: usize, lp: isize) -> bool {
        let Some(p) = self.panel.as_mut().filter(|p| p.hwnd == hwnd) else {
            return false;
        };
        match msg {
            WM_CLOSE => self.close_panel(),
            WM_SETFOCUS => p.invalidate(),
            WM_PAINT => self.panel.as_ref().unwrap().canvas.paint_settings(self),
            WM_MOUSEWHEEL if p.form.is_none() => {
                self.move_panel(if (wp >> 16) as i16 > 0 { -1 } else { 1 })
            }
            WM_LBUTTONUP | WM_MOUSEMOVE => {
                let scale = p.canvas.scale;
                let hit = p.hit(
                    (lp as i16 as f32 / scale) as i32,
                    ((lp >> 16) as i16 as f32 / scale) as i32,
                );
                if msg == WM_MOUSEMOVE {
                    if hit != p.hover {
                        p.hover = hit;
                        p.invalidate();
                    }
                } else if let Some(h) = hit {
                    self.panel_action(h);
                }
            }
            _ => return false,
        }
        true
    }
    pub fn panel_key(&mut self, m: &MSG) -> bool {
        let Some(p) = self.panel.as_mut() else {
            return false;
        };
        let field = p
            .fields
            .iter()
            .position(|&hwnd| !hwnd.is_null() && hwnd == m.hwnd);
        if m.hwnd != p.hwnd && field.is_none() {
            return false;
        }
        let vk = m.wParam as u16;
        let ctrl = key_down(VK_CONTROL);
        if p.form.is_some() {
            match vk {
                VK_ESCAPE => p.cancel(),
                VK_TAB => {
                    let next = (field.unwrap_or(0) + if key_down(VK_SHIFT) { 2 } else { 1 }) % 3;
                    unsafe {
                        SetFocus(p.fields[next]);
                    }
                }
                VK_A if ctrl => unsafe {
                    SendMessageW(m.hwnd, EM_SETSEL, 0, -1);
                },
                VK_S if ctrl => self.panel_action(Hit::Save),
                VK_RETURN if ctrl || p.tab != 3 || field != Some(2) => self.panel_action(Hit::Save),
                VK_DELETE if ctrl && key_down(VK_SHIFT) && m.lParam & (1 << 30) == 0 => {
                    self.panel_action(Hit::Delete)
                }
                _ => return false,
            }
        } else {
            let (tab, i) = (p.tab, p.selected);
            match vk {
                VK_ESCAPE => self.close_panel(),
                VK_UP => self.move_panel(-1),
                VK_DOWN => self.move_panel(1),
                VK_NEXT => self.move_panel(PAGE as isize),
                VK_PRIOR => self.move_panel(-(PAGE as isize)),
                VK_LEFT | VK_RIGHT | VK_TAB => {
                    let prev = vk == VK_LEFT || vk == VK_TAB && key_down(VK_SHIFT);
                    self.panel_action(Hit::Tab(
                        (tab + if prev { TABS.len() - 1 } else { 1 }) % TABS.len(),
                    ));
                }
                VK_RETURN | VK_SPACE if m.lParam & (1 << 30) == 0 => self.panel_action(Hit::Row(i)),
                VK_I | VK_E if ctrl && matches!(tab, 2 | 3) => {
                    self.panel_action(Hit::Transfer(vk == VK_E))
                }
                VK_N if ctrl && matches!(tab, 2 | 3) => self.panel_action(Hit::Row(0)),
                _ => return false,
            }
        }
        true
    }
}
