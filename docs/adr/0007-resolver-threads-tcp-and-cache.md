# 0007 · Resolver: standard threads, UDP and TCP, a small cache

- **Status:** Proposed
- **Date:** 2026-12-14

## Context

The computer's only DNS has to answer everything the original one did, in under 1 ms of its own and under 20 MB (DE-2, DE-9).

## Decision

- Standard library threads and sockets. Blocks and kept answers are answered on the receiving thread; eight forwarders wait for the network.
- The original server that answered last is asked first, with 2 s for each: a dead one costs a wait once, not on every query.
- TCP besides UDP: an answer too big for UDP is asked again over TCP, and without it that name would stop working.
- A cache of 1,024 answers, only successful and complete ones, for their TTL and an hour at most. Reading TTLs lives here, not in `condor-dns`: only the desktop needs it.
- If any address cannot be listened on, none is, so the service never points the system at half a resolver.

## Rejected alternatives

- An async runtime: a large dependency for two addresses and a handful of queries at a time.
- A DNS server library: it would parse names differently from the core the phones use.

## Consequences

- When the original DNS does not answer, the query is dropped and the client asks again, as on the phones.
- Stopping can take as long as one upstream timeout for each server (2 s) while a forward is in flight.
- The core is pinned to a commit of `condor-apps` until it has a `core-vX.Y.Z` tag (ADR 0002).
