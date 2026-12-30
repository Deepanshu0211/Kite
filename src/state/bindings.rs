use super::*;
use kite::shortcuts::{Binding, WINDOWS};

#[derive(Default)]
pub struct Draft {
    pub name: String,
    pub target: Option<String>,
    pub chord: Option<Chord>,
    pub recording: bool,
    pub error: String,
    from_manager: bool,
}

impl App {
    // The registry maps a packed chord ID to a current catalog position.
    // Never execute a command or path supplied only by the preferences file.
    pub(super) fn sync_bindings(&mut self, staged: Option<Chord>) {
        if !self.flow.lib.ranking {
            for item in &mut self.index {
                item.usage.count = 0;
                item.usage.last = 0;
            }
        }
        search::attach_bindings(&mut self.index, &self.prefs.bindings);
        let mut active = HashMap::new();
        for (i, item) in self.index.iter().enumerate() {
            if let Some(chord) = item.binding.as_ref().and_then(|b| b.chord)
                && Some(chord) != self.key
                && !active.contains_key(&chord.id())
                && (staged == Some(chord)
                    || self.registered.contains_key(&chord.id())
                    || register(self.hwnd, chord))
            {
                active.insert(chord.id(), i);
            }
        }
        for &id in self.registered.keys() {
            if !active.contains_key(&id) {
                unregister_id(self.hwnd, id);
            }
        }
        self.registered = active;
    }

    pub fn unavailable(&self, item: &Item) -> bool {
        item.binding
            .as_ref()
            .and_then(|b| b.chord)
            .is_some_and(|k| !self.registered.contains_key(&k.id()))
    }

    pub(super) fn hotkey(&mut self, id: usize) {
        let launcher = self.key.filter(|k| k.id() == id);
        let item = self.registered.get(&id).and_then(|&i| self.index.get(i));
        // Already registered combinations arrive as WM_HOTKEY, even when
        // recording. Never run a command while the user is assigning it.
        if self.view == View::Editor && self.visible() {
            if self.draft.recording {
                if let Some(chord) = launcher.or_else(|| item?.binding.as_ref()?.chord) {
                    self.capture(chord);
                }
            } else if launcher.is_some() {
                self.hide();
            }
            return;
        }
        if launcher.is_some() {
            self.toggle();
        } else if let Some(item) = item.cloned() {
            if item.kind == Kind::Command
                && item.target.starts_with(':')
                && !matches!(
                    item.target.as_str(),
                    ":quit" | ":filters" | ":settings" | ":new-link" | ":new-snippet"
                )
            {
                self.show();
            }
            self.run(item);
        }
    }

    pub(super) fn manage(&mut self) {
        self.page(View::Manage);
        self.rows = self
            .prefs
            .bindings
            .iter()
            .map(|(target, binding)| {
                self.index
                    .iter()
                    .find(|i| i.target == *target)
                    .cloned()
                    .unwrap_or_else(|| {
                        let name = std::path::Path::new(target)
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or(target);
                        let mut item =
                            Item::new(&format!("{name} (unavailable)"), target, Kind::App, "");
                        item.binding = Some(binding.clone());
                        item
                    })
            })
            .collect();
        self.rows
            .sort_by_cached_key(|item| item.name.to_lowercase());
    }

    pub(super) fn edit_binding(&mut self) {
        let Some(item) = self
            .current()
            .filter(|item| item.pinnable() && (self.view == View::Manage || self.in_catalog()))
        else {
            return;
        };
        let binding = item.binding.as_ref();
        let raw = binding.map(|b| b.aliases.join(", ")).unwrap_or_default();
        self.draft = Draft {
            name: item.name.clone(),
            target: Some(item.target.clone()),
            chord: binding.and_then(|b| b.chord),
            from_manager: self.view == View::Manage,
            error: if self.unavailable(item) {
                "Hotkey unavailable. Record another or save to retry.".into()
            } else {
                String::new()
            },
            ..Draft::default()
        };
        self.notice.clear();
        self.page(View::Editor);
        self.place_edit(true);
        HINT_TEXT.set(w!("Add aliases, separated by commas…"));
        unsafe {
            SetWindowTextW(self.edit, wide(&raw).as_ptr());
            SendMessageW(self.edit, EM_SETSEL, raw.encode_utf16().count(), -1);
            ShowWindow(self.edit, SW_SHOW);
            SetFocus(self.edit);
        }
    }

