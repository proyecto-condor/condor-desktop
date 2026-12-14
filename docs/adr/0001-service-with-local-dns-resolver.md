# 0001 · Rust service with a local DNS resolver

- **Status:** Proposed
- **Date:** 2026-12-07

## Context

We need to block in every browser and app on the computer, without windows and without seeing the content of what the user browses.

## Decision

A Rust service that configures itself as the system DNS (`127.0.0.1`), queries the shared core and forwards what is allowed to the original DNS.

## Rejected alternatives

- **Browser extension**: it has to be installed in every browser and the user can remove it without noticing.
- **`hosts` file**: it does not scale, it does not update well and other programs touch it.
- **System network filter (WFP on Windows)**: more powerful, more complex; it can be evaluated later.

## Consequences

- Same model as mobile: domains only, not paths.
- Network changes and DNS restoration have to be handled with care.
