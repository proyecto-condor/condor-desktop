//! What depends on the operating system. Nothing outside this crate asks which one it is on.

pub mod fake;
mod network_changes;
#[cfg(not(windows))]
mod unsupported;
#[cfg(windows)]
mod windows;

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use thiserror::Error;

pub use network_changes::{NetworkWatch, watch_network};
#[cfg(not(windows))]
pub use unsupported::{CurrentPlatform, data_folder, host};
#[cfg(windows)]
pub use windows::{CurrentPlatform, data_folder, host};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum PlatformError {
    #[error("the network adapters cannot be read")]
    Adapters,
    #[error("the DNS of an adapter cannot be changed")]
    Dns,
    #[error("changes in the network cannot be watched")]
    Watch,
    #[error("the service cannot be hosted")]
    Host,
    #[error("this operating system is not supported yet")]
    Unsupported,
}

/// What the system tells a running service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    NetworkChanged,
    Stop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Family {
    V4,
    V6,
}

impl Family {
    pub fn loopback(self) -> IpAddr {
        match self {
            Self::V4 => Ipv4Addr::LOCALHOST.into(),
            Self::V6 => Ipv6Addr::LOCALHOST.into(),
        }
    }
}

/// How an adapter chooses its DNS servers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DnsSetting {
    /// Whatever the network hands out.
    Automatic,
    Servers(Vec<IpAddr>),
}

impl DnsSetting {
    /// Only the resolver on this computer.
    pub fn resolver(family: Family) -> Self {
        Self::Servers(vec![family.loopback()])
    }
}

/// One adapter in one IP family: each has its own DNS setting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adapter {
    /// Stays the same when the adapter is renamed or the computer restarts.
    pub id: String,
    pub family: Family,
    pub setting: DnsSetting,
    /// The servers the network handed out, in use when the setting is automatic.
    pub leased: Vec<IpAddr>,
}

pub trait Platform {
    /// The adapters that are up.
    fn adapters(&self) -> Result<Vec<Adapter>, PlatformError>;

    fn set_dns(&self, id: &str, family: Family, setting: &DnsSetting) -> Result<(), PlatformError>;
}
