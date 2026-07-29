use crate::core::apdu::apdu::ApduResponse;
use crate::core::apdu::command::get_uid_command;
use crate::core::apdu::{ApduError, ApduResponseError};
use crate::core::card::types::CardType;
use crate::core::pcsc::context::PcscContext;
use crate::core::pcsc::error::PcscError;

#[derive(Debug)]
pub struct Session {
    pub uid: Vec<u8>,
    pub atr: Vec<u8>,
    pub card_type: CardType,
}

pub fn card_session(context: &PcscContext, reader_name: &str) -> Result<Session, SessionError> {
    let uid = read_card_uid(context, reader_name)?;
    let atr = read_card_atr(context, reader_name)?;
    let card_type = CardType::from_atr(&atr);

    Ok(Session {
        uid,
        atr,
        card_type,
    })
}

fn read_card_uid(context: &PcscContext, reader_name: &str) -> Result<Vec<u8>, SessionError> {
    let command = get_uid_command().encode()?;
    let raw_response = context.transmit(reader_name, &command)?;
    let response = ApduResponse::try_from(raw_response)?;

    let sw = response.status_words();
    if !sw.is_success() || response.data().is_empty() {
        return Err(SessionError::EmptyUid);
    }

    Ok(response.data().to_vec())
}

pub fn read_card_atr(context: &PcscContext, reader_name: &str) -> Result<Vec<u8>, SessionError> {
    let card = context.card(reader_name)?;
    let status = card.status2_owned().map_err(PcscError::Native)?;

    Ok(status.atr().to_vec())
}

// TODO: Move this to another file
pub fn format_bytes(values: &[u8]) -> String {
    values
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Debug)]
pub enum SessionError {
    Encode(ApduError),
    Pcsc(PcscError),
    InvalidResponse(ApduResponseError),
    EmptyUid,
}

impl From<ApduError> for SessionError {
    fn from(err: ApduError) -> Self {
        Self::Encode(err)
    }
}

impl From<PcscError> for SessionError {
    fn from(err: PcscError) -> Self {
        Self::Pcsc(err)
    }
}

impl From<ApduResponseError> for SessionError {
    fn from(err: ApduResponseError) -> Self {
        Self::InvalidResponse(err)
    }
}

impl std::fmt::Display for SessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SessionError::Encode(e) => write!(f, "Could not encode GET UID APDU: {e}"),
            SessionError::Pcsc(e) => write!(f, "PC/SC operation failed while getting session: {e}"),
            SessionError::InvalidResponse(e) => write!(f, "Invalid APDU response: {e}"),
            SessionError::EmptyUid => write!(f, "APDU succeeded but returned no UID"),
        }
    }
}

impl std::error::Error for SessionError {}
