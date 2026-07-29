use std::{ffi::CString, time::Duration};

use crate::core::pcsc::error::PcscError;

use super::PcscResult;

pub struct PcscContext {
    inner: pcsc::Context,
}

impl PcscContext {
    pub fn establish_context() -> PcscResult<Self> {
        let ctx = pcsc::Context::establish(pcsc::Scope::User)?;
        Ok(Self { inner: ctx })
    }

    pub fn list_readers(&self) -> PcscResult<Vec<String>> {
        self.inner
            .list_readers_owned()?
            .into_iter()
            .map(|name| name.into_string().map_err(PcscError::Conversion))
            .collect()
    }

    pub fn get_status_change(
        &self,
        timeout: Duration,
        states: &mut [pcsc::ReaderState],
    ) -> PcscResult<()> {
        self.inner.get_status_change(timeout, states)?;
        Ok(())
    }

    pub fn transmit(&self, reader_name: &str, command: &[u8]) -> PcscResult<Vec<u8>> {
        let card = self.card(reader_name)?;

        let mut response_buffer = [0u8; pcsc::MAX_BUFFER_SIZE];
        let response = card.transmit(command, &mut response_buffer)?;

        Ok(response.to_vec())
    }

    pub fn card(&self, reader_name: &str) -> PcscResult<pcsc::Card> {
        let reader_name = CString::new(reader_name)?;
        let card =
            self.inner
                .connect(&reader_name, pcsc::ShareMode::Shared, pcsc::Protocols::ANY)?;

        Ok(card)
    }
}
