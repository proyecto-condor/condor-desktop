# `condor-service`

The process that always runs (`process name: condor-desktop`).

- Starts with the system as a service (Windows), LaunchDaemon (macOS) or systemd unit (Linux).
- Wires the dependencies: the only crate that chooses concrete adapters.
- Schedules `sync_list` and `flush_signals`.
- If anything fails on startup, it leaves the system DNS as it was: it never leaves the user without internet.
