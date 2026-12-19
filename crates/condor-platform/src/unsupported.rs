//! Stands in until `macos/` and `linux/` exist, so the rest of the workspace builds and is
//! tested there.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};

use crate::{Adapter, DnsSetting, Family, Platform, PlatformError, Signal};

#[derive(Debug, Clone, Copy, Default)]
pub struct CurrentPlatform;

impl Platform for CurrentPlatform {
    fn adapters(&self) -> Result<Vec<Adapter>, PlatformError> {
        Err(PlatformError::Unsupported)
    }

    fn set_dns(&self, _: &str, _: Family, _: &DnsSetting) -> Result<(), PlatformError> {
        Err(PlatformError::Unsupported)
    }
}

pub fn data_folder() -> Result<PathBuf, PlatformError> {
    Err(PlatformError::Unsupported)
}

pub fn host(_: &'static str, _: fn(Sender<Signal>, Receiver<Signal>)) -> Result<(), PlatformError> {
    Err(PlatformError::Unsupported)
}
