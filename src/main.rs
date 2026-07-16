mod config;

mod app;
mod ui;

use gtk::gio;
use gtk::glib;
use gtk::prelude::*;

use app::LyraApplication;
use config::RESOURCES_FILE;

fn main() -> glib::ExitCode {
    let res = gio::Resource::load(RESOURCES_FILE).expect("Could not load gresource file");
    gio::resources_register(&res);

    let app = LyraApplication::new();
    app.run()
}
