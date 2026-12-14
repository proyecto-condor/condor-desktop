# `crates`

The desktop app reuses the core of `condor-apps` (`condor-domain`, `condor-engine`, `condor-dns`, `condor-adapters`) as a git dependency. Only what is specific to the computer lives here. See [ADR 0002](../docs/adr/0002-shared-core-with-condor-apps.md).

| Crate | What it does | May depend on |
|---|---|---|
| [`condor-service`](condor-service/) | *Composition root*: starts up, wires dependencies, schedules sync. | Everything |
| [`condor-resolver`](condor-resolver/) | Local DNS resolver that queries the core and forwards what is allowed. | core, `condor-dns` |
| [`condor-platform`](condor-platform/) | What changes per operating system, behind a trait. | core |
| [`condor-blockpage`](condor-blockpage/) | Minimal local HTTP server for the block page. | core |
