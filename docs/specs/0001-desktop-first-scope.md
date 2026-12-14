# Spec 0001 · `condor-desktop` · First scope

> **Status:** draft · **Architecture:** [architecture.md](../architecture.md) · **Core:** [condor-apps](https://github.com/proyecto-condor/condor-apps/blob/main/docs/architecture.md)

## 1. Goal

A computer with Cóndor installed cannot open phishing sites or download from listed malicious URLs, with the user doing nothing after installing.

## 2. Out of scope

File antivirus, HTTPS inspection, browser extensions, settings windows.

## 3. Requirements

| ID | Requirement |
|---|---|
| DE-1 | Service that starts with the system (Windows Service in the first scope). |
| DE-2 | Local resolver on `127.0.0.1:53` and `::1`; blocks using the core and forwards what is allowed to the original DNS with a TTL cache. |
| DE-3 | Sets the DNS of all network adapters and reapplies it if the network changes (new Wi-Fi, corporate VPN). |
| DE-4 | Stores the original DNS and restores it on stop, on failure or on uninstall. |
| DE-5 | Local block page over HTTP; on HTTPS the browser error is accepted (no root certificates). |
| DE-6 | Answers `use-application-dns.net` with `NXDOMAIN` so Firefox does not use its automatic DoH. |
| DE-7 | Syncs the signed list on start and every 6 h; sends signals in batches. |
| DE-8 | Signed MSI installer. No windows after installing. |
| DE-9 | Footprint: < 20 MB of RAM, < 1 % of CPU at rest, < 1 ms of latency added per query. |

## 4. Acceptance criteria

1. After installing, a listed test domain does not open in Edge, Chrome and Firefox.
2. Uninstalling leaves the DNS exactly as it was.
3. Killing the process does not leave the machine without internet (the service recovers or the DNS is restored).
4. Switching Wi-Fi networks keeps the protection.

## 5. Milestones

| Milestone | Deliverable |
|---|---|
| M1 · Resolver | `condor-resolver` + e2e with a test list, using the `condor-apps` core. |
| M2 · Windows | `condor-platform::windows` + service + block page. |
| M3 · Installer | Signed MSI + install/uninstall test. |
| M4 · macOS and Linux | After the first scope. |

## 6. Risks and open questions

1. Browsers with manually configured DoH bypass the filter.
2. Antivirus products that flag the DNS change as suspicious: sign the binary and document it.
3. Cost of the Windows code-signing certificate.
4. Corporate VPNs that force their own DNS.
