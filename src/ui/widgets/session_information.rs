use adw::prelude::*;

use gtk::glib;
use gtk::glib::subclass::types::ObjectSubclassIsExt;

mod imp {
    use adw::subclass::prelude::*;

    use gtk::CompositeTemplate;
    use gtk::glib;

    #[derive(CompositeTemplate, Default)]
    #[template(resource = "/dev/clozer/Lyra/ui/session_information.ui")]
    pub struct SessionInformation {
        #[template_child(id = "uid_row")]
        pub uid_row: TemplateChild<adw::ActionRow>,

        #[template_child(id = "btn_copy_uid")]
        pub btn_copy_uid: TemplateChild<gtk::Button>,

        #[template_child(id = "atr_row")]
        pub atr_row: TemplateChild<adw::ExpanderRow>,

        #[template_child(id = "type_row")]
        pub type_row: TemplateChild<adw::ActionRow>,

        #[template_child(id = "capacity_row")]
        pub capacity_row: TemplateChild<adw::ActionRow>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for SessionInformation {
        const NAME: &'static str = "SessionInformation";
        type Type = super::SessionInformation;
        type ParentType = adw::PreferencesGroup;

        fn class_init(klass: &mut Self::Class) {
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
        self.set_uid(uid);
        self.set_atr(atr);

        self.imp().type_row.set_subtitle(card_type);
        self.imp().capacity_row.set_subtitle(capacity);
    }

    pub fn set_session_loading(&self) {
        self.imp().uid_row.set_subtitle("Loading...");
        self.imp().btn_copy_uid.set_sensitive(false);

        self.imp().atr_row.set_subtitle("Loading...");
        self.imp().type_row.set_subtitle("Loading...");
        self.imp().capacity_row.set_subtitle("Loading...");
    }

    fn set_uid(&self, uid: &str) {
        self.imp().uid_row.add_css_class("monospace");
        self.imp().uid_row.set_subtitle(uid);

        self.imp().btn_copy_uid.set_sensitive(true);
    }

    fn set_atr(&self, atr: &str) {
        self.imp().atr_row.add_css_class("monospace");
        self.imp().atr_row.set_subtitle(atr);
    }

    pub fn clear(&self) {
        let imp = self.imp();

        imp.uid_row.set_subtitle("Not available");
        // imp.uid_row.remove_css_class("monospace");

        imp.btn_copy_uid.set_sensitive(false);

        imp.atr_row.set_subtitle("Not available");
        imp.atr_row.set_expanded(false);
        // imp.atr_row.remove_css_class("monospace");
        imp.atr_row.set_enable_expansion(false);

        imp.type_row.set_subtitle("Unknown");
        imp.capacity_row.set_subtitle("Unknown");
    }
}
