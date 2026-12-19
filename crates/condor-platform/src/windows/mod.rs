mod netsh;
mod registry;
mod service;

use std::env;
use std::path::PathBuf;

use crate::{Adapter, DnsSetting, Family, Platform, PlatformError};

pub use service::host;

/// Reads the adapters from the registry and changes them with `netsh`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CurrentPlatform;

impl Platform for CurrentPlatform {
    fn adapters(&self) -> Result<Vec<Adapter>, PlatformError> {
        let up = netwatcher::list_interfaces().map_err(|_| PlatformError::Adapters)?;
        let names = registry::adapter_ids()?;
        Ok(up
            .values()
            .filter_map(|interface| Some((names.get(&interface.name)?, interface)))
            .flat_map(|(id, interface)| {
                let has_v6 = interface.ipv6_ips().next().is_some();
                let has_v4 = interface.ipv4_ips().next().is_some();
                [(has_v4, Family::V4), (has_v6, Family::V6)]
                    .into_iter()
                    .filter(|(present, _)| *present)
                    .map(|(_, family)| registry::adapter(id, family))
            })
            .collect())
    }

    fn set_dns(&self, id: &str, family: Family, setting: &DnsSetting) -> Result<(), PlatformError> {
        let applied = registry::name_of(id).and_then(|name| netsh::apply(&name, family, setting));
        // `netsh` cannot reach an adapter that was unplugged, and it would come back pointing
        // at a resolver that may be gone: its stored setting is written instead.
        applied.or_else(|_| registry::write(id, family, setting))
    }
}

pub fn data_folder() -> Result<PathBuf, PlatformError> {
    env::var_os("ProgramData")
        .map(|folder| PathBuf::from(folder).join("Condor"))
        .ok_or(PlatformError::Host)
}
