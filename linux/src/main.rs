mod editor;
mod ui;
use gtk::{glib, prelude::*};
use kite_linux::{APP_ID, Catalog, library::Library, results, search::Scope, storage::Preferences};
use std::cell::OnceCell;

fn main() -> glib::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => {}
        [flag] if flag == "--version" => {
            println!("Kite {}", env!("CARGO_PKG_VERSION"));
            return glib::ExitCode::SUCCESS;
        }
        [flag, query] if flag == "--search" => {
            let mut catalog = Catalog::discover();
            let lib = Library::load();
            catalog.sync(&Preferences::load(), lib.ranking);
            for item in results(&catalog.items, &lib, query, Scope::All)
                .iter()
                .take(10)
            {
                println!("{}\t{}", item.kind.label(), item.name);
            }
            return glib::ExitCode::SUCCESS;
        }
        _ => {
            println!(
                "Usage: kite [--version | --search QUERY | --help]\nRun without arguments to show or hide the launcher."
            );
            return if args == ["--help"] {
                glib::ExitCode::SUCCESS
            } else {
                glib::ExitCode::FAILURE
            };
        }
    }
    let app = gtk::Application::new(Some(APP_ID), Default::default());
    let launcher = OnceCell::new();
    app.connect_activate(move |app| launcher.get_or_init(|| ui::Launcher::new(app)).toggle());
    app.run()
}
