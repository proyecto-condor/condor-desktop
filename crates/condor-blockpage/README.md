# `condor-blockpage`

Local HTTP server, on `127.0.0.1` only, that shows: "Cóndor blocked this site because it impersonates {brand}". No third-party JavaScript or external resources.

On HTTPS the browser will show a certificate error before the page: this is expected and we do not try to bypass it (we do not install root certificates).
