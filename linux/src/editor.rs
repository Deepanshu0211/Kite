use crate::ui::{Launcher, label};
use gtk::{gdk, glib, prelude::*};
use kite_linux::{
    search::{Item, Kind, Scope},
    shortcuts::Binding,
};
use std::rc::Rc;

struct Form {
    dialog: gtk::Window,
    fields: gtk::Box,
    error: gtk::Label,
    save: gtk::Button,
}
impl Form {
    fn new(ui: &Launcher, title: &str) -> Self {
        let dialog = gtk::Window::builder()
            .title(title)
            .modal(true)
            .transient_for(&ui.window)
            .default_width(460)
            .resizable(false)
            .destroy_with_parent(true)
            .build();
        dialog.add_css_class("kite");
        let body = gtk::Box::new(gtk::Orientation::Vertical, 14);
        body.add_css_class("form");
        body.append(&label(title, "title"));
        let fields = gtk::Box::new(gtk::Orientation::Vertical, 10);
        body.append(&fields);
        let error = label("", "error");
        error.set_wrap(true);
        error.set_max_width_chars(48);
        body.append(&error);
        let actions = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        actions.set_halign(gtk::Align::End);
        let cancel = gtk::Button::with_label("Cancel");
        let save = gtk::Button::with_label("Save");
        save.add_css_class("primary");
        actions.append(&cancel);
        actions.append(&save);
        body.append(&actions);
        dialog.set_child(Some(&body));
        dialog.set_default_widget(Some(&save));
        let weak = dialog.downgrade();
        cancel.connect_clicked(move |_| {
            if let Some(d) = weak.upgrade() {
                d.close()
            }
        });
        let keys = gtk::EventControllerKey::new();
        let weak = dialog.downgrade();
        keys.connect_key_pressed(move |_, key, _, mods| {
            if let Some(d) = weak.upgrade() {
                if key == gdk::Key::Escape {
                    d.close();
                    return glib::Propagation::Stop;
                }
                if key == gdk::Key::s && mods.contains(gdk::ModifierType::CONTROL_MASK) {
                    d.activate_default();
                    return glib::Propagation::Stop;
                }
            }
            glib::Propagation::Proceed
        });
        dialog.add_controller(keys);
        Self {
            dialog,
            fields,
            error,
            save,
        }
    }
    fn note(&self, text: &str) {
        let note = label(text, "muted");
        note.set_wrap(true);
        note.set_max_width_chars(48);
        self.fields.append(&note);
    }
    fn entry(&self, title: &str, value: &str) -> gtk::Entry {
        let entry = gtk::Entry::builder()
            .placeholder_text(title)
            .activates_default(true)
            .text(value)
            .build();
        self.fields.append(&entry);
        entry
    }
    fn switch(&self, title: &str, value: bool) -> gtk::Switch {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let text = label(title, "");
        text.set_hexpand(true);
        let toggle = gtk::Switch::builder().active(value).build();
        row.append(&text);
        row.append(&toggle);
        self.fields.append(&row);
        toggle
    }
    fn show(
        self,
        ui: &Rc<Launcher>,
        apply: impl Fn(&Launcher) -> Result<(), &'static str> + 'static,
    ) {
        let weak = Rc::downgrade(ui);
        let dialog = self.dialog.downgrade();
        let error = self.error;
        self.save.connect_clicked(move |_| {
            if let (Some(ui), Some(dialog)) = (weak.upgrade(), dialog.upgrade()) {
                match apply(&ui) {
                    Ok(()) => {
                        ui.sync();
                        ui.render();
                        dialog.close();
                        ui.input.grab_focus();
                    }
                    Err(msg) => error.set_text(msg),
                }
            }
        });
        self.dialog.present();
    }
}

