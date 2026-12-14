# `condor-platform`

A `Platform` trait with everything that depends on the operating system, and one module per system:

| Module | What it implements |
|---|---|
| `windows/` | Changing the DNS of network adapters, Windows service, network change detection. |
| `macos/` | Changing the DNS (`networksetup` / SystemConfiguration), LaunchDaemon. |
| `linux/` | `systemd-resolved` or `resolv.conf`, systemd unit. |

It always saves the original configuration and restores it on uninstall or when the service stops.
