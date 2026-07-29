use crate::core::pcsc::error::PcscError;

pub type PcscResult<T> = Result<T, PcscError>;

pub mod context;
pub mod error;
pub mod watcher;
pub mod worker;

pub use worker::{PcscCommand, PcscEvent};
