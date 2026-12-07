# `condor-platform`

Un trait `Platform` con lo que depende del sistema operativo, y un módulo por sistema:

| Módulo | Qué implementa |
|---|---|
| `windows/` | Cambiar el DNS de los adaptadores de red, servicio de Windows, detección de cambios de red. |
| `macos/` | Cambiar el DNS (`networksetup` / SystemConfiguration), LaunchDaemon. |
| `linux/` | `systemd-resolved` o `resolv.conf`, unidad systemd. |

Siempre guarda la configuración original y la restaura al desinstalar o detener el servicio.
