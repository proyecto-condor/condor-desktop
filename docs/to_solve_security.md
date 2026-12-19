# Security issues to solve

| Where | Severity | Date | Evidence | Proposal |
|---|---|---|---|---|
| `%ProgramData%\Condor` | High | 2026-12-14 | The service creates it with inherited permissions, and by default any user can create folders under `ProgramData`: one made beforehand could hold saved DNS settings that are later restored as SYSTEM. | The installer creates it writable only by SYSTEM and Administrators (#5). |
| `threat-list` beside the program | Medium | 2026-12-14 | The list is not signed; whoever can write there decides what is blocked. | Install under `Program Files` (#5) and verify signed lists once the core does (condor-apps ADR 0012, proposed). |
