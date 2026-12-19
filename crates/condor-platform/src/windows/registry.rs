//! What Windows keeps about each adapter. Reading it costs no process and does not depend on
//! the language of the system, unlike the output of `netsh` or `ipconfig`.

use std::collections::HashMap;
use std::net::IpAddr;

use winreg::RegKey;
use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE};

use crate::{Adapter, DnsSetting, Family, PlatformError};

const CONNECTIONS: &str =
    r"SYSTEM\CurrentControlSet\Control\Network\{4D36E972-E325-11CE-BFC1-08002BE10318}";

fn interface_path(id: &str, family: Family) -> String {
    let stack = match family {
        Family::V4 => "Tcpip",
        Family::V6 => "Tcpip6",
    };
    format!(r"SYSTEM\CurrentControlSet\Services\{stack}\Parameters\Interfaces\{id}")
}

fn machine() -> RegKey {
    RegKey::predef(HKEY_LOCAL_MACHINE)
}

pub(super) fn name_of(id: &str) -> Result<String, PlatformError> {
    machine()
        .open_subkey(format!(r"{CONNECTIONS}\{id}\Connection"))
        .and_then(|key| key.get_value("Name"))
        .map_err(|_| PlatformError::Adapters)
}

/// Adapter ids by the name the system shows for them.
pub(super) fn adapter_ids() -> Result<HashMap<String, String>, PlatformError> {
    let connections = machine()
        .open_subkey(CONNECTIONS)
        .map_err(|_| PlatformError::Adapters)?;
    Ok(connections
        .enum_keys()
        .filter_map(Result::ok)
        .filter_map(|id| Some((name_of(&id).ok()?, id)))
        .collect())
}

pub(super) fn adapter(id: &str, family: Family) -> Adapter {
    let key = machine().open_subkey(interface_path(id, family)).ok();
    let servers = |value: &str| {
        let text: Option<String> = key.as_ref().and_then(|key| key.get_value(value).ok());
        parse(&text.unwrap_or_default())
    };
    let chosen = servers("NameServer");
    Adapter {
        id: id.to_string(),
        family,
        setting: if chosen.is_empty() {
            DnsSetting::Automatic
        } else {
            DnsSetting::Servers(chosen)
        },
        leased: servers("DhcpNameServer"),
    }
}

pub(super) fn write(id: &str, family: Family, setting: &DnsSetting) -> Result<(), PlatformError> {
    let text = match setting {
        DnsSetting::Automatic => String::new(),
        DnsSetting::Servers(servers) => {
            let servers: Vec<String> = servers.iter().map(IpAddr::to_string).collect();
            servers.join(",")
        }
    };
    machine()
        .open_subkey_with_flags(interface_path(id, family), KEY_READ | KEY_SET_VALUE)
        .and_then(|key| key.set_value("NameServer", &text))
        .map_err(|_| PlatformError::Dns)
}

/// Windows separates them with commas or spaces.
fn parse(text: &str) -> Vec<IpAddr> {
    text.split([',', ' '])
        .filter_map(|server| server.parse().ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_both_separators() {
        let expected: Vec<IpAddr> = vec![[192, 0, 2, 1].into(), [192, 0, 2, 2].into()];
        assert_eq!(parse("192.0.2.1,192.0.2.2"), expected);
        assert_eq!(parse("192.0.2.1 192.0.2.2"), expected);
        assert!(parse("").is_empty());
    }
}
