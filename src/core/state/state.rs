use crate::core::card::types::CardType;
use crate::core::state::reader::{ApplicationReaderState, ReaderStatus};
use crate::core::state::session::SessionState;

#[derive(Debug, Default)]
pub struct ApplicationState {
    readers: ApplicationReaderState,
    session: SessionState,
}

// Readers
impl ApplicationState {
    // Getters
    pub fn readers(&self) -> &ApplicationReaderState {
        &self.readers
    }

    pub fn select_reader(&mut self, reader_name: &str) -> bool {
        self.readers.set_selected_reader(reader_name)
    }

    pub fn selected_reader(&self) -> Option<&str> {
        self.readers.selected_reader()
    }

    // Setters
    pub fn set_readers(&mut self, readers: Vec<String>) {
        self.readers = ApplicationReaderState::from_readers(readers);
    }

    pub fn set_reader_status(&mut self, reader_name: &str, status: ReaderStatus) -> bool {
        self.readers.set_reader_status(reader_name, status)
    }

    pub fn set_reader_error(&mut self, message: String) {
        self.readers = ApplicationReaderState::Error(message);
    }
}

// Session
impl ApplicationState {
    pub fn session(&self) -> &SessionState {
        &self.session
    }

    pub fn set_session(&mut self, uid: Vec<u8>, atr: Vec<u8>, card_type: CardType) {
        self.session = SessionState::Card {
            uid,
            atr,
            card_type,
        }
    }

    pub fn set_session_reading(&mut self) {
        self.session = SessionState::Reading;
    }

    pub fn set_session_error(&mut self, message: String) {
        self.session = SessionState::Error(message);
    }

    pub fn clear_session(&mut self) {
        self.session = SessionState::Empty;
    }
}
