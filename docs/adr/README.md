# Architecture decisions (ADRs)

Read them before touching their area. To propose one, copy the [template](0000-template.md) with the next number and open a PR.

| ADR | Decision | Status |
|---|---|---|
| [0001](0001-service-with-local-dns-resolver.md) | Rust service with a local DNS resolver | Proposed |
| [0002](0002-shared-core-with-condor-apps.md) | Use the Rust core of `condor-apps` | Proposed |
| [0003](0003-windows-first.md) | Windows first | Proposed |
| [0004](0004-no-root-certificates.md) | Do not intercept HTTPS or install root certificates | Accepted |
| [0005](0005-english-for-code-and-docs.md) | English for code and docs, Spanish only for what people read | Accepted |
| [0006](0006-condor-wide-working-rules.md) | Cóndor-wide working rules | Accepted |
| [0007](0007-resolver-threads-tcp-and-cache.md) | Resolver: standard threads, UDP and TCP, a small cache | Proposed |
| [0008](0008-service-changes-dns-without-unsafe.md) | Windows service: registry to read, `netsh` to change, events to react | Proposed |
