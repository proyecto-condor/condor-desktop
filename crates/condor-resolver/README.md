# `condor-resolver`

The computer's DNS (DE-2, DE-6, DE-9). It listens on the addresses the service gives it (`127.0.0.1:53` and `[::1]:53`) over UDP and TCP, and for each query:

1. `use-application-dns.net` does not exist, so Firefox leaves its automatic DoH off.
2. A listed name, checked with the core's `check_domain`, goes to the local block page; the block is kept as `{ hash, hour }`.
3. An answer kept from before is served while its TTL lasts, an hour at most.
4. Anything else goes to the DNS the system had before. What cannot be read is forwarded too.

| Module | Its one job |
|---|---|
| `answer_query` | The use case, and its `Upstream` port. |
| `blocklist` | The list in use and the signals its blocks leave. |
| `block_answer` | What a blocked name gets. |
| `answer_cache` | Kept answers. Time comes in as a parameter. |
| `record_ttls` | How long an answer may be kept, read from its bytes. |
| `socket_upstream` | `Upstream` over the network, with `fake.rs`. |
| `server` | Listening over UDP and TCP, and freeing the ports when stopped. |

It does not sync the list, send signals, or touch the system's DNS: that is `condor-service` and `condor-platform`. No queried name is logged.

Latency added on loopback: `cargo bench`.
