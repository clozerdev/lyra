use gtk::gio::prelude::*;
use gtk::prelude::*;

use gtk::gio;
use gtk::glib;

use glib::Object;
use glib::subclass::types::ObjectSubclassIsExt;

use async_channel::Receiver;

use crate::config::APP_ID;

use crate::core::card::types::CardType;
use crate::core::pcsc::worker::{PcscWorker, SendCommandError};
use crate::core::pcsc::{PcscCommand, PcscEvent};
use crate::core::state::reader::ReaderStatus;
use crate::core::state::state::ApplicationState;

mod imp {
    use std::cell::RefCell;

    use adw::subclass::prelude::*;
    use async_channel::Receiver;
    use gtk::prelude::*;

    use gtk::glib;

    use crate::application::setup_style;
    use crate::core::pcsc::PcscEvent;
    use crate::core::pcsc::worker::PcscWorker;
    use crate::core::state::state::ApplicationState;
    use crate::window::LyraWindow;

    #[derive(Default)]
    pub struct LyraApplication {
        pub state: RefCell<ApplicationState>,

        pub pcsc_worker: RefCell<Option<PcscWorker>>,
        pub pcsc_event_receiver: RefCell<Option<Receiver<PcscEvent>>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for LyraApplication {
        const NAME: &'static str = "LyraApplication";
        type Type = super::LyraApplication;
        type ParentType = adw::Application;
    }

    impl ObjectImpl for LyraApplication {}

    impl ApplicationImpl for LyraApplication {
        fn startup(&self) {
            self.parent_startup();

            setup_style();

            self.obj().setup_gactions();
            self.obj().setup_accels();
            self.obj().setup_pcsc_worker();
        }

        fn activate(&self) {
            self.parent_activate();

            let app = self.obj();
            if let Some(window) = app.active_window() {
                window.present();
                return;
            }

            let window = LyraWindow::new(&app);
            window.setup_pcsc_events(&app);

            app.request_readers();
            window.present();
        }

        fn shutdown(&self) {
            self.obj().close_pcsc_worker();
            self.parent_shutdown();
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

impl Default for LyraApplication {
    fn default() -> Self {
        Self::new()
    }
}

impl LyraApplication {
    pub fn new() -> Self {
        Object::builder().property("application-id", APP_ID).build()
    }

    // Readers
    pub fn select_reader(&self, reader_name: &str) -> bool {
        self.imp().state.borrow_mut().select_reader(reader_name)
    }

    pub fn selected_reader(&self) -> Option<String> {
        self.read_app_state(|state| state.selected_reader().map(str::to_owned))
    }

    pub fn set_readers(&self, readers: Vec<String>) {
        self.imp().state.borrow_mut().set_readers(readers);
    }

    pub fn set_reader_status(&self, reader_name: &str, status: ReaderStatus) -> bool {
        self.imp()
            .state
            .borrow_mut()
            .set_reader_status(reader_name, status)
    }

    pub fn set_reader_error(&self, error_message: impl Into<String>) {
        self.imp()
            .state
            .borrow_mut()
            .set_reader_error(error_message.into());
    }

    pub fn watch_reader(&self, reader_name: &str) {
        let cmd = PcscCommand::Watch(reader_name.to_owned());

        if let Err(error) = self.send_pcsc_command(cmd) {
            eprintln!("Error requesting reader watch: {error}");
        }
    }

    // Session
    pub fn set_session(&self, uid: Vec<u8>, atr: Vec<u8>, card_type: CardType) {
        self.imp()
            .state
            .borrow_mut()
            .set_session(uid, atr, card_type);
    }

    pub fn set_session_reading(&self) {
        self.imp().state.borrow_mut().set_session_reading();
    }

    pub fn clear_session(&self) {
        self.imp().state.borrow_mut().clear_session();
    }

    pub fn set_session_error(&self, message: impl Into<String>) {
        self.imp()
            .state
            .borrow_mut()
            .set_session_error(message.into());
    }

    // Setup methods
    fn setup_pcsc_worker(&self) {
        let (s, r) = async_channel::unbounded::<PcscEvent>();
        let worker = PcscWorker::new(s);

        self.imp().pcsc_worker.replace(Some(worker));
        self.imp().pcsc_event_receiver.replace(Some(r));
    }

    fn close_pcsc_worker(&self) {
        let Some(mut worker) = self.imp().pcsc_worker.take() else {
            return;
        };

        worker.shutdown();
    }

    fn send_pcsc_command(&self, cmd: PcscCommand) -> Result<(), SendCommandError> {
        let worker = self.imp().pcsc_worker.borrow();
        let Some(worker) = worker.as_ref() else {
            return Err(async_channel::SendError(cmd));
        };

        worker.send_command(cmd)
    }

    // Public API
    pub fn request_readers(&self) {
        if let Err(e) = self.send_pcsc_command(PcscCommand::ListReaders) {
            eprintln!("Error requesting readers: {e}");
        }
    }

    pub fn request_session_info(&self, reader_name: String) {
        if let Err(e) = self.send_pcsc_command(PcscCommand::GetSession(reader_name)) {
            eprintln!("Error requesting session info: {e}");
        }
    }

    // Getters
    pub fn pcsc_event_receiver(&self) -> Option<Receiver<PcscEvent>> {
        self.imp().pcsc_event_receiver.take()
    }

    // Aux
    pub fn read_app_state<R>(&self, f: impl FnOnce(&ApplicationState) -> R) -> R {
        let state = self.imp().state.borrow();
        f(&state)
    }

    // GActions & accels
    fn setup_gactions(&self) {
        let action_quit = gio::ActionEntry::builder("quit")
            .activate(move |app: &Self, _, _| {
                app.quit();
            })
            .build();

        self.add_action_entries([action_quit]);
    }

    fn setup_accels(&self) {
        // self.set_accels_for_action("win.help", &["F1"]);
        // self.set_accels_for_action("window.close", &["<Control>w"]);
        self.set_accels_for_action("win.preferences", &["<Control>comma"]);
        self.set_accels_for_action("app.quit", &["<Control>q"]);
    }
}

fn setup_style() {
    gtk::Window::set_default_icon_name(APP_ID);

    install_css();
}

fn install_css() {
    let provider = gtk::CssProvider::new();
    provider.load_from_resource("/dev/clozer/Lyra/style.css");

    let display = gtk::gdk::Display::default().expect("Could not connect to a display.");
    gtk::style_context_add_provider_for_display(
        &display,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}
