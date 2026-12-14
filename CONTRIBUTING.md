# Project rules

Thank you for joining **Proyecto Cóndor**. We are a group of people building something that will run on the phones of people who trust us without even knowing we exist. These rules exist to deserve that trust.

> If a rule gets in your way or makes no sense, open an issue and let's discuss it. What is not allowed is skipping it.

---

## 🧭 The golden rules

1. **The user's browsing is sacred.** No change may send the history, visited URLs, location or personal data out of the device. The only thing that may be reported, anonymously, is the domain that was blocked.
2. **Invisible first.** Cóndor is installed and forgotten. Every new screen, button, notification or permission has to justify why the user cannot live without it.
3. **Focus: phishing and malware.** No disinformation, parental control, ad blocking or "while we're at it". If it does not protect someone from being robbed, it does not go in (for now).
4. **Open data with evidence.** Every domain we block has a public source, date and evidence. Blocking a legitimate business by mistake is serious: false positives are handled first.
5. **Lightweight.** We think of a low-end Android with little battery and prepaid data. Every MB of RAM, every CPU cycle and every dependency counts.

---

## 🛠️ How we work

### 1. Everything starts with an issue

- Before writing code, **search for or open an issue** and ask to be assigned.
- One issue = one concrete task, with a definition of "done".
- If you go more than a week without progress, comment: releasing a task is also helping.

### 2. Branches

- `main` is protected: **nobody pushes directly**. Only exception: the project maintainer ([@judare](https://github.com/judare)).
- Create your branch from `main` with a clear prefix:

| Prefix | What for |
|---|---|
| `feat/` | New functionality |
| `fix/` | Bug fix |
| `docs/` | Documentation |
| `refactor/` | Internal changes without changing behavior |
| `chore/` | Dependencies, CI, configuration |

Example: `feat/12-android-dns-filter`

### 3. Commits

[Conventional Commits](https://www.conventionalcommits.org/) format, in English and in the imperative:

```
feat: add local DNS filter on Android
fix: stop blocking legitimate subdomains
docs: explain the reporting flow
```

Small commits that make sense on their own. No `wip`, `changes` or `misc fixes` in `main`.

### 4. Pull requests

- **Small.** A PR that can be reviewed in 15 minutes gets approved today; one of 2,000 lines, never.
- Link the issue in the description: `Closes #12`.
- Explain **what** changes, **why** and **how you tested it**.
- **At least 1 approval** is required from [`@proyecto-condor/aprobadores`](https://github.com/orgs/proyecto-condor/teams/aprobadores) (see `CODEOWNERS`). The author does not count. Only exception: [@judare](https://github.com/judare), as maintainer, may merge without approval.
- CI must be green. No exceptions.
- It is merged with **squash merge**; the PR title becomes the commit message, so write it in English in Conventional Commits format.
- Reviewing is as valuable as coding: if you have time, review someone else's PR.

### 5. Language

Per [ADR 0005](docs/adr/0005-english-for-code-and-docs.md):

| What | Language |
|---|---|
| Code, identifiers, comments, commits, branches, PR titles and descriptions, issues, every doc | English |
| What end users read (UI strings) | Neutral Spanish |

The full rules for writing code (design, errors, tests, comments) are in [`CLAUDE.md`](CLAUDE.md). They apply equally to people and AI agents.

---

## 🦀 Technical standards

### Rust (apps and desktop)

- `cargo fmt` with no differences and `cargo clippy -- -D warnings` clean.
- Tests for all new logic (`cargo test`).
- `unsafe` only with a `// SAFETY:` comment explaining why it is correct, and with explicit approval in review.
- Minimal dependencies. Every new crate is justified in the PR and passes `cargo audit` / `cargo deny`.

### Backend (hexagonal architecture)

- **The domain knows nothing about infrastructure.** No databases, HTTP or external providers inside the core.
- Everything external comes in through a **port** (interface) and is implemented in an **adapter**.
- Every use case can be tested without network or database.

### Always

- **Zero secrets in the repository**: keys, tokens, passwords, server IPs. Use environment variables. If you pushed one by mistake, tell us immediately: it gets rotated, deleting it is not enough.
- No third-party analytics, advertising or tracking SDKs. Never.
- Every server process starts with its own name (`condor-api`, `condor-worker`…), never a generic one.

---

## 🧪 Threat data

How we handle malicious URLs and files, in issues, PRs, tests and the database:

- **Defang URLs** when writing them so nobody clicks by mistake:
  `hxxps://pagos-acueducto-bogota[.]com/login`
- **Never upload malware binaries** to the repository or as an attachment. Only their `SHA-256` hash.
- Every database entry carries: domain or URL, type (`phishing` / `malware`), impersonated brand, source, detection date and evidence (screenshot, hash or record).
- Was a legitimate site blocked? Open an issue with the `falso-positivo` label. It takes priority over everything else.
- The threat database lives in [`condor-datos`](https://github.com/proyecto-condor/condor-datos): schema, cases and how to contribute a new one.

---

## 🚫 What we do not accept

- Out-of-scope features (see the README).
- Telemetry, analytics or any sending of user data other than the anonymous report of a blocked domain.
- Interfaces, settings or notifications "just in case".
- Code copied without a license compatible with MIT.
- Large changes without a previously discussed issue.

---

## 🤝 Conduct

- Respect always. Criticize the code, not the person.
- Zero tolerance for harassment, discrimination or personal attacks.
- There are people here with many levels of experience: "basic" questions are welcome.
- Maintainers may edit, close or lock anything that breaks these rules.

---

## 🔐 Found a vulnerability?

Do not open a public issue. Follow [SECURITY.md](SECURITY.md).

By contributing, you agree that your contribution is published under the [MIT license](LICENSE).
