#[rustfmt::skip]
mod config;

mod application;
mod core;
mod ui;
mod window;

use gtk::prelude::*;
use gtk::{gio, glib};

use application::LyraApplication;
use config::RESOURCES_FILE;

fn main() -> glib::ExitCode {
    let res = gio::Resource::load(RESOURCES_FILE).expect("Could not load gresource file");
    gio::resources_register(&res);

    let app = LyraApplication::new();
    app.run()
}
