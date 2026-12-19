# 0008 · Windows service: registry to read, `netsh` to change, events to react

- **Status:** Proposed
- **Date:** 2026-12-14

## Context

The service has to change the DNS of every adapter and give it back (DE-3, DE-4), react to network changes and stay within DE-9. The project forbids `unsafe` without approval.

## Decision

- Read each adapter's setting and the servers the network handed out from the registry.
- Change them with `netsh`, by full path. An unplugged adapter, which `netsh` cannot reach, gets its registry value written instead.
- Learn of network changes from the system (`netwatcher`), with no polling.
- Host the service with `windows-service`.
- Save each setting before changing it, and give it back on any doubt rather than leave the computer depending on the resolver.

## Rejected alternatives

- Calling `SetInterfaceDnsSettings`: needs `unsafe` of our own and a recent Windows 10.
- PowerShell: much heavier to start, on the old computers this is for.
- Reading `netsh` or `ipconfig` output: it changes with the language of the system.
- A second, public DNS server as a fallback: listed names would get through it.

## Consequences

- `netsh` runs only when the service starts, stops or the network changes.
- Each network change costs one process per adapter that needs it.