    pub(super) fn launcher_choice(&mut self) {
        if let Some(&chord) = PRESETS.get(self.selected) {
            if let Err(error) = self.set_launcher(chord) {
                self.toast(&error);
            }
        } else {
            self.draft = Draft {
                name: "Show or hide Kite".into(),
                chord: self.key.filter(|k| !PRESETS.contains(k)),
                recording: true,
                ..Draft::default()
            };
            self.page(View::Editor);
        }
    }

    fn finish_editor(&mut self) {
        let draft = std::mem::take(&mut self.draft);
        if draft.from_manager {
            self.manage();
        } else if draft.target.is_none() {
            self.page(View::Hotkeys);
        } else {
            self.set_query(&self.query.clone());
            if let Some(i) = self
                .rows
                .iter()
                .position(|i| Some(&i.target) == draft.target.as_ref())
            {
                self.selected = i;
                self.reveal();
            }
        }
    }

    fn owner(&self, target: &str) -> &str {
        self.index
            .iter()
            .find(|i| i.target == target)
            .map_or("an unavailable app", |i| i.name.as_str())
    }

    fn check_chord(&self, chord: Chord, target: Option<&str>) -> Result<(), String> {
        if target.is_some()
            && (chord == WINDOWS || self.key == Some(chord) || self.prefs.hotkey == chord)
        {
            return Err("That shortcut opens Kite. Choose another.".into());
        }
        if let Some((other, _)) = self
            .prefs
            .bindings
            .iter()
            .find(|(t, b)| Some(t.as_str()) != target && b.chord == Some(chord))
        {
            return Err(format!("Already assigned to {}", self.owner(other)));
        }
        Ok(())
    }

    fn capture(&mut self, chord: Chord) {
        if let Err(error) = self.check_chord(chord, self.draft.target.as_deref()) {
            self.draft.error = error;
        } else {
            self.draft.chord = Some(chord);
            self.record(false);
        }
        self.invalidate();
    }

    fn record(&mut self, on: bool) {
        self.draft.recording = on;
        self.draft.error.clear();
        unsafe {
            SetFocus(if on || self.draft.target.is_none() {
                self.hwnd
            } else {
                self.edit
            });
        }
        self.invalidate();
    }

    fn set_launcher(&mut self, chord: Chord) -> Result<(), String> {
        self.check_chord(chord, None)?;
        let changed = self.key != Some(chord);
        if changed && !register(self.hwnd, chord) {
            return Err("Hotkey unavailable. Choose another.".into());
        }
        let previous = std::mem::replace(&mut self.prefs.hotkey, chord);
        if self.persist_shortcuts().is_err() {
            self.prefs.hotkey = previous;
            if changed {
                unregister(self.hwnd, chord);
            }
            return Err("Couldn’t save preferences".into());
        }
        if let Some(old) = self.key.replace(chord)
            && changed
        {
            unregister(self.hwnd, old);
        }
        self.notify(NIM_MODIFY);
        self.draft = Draft::default();
        self.page(View::Main);
        self.toast(&format!("Hotkey set to {chord}"));
        Ok(())
    }

