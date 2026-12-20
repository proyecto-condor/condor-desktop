# `tests/e2e`

`block_page.rs` asks the block page as a browser would.

`service-smoke.ps1` installs the real Windows service on a CI runner: it blocks, forwards, stays within DE-9, survives being killed and restores the DNS, and Edge, Chrome and Firefox show the block page (their screenshots are a CI artifact).

`installer-smoke.ps1` installs and uninstalls the MSI on a CI runner: it blocks, locks its data folder, comes back when killed and leaves the DNS as it was.

Tests the resolver end to end without touching the real DNS of the machine running the tests. The fake original DNS and the queries are built in the test itself, on loopback.
