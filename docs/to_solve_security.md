# Security issues to solve

| Where | Severity | Date | Evidence | Proposal |
|---|---|---|---|---|
| `threat-list` beside the program | Medium | 2026-12-14 | The list is not signed; whoever can write there decides what is blocked. | The MSI installs it under `Program Files`; verify signed lists once the core does (condor-apps ADR 0012, proposed). |
| `target/condor.msi` | Medium | 2026-12-20 | Not signed: nobody can tell it from a tampered copy. | Sign the program and the MSI once there is a certificate (#5, open question). |
