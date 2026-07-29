/*
* An APDU command has a mandatory 4-byte header and an optional body:
*   - CLA (1B): Class byte: industry (0x00), proprietary (0x80), chaining (bit 4)
*   - INS (1B): Instruction: identifies the command
*   - P1, P2 (1B, 1B): Parameters: command-specific
*   - Lc: Length of command data; absent if no data sent to card
*   - Data: Command data field, Lc bytes long
*   - Le: Expected response length; 0x00 = up to 256 bytes; absent if no response expected
* */

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Apdu {
    cla: u8,       // Instruction class: indicates the type of command
    ins: Ins,      // Instruction code: indicates the specific command (e.g. "load keys")
    p1: u8,        // Instruction parameter 1 for the command
    p2: u8,        // Instruction parameter 2 for the command
    data: Vec<u8>, // Command data to be sent (`lc` is calculated as data.len())
    le: Option<u8>,
}

impl Apdu {
    pub fn new(ins: impl Into<Ins>) -> Self {
        Self {
            cla: 0,
            ins: ins.into(),
            p1: 0,
            p2: 0,
            data: Vec::new(),
            le: None,
        }
    }

    pub fn encode(&self) -> Result<Vec<u8>, ApduError> {
        let data_len = u8::try_from(self.data.len()).map_err(|_| ApduError::DataTooLong {
            length: self.data.len(),
            maximum: u8::MAX as usize,
        })?;

        // 4 first bytes always takes CLA INS P1 P2
        // If there is data, we need one more byte for LC and add the byte for the length
        let le = usize::from(self.le.is_some());
        let capacity = usize::from(!self.data.is_empty()) + self.data.len() + le;
        let mut bytes = Vec::with_capacity(4 + capacity);

        // Header: CLA INS P1 P2
        bytes.extend_from_slice(&[self.cla, self.ins.code(), self.p1, self.p2]);

        if !self.data.is_empty() {
            bytes.push(data_len);
            bytes.extend_from_slice(&self.data);
        }

        if let Some(le) = self.le {
            bytes.push(le);
        }

        Ok(bytes)
    }
}

impl Apdu {
    pub fn cla(&self) -> u8 {
        self.cla
    }

    pub fn ins(&self) -> Ins {
        self.ins
    }

    pub fn p1(&self) -> u8 {
        self.p1
    }

    pub fn p2(&self) -> u8 {
        self.p2
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    pub fn le(&self) -> Option<u8> {
        self.le
    }
}

impl Apdu {
    pub fn set_cla(&mut self, value: u8) -> &mut Self {
        self.cla = value;
        self
    }

    pub fn set_p1(&mut self, value: u8) -> &mut Self {
        self.p1 = value;
        self
    }

    pub fn set_p2(&mut self, value: u8) -> &mut Self {
        self.p2 = value;
        self
    }

    pub fn set_params(&mut self, p1: u8, p2: u8) -> &mut Self {
        self.p1 = p1;
        self.p2 = p2;
        self
    }

    pub fn set_data(&mut self, data: impl Into<Vec<u8>>) -> &mut Self {
        self.data = data.into();
        self
    }

    pub fn clear_data(&mut self) -> &mut Self {
        self.data.clear();
        self
    }

    pub fn set_le(&mut self, value: u8) -> &mut Self {
        self.le = Some(value);
        self
    }

    pub fn clear_le(&mut self) -> &mut Self {
        self.le = None;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApduError {
    DataTooLong { length: usize, maximum: usize },
}

impl std::fmt::Display for ApduError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApduError::DataTooLong { length, maximum } => {
                write!(
                    f,
                    "APDU data is too long: {length} bytes; maximum is {maximum}"
                )
            }
        }
    }
}

impl std::error::Error for ApduError {}

// TODO: by now we keep only GetData, implement more instructions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ins {
    GetData,
    Other(u8),
}

impl Ins {
    /// Get the code that corresponds to this instruction
    pub const fn code(self) -> u8 {
        match self {
            Self::GetData => 0xca,
            Self::Other(code) => code,
        }
    }
}

impl From<u8> for Ins {
    fn from(code: u8) -> Self {
        match code {
            0xcb => Ins::GetData,
            n => Ins::Other(n),
        }
    }
}

impl From<Ins> for u8 {
    fn from(instruction: Ins) -> Self {
        instruction.code()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApduResponse {
    status_words: StatusWords, // Status words
    data: Vec<u8>,             // Buffer
}

impl ApduResponse {
    pub fn new(status_words: StatusWords, data: &[u8]) -> Self {
        Self {
            status_words,
            data: data.to_vec(),
        }
    }

    pub fn status_words(&self) -> StatusWords {
        self.status_words
    }

    pub fn data(&self) -> &[u8] {
        self.data.as_ref()
    }
}

impl TryFrom<Vec<u8>> for ApduResponse {
    type Error = ApduResponseError;

    fn try_from(mut bytes: Vec<u8>) -> Result<Self, Self::Error> {
        if bytes.len() < 2 {
            return Err(ApduResponseError::MissingStatusWord {
                length: bytes.len(),
            });
        }

        let len = bytes.len();

        let sw1 = bytes[len - 2];
        let sw2 = bytes[len - 1];
        let status = StatusWords::from(u16::from_be_bytes([sw1, sw2]));

        bytes.truncate(len - 2);

        Ok(Self {
            status_words: status,
            data: bytes,
        })
    }
}

impl AsRef<[u8]> for ApduResponse {
    fn as_ref(&self) -> &[u8] {
        self.data()
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum StatusWords {
    Success,
    Other(u16),
}

impl StatusWords {
    pub const fn code(self) -> u16 {
        match self {
            StatusWords::Success => 0x9000,
            StatusWords::Other(n) => n,
        }
    }

    pub fn is_success(self) -> bool {
        self == StatusWords::Success
    }
}

impl From<u16> for StatusWords {
    fn from(status: u16) -> Self {
        match status {
            0x9000 => StatusWords::Success,
            n => StatusWords::Other(n),
        }
    }
}

impl From<StatusWords> for u16 {
    fn from(sw: StatusWords) -> Self {
        sw.code()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApduResponseError {
    MissingStatusWord { length: usize },
}

impl std::fmt::Display for ApduResponseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApduResponseError::MissingStatusWord { length } => {
                write!(
                    f,
                    "APDU response contains {length} bytes; at least 2 are required"
                )
            }
        }
    }
}

impl std::error::Error for ApduResponseError {}

#[cfg(test)]
mod tests {
    use crate::core::apdu::command::get_uid_command;

    #[test]
    fn encode_get_uid_apdu() {
        let apdu = get_uid_command();
        let bytes = apdu.encode().expect("GET UID APDU should be encodable");

        assert_eq!(bytes, [0xFF, 0xCA, 0x00, 0x00, 0x00])
    }
}
