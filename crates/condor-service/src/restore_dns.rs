//! Gives every adapter back what it had (DE-4).

use condor_platform::{DnsSetting, Platform};

use crate::original_dns::{OriginalDnsError, OriginalDnsStore, Originals};
use crate::protect_dns::points_here;

/// Forgets each setting once it is back, so what could not be restored is tried again.
/// Returns how many are left.
pub fn restore_dns(
    platform: &impl Platform,
    store: &mut impl OriginalDnsStore,
) -> Result<usize, OriginalDnsError> {
    let mut originals = match store.load() {
        Ok(originals) => originals,
        // A damaged file must not leave adapters pointing at a resolver that may be gone.
        Err(error) => handed_back_to_network(platform).ok_or(error)?,
    };
    originals.retain(|(id, family), setting| platform.set_dns(id, *family, setting).is_err());
    store.save(&originals)?;
    Ok(originals.len())
}

fn handed_back_to_network(platform: &impl Platform) -> Option<Originals> {
    let adapters = platform.adapters().ok()?;
    Some(
        adapters
            .into_iter()
            .filter(points_here)
            .map(|adapter| ((adapter.id, adapter.family), DnsSetting::Automatic))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use condor_platform::fake::FakePlatform;
    use condor_platform::{Adapter, DnsSetting, Family};

    use super::*;
    use crate::original_dns_file::fake::MemoryOriginalDns;

    #[test]
    fn restores_what_it_can_and_remembers_the_rest() {
        let chosen = DnsSetting::Servers(vec![[192, 0, 2, 1].into()]);
        let platform = FakePlatform::new(vec![Adapter {
            id: "{a}".into(),
            family: Family::V4,
            setting: DnsSetting::Automatic,
            leased: vec![],
        }]);
        let mut store = MemoryOriginalDns(Originals::from([
            (("{a}".into(), Family::V4), chosen.clone()),
            (("{gone}".into(), Family::V4), DnsSetting::Automatic),
        ]));

        assert_eq!(restore_dns(&platform, &mut store), Ok(1));

        assert_eq!(platform.adapters().unwrap()[0].setting, chosen);
        assert!(store.0.contains_key(&("{gone}".into(), Family::V4)));
        assert!(!store.0.contains_key(&("{a}".into(), Family::V4)));
    }

    struct Damaged;

    impl OriginalDnsStore for Damaged {
        fn load(&self) -> Result<Originals, OriginalDnsError> {
            Err(OriginalDnsError::Unreadable)
        }

        fn save(&mut self, _: &Originals) -> Result<(), OriginalDnsError> {
            Ok(())
        }
    }

    #[test]
    fn frees_the_adapters_when_the_saved_settings_are_damaged() {
        let platform = FakePlatform::new(vec![Adapter {
            id: "{a}".into(),
            family: Family::V4,
            setting: DnsSetting::resolver(Family::V4),
            leased: vec![],
        }]);

        assert_eq!(restore_dns(&platform, &mut Damaged), Ok(0));

        assert_eq!(
            platform.adapters().unwrap()[0].setting,
            DnsSetting::Automatic
        );
    }
}
