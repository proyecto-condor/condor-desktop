use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::{Adapter, DnsSetting, Family, Platform, PlatformError};

/// Adapters in memory. Setting one that is not there fails, as with an unplugged one.
#[derive(Debug, Default)]
pub struct FakePlatform {
    adapters: Mutex<Vec<Adapter>>,
}

impl FakePlatform {
    pub fn new(adapters: Vec<Adapter>) -> Self {
        Self {
            adapters: Mutex::new(adapters),
        }
    }

    pub fn replace(&self, adapters: Vec<Adapter>) {
        *self.lock() = adapters;
    }

    fn lock(&self) -> MutexGuard<'_, Vec<Adapter>> {
        self.adapters.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Platform for FakePlatform {
    fn adapters(&self) -> Result<Vec<Adapter>, PlatformError> {
        Ok(self.lock().clone())
    }

    fn set_dns(&self, id: &str, family: Family, setting: &DnsSetting) -> Result<(), PlatformError> {
        let mut adapters = self.lock();
        let adapter = adapters
            .iter_mut()
            .find(|adapter| adapter.id == id && adapter.family == family)
            .ok_or(PlatformError::Dns)?;
        adapter.setting = setting.clone();
        Ok(())
    }
}
