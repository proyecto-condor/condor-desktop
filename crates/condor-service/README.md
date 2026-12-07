# `condor-service`

El proceso que corre siempre (`process name: condor-desktop`).

- Arranca con el sistema como servicio (Windows), LaunchDaemon (macOS) o unidad systemd (Linux).
- Arma las dependencias: el único crate que elige adaptadores concretos.
- Programa `sync_list` y `flush_signals`.
- Si algo falla al arrancar, deja el DNS del sistema como estaba: nunca deja al usuario sin internet.
