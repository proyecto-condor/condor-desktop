use std::env;
use std::net::IpAddr;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::{DnsSetting, Family, PlatformError};

pub(super) fn apply(name: &str, family: Family, setting: &DnsSetting) -> Result<(), PlatformError> {
    // By full path: the service runs as SYSTEM and must not take whatever `PATH` offers.
    let netsh = env::var_os("SystemRoot")
        .map(|root| PathBuf::from(root).join("System32").join("netsh.exe"))
        .ok_or(PlatformError::Dns)?;
    for arguments in commands(name, family, setting) {
        let done = Command::new(&netsh)
            .args(arguments)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|_| PlatformError::Dns)?;
        if !done.success() {
            return Err(PlatformError::Dns);
        }
    }
    Ok(())
}

/// The first command replaces what the adapter had; the rest add the other servers.
fn commands(name: &str, family: Family, setting: &DnsSetting) -> Vec<Vec<String>> {
    let base = |verb: &str| {
        let family = match family {
            Family::V4 => "ipv4",
            Family::V6 => "ipv6",
        };
        [
            "interface",
            family,
            verb,
            "dnsservers",
            &format!("name={name}"),
        ]
        .map(String::from)
        .to_vec()
    };
    let with = |mut command: Vec<String>, rest: &[String]| {
        command.extend_from_slice(rest);
        command
    };
    let servers: &[IpAddr] = match setting {
        DnsSetting::Automatic => return vec![with(base("set"), &["source=dhcp".into()])],
        DnsSetting::Servers(servers) => servers,
    };
    servers
        .iter()
        .enumerate()
        .map(|(index, server)| {
            let address = format!("address={server}");
            // `validate=no`: netsh would otherwise wait for the server to answer.
            let no_wait = "validate=no".to_string();
            if index == 0 {
                with(base("set"), &["source=static".into(), address, no_wait])
            } else {
                let position = format!("index={}", index + 1);
                with(base("add"), &[address, position, no_wait])
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(family: Family, setting: DnsSetting) -> Vec<String> {
        commands("Wi-Fi 2", family, &setting)
            .iter()
            .map(|command| command.join(" "))
            .collect()
    }

    #[test]
    fn returns_an_adapter_to_automatic() {
        assert_eq!(
            lines(Family::V4, DnsSetting::Automatic),
            ["interface ipv4 set dnsservers name=Wi-Fi 2 source=dhcp"]
        );
    }

    #[test]
    fn keeps_the_order_of_several_servers() {
        let servers = vec![Family::V6.loopback(), Family::V4.loopback()];
        assert_eq!(
            lines(Family::V6, DnsSetting::Servers(servers)),
            [
                "interface ipv6 set dnsservers name=Wi-Fi 2 source=static address=::1 validate=no",
                "interface ipv6 add dnsservers name=Wi-Fi 2 address=127.0.0.1 index=2 validate=no",
            ]
        );
    }
}
