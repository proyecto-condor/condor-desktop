# 0002 · Use the Rust core of `condor-apps`

- **Status:** Proposed
- **Date:** 2026-12-07

## Decision

`condor-desktop` consumes `condor-domain`, `condor-engine`, `condor-dns` and `condor-adapters` from `condor-apps` as a git dependency pinned to a `core-vX.Y.Z` tag. Only what is specific to the computer lives here. See [ADR 0002 of condor-apps](https://github.com/proyecto-condor/condor-apps/blob/main/docs/adr/0002-nucleo-rust-compartido.md).

## Consequences

- A phone and a computer decide exactly the same way.
- Updating the core means bumping the tag in `Cargo.toml`, with its PR and CI.
