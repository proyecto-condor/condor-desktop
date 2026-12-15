# `condor-platform`

Everything that depends on the operating system, behind the `Platform` trait. No other crate asks which system it is on.

| Module | What it is |
|---|---|
| `lib.rs` | The `Platform` trait: the adapters that are up and their DNS, one entry per IP family. |
| `network_changes` | Tells when an adapter or address changes. The system calls; nothing polls. |
| `fake.rs` | Adapters in memory, for the service's tests. |
| `windows/` | Reads the registry, changes the DNS with `netsh`, runs under the Service Control Manager. |
| `unsupported.rs` | Stands in on other systems until `macos/` and `linux/` exist. |

| Planned module | What it will implement |
|---|---|
| `macos/` | Changing the DNS (`networksetup` / SystemConfiguration), LaunchDaemon. |
| `linux/` | `systemd-resolved` or `resolv.conf`, systemd unit. |

It only reads and changes what it is told to: what to save and when to restore is decided in `condor-service`.
