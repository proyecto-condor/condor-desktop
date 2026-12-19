//! What each adapter had before Cóndor, so it can have it again.

use std::collections::BTreeMap;
use std::net::IpAddr;

use condor_platform::{DnsSetting, Family};
use thiserror::Error;

pub type Originals = BTreeMap<(String, Family), DnsSetting>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum OriginalDnsError {
    #[error("the saved DNS settings cannot be read")]
    Unreadable,
    #[error("the DNS settings could not be saved")]
    Unwritable,
}

pub trait OriginalDnsStore {
    /// Empty when nothing was saved.
    fn load(&self) -> Result<Originals, OriginalDnsError>;
    fn save(&mut self, originals: &Originals) -> Result<(), OriginalDnsError>;
}

/// One line per adapter and family: id, family, and its servers or `auto`.
pub fn write(originals: &Originals) -> String {
    originals
        .iter()
        .map(|((id, family), setting)| {
            let family = match family {
                Family::V4 => "v4",
                Family::V6 => "v6",
            };
            let servers = match setting {
                DnsSetting::Automatic => "auto".to_string(),
                DnsSetting::Servers(servers) => {
                    let servers: Vec<String> = servers.iter().map(IpAddr::to_string).collect();
                    servers.join(",")
                }
            };
            format!("{id} {family} {servers}\n")
        })
        .collect()
}

/// `None` when any line cannot be read: half of the settings is not what the computer had.
pub fn read(text: &str) -> Option<Originals> {
    text.lines()
        .map(|line| {
            let mut fields = line.split(' ');
            let id = fields.next().filter(|id| !id.is_empty())?;
            let family = match fields.next()? {
                "v4" => Family::V4,
                "v6" => Family::V6,
                _ => return None,
            };
            let setting = match fields.next()? {
                "auto" => DnsSetting::Automatic,
                servers => DnsSetting::Servers(
                    servers
                        .split(',')
                        .map(|server| server.parse().ok())
                        .collect::<Option<_>>()?,
                ),
            };
            Some(((id.to_string(), family), setting))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_it_wrote() {
        let originals = Originals::from([
            (("{a}".into(), Family::V4), DnsSetting::Automatic),
            (
                ("{a}".into(), Family::V6),
                DnsSetting::Servers(vec![Family::V6.loopback(), Family::V4.loopback()]),
            ),
        ]);
        assert_eq!(read(&write(&originals)), Some(originals));
    }

    #[test]
    fn refuses_a_damaged_file() {
        assert_eq!(read("{a} v4 auto\n{b} v4 192.0.2"), None);
    }
}
