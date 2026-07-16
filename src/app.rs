use gtk::gio;
use gtk::glib;

use glib::Object;

use crate::config::APP_ID;

mod imp {
    use adw::subclass::prelude::*;
    use gtk::glib;
    use gtk::prelude::*;

    use crate::ui::window::LyraWindow;

    #[derive(Default)]
    pub struct LyraApplication {}

    #[glib::object_subclass]
    impl ObjectSubclass for LyraApplication {
        const NAME: &'static str = "LyraApplication";
        type Type = super::LyraApplication;
        type ParentType = adw::Application;
    }

    impl ObjectImpl for LyraApplication {}

    impl ApplicationImpl for LyraApplication {
        fn activate(&self) {
            self.parent_activate();

            let app = self.obj();
            if let Some(window) = app.active_window() {
                window.present();
                return;
            }

            let window = LyraWindow::new(&app);
            window.present();
        }
    }

    impl GtkApplicationImpl for LyraApplication {}

    impl AdwApplicationImpl for LyraApplication {}
}

glib::wrapper! {
    pub struct LyraApplication(ObjectSubclass<imp::LyraApplication>)
        @extends gio::Application, gtk::Application, adw::Application,
        @implements gio::ActionMap, gio::ActionGroup;
}

impl LyraApplication {
    pub(crate) fn new() -> Self {
        Object::builder().property("application-id", APP_ID).build()
    }
}
