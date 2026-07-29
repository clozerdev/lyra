use crate::core::apdu::apdu::{Apdu, Ins};

pub fn get_uid_command() -> Apdu {
    let mut apdu = Apdu::new(Ins::GetData);
    apdu.set_cla(0xFF).set_params(0x00, 0x00).set_le(0x00);

    apdu
}
