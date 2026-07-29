use gtk::prelude::*;

use gtk::gio;
use gtk::glib;

use glib::Object;
use gtk::glib::subclass::types::ObjectSubclassIsExt;

use crate::application::LyraApplication;

use crate::core::card::session::Session;
use crate::core::card::session::format_bytes;
use crate::core::pcsc::PcscEvent;
use crate::core::pcsc::error::PcscError;
use crate::core::state::reader::{ApplicationReaderState, ReaderStatus};
use crate::core::state::session::SessionState;

mod imp {
    use adw::subclass::prelude::*;
    use gtk::CompositeTemplate;
    use gtk::glib::{self, types::StaticTypeExt};

    use crate::ui::widgets::reader_selector::ReaderSelector;
    use crate::ui::widgets::session_information::SessionInformation;

    #[derive(CompositeTemplate, Default)]
    #[template(resource = "/dev/clozer/Lyra/ui/main_window.ui")]
    pub struct LyraWindow {
        #[template_child(id = "reader_selector")]
        pub reader_selector: TemplateChild<ReaderSelector>,

        #[template_child(id = "session_information")]
        pub session_information: TemplateChild<SessionInformation>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for LyraWindow {
        const NAME: &'static str = "LyraWindow";
        type Type = super::LyraWindow;
        type ParentType = adw::ApplicationWindow;

        fn class_init(klass: &mut Self::Class) {
            ReaderSelector::ensure_type();
            SessionInformation::ensure_type();

            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for LyraWindow {
        fn constructed(&self) {
            self.parent_constructed();
            self.obj().init_selector();
        }
    }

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
    pub fn new(app: &LyraApplication) -> Self {
        Object::builder().property("application", Some(app)).build()
    }

    fn init_selector(&self) {
        let imp = self.imp();

        imp.reader_selector.connect_reader_selected(glib::clone!(
            #[weak(rename_to = window)]
            self,
            move |_, reader_name| {
                window.handle_reader_selected(&reader_name);
            }
        ));
    }

    pub fn setup_pcsc_events(&self, app: &LyraApplication) {
        let Some(receiver) = app.pcsc_event_receiver() else {
            return;
        };

        glib::MainContext::default().spawn_local(glib::clone!(
            #[weak(rename_to = window)]
            self,
            async move {
                while let Ok(event) = receiver.recv().await {
                    window.handle_pcsc_event(event);
                }
            }
        ));
    }

    fn render_ui(&self) {
        let app = self.app();

        app.read_app_state(|state| {
            self.update_reader_selector_ui(state.readers());
        });
    }

    fn render_session_ui(&self) {
        let app = self.app();
        app.read_app_state(|state| self.update_session_ui(state.session()));
    }

    fn update_session_ui(&self, session: &SessionState) {
        match session {
            SessionState::Empty => self.imp().session_information.clear(),
            SessionState::Card {
                uid,
                atr,
                card_type,
            } => {
                let uid = format_bytes(uid);
                let atr = format_bytes(atr);
                let (type_label, capacity) = card_type.info();
                let capacity = capacity.label();

                self.imp()
                    .session_information
                    .set_session_info(&uid, &atr, type_label, &capacity);
            }
            SessionState::Reading => self.imp().session_information.set_session_loading(),
            _ => println!("Need to implement"),
        }
    }

    fn update_reader_selector_ui(&self, state: &ApplicationReaderState) {
        let selector = &self.imp().reader_selector;

        match state {
            ApplicationReaderState::Available {
                readers, selected, ..
            } => selector.set_reader_list(readers, selected.as_deref()),
            _ => selector.clear(),
        }

        selector.set_status(state.status_label());
    }

    fn update_reader_status_ui(&self, state: &ApplicationReaderState) {
        let status = match state {
            ApplicationReaderState::Loading => "Detecting readers...",
            ApplicationReaderState::NoReaders => "No readers found",
            ApplicationReaderState::Available { status, .. } => match status {
                ReaderStatus::Unknown => "Checking...",
                ReaderStatus::Empty => "No card present",
                ReaderStatus::CardPresent => "Card present",
            },
            ApplicationReaderState::Error(_) => "Unavailable",
        };

        self.imp().reader_selector.set_status(status);
    }

    fn handle_reader_selected(&self, reader_name: &str) {
        let app = self.app();
        if !app.select_reader(reader_name) {
            return;
        }

        app.watch_reader(reader_name);
        self.imp()
            .reader_selector
            .set_selected_reader(Some(reader_name));

        // TODO: Check if this is worth it or not, because it seems in the UI like its a bug
        // self.render_reader_status();
    }

    fn handle_pcsc_event(&self, event: PcscEvent) {
        match event {
            PcscEvent::Readers(readers) => self.handle_readers_event(readers),
            PcscEvent::StatusChanged {
                reader_name,
                status,
            } => self.handle_reader_status_event(reader_name, status),
            PcscEvent::Session {
                reader_name,
                session,
            } => self.handle_session_event(reader_name, session),
            PcscEvent::SessionError { reader_name, error } => {
                self.handle_session_error_event(reader_name, error)
            }
            PcscEvent::Error(err) => self.handle_error_event(err),
        }
    }

    fn app(&self) -> LyraApplication {
        self.application()
            .and_downcast::<LyraApplication>()
            .expect("Window must belong to an application")
    }

    // Handler methods
    fn handle_readers_event(&self, readers: Vec<String>) {
        let app = self.app();
        app.set_readers(readers);

        if let Some(selected) = app.selected_reader() {
            app.watch_reader(&selected);
        }

        self.render_ui();
    }

    fn handle_reader_status_event(&self, reader_name: String, status: ReaderStatus) {
        let app = self.app();
        if !app.set_reader_status(&reader_name, status) {
            return;
        }

        app.read_app_state(|state| self.update_reader_status_ui(state.readers()));

        match status {
            ReaderStatus::CardPresent => {
                app.set_session_reading();
                app.request_session_info(reader_name);
            }
            _ => app.clear_session(),
        }

        self.render_session_ui();
    }

    fn handle_session_event(&self, reader_name: String, session: Session) {
        let app = self.app();
        if app.selected_reader() != Some(reader_name) {
            return;
        }

        app.set_session(session.uid, session.atr, session.card_type);
        self.render_session_ui();
    }

    fn handle_session_error_event(&self, reader_name: String, e: PcscError) {
        let app = self.app();
        if app.selected_reader() != Some(reader_name) {
            return;
        }

        app.set_session_error(e.to_string());
        self.render_session_ui();
    }

    fn handle_error_event(&self, e: PcscError) {
        let app = self.app();
        app.set_reader_error(e.to_string());
        // TODO: Render global error UI
    }
}
