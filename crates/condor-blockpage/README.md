# `condor-blockpage`

The page a blocked site shows (DE-5), served over HTTP on `127.0.0.1` and `[::1]` only:

> Sitio bloqueado · `pagos-banco[.]test` · Cóndor lo detuvo antes de que abriera.

The words are the phone's notification's; the address is defanged by the core. No scripts and nothing from outside. It does not name the impersonated brand: the list carries hashes only.

On HTTPS the browser shows its own error instead, and we do not try to get around it (no root certificates, [ADR 0004](../../docs/adr/0004-no-root-certificates.md)). If another program holds port 80, blocked names are answered with `0.0.0.0`: still blocked, without the page and without showing that program's.
