<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/banner-dark.png">
    <img src=".github/assets/banner.png" width="830" alt="Proyecto Cóndor · condor-desktop: El escudo en tu computador">
  </picture>
</p>

<p align="center">
  <b>A world without fraud.</b><br>
  Invisible, free protection against phishing and malware,<br>
  for the people nobody else protects.
</p>

<p align="center">
  <img alt="MIT license" src="https://img.shields.io/badge/license-MIT-E4484A?style=flat-square">
  <img alt="Status: design" src="https://img.shields.io/badge/status-design-2B2B2E?style=flat-square">
  <img alt="Colombia and Ecuador" src="https://img.shields.io/badge/starting%20in-Colombia%20%C2%B7%20Ecuador-F59792?style=flat-square">
  <img alt="Built with Rust" src="https://img.shields.io/badge/built%20with-Rust-18181A?style=flat-square&logo=rust">
  <img alt="PRs welcome" src="https://img.shields.io/badge/PRs-welcome-2EA043?style=flat-square">
</p>

<p align="center">
  <a href="#project-status">Project status</a> ·
  <a href="#why">Why</a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="#ecosystem">Ecosystem</a> ·
  <a href="#roadmap">Roadmap</a> ·
  <a href="#join-us">Join us</a>
</p>

---

<a id="project-status"></a>

## Project status

**As of 2026-12-14:** Cóndor is in its first build phase: the open threat data is published and the shared Rust core, the backend and the website have code in progress. This repo, `condor-desktop`, has the local DNS resolver and the Windows service; **there is no app to install yet.**

**Works today in this repo**

- Written design: [architecture](docs/architecture.md), [spec 0001](docs/specs/0001-desktop-first-scope.md) (draft) and [ADRs 0001 to 0008](docs/adr/).
- [`condor-resolver`](crates/condor-resolver/): local DNS that blocks listed names, forwards the rest to the previous DNS and caches the answers. 
- [`condor-service`](crates/condor-service/): the Windows service that points every adapter at the resolver and restores the DNS. The [MSI](packaging/windows/) installs it; it is not signed yet.
- [`condor-blockpage`](crates/condor-blockpage/): the page a blocked site shows over HTTP.
- CI: format, lint and tests on Windows and macOS, dependency checks, plus secret and advisory scans.
- Placeholder folders with a purpose README each for what is not written yet, under [`crates/`](crates/) and in [`packaging/`](packaging/).
- Contribution rules ([`CONTRIBUTING.md`](CONTRIBUTING.md), [`CLAUDE.md`](CLAUDE.md)) and the [security policy](SECURITY.md).
- No releases yet.

**In progress.** The four open issues:

