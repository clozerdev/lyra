use adw::prelude::*;

use gtk::glib;
use gtk::glib::subclass::types::ObjectSubclassIsExt;

mod imp {
    use std::cell::RefCell;
    use std::sync::OnceLock;

    use adw::subclass::prelude::*;

    use gtk::glib;
    use gtk::glib::subclass::Signal;
    use gtk::glib::types::{StaticType, StaticTypeExt};
    use gtk::{CompositeTemplate, TemplateChild};

    use crate::ui::widgets::PropertyRow;

    #[derive(CompositeTemplate, Default)]
    #[template(resource = "/dev/clozer/Lyra/ui/widgets/selectors/reader_selector.ui")]
    pub struct ReaderSelector {
        #[template_child(id = "reader_expander_row")]
        pub reader_expander_row: TemplateChild<adw::ExpanderRow>,

        #[template_child(id = "reader_status_row")]
        pub reader_status_row: TemplateChild<PropertyRow>,

        pub reader_rows: RefCell<Vec<adw::ActionRow>>,
        pub reader_buttons: RefCell<Vec<(String, gtk::CheckButton)>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ReaderSelector {
        const NAME: &'static str = "ReaderSelector";
        type Type = super::ReaderSelector;
        type ParentType = adw::PreferencesGroup;

        fn class_init(klass: &mut Self::Class) {
            PropertyRow::ensure_type();

            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for ReaderSelector {
        fn constructed(&self) {
            self.parent_constructed();
            self.obj().clear();
        }

        fn signals() -> &'static [Signal] {
            static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();

            SIGNALS.get_or_init(|| {
                vec![
                    Signal::builder("reader-selected")
                        .param_types([String::static_type()])
                        .build(),
                ]
            })
        }
    }

    impl WidgetImpl for ReaderSelector {}

    impl PreferencesGroupImpl for ReaderSelector {}
}

glib::wrapper! {
    pub struct ReaderSelector(ObjectSubclass<imp::ReaderSelector>)
        @extends gtk::Widget, adw::PreferencesGroup,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl ReaderSelector {
    // Setters
    pub fn set_reader_list(&self, readers: &[String], selected: Option<&str>) {
        self.remove_reader_rows();

        let imp = self.imp();
        if readers.is_empty() {
            imp.reader_expander_row.set_subtitle("No devices");
            imp.reader_expander_row.set_enable_expansion(false);
            return;
        }

        let mut group: Option<gtk::CheckButton> = None;
        for reader_name in readers {
            let is_selected = selected == Some(reader_name.as_str());
            let (row, button) = create_reader_row(self, reader_name, is_selected, group.as_ref());

            if group.is_none() {
                group = Some(button.clone());
            }

            let item = (reader_name.clone(), button);

            imp.reader_expander_row.add_row(&row);
            imp.reader_buttons.borrow_mut().push(item);
            imp.reader_rows.borrow_mut().push(row);
        }

        self.update_selected_reader_ui(selected);
        imp.reader_expander_row.set_enable_expansion(true);
        imp.reader_expander_row.set_expanded(false);
    }

    pub fn set_selected_reader(&self, selected: Option<&str>) {
        let imp = self.imp();

        for (name, button) in imp.reader_buttons.borrow().iter() {
            let should_be_active = selected == Some(name.as_str());

            if button.is_active() != should_be_active {
                button.set_active(should_be_active);
            }
        }

        self.update_selected_reader_ui(selected);
    }

    pub fn set_status(&self, reader_status: &str) {
        self.imp().reader_status_row.set_value(reader_status);
    }

    pub fn clear(&self) {
        self.remove_reader_rows();

        let imp = self.imp();

        imp.reader_expander_row.set_expanded(false);
        imp.reader_expander_row.set_enable_expansion(false);
        self.update_selected_reader_ui(None);

        imp.reader_status_row.set_value("Unknown");
    }

    fn update_selected_reader_ui(&self, selected: Option<&str>) {
        let imp = self.imp();
        let text = selected.unwrap_or("No device selected");

        imp.reader_expander_row.set_subtitle(text);
        imp.reader_expander_row.set_tooltip_text(selected);
    }

    fn remove_reader_rows(&self) {
        let imp = self.imp();

        for row in imp.reader_rows.take() {
            imp.reader_expander_row.remove(&row);
        }

        imp.reader_buttons.borrow_mut().clear();
    }

    // Aux API
    pub fn connect_reader_selected<F>(&self, callback: F) -> glib::SignalHandlerId
    where
        F: Fn(&Self, String) + 'static,
    {
        self.connect_local("reader-selected", false, move |values| {
            let selector = values[0]
                .get::<ReaderSelector>()
                .expect("Invalid ReaderSelector");

            let reader_name = values[1]
                .get::<String>()
                .expect("Invalid reader-selected argument");

            callback(&selector, reader_name);

            None
        })
    }
}

fn create_reader_row(
    selector: &ReaderSelector,
    reader_name: &str,
    selected: bool,
    group: Option<&gtk::CheckButton>,
) -> (adw::ActionRow, gtk::CheckButton) {
    let check_button = gtk::CheckButton::new();

    if let Some(group) = group {
        check_button.set_group(Some(group));
    }

    check_button.set_active(selected);
    check_button.set_valign(gtk::Align::Center);

    let row = adw::ActionRow::builder()
        .title(reader_name)
        .title_lines(2)
        .activatable(true)
        .tooltip_text(reader_name)
        .build();

    row.add_suffix(&check_button);
    row.set_activatable_widget(Some(&check_button));

    let reader_name = reader_name.to_owned();
    check_button.connect_toggled(glib::clone!(
        #[weak]
        selector,
        move |button| {
            if !button.is_active() {
                return;
            }

            selector.emit_by_name::<()>("reader-selected", &[&reader_name]);
        }
    ));

    (row, check_button)
}
