use std::ffi::{IntoStringError, NulError};

#[derive(Debug)]
pub enum PcscError {
    Native(pcsc::Error),
    Conversion(IntoStringError),
    InvalidReaderName(NulError),
    OperationError(String),
}

impl std::fmt::Display for PcscError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Native(e) => write!(f, "PC/SC native error: {e}"),
            Self::Conversion(e) => write!(f, "Could not convert PC/SC string: {e}"),
            Self::InvalidReaderName(e) => write!(f, "Invalid PC/SC reader name: {e}"),
            Self::OperationError(e) => write!(f, "Error on operation: {e}"),
        }
    }
}

impl std::error::Error for PcscError {}

impl From<pcsc::Error> for PcscError {
    fn from(error: pcsc::Error) -> Self {
        Self::Native(error)
    }
}

impl From<NulError> for PcscError {
    fn from(error: NulError) -> Self {
        Self::InvalidReaderName(error)
    }
}
