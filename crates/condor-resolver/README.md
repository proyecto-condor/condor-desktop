# `condor-resolver`

Listens on `127.0.0.1:53` (and `::1`), queries the core's `check_domain` and:

- if it is blocked: answers with the IP of the local block page;
- if not: forwards to the DNS the system had before and caches according to the TTL.

Goal: added latency < 1 ms per query.