impl Launcher {
    pub fn settings(self: &Rc<Self>) {
        let f = Form::new(self, "Kite Settings");
        let lib = self.library.borrow();
        let ranking = f.switch("Learn from app launches", lib.ranking);
        let icons = f.switch("Show icons", lib.icons);
        let web = f.switch("Show web search results", lib.web);
        let provider = gtk::DropDown::from_strings(&["Google", "DuckDuckGo", "Bing"]);
        provider.set_selected(lib.provider as u32);
        f.fields.append(&provider);
        f.note("Ctrl+L   Quicklinks     ·     Ctrl+S   Snippets\nCtrl+N   New entry     ·     Ctrl+E   Edit or alias\nF5   Refresh apps     ·     Ctrl+Q   Quit Kite");
        f.note("Set a keyboard shortcut for Kite in your desktop settings. Launch counts and snippets stay on this PC.");
        f.show(self, move |ui| {
            let mut lib = ui.library.borrow().clone();
            lib.ranking = ranking.is_active();
            lib.icons = icons.is_active();
            lib.web = web.is_active();
            lib.provider = (provider.selected() as usize).min(2);
            lib.save().map_err(|_| "Unable to save settings.")?;
            ui.library.replace(lib);
            Ok(())
        });
    }

    pub fn edit(self: &Rc<Self>) {
        let Some(item) = self.current() else { return };
        if matches!(item.kind, Kind::Snippet | Kind::Quicklink) {
            self.entry_editor(Some(item));
            return;
        }
        if !item.pinnable() {
            return;
        }
        let f = Form::new(self, "Search aliases");
        f.note(&item.name);
        let names = f.entry(
            "Comma-separated aliases",
            &item
                .binding
                .as_ref()
                .map(|b| b.aliases.join(", "))
                .unwrap_or_default(),
        );
        f.note("Leave this empty to remove aliases. Use up to eight names.");
        f.show(self, move |ui| {
            let binding = Binding::parse(&names.text(), None)?;
            let mut p = ui.prefs.borrow_mut();
            if binding.conflict(&p.bindings, &item.target).is_some() {
                return Err("An alias already belongs to another item.");
            }
            let old = p.bindings.remove(&item.target);
            if !binding.empty() {
                p.bindings.insert(item.target.clone(), binding.into());
            }
            if p.save().is_err() {
                p.bindings.remove(&item.target);
                if let Some(old) = old {
                    p.bindings.insert(item.target.clone(), old);
                }
                return Err("Unable to save aliases.");
            }
            Ok(())
        });
    }

    pub fn entry_editor(self: &Rc<Self>, selected: Option<Item>) {
        let snippet = selected
            .as_ref()
            .map_or(self.scope.get() == Scope::Snippets, |i| {
                i.kind == Kind::Snippet
            });
        let f = Form::new(self, if snippet { "Snippet" } else { "Quicklink" });
        let lib = self.library.borrow();
        let list = lib.entries(snippet);
        let index = selected.and_then(|i| list.iter().position(|e| e.key == i.target));
        let entry = index.map(|i| &list[i]);
        let name = f.entry("Name", entry.map_or("", |e| &e.name));
        let key = f.entry("Keyword", entry.map_or("", |e| &e.key));
        f.note(if snippet{"Copied on selection. Use {date} or {time}. Saved as plain text, so leave out passwords and secrets."}
            else{"Type a web address. Use {query} for a search term, for example https://github.com/search?q={query}."});
        let value = gtk::TextView::builder()
            .wrap_mode(gtk::WrapMode::WordChar)
            .accepts_tab(false)
            .left_margin(10)
            .right_margin(10)
            .top_margin(8)
            .bottom_margin(8)
            .build();
        value.buffer().set_text(entry.map_or("", |e| &e.value));
        let scroll = gtk::ScrolledWindow::builder()
            .min_content_height(if snippet { 105 } else { 58 })
            .child(&value)
            .build();
        f.fields.append(&scroll);
        let delete = gtk::CheckButton::with_label("Delete this entry when saving");
        if index.is_some() {
            f.fields.append(&delete);
        }
        f.show(self, move |ui| {
            let mut lib = ui.library.borrow().clone();
            if let Some(i) = index
                && delete.is_active()
            {
                lib.entries_mut(snippet).remove(i);
            } else {
                let buf = value.buffer();
                let text = buf.text(&buf.start_iter(), &buf.end_iter(), false);
                lib.update(snippet, index, &name.text(), &key.text(), &text)?;
            }
            lib.save().map_err(|_| "Unable to save entries.")?;
            ui.library.replace(lib);
            Ok(())
        });
    }
}
