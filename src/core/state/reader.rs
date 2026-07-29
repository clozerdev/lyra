#[derive(Debug, Clone, Default)]
pub enum ApplicationReaderState {
    #[default]
    Loading,
    NoReaders,
    Available {
        readers: Vec<String>,
        selected: Option<String>,
        status: ReaderStatus,
    },
    Error(String),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ReaderStatus {
    #[default]
    Unknown,
    Empty,
    CardPresent,
}

impl ApplicationReaderState {
    pub fn from_readers(readers: Vec<String>) -> Self {
        if readers.is_empty() {
            return Self::NoReaders;
        }

        let selected = readers.first().cloned();
        Self::Available {
            readers,
            selected,
            status: ReaderStatus::Unknown,
        }
    }

    pub fn status_label(&self) -> &'static str {
        match self {
            ApplicationReaderState::Loading => "Detecting...",
            ApplicationReaderState::NoReaders => "No readers found",
            ApplicationReaderState::Available { status, .. } => status.label(),
            ApplicationReaderState::Error(_) => "Unavailable",
        }
    }

    // Getters
    pub fn readers(&self) -> &[String] {
        match self {
            Self::Available { readers, .. } => readers,
            _ => &[],
        }
    }

    pub fn selected_reader(&self) -> Option<&str> {
        match self {
            Self::Available { selected, .. } => selected.as_deref(),
            _ => None,
        }
    }

    // Setters
    pub fn set_selected_reader(&mut self, reader_name: &str) -> bool {
        let Self::Available {
            readers,
            selected,
            status,
        } = self
        else {
            return false;
        };

        if !readers.iter().any(|r| r == reader_name) {
            return false;
        }

        if selected.as_deref() == Some(reader_name) {
            return false;
        }

        *selected = Some(reader_name.to_owned());
        *status = ReaderStatus::Unknown;

        true
    }

    pub fn set_reader_status(&mut self, reader_name: &str, new_status: ReaderStatus) -> bool {
        let Self::Available {
            selected, status, ..
        } = self
        else {
            return false;
        };

        if selected.as_deref() != Some(reader_name) {
            return false;
        }

        if *status == new_status {
            return false;
        }

        *status = new_status;
        true
    }
}

impl ReaderStatus {
    pub fn label(&self) -> &'static str {
        match self {
            ReaderStatus::Unknown => "Unknown",
            ReaderStatus::Empty => "No card present",
            ReaderStatus::CardPresent => "Card present",
        }
    }
}