- [#2](https://github.com/proyecto-condor/condor-desktop/issues/2) `condor-resolver`: local DNS with the shared core.
- [#3](https://github.com/proyecto-condor/condor-desktop/issues/3) `condor-service` and `condor-platform::windows`.
- [#4](https://github.com/proyecto-condor/condor-desktop/issues/4) Local block page and e2e tests.
- [#5](https://github.com/proyecto-condor/condor-desktop/issues/5) Signed MSI installer.

**Not started / next.** The four issues above, in the order of the spec milestones M1 to M3 ([spec, section 5](docs/specs/0001-desktop-first-scope.md)). macOS and Linux (M4) come after the first scope ([ADR 0003](docs/adr/0003-windows-first.md)). The ADRs 0001 to 0003 are still marked as proposals.

**Try it today:** nothing to install yet. `cargo test` runs the resolver against a fake DNS on loopback; the service is tried on CI.

| Repo | State, from its GitHub | Details |
|---|---|---|
| [`condor-datos`](https://github.com/proyecto-condor/condor-datos) | Data published. Latest release: [v0.2.0](https://github.com/proyecto-condor/condor-datos/releases/tag/v0.2.0), "368 sitios de phishing en Colombia y Ecuador". No open issues. | [README](https://github.com/proyecto-condor/condor-datos#readme) |
| [`condor-apps`](https://github.com/proyecto-condor/condor-apps) | Rust workspace with `condor-domain`, `condor-engine`, `condor-dns`, `condor-adapters` and `condor-ffi`; Android and iOS folders. Latest CI runs (`rust`, `security`) succeeded. 6 open issues; no releases. | [README](https://github.com/proyecto-condor/condor-apps#readme) |
| [`condor-backend`](https://github.com/proyecto-condor/condor-backend) | Code skeleton (`src/`, `infra/`, `config/`) and 12 open issues, one per context (ingestion, analysis, distribution, reporting...). No releases. | [README](https://github.com/proyecto-condor/condor-backend#readme) |
| [`condor-web`](https://github.com/proyecto-condor/condor-web) | Site code (`src/`, `content/`, `brands/`) with a CI workflow; 8 open issues. No releases. | [README](https://github.com/proyecto-condor/condor-web#readme) |
| `condor-desktop` (this repo) | Design only; 4 open issues; no releases. | see above |

Issue and release counts were read from GitHub on 2026-12-13 and change over time.

## This repository: `condor-desktop`

The Cóndor app for **desktop computers**: Windows, macOS and Linux.

| | |
|---|---|
| **What it does** | Runs as a background service and blocks phishing sites and downloads of viruses, trojans and fake installers in any browser. |
| **How** | Written in **Rust**, with a local DNS filter and download URL checks. The per-OS detail is defined in the specification. |
| **Privacy** | The threat list lives on the machine and the check is local. Browsing history never leaves the computer. |
| **Experience** | Installed once, starts with the system. No windows, no accounts, no needless notices. |
| **Goal** | Minimal memory and CPU use, also on old machines. |

**Documentation:** [architecture](docs/architecture.md) · [first-scope spec](docs/specs/) · [decisions (ADRs)](docs/adr/) · [code rules](CLAUDE.md)

<a id="why"></a>

## Why it exists

Attacking has never been this cheap.

Today, an open-source tool with a language model takes a URL and works out on its own how to break into it. Cloning a bank's web page takes minutes. Registering a fake domain for the water utility, the power company or a digital wallet costs less than a lunch, and the same day it is already arriving over WhatsApp.

Before, the time, effort and money an attack demanded were not worth it. **With AI, the math now always favors the criminal.**

Companies have security teams, firewalls and insurance. Your mom does not. Neither do your grandfather, the corner shopkeeper or the young person buying a first phone. They are the easiest target, and they are the people we want to protect.

**Proyecto Cóndor is that: a group of people who want to reduce fraud.**

<p align="center">
  <i>The Andean condor is the national bird of Colombia and Ecuador.<br>It flies high, sees far and guards its territory.</i>
</p>

<a id="how-it-works"></a>

## How it works

Cóndor acts on two fronts at the same time.

```mermaid
flowchart LR
    A["🌐 New domains<br/>and reports"] --> B["📥 Ingestion"]
    B --> C["🧠 AI analyzer"]
    C --> D[("🗂️ Open threat<br/>database")]
    D --> E["📱💻 Cóndor apps<br/>Android · iOS · PC"]
    D --> F["📣 Automatic reports<br/>brands · Cloudflare · Google · prosecutors"]
    E -. "blocked domain<br/>(anonymous)" .-> B
```

| 🛡️ **Direct shield** | 📣 **Indirect effect** |
|---|---|
| A free app for Android, iOS and desktop that runs in the background. | Every detected threat is reported automatically. |
| Blocks phishing pages before they load. | The impersonated brand is notified. |
| Blocks downloads of viruses, trojans and fake installers. | It is reported to providers such as Cloudflare and Google so they block it at the DNS and browser level. |
| Asks for nothing. Shows nothing. It just works. | A formal complaint goes to the prosecutor's office (Fiscalía). |

**We don't need millions of users.** If only a few people have Cóndor installed, every site we block for them gets reported and ends up going down for everyone, app or not.

## Principles

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>👻 Invisible</h3>
      Install it and forget it. No buttons, no panels, no scary alerts. The best protection is the one you don't have to understand.
    </td>
    <td width="50%" valign="top">
      <h3>🎁 Free, forever</h3>
      No subscriptions, no "premium" version, no ads. Nobody makes money from this.
    </td>
  </tr>
  <tr>
    <td valign="top">
      <h3>🔒 Your browsing is yours</h3>
      The check happens on your device. Your history never leaves it; only the blocked malicious domain is reported, anonymously.
    </td>
    <td valign="top">
      <h3>📖 Open data</h3>
      Every blocked domain has public source and evidence. Any internet provider, bank or company can use the database to protect its own people.
    </td>
  </tr>
  <tr>
    <td valign="top">
      <h3>🪶 Light</h3>
      Built in Rust to spare battery, memory and data. Designed for the low-end phone, not the latest model.
    </td>
    <td valign="top">
      <h3>🎯 Focused</h3>
      Phishing and malware. Nothing else. Do one thing and do it very well.
    </td>
  </tr>
</table>

## Scope

| ✅ What we do | ❌ What we don't do (for now) |
|---|---|
| Block phishing sites | Fact-check news or fight disinformation |
| Block URLs that download viruses, trojans or fake APKs | Be a full antivirus |
| Report every threat automatically | Parental control or ad blocking |
| Publish the threat database, open and with evidence | Sell data, subscriptions or ads |
| Start with 🇨🇴 Colombia and 🇪🇨 Ecuador | Ask the user to do anything |

<a id="ecosystem"></a>

## The ecosystem

| Repository | What it holds | |
|---|---|---|
| [`condor-apps`](https://github.com/proyecto-condor/condor-apps) | Mobile apps for Android and iOS, plus the shared Rust core | |
| [`condor-desktop`](https://github.com/proyecto-condor/condor-desktop) | Desktop app for Windows, macOS and Linux | 📍 **you are here** |
| [`condor-web`](https://github.com/proyecto-condor/condor-web) | Website: downloads, fraud site search, reports and companies | |
| [`condor-backend`](https://github.com/proyecto-condor/condor-backend) | Ingestion, AI analyzer, API and reporting system | |
| [`condor-datos`](https://github.com/proyecto-condor/condor-datos) | The open threat database: every site with brand, date and source | |

<a id="roadmap"></a>

## Roadmap

The Cóndor-wide stages. Checkboxes are ticked only when the stage is complete; none is complete as of 2026-12-13.

- [ ] **Stage 0 · Foundations.** Technical specification, GitHub organization, repositories, rules and assigned issues. *All five repos exist with rules and specified issues.*
- [ ] **Stage 1 · Ingestion.** Detect newly registered domains that impersonate brands and store them in a central repository.
- [ ] **Stage 2 · AI analyzer.** Visit each suspicious site and decide, with evidence, whether it is fraud or malware.
- [ ] **Stage 3 · Shield.** Android, iOS and desktop apps that block in the background, and a site to download them and check links. For this repo: issues [#2](https://github.com/proyecto-condor/condor-desktop/issues/2) to [#5](https://github.com/proyecto-condor/condor-desktop/issues/5).
- [ ] **Stage 4 · Reports.** Automatic reports to brands, providers and authorities, and a public subscription so any company can receive alerts for its brand.
- [ ] **Stage 5 · Allies.** Companies, internet providers and institutions that integrate the open database.

<a id="join-us"></a>

## Join us

- **🧑‍💻 Code.** Pick an open issue (see [Project status](#project-status)) and read the [project rules](CONTRIBUTING.md).
- **🔎 Report a fake site.** Open an issue in [`condor-datos`](https://github.com/proyecto-condor/condor-datos/issues/new/choose) with the URL defanged: `hxxps://sitio-falso[.]com`.
- **🏢 Is your company being impersonated?** Soon you will be able to subscribe to alerts for your brand. Meanwhile, open an issue and we will contact you.
- **📢 Spread the word.** Tell someone. The next victim could be in your family.

## Security

Found a vulnerability? Don't open a public issue: follow our [security policy](SECURITY.md).

## License

[MIT](LICENSE). Use it, improve it and share it.

---

<p align="center">
  <img src=".github/assets/logo.svg" width="96" alt="Cóndor"><br>
  <sub>Made in the Andes by people who believe in <b>a world without fraud</b>.</sub>
</p>
