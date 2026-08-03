use gtk::glib;

mod imp {
    use std::cell::{Cell, RefCell};

    use adw::{prelude::ActionRowExt, subclass::prelude::*};
    use gtk::prelude::*;

    use glib::Properties;
    use gtk::{CompositeTemplate, glib};

    #[derive(CompositeTemplate, Properties)]
    #[properties(wrapper_type = super::PropertyRow)]
    #[template(resource = "/dev/clozer/Lyra/ui/widgets/models/property_row.ui")]
    pub struct PropertyRow {
        #[template_child(id = "copy_button")]
        copy_button: TemplateChild<gtk::Button>,

        #[property(get, set = Self::set_value)]
        value: RefCell<String>,

        #[property(get, set = Self::set_copyable)]
        copyable: Cell<bool>,
    }

    impl Default for PropertyRow {
        fn default() -> Self {
            Self {
                value: RefCell::new(String::from("Initial value")),
                copyable: Cell::new(false),
                copy_button: TemplateChild::default(),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PropertyRow {
        const NAME: &'static str = "LyraPropertyRow";
        type Type = super::PropertyRow;
        type ParentType = adw::ActionRow;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for PropertyRow {
        fn constructed(&self) {
            self.parent_constructed();

            self.init_row();
        }
    }

    impl WidgetImpl for PropertyRow {}

    impl ListBoxRowImpl for PropertyRow {}

    impl PreferencesRowImpl for PropertyRow {}

    impl ActionRowImpl for PropertyRow {}

    impl PropertyRow {
        fn init_row(&self) {
            self.obj().set_subtitle(&self.value.borrow());
            self.copy_button.set_visible(self.copyable.get());
        }

        fn set_value(&self, value: String) {
            if *self.value.borrow() == value {
                return;
            }

            self.value.replace(value.clone());
            self.obj().set_subtitle(&value);
        }

        fn set_copyable(&self, can_copy: bool) {
            if self.copyable.get() == can_copy {
                return;
            }

            self.copyable.set(can_copy);
            self.copy_button.set_visible(can_copy);
        }
    }
}

glib::wrapper! {
    pub struct PropertyRow(ObjectSubclass<imp::PropertyRow>)
        @extends adw::ActionRow, adw::PreferencesRow, gtk::ListBoxRow, gtk::Widget,
        @implements gtk::Accessible, gtk::Actionable, gtk::Buildable, gtk::ConstraintTarget;
}

impl PropertyRow {
    pub fn new() -> Self {
        glib::Object::builder().build()
    }
}
