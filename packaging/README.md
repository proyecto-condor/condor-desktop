# `packaging`

Instaladores firmados por sistema operativo. Un instalador sin firma asusta al usuario y lo frenan los antivirus.

| Carpeta | Qué va |
|---|---|
| [`windows/`](windows/) | MSI (WiX) que instala el servicio. Primera plataforma del primer alcance. |
| [`macos/`](macos/) | `.pkg` firmado y notarizado + LaunchDaemon. |
| [`linux/`](linux/) | `.deb` / `.rpm` con unidad systemd. |
