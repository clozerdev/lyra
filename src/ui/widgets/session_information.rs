use adw::prelude::*;

use gtk::glib;
use gtk::glib::subclass::types::ObjectSubclassIsExt;

mod imp {
    use adw::subclass::prelude::*;

    use gtk::CompositeTemplate;
    use gtk::glib;
    use gtk::glib::types::StaticTypeExt;

    use crate::ui::widgets::PropertyRow;

    #[derive(CompositeTemplate, Default)]
    #[template(resource = "/dev/clozer/Lyra/ui/widgets/containers/session_information.ui")]
    pub struct SessionInformation {
        #[template_child(id = "uid_row")]
        pub uid_row: TemplateChild<PropertyRow>,

        #[template_child(id = "atr_row")]
        pub atr_row: TemplateChild<adw::ExpanderRow>,

        #[template_child(id = "type_row")]
        pub type_row: TemplateChild<PropertyRow>,

        #[template_child(id = "capacity_row")]
        pub capacity_row: TemplateChild<PropertyRow>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for SessionInformation {
        const NAME: &'static str = "SessionInformation";
        type Type = super::SessionInformation;
        type ParentType = adw::PreferencesGroup;

        fn class_init(klass: &mut Self::Class) {
            PropertyRow::ensure_type();

            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for SessionInformation {
        fn constructed(&self) {
            self.parent_constructed();
            self.obj().clear();
        }
    }

    impl WidgetImpl for SessionInformation {}

    impl PreferencesGroupImpl for SessionInformation {}
}

glib::wrapper! {
    pub struct SessionInformation(ObjectSubclass<imp::SessionInformation>)
        @extends gtk::Widget, adw::PreferencesGroup,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl SessionInformation {
    pub fn set_session_info(&self, uid: &str, atr: &str, card_type: &str, capacity: &str) {
        self.set_uid(uid, true);
        self.set_atr(atr);
        self.set_type(card_type);
        self.set_capacity(capacity);
    }

    pub fn set_session_loading(&self) {
        self.set_uid("Loading...", false);
        self.imp().atr_row.set_subtitle("Loading...");
        self.set_type("Loading...");
        self.set_capacity("Loading...");
    }

    fn set_uid(&self, uid: &str, copyable: bool) {
        self.imp().uid_row.set_value(uid);
        self.imp().uid_row.set_copyable(copyable);
    }

    fn set_atr(&self, atr: &str) {
        self.imp().atr_row.set_subtitle(atr);
    }

    pub fn set_type(&self, value: &str) {
        self.imp().type_row.set_value(value);
    }

    pub fn set_capacity(&self, capacity: &str) {
        self.imp().capacity_row.set_value(capacity);
    }

    pub fn clear(&self) {
        let imp = self.imp();

        self.set_uid("Not available", false);
        self.set_type("Unknown");
        self.set_capacity("Unknown");

        imp.atr_row.set_subtitle("Not available");
        imp.atr_row.set_expanded(false);
        imp.atr_row.set_enable_expansion(false);
    }
}