    // Reserve the new chord first. A failed registration or disk write must
    // leave the old registration and aliases usable.
    fn commit_editor(&mut self) -> Result<(), String> {
        let Some(target) = self.draft.target.clone() else {
            return self.set_launcher(self.draft.chord.ok_or("Record a shortcut first")?);
        };
        let binding = Binding::parse(&text(self.edit), self.draft.chord)?;
        if let Some(chord) = binding.chord {
            self.check_chord(chord, Some(&target))?;
        }
        if let Some(other) = binding.conflict(&self.prefs.bindings, &target) {
            return Err(format!("Alias already used by {}", self.owner(other)));
        }
        let remove = binding.empty();
        let live = self.index.iter().any(|i| i.target == target);
        if !remove && !live {
            return Err("App unavailable. Clear both fields to remove.".into());
        }
        let staged = binding
            .chord
            .filter(|k| !self.registered.contains_key(&k.id()));
        if let Some(chord) = staged
            && !register(self.hwnd, chord)
        {
            return Err("Windows couldn’t register this hotkey. Try another.".into());
        }
        let previous = self.prefs.bindings.remove(&target);
        if !remove {
            self.prefs.bindings.insert(target.clone(), binding.into());
        }
        if self.persist_shortcuts().is_err() {
            self.prefs.bindings.remove(&target);
            if let Some(old) = previous {
                self.prefs.bindings.insert(target, old);
            }
            if let Some(chord) = staged {
                unregister(self.hwnd, chord);
            }
            return Err("Couldn’t save preferences".into());
        }
        self.sync_bindings(staged);
        self.finish_editor();
        self.toast(if remove {
            "Shortcuts cleared"
        } else {
            "Shortcuts saved"
        });
        Ok(())
    }

    fn persist_shortcuts(&self) -> std::io::Result<()> {
        #[cfg(test)]
        {
            if self.fail_save {
                Err(std::io::Error::other("simulated write failure"))
            } else {
                Ok(())
            }
        }
        #[cfg(not(test))]
        self.prefs.save()
    }

    pub(super) fn save_editor(&mut self) {
        if let Err(error) = self.commit_editor() {
            self.draft.error = error;
            self.invalidate();
        }
    }

    pub(super) fn editor_key(&mut self, vk: u16) -> bool {
        if vk == VK_ESCAPE {
            if self.draft.recording && self.draft.target.is_some() {
                self.record(false);
            } else {
                self.finish_editor();
            }
        } else if vk == VK_TAB {
            self.record(!self.draft.recording);
        } else if self.draft.recording {
            match vk {
                VK_BACK | VK_DELETE if self.draft.target.is_some() => {
                    self.draft.chord = None;
                    self.record(false);
                }
                VK_CONTROL | VK_SHIFT | VK_MENU | VK_LWIN | VK_RWIN => {}
                _ => {
                    let mut mods = 0;
                    for (key, flag) in [
                        (VK_CONTROL, MOD_CONTROL),
                        (VK_MENU, MOD_ALT),
                        (VK_SHIFT, MOD_SHIFT),
                        (VK_LWIN, MOD_WIN),
                        (VK_RWIN, MOD_WIN),
                    ] {
                        if key_down(key) {
                            mods |= flag;
                        }
                    }
                    match Chord::new(mods, vk) {
                        Ok(chord) => self.capture(chord),
                        Err(msg) => {
                            self.draft.error = msg.into();
                            self.invalidate();
                        }
                    }
                }
            }
        } else if vk == VK_RETURN {
            self.save_editor();
        } else if vk == VK_A && key_down(VK_CONTROL) {
            unsafe {
                SendMessageW(self.edit, EM_SETSEL, 0, -1);
            }
        } else {
            return self.draft.target.is_none();
        }
        true
    }

    pub(super) fn editor_click(&mut self, x: i32, y: i32) {
        if y < 62 && !(54..=paint::WIDTH - 90).contains(&x) || y >= paint::FOOT && x < 150 {
            self.finish_editor();
        } else if y >= paint::FOOT && x > paint::WIDTH - 140 {
            if self.draft.recording {
                self.record(false);
            } else {
                self.save_editor();
            }
        } else if (216..272).contains(&y) || ((177..216).contains(&y) && x > paint::WIDTH - 170) {
            self.record(!self.draft.recording);
        } else if (272..312).contains(&y) && self.draft.target.is_some() && x > paint::WIDTH - 160 {
            self.draft.chord = None;
            self.record(false);
        } else if self.draft.target.is_some() {
            self.record(false);
        }
    }
}

