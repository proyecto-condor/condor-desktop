# `.github/workflows`

| Workflow | What it checks |
|---|---|
| `rust.yml` | Format, lint and tests on Windows and macOS; `cargo deny` for bans, licenses and sources. |
| `security.yml` | Secret scan on every change; advisories weekly. |
