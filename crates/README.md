# `crates`

La app de escritorio reutiliza el núcleo de `condor-apps` (`condor-domain`, `condor-engine`, `condor-dns`, `condor-adapters`) como dependencia git. Aquí solo vive lo propio del computador. Ver [ADR 0002](../docs/adr/0002-nucleo-rust-compartido.md).

| Crate | Qué hace | Puede depender de |
|---|---|---|
| [`condor-service`](condor-service/) | *Composition root*: arranca, arma dependencias, programa la sincronización. | Todo |
| [`condor-resolver`](condor-resolver/) | Resolver DNS local que consulta al núcleo y reenvía lo permitido. | núcleo, `condor-dns` |
| [`condor-platform`](condor-platform/) | Lo que cambia por sistema operativo, detrás de un trait. | núcleo |
| [`condor-blockpage`](condor-blockpage/) | Servidor HTTP local mínimo para la página de bloqueo. | núcleo |