#[cfg(test)]
impl App {
    pub(crate) fn check_bindings(&mut self) -> usize {
        // These registrations live only for the interactive test. Never write
        // into the user's preferences or launch a real external program.
        let combo = |vk| Chord::new(MOD_CONTROL | MOD_ALT | MOD_SHIFT, vk).unwrap();
        let shortcut = combo(VK_F23);
        let other = combo(VK_F24);
        self.scope = Scope::Tools;
        self.set_query("Search Files");
        assert_eq!(self.current().unwrap().target, ":find");
        assert!(self.actions().len() <= ROWS);
        self.canvas.preview(self, "find");
        self.menu = Some(2);
        self.canvas.preview(self, "edit-menu");
        self.activate();
        assert!(self.view == View::Editor);
        self.canvas.preview(self, "empty-editor");
        unsafe {
            SetWindowTextW(self.edit, w!("seek, docs"));
        }
        self.keypress(VK_TAB);
        assert!(self.draft.recording);
        self.canvas.preview(self, "record");
        self.capture(Chord::new(MOD_CONTROL | MOD_ALT, VK_D).unwrap());
        self.canvas.preview(self, "shortcuts");
        self.draft.chord = Some(shortcut);
        self.commit_editor().unwrap();
        assert!(self.registered.contains_key(&shortcut.id()));
        self.index.reverse();
        self.sync_bindings(None);
        self.set_query("SeEk");
        assert_eq!(self.current().unwrap().target, ":find");

        self.scope = Scope::Apps;
        self.set_query("Notepad");
        assert_eq!(self.current().unwrap().kind, Kind::App);
        self.act(Action::Edit);
        self.keypress(VK_TAB);
        self.event(WM_HOTKEY, shortcut.id(), 0);
        assert!(self.draft.recording && self.draft.error.contains("Search Files"));
        self.keypress(VK_ESCAPE);
        unsafe {
            SetWindowTextW(self.edit, w!("SEEK"));
        }
        assert!(self.commit_editor().unwrap_err().contains("Search Files"));
        self.keypress(VK_ESCAPE);
        assert_eq!(text(self.edit), "Notepad");

        self.hide();
        self.event(WM_HOTKEY, shortcut.id(), 0);
        assert!(self.visible() && self.scope == Scope::Files && self.query.is_empty());
        self.scope = Scope::All;
        self.set_query("manage shortcuts");
        self.activate();
        assert!(self.view == View::Manage && self.rows.len() == 1);
        self.canvas.preview(self, "manager");
        self.activate();
        assert_eq!(text(self.edit), "seek, docs");
        self.draft.chord = Some(other);
        assert!(register(std::ptr::null_mut(), other));
        assert!(self.commit_editor().unwrap_err().contains("Windows"));
        unregister(std::ptr::null_mut(), other);
        assert!(self.registered.contains_key(&shortcut.id()));
        self.fail_save = true;
        assert!(self.commit_editor().is_err());
        self.fail_save = false;
        assert_eq!(self.prefs.bindings[":find"].chord, Some(shortcut));
        self.commit_editor().unwrap();
        assert!(!self.registered.contains_key(&shortcut.id()));
        assert!(self.registered.contains_key(&other.id()));
        self.activate();
        self.keypress(VK_TAB);
        self.keypress(VK_BACK);
        unsafe {
            SetWindowTextW(self.edit, w!(""));
        }
        self.commit_editor().unwrap();
        assert!(self.registered.is_empty() && self.prefs.bindings.is_empty());
        self.keypress(VK_ESCAPE);
        assert_eq!(text(self.edit), "manage shortcuts");
        self.page(View::Hotkeys);
        self.selected = PRESETS.len();
        self.canvas.preview(self, "launcher");
        self.activate();
        assert!(self.draft.recording);
        self.capture(other);
        self.commit_editor().unwrap();
        self.hide();
        self.event(WM_HOTKEY, other.id(), 0);
        assert!(self.visible() && self.key == Some(other));
        self.set_launcher(WINDOWS).unwrap();
        assert!(self.key == Some(WINDOWS));
        self.scope = Scope::Tools;
        self.set_query("Search Files");
        self.act(Action::Edit);
        unsafe {
            SetWindowTextW(self.edit, w!("seek, docs"));
        }
        self.draft.chord = Some(shortcut);
        self.commit_editor().unwrap();
        self.set_query("seek");
        self.notice.clear();
        self.canvas.preview(self, "alias-result");
        println!("Shortcut editor, conflicts, rollback, dispatch and launcher restore passed");
        shortcut.id()
    }
}
