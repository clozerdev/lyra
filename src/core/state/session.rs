use crate::core::card::types::CardType;

#[derive(Debug, Default)]
pub enum SessionState {
    #[default]
    Empty,
    Reading,
    Card {
        uid: Vec<u8>,
        atr: Vec<u8>,
        card_type: CardType,
    },
    Error(String),
}

impl SessionState {
    pub fn uid(&self) -> Option<&[u8]> {
        let Self::Card { uid, .. } = self else {
            return None;
        };

        Some(&uid)
    }

    pub fn atr(&self) -> Option<&[u8]> {
        let Self::Card { atr, .. } = self else {
            return None;
        };

        Some(&atr)
    }
}
