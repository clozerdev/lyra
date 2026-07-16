use gtk::glib;

mod imp {
    use adw::subclass::prelude::*;

    use gtk::glib;
    use gtk::{CompositeTemplate, TemplateChild};

    #[derive(CompositeTemplate, Default)]
    #[template(resource = "/dev/clozer/Lyra/ui/reader_selector.ui")]
    pub struct ReaderSelector {
        #[template_child(id = "readers_list")]
        pub reader_list: TemplateChild<gtk::ListBox>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ReaderSelector {
        const NAME: &'static str = "ReaderSelector";
        type Type = super::ReaderSelector;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for ReaderSelector {}

    impl WidgetImpl for ReaderSelector {}

    impl BoxImpl for ReaderSelector {}
}

glib::wrapper! {
    pub struct ReaderSelector(ObjectSubclass<imp::ReaderSelector>)
        @extends gtk::Widget, gtk::Box,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl ReaderSelector {}

