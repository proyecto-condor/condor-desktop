# `tests/e2e`

`service-smoke.ps1` installs the real Windows service on a CI runner: it blocks, forwards, stays within DE-9, survives being killed and restores the DNS.

Tests the resolver end to end without touching the real DNS of the machine running the tests. The fake original DNS and the queries are built in the test itself, on loopback.
