#[derive(Debug)]
pub enum CardType {
    Unknown,
    MifareClassic1K,
    MifareClassic4K,
    MifareUltralight,
    MifareDesfire,
}

pub struct CardCapacity {
    total_bytes: u32,
    total_sectors: u32,
}

impl CardType {
    pub fn from_atr(atr: &[u8]) -> Self {
        if atr.len() < 15 {
            return Self::Unknown;
        }

        // PC/SC pseudo-ATR for ISO1443-3 cards usually carries PICC type in C1.
        if atr[13] != 0x00 {
            return Self::Unknown;
        }

        match atr[14] {
            0x01 => Self::MifareClassic1K,
            0x02 => Self::MifareClassic4K,
            _ => Self::Unknown,
        }
    }

    pub fn info(&self) -> (&str, CardCapacity) {
        match self {
            CardType::Unknown => (
                "Unknown",
                CardCapacity {
                    total_bytes: 0,
                    total_sectors: 0,
                },
            ),
            CardType::MifareClassic1K => (
                "Mifare Classic 1K",
                CardCapacity {
                    total_bytes: 1024,
                    total_sectors: 16,
                },
            ),
            CardType::MifareClassic4K => (
                "Mifare Classic 4K",
                CardCapacity {
                    total_bytes: 4096,
                    total_sectors: 40,
                },
            ),
            CardType::MifareUltralight => (
                "Mifare Ultralight",
                CardCapacity {
                    total_bytes: 0,
                    total_sectors: 0,
                },
            ),
            CardType::MifareDesfire => (
                "Mifare Desfire",
                CardCapacity {
                    total_bytes: 0,
                    total_sectors: 0,
                },
            ),
        }
    }
}

impl CardCapacity {
    pub fn label(&self) -> String {
        format!("{} KiB", self.total_bytes / 1024)

        // format!(
        //     "{} bytes · {} blocks · {} sectors",
        //     self.total_bytes,
        //     self.total_sectors * 4,
        //     self.total_sectors
        // )
    }
}
