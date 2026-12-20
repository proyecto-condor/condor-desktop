# `packaging/windows`

The MSI (DE-8). It installs `condor-desktop.exe` and the threat list under `Program Files\Condor`, registers the service to start with the computer and to come back if it dies, and shows no window of its own.

| What | How |
|---|---|
| Data folder `%ProgramData%\Condor` | Emptied on a first install, writable only by SYSTEM and Administrators. |
| Uninstall | Stops the service, gives every adapter its DNS back and then removes the data folder. If an adapter cannot be given back, the folder stays. |
| Threat list | `data/threat-list.txt` of `condor-apps` at the commit in `build.ps1`. |

```powershell
dotnet tool install --global wix --version 5.0.2   # 6 and later have a maintenance fee
wix extension add -g WixToolset.Util.wixext/5.0.2
packaging\windows\build.ps1                        # target\condor.msi
```

`tests/e2e/installer-smoke.ps1` installs and uninstalls it, on CI only.

Not signed yet: Windows warns before running it. The certificate is an open question of the spec.
