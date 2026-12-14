# `condor-desktop` architecture

A windowless Rust service that becomes the computer's DNS: it queries the shared core of `condor-apps` and blocks before the browser loads anything ([ADR 0001](adr/0001-service-with-local-dns-resolver.md)).

## Overview

```mermaid
flowchart LR
    BROWSER[Browsers and apps] -->|DNS query| RES[condor-resolver<br/>127.0.0.1:53]
    RES --> CORE[Shared core<br/>condor-engine · condor-domain]
    RES -->|allowed| UP[Original DNS]
    RES -->|blocked| BP[condor-blockpage<br/>127.0.0.1:80]
    SVC[condor-service] --> RES
    SVC --> PLAT[condor-platform<br/>Windows · macOS · Linux]
    SVC -->|signed delta / signals| BE[condor-backend]
```

## Crates

| Crate | Responsibility |
|---|---|
| `condor-service` | *Composition root*: starts up, wires dependencies, schedules sync, restores the DNS if anything fails. |
| `condor-resolver` | Local DNS resolver with a TTL cache. |
| `condor-platform` | `Platform` trait + one module per operating system (system DNS, service, network changes). |
| `condor-blockpage` | Local block page. |
| Core (from `condor-apps`) | Rules, use cases, DNS protocol and adapters ([ADR 0002](adr/0002-shared-core-with-condor-apps.md)). |

## Golden rules

- **Never leave the user without internet.** If the resolver fails, `condor-service` restores the original DNS.
- **Never intercept HTTPS** or install root certificates ([ADR 0004](adr/0004-no-root-certificates.md)).
- **Privacy:** same as on mobile, only `{ hash, hour }` signals leave.

## Browsers with their own DNS

Some browsers may use encrypted DNS (DoH) and bypass the system DNS. First-scope mitigation: answer the canary domain `use-application-dns.net` (Firefox disables its automatic DoH) and document the Chrome/Edge configuration. See the spec.

The rules for writing code are in [`CLAUDE.md`](../CLAUDE.md).
