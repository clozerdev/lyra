use gtk::gio;
use gtk::glib;

use glib::Object;

use crate::app::LyraApplication;

mod imp {
    use adw::subclass::prelude::*;
    use gtk::CompositeTemplate;
    use gtk::glib::{self, types::StaticTypeExt};

    use crate::ui::widgets::reader_selector::ReaderSelector;

    #[derive(CompositeTemplate, Default)]
    #[template(resource = "/dev/clozer/Lyra/ui/main_window.ui")]
    pub struct LyraWindow {
        #[template_child(id = "reader_selector")]
        pub(super) reader_selector: TemplateChild<ReaderSelector>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for LyraWindow {
        const NAME: &'static str = "LyraWindow";
        type Type = super::LyraWindow;
        type ParentType = adw::ApplicationWindow;

        fn class_init(klass: &mut Self::Class) {
            ReaderSelector::ensure_type();

            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for LyraWindow {}

    impl WidgetImpl for LyraWindow {}

    impl WindowImpl for LyraWindow {}

    impl ApplicationWindowImpl for LyraWindow {}

    impl AdwApplicationWindowImpl for LyraWindow {}
}

glib::wrapper! {
    pub struct LyraWindow(ObjectSubclass<imp::LyraWindow>)
        @extends gtk::Widget, gtk::Window, gtk::ApplicationWindow, adw::ApplicationWindow,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

impl LyraWindow {
    pub(crate) fn new(app: &LyraApplication) -> Self {
        Object::builder().property("application", Some(app)).build()
    }
}
