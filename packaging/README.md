# `packaging`

Signed installers per operating system. An unsigned installer scares the user and gets stopped by antivirus products.

| Folder | What goes here |
|---|---|
| [`windows/`](windows/) | MSI (WiX) that installs the service. First platform of the first scope. |
| [`macos/`](macos/) | Signed and notarized `.pkg` + LaunchDaemon. |
| [`linux/`](linux/) | `.deb` / `.rpm` with a systemd unit. |
