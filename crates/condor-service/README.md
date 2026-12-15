# `condor-service`

The process that always runs (binary and process name: `condor-desktop`). It wires the dependencies: the only crate that chooses concrete adapters.

| Module | Its one job |
|---|---|
| `protect_dns` | Save each adapter's DNS and point it at the resolver (DE-3). |
| `restore_dns` | Give each adapter back what it had (DE-4). |
| `original_dns` | The saved settings, their format and the port that keeps them; `original_dns_file` implements it. |
| `refresh_list` | Use the kept list and take newer ones (DE-7). |
| `keep_running` | Protect again on each network change, sync every 6 h, stop. |
| `log` | What went wrong. Never a queried name. |

## Never without internet

The computer gets its own DNS back when the service stops or shuts down, when the resolver cannot listen, when there is no server to forward to, when protecting fails, and when uninstalling runs `condor-desktop restore-dns`. Each setting is saved before it is changed. If the process is killed, the system starts it again (set up by the installer).

## Not yet

- The list comes from a `threat-list` file beside the program: `condor-backend` does not distribute signed lists yet.
- Signals are kept on the computer: there is no signals endpoint yet.
- The IPv6 servers a network hands out are not read; forwarding uses the IPv4 ones. On a network with IPv6 DNS only, Cóndor stays out of the way.

## Trying it

`tests/e2e/service-smoke.ps1` installs the service and changes the DNS, so it runs only on CI.
