# Security policy

Cóndor protects people who know nothing about cybersecurity. A failure on our side does not only affect us: it can expose the people who trust the app. That is why we take every report seriously.

## 🔐 How to report a vulnerability

**Do not open a public issue, or comment on it in a PR or on social media.**

Report it privately from GitHub:

👉 **[Report a vulnerability](https://github.com/proyecto-condor/condor-desktop/security/advisories/new)**
(**Security** tab → **Report a vulnerability**)

Include, if you can:

- Which component is affected (Android app, iOS, desktop, backend, database).
- Steps to reproduce it and the impact you imagine.
- Version, commit or date when you saw it.
- A minimal proof of concept. **No real malware**: use `SHA-256` hashes and defanged URLs (`hxxps://ejemplo[.]com`).

## ⏱️ What you can expect

| Stage | Time frame |
|---|---|
| We confirm we received your report | 72 hours |
| Initial assessment and severity | 7 days |
| Fix for critical flaws | As soon as possible, 30 days at most |
| Coordinated public disclosure | Up to 90 days, agreed with you |

We work in our spare time: if something takes longer, we will tell you. We will keep you updated in the same report.

## 🎯 What matters most to us

Given the nature of the project, these flaws are **top priority**:

- **Privacy leak**: any way for browsing history, visited URLs or user data to leave the device.
- **List poisoning**: getting Cóndor to block legitimate sites or stop blocking malicious ones.
- **Fake updates**: spoofing the threat list or an app binary.
- **On-device escalation**: using Cóndor's network permissions (local VPN, DNS filter, network extension) for anything other than blocking threats.
- **Abuse of the reporting system**: using Cóndor to send false reports against companies, providers or authorities.
- **Infrastructure compromise**: servers, CI, signing keys or credentials.

## ✅ Good-faith research

If you research in good faith and follow this policy, we will not take action against you and we will thank you publicly (if you want). In return we ask you to:

- Not access, modify or delete other people's data.
- Not run denial-of-service attacks or tests that degrade the service.
- Not use social engineering against the team, partners or users.
- Test only against your own accounts, devices or a local environment.
- Give us a reasonable time to fix before publishing.

## ℹ️ This is not a Cóndor vulnerability

| Case | Where it goes |
|---|---|
| You found a **phishing site** or a **malicious download** | [Public issue](https://github.com/proyecto-condor/condor-desktop/issues/new) with the URL defanged |
| A **legitimate site** was blocked | Issue with the `falso-positivo` label |
| You were **scammed** | Report to your country's authority (in Colombia, the Fiscalía or the Policía's CAI Virtual) and contact your bank immediately |

## 🏅 Recognition

We have no cash bounty program: nobody makes money from this project. We do credit those who report responsibly in the release notes of the version that fixes the flaw.

## 📦 Supported versions

The project is in the design stage and there are no published versions yet. Meanwhile, only the `main` branch is supported.
