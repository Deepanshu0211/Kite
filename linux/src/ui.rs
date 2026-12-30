use gtk::{gdk, gio, glib, prelude::*};
use kite_linux::{
    APP_ID, Catalog,
    library::Library,
    record_launch, results,
    search::{Item, Kind, Scope},
    storage::Preferences,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

const VISIBLE: usize = 7;

pub struct Launcher {
    pub window: gtk::ApplicationWindow,
    pub catalog: RefCell<Catalog>,
    pub prefs: RefCell<Preferences>,
    pub library: RefCell<Library>,
    pub scope: Cell<Scope>,
    pub input: gtk::Entry,
    caption: gtk::Label,
    status: gtk::Label,
    action: gtk::Label,
    rows: Vec<Row>,
    selected: Cell<usize>,
    matches: RefCell<Vec<Item>>,
    stale: Cell<bool>,
    _monitor: gio::AppInfoMonitor,
}

struct Row {
    button: gtk::Button,
    icon: gtk::Image,
    name: gtk::Label,
    kind: gtk::Label,
}

pub fn label(text: &str, class: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    if !class.is_empty() {
        label.add_css_class(class);
    }
    label.set_xalign(0.);
    label
}
fn flexible(text: &str, class: &str) -> gtk::Label {
    let l = label(text, class);
    l.set_hexpand(true);
    l.set_ellipsize(gtk::pango::EllipsizeMode::End);
    l
}
impl Row {
    fn new(parent: &gtk::Box) -> Self {
        let button = gtk::Button::new();
        button.add_css_class("result");
        button.set_focusable(false);
        let bx = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let icon = gtk::Image::new();
        icon.set_pixel_size(22);
        let name = flexible("", "");
        let kind = label("", "muted");
        bx.append(&icon);
        bx.append(&name);
        bx.append(&kind);
        button.set_child(Some(&bx));
        parent.append(&button);
        Self {
            button,
            icon,
            name,
            kind,
        }
    }

    fn paint(&self, item: &Item, catalog: &Catalog, icons: bool) {
        self.name.set_text(&item.name);
        let role = match item.kind {
            Kind::Quicklink | Kind::Snippet => item.target.as_str(),
            _ if item.usage.pinned => "Pinned",
            _ => item.kind.label(),
        };
        self.kind.set_text(role);
        self.icon.set_visible(icons);
        if !icons {
            return;
        }
        if let Some(icon) = catalog.apps.get(&item.target).and_then(|app| app.icon()) {
            self.icon.set_from_gicon(&icon);
        } else {
            let id = match item.kind {
                Kind::Folder => "folder-symbolic",
                Kind::App => "application-x-executable-symbolic",
                Kind::Answer => "accessories-calculator-symbolic",
                Kind::Snippet => "edit-copy-symbolic",
                Kind::Web | Kind::Url | Kind::Quicklink => "web-browser-symbolic",
                _ => "preferences-system-symbolic",
            };
            self.icon.set_icon_name(Some(id));
        }
    }
}

impl Launcher {
    pub fn new(app: &gtk::Application) -> Rc<Self> {
        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title("Kite")
            .icon_name(APP_ID)
            .decorated(false)
            .resizable(false)
            .default_width(640)
            .hide_on_close(true)
            .build();
        let css = gtk::CssProvider::new();
        css.load_from_data(include_str!("style.css"));
        gtk::style_context_add_provider_for_display(
            &gtk::prelude::WidgetExt::display(&window),
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        window.add_css_class("kite");
        let body = gtk::Box::new(gtk::Orientation::Vertical, 2);
        body.add_css_class("body");
        window.set_child(Some(&body));
        let bar = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        bar.add_css_class("bar");
        let glass = gtk::Image::from_icon_name("system-search-symbolic");
        glass.set_pixel_size(21);
        glass.add_css_class("coral");
        bar.append(&glass);
        let input = gtk::Entry::builder().hexpand(true).max_length(512).build();
        input.add_css_class("query");
        bar.append(&input);
        bar.append(&label("Esc", "key"));
        body.append(&bar);
        let caption = label("", "caption");
        body.append(&caption);
        let list = gtk::Box::new(gtk::Orientation::Vertical, 2);
        list.set_size_request(-1, (VISIBLE * 47) as i32);
        let rows = (0..VISIBLE).map(|_| Row::new(&list)).collect();
        body.append(&list);
        let footer = gtk::Box::new(gtk::Orientation::Horizontal, 9);
        footer.add_css_class("status");
        let brand = label("Kite", "coral");
        footer.append(&brand);
        let status = flexible("", "muted");
        footer.append(&status);
        let settings = gtk::Button::with_label("Settings");
        settings.set_tooltip_text(Some("Ctrl+,"));
        settings.set_focusable(false);
        footer.append(&settings);
        let action = label("Open", "key");
        footer.append(&action);
        body.append(&footer);
        let ui = Rc::new(Self {
            window,
            input,
            rows,
            caption,
            status,
            action,
            scope: Cell::new(Scope::All),
            catalog: RefCell::new(Catalog::discover()),
            prefs: RefCell::new(Preferences::load()),
            library: RefCell::new(Library::load()),
            matches: RefCell::new(vec![]),
            selected: Cell::new(0),
            stale: Cell::new(false),
            _monitor: gio::AppInfoMonitor::get(),
        });
        ui.sync();
        let weak = Rc::downgrade(&ui);
        settings.connect_clicked(move |_| {
            if let Some(ui) = weak.upgrade() {
                ui.settings()
            }
        });
        ui.connect();
        ui
    }

    fn connect(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        self.input.connect_changed(move |_| {
            if let Some(ui) = weak.upgrade() {
                ui.render()
            }
        });
        let weak = Rc::downgrade(self);
        self.input.connect_activate(move |_| {
            if let Some(ui) = weak.upgrade() {
                ui.open()
            }
        });
        let weak = Rc::downgrade(self);
        self._monitor.connect_changed(move |_| {
            if let Some(ui) = weak.upgrade() {
                ui.stale.set(true)
            }
        });
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak = Rc::downgrade(self);
        keys.connect_key_pressed(move |_, key, _, mods| {
            let Some(ui) = weak.upgrade() else {
                return glib::Propagation::Proceed;
            };
            let ctrl = mods.contains(gdk::ModifierType::CONTROL_MASK);
            match (key, ctrl) {
                (gdk::Key::Escape, _) if ui.scope.get() != Scope::All => ui.set_scope(Scope::All),
                (gdk::Key::Escape, _) => ui.window.set_visible(false),
                (gdk::Key::Down, false) => ui.step(1),
                (gdk::Key::Up, false) => ui.step(-1),
                (gdk::Key::Tab, false) => ui.set_scope(match ui.scope.get() {
                    Scope::All => Scope::Apps,
                    Scope::Apps => Scope::Links,
                    Scope::Links => Scope::Snippets,
                    _ => Scope::All,
                }),
                (gdk::Key::F5, _) => ui.refresh(),
                (gdk::Key::p, true) => ui.pin(),
                (gdk::Key::q, true) => ui.window.application().unwrap().quit(),
                (gdk::Key::comma, true) => ui.settings(),
                (gdk::Key::l, true) => ui.set_scope(Scope::Links),
                (gdk::Key::s, true) => ui.set_scope(Scope::Snippets),
                (gdk::Key::e, true) => ui.edit(),
                (gdk::Key::n, true) if matches!(ui.scope.get(), Scope::Links | Scope::Snippets) => {
                    ui.entry_editor(None)
                }
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        });
        self.window.add_controller(keys);
        for (i, row) in self.rows.iter().enumerate() {
            let weak = Rc::downgrade(self);
            row.button.connect_clicked(move |_| {
                if let Some(ui) = weak.upgrade() {
                    let first = ui.first();
                    ui.selected.set(first + i);
                    ui.open();
                }
            });
        }
    }

    pub fn toggle(&self) {
        if self.window.is_visible() {
            self.window.set_visible(false);
        } else {
            if self.stale.get() {
                self.refresh();
            }
            self.set_scope(Scope::All);
            self.window.present();
            self.input.grab_focus();
        }
    }

    fn refresh(&self) {
        self.stale.set(false);
        self.catalog.replace(Catalog::discover());
        self.sync();
        self.render();
    }
    pub fn sync(&self) {
        self.catalog
            .borrow_mut()
            .sync(&self.prefs.borrow(), self.library.borrow().ranking);
    }

    fn set_scope(&self, scope: Scope) {
        self.scope.set(scope);
        self.input.set_placeholder_text(Some(match scope {
            Scope::Apps => "Search applications…",
            Scope::Links => "Find a quicklink or type gh rust…",
            Scope::Snippets => "Find a snippet…",
            _ => "Search apps, links and commands…",
        }));
        self.input.set_text("");
        self.render();
        self.input.grab_focus();
    }

    pub fn render(&self) {
        let lib = self.library.borrow();
        let scope = self.scope.get();
        let q = self.input.text();
        let items = results(&self.catalog.borrow().items, &lib, &q, scope);
        let heading = if items.is_empty() {
            "No matches"
        } else if scope != Scope::All {
            scope.label()
        } else if !q.is_empty() {
            "Results"
        } else if items[0].usage.pinned {
            "Pinned & most used"
        } else if items[0].usage.count > 0 {
            "Most used"
        } else {
            "Suggestions"
        };
        self.caption.set_text(heading);
        self.status
            .set_text(if matches!(scope, Scope::Links | Scope::Snippets) {
                "Ctrl+N  New     Ctrl+E  Edit"
            } else {
                "Tab  Filter     Ctrl+P  Pin     Ctrl+E  Edit"
            });
        self.matches.replace(items);
        self.selected.set(0);
        self.paint();
    }

    fn first(&self) -> usize {
        self.selected.get().saturating_sub(VISIBLE - 1)
    }
    fn paint(&self) {
        let matches = self.matches.borrow();
        let catalog = self.catalog.borrow();
        let active = self.selected.get();
        for (n, row) in self.rows.iter().enumerate() {
            let pos = self.first() + n;
            let Some(item) = matches.get(pos) else {
                row.button.set_visible(false);
                continue;
            };
            row.button.set_visible(true);
            row.paint(item, &catalog, self.library.borrow().icons);
            if pos == active {
                row.button.add_css_class("selected");
            } else {
                row.button.remove_css_class("selected");
            }
        }
        self.action.set_visible(!matches.is_empty());
        if let Some(item) = matches.get(active) {
            self.action.set_text(match item.kind {
                Kind::Snippet | Kind::Answer => "Copy  ↵",
                Kind::Command => "Run  ↵",
                _ => "Open  ↵",
            });
        }
    }
    pub fn current(&self) -> Option<Item> {
        self.matches.borrow().get(self.selected.get()).cloned()
    }
    fn step(&self, d: isize) {
        let n = self.matches.borrow().len();
        if n > 0 {
            self.selected
                .set((self.selected.get() as isize + d).rem_euclid(n as isize) as usize);
            self.paint();
        }
    }
    fn pin(&self) {
        if let Some(item) = self.current().filter(|i| i.pinnable()) {
            let mut prefs = self.prefs.borrow_mut();
            prefs.history.entry(item.target).or_default().pinned = !item.usage.pinned;
            let saved = prefs.save();
            drop(prefs);
            self.sync();
            self.render();
            if saved.is_err() {
                self.status.set_text("Could not save your pin");
            }
        }
    }

    fn open(self: &Rc<Self>) {
        let Some(item) = self.current() else { return };
        let id = item.target.as_str();
        if item.kind == Kind::Command {
            match id {
                ":settings" => self.settings(),
                ":quit" => self.window.application().unwrap().quit(),
                ":links" => self.set_scope(Scope::Links),
                ":snippets" => self.set_scope(Scope::Snippets),
                ":refresh" => self.refresh(),
                _ => {}
            }
            return;
        }
        let context = gtk::prelude::WidgetExt::display(&self.window).app_launch_context();
        let launch = |uri: &str| gio::AppInfo::launch_default_for_uri(uri, Some(&context));
        let result = match item.kind {
            Kind::App => {
                let catalog = self.catalog.borrow();
                let Some(app) = catalog.apps.get(id) else {
                    return;
                };
                app.launch(&[], Some(&context))
            }
            Kind::Folder => {
                let path = if id == "home" {
                    glib::home_dir()
                } else {
                    id.into()
                };
                launch(&gio::File::for_path(path).uri())
            }
            Kind::Answer => {
                self.window.clipboard().set_text(id);
                Ok(())
            }
            Kind::Quicklink => {
                let q = self.input.text();
                let term = q
                    .trim()
                    .split_once(char::is_whitespace)
                    .map(|(_, v)| v)
                    .unwrap_or("");
                let url = self
                    .library
                    .borrow()
                    .links
                    .iter()
                    .find(|e| e.key == id)
                    .and_then(|e| e.link(term));
                let Some(url) = url else {
                    self.input.set_text(&format!("{id} "));
                    self.input.set_position(-1);
                    return;
                };
                launch(&url)
            }
            Kind::Snippet => {
                let now = glib::DateTime::now_local().ok();
                let stamp = |format: &str| {
                    now.as_ref()
                        .and_then(|d| d.format(format).ok())
                        .unwrap_or_default()
                };
                if let Some(e) = self.library.borrow().snippet(id) {
                    self.window
                        .clipboard()
                        .set_text(&e.expand(&stamp("%Y-%m-%d"), &stamp("%H:%M")));
                }
                Ok(())
            }
            Kind::Web | Kind::Url => launch(id),
            _ => return,
        };
        if let Err(err) = result {
            self.status.set_text(&format!("Could not open · {err}"));
            return;
        }
        if item.kind == Kind::App && self.library.borrow().ranking {
            let mut p = self.prefs.borrow_mut();
            record_launch(&mut p, &item, true);
            let saved = p.save();
            drop(p);
            self.sync();
            if saved.is_err() {
                eprintln!("Kite could not save launch counts.")
            }
        }
        self.window.set_visible(false);
    }
}
