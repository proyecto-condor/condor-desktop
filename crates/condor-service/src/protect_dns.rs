//! Points every adapter at the resolver, keeping what it had (DE-3, DE-4).

use std::net::IpAddr;

use condor_platform::{Adapter, DnsSetting, Platform, PlatformError};
use thiserror::Error;

use crate::original_dns::{OriginalDnsError, OriginalDnsStore, Originals};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ProtectError {
    #[error(transparent)]
    Platform(#[from] PlatformError),
    #[error(transparent)]
    Store(#[from] OriginalDnsError),
    #[error("no DNS server to forward to")]
    NoUpstream,
}

/// Who is told where to forward.
pub trait Forwarding {
    fn forward_to(&self, servers: &[IpAddr]);
}

/// Safe to run again after every change in the network. Nothing is touched unless there is a
/// server to forward to, and each setting is saved before it is changed.
/// Returns how many adapters refused the change.
pub fn protect_dns(
    platform: &impl Platform,
    store: &mut impl OriginalDnsStore,
    forwarding: &impl Forwarding,
) -> Result<usize, ProtectError> {
    let adapters = platform.adapters()?;
    let mut originals = store.load()?;
    remember(&mut originals, &adapters);

    let servers = upstreams(&originals, &adapters);
    if servers.is_empty() {
        return Err(ProtectError::NoUpstream);
    }
    forwarding.forward_to(&servers);
    store.save(&originals)?;

    Ok(adapters
        .iter()
        .filter(|adapter| !points_here(adapter))
        .filter(|adapter| {
            let resolver = DnsSetting::resolver(adapter.family);
            platform
                .set_dns(&adapter.id, adapter.family, &resolver)
                .is_err()
        })
        .count())
}

pub(crate) fn points_here(adapter: &Adapter) -> bool {
    adapter.setting == DnsSetting::resolver(adapter.family)
}

/// What an adapter has now is its own setting, unless it is the one Cóndor put there.
fn remember(originals: &mut Originals, adapters: &[Adapter]) {
    for adapter in adapters {
        let key = (adapter.id.clone(), adapter.family);
        if !points_here(adapter) {
            originals.insert(key, adapter.setting.clone());
        } else {
            originals.entry(key).or_insert(DnsSetting::Automatic);
        }
    }
}

/// The servers the adapters that are up would use without Cóndor.
fn upstreams(originals: &Originals, adapters: &[Adapter]) -> Vec<IpAddr> {
    let mut servers = Vec::new();
    for adapter in adapters {
        let used = match originals.get(&(adapter.id.clone(), adapter.family)) {
            Some(DnsSetting::Servers(chosen)) => chosen,
            _ => &adapter.leased,
        };
        for &server in used {
            if !server.is_loopback() && !servers.contains(&server) {
                servers.push(server);
            }
        }
    }
    servers
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use std::cell::RefCell;

    use condor_platform::Family;
    use condor_platform::fake::FakePlatform;

    use super::*;
    use crate::original_dns_file::fake::MemoryOriginalDns;

    #[derive(Default)]
    struct Told(RefCell<Vec<IpAddr>>);

    impl Forwarding for Told {
        fn forward_to(&self, servers: &[IpAddr]) {
            *self.0.borrow_mut() = servers.to_vec();
        }
    }

    const ROUTER: [u8; 4] = [192, 0, 2, 1];
    const OTHER_ROUTER: [u8; 4] = [198, 51, 100, 1];

    fn adapter(setting: DnsSetting, leased: [u8; 4]) -> Adapter {
        Adapter {
            id: "{a}".into(),
            family: Family::V4,
            setting,
            leased: vec![leased.into()],
        }
    }

    #[test]
    fn saves_the_setting_and_forwards_to_what_the_network_handed_out() {
        let platform = FakePlatform::new(vec![adapter(DnsSetting::Automatic, ROUTER)]);
        let (mut store, told) = (MemoryOriginalDns::default(), Told::default());

        assert_eq!(protect_dns(&platform, &mut store, &told), Ok(0));

        assert_eq!(
            platform.adapters().unwrap()[0].setting,
            DnsSetting::resolver(Family::V4)
        );
        assert_eq!(*told.0.borrow(), [IpAddr::from(ROUTER)]);
        assert_eq!(store.0[&("{a}".into(), Family::V4)], DnsSetting::Automatic);
    }

    #[test]
    fn never_takes_its_own_address_for_the_original() {
        let chosen = DnsSetting::Servers(vec![OTHER_ROUTER.into()]);
        let platform = FakePlatform::new(vec![adapter(chosen.clone(), ROUTER)]);
        let (mut store, told) = (MemoryOriginalDns::default(), Told::default());

        protect_dns(&platform, &mut store, &told).unwrap();
        protect_dns(&platform, &mut store, &told).unwrap();

        assert_eq!(store.0[&("{a}".into(), Family::V4)], chosen);
        assert_eq!(*told.0.borrow(), [IpAddr::from(OTHER_ROUTER)]);
    }

    #[test]
    fn never_forwards_to_itself() {
        let mut local = adapter(DnsSetting::Automatic, ROUTER);
        local.leased.insert(0, Family::V4.loopback());
        let platform = FakePlatform::new(vec![local]);
        let (mut store, told) = (MemoryOriginalDns::default(), Told::default());

        protect_dns(&platform, &mut store, &told).unwrap();

        assert_eq!(*told.0.borrow(), [IpAddr::from(ROUTER)]);
    }

    #[test]
    fn follows_the_network_to_its_new_server() {
        let platform = FakePlatform::new(vec![adapter(DnsSetting::Automatic, ROUTER)]);
        let (mut store, told) = (MemoryOriginalDns::default(), Told::default());
        protect_dns(&platform, &mut store, &told).unwrap();

        let ours = DnsSetting::resolver(Family::V4);
        platform.replace(vec![adapter(ours, OTHER_ROUTER)]);
        protect_dns(&platform, &mut store, &told).unwrap();

        assert_eq!(*told.0.borrow(), [IpAddr::from(OTHER_ROUTER)]);
    }

    #[test]
    fn touches_nothing_without_a_server_to_forward_to() {
        let mut offline = adapter(DnsSetting::Automatic, ROUTER);
        offline.leased.clear();
        let platform = FakePlatform::new(vec![offline]);
        let (mut store, told) = (MemoryOriginalDns::default(), Told::default());

        assert_eq!(
            protect_dns(&platform, &mut store, &told),
            Err(ProtectError::NoUpstream)
        );
        assert_eq!(
            platform.adapters().unwrap()[0].setting,
            DnsSetting::Automatic
        );
        assert!(store.0.is_empty());
    }
}
