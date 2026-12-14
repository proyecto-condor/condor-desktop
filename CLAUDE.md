# CLAUDE.md · condor-desktop

Rules for anyone (human or AI) writing code in this repo.

## Project in one paragraph

Proyecto Cóndor ("un mundo sin fraude") blocks phishing sites and malware downloads for ordinary people in Colombia and Ecuador, invisibly and for free, and reports every threat so it goes down for everyone. Five repos: `condor-backend` (detect, analyze, distribute, report), `condor-apps` (Android/iOS + shared Rust core), `condor-desktop` (Windows/macOS/Linux), `condor-web` (site: downloads, search, report), `condor-datos` (open threat data). Read `README.md`, then `docs/architecture.md`, then the spec in `docs/specs/` before any change.

## Non-negotiables

1. **User browsing never leaves the device, unless the person opts in.** No history, URLs, DNS queries, IPs or device IDs are sent or logged. By default the only thing that leaves a client is `{ hash, hour }` for a domain that is already listed. A client may also send rare visited domains (registrable domain only) and links from SMS (never sender or text) only when the person turns it on, off by default (owner decision, 2026-12-13; see condor-backend ADR 0010 and the condor-apps ADR).
2. **Invisible.** No new screen, setting, notification or permission without an issue that justifies it.
3. **Scope: phishing and malware only.** Anything else needs an issue first.
4. **A false positive is the worst bug.** Official brand domains are never blocked; appeals beat any other work.
5. **Never leave the user without internet.** Any failure in a client degrades to "allow and log".

## Language

See [ADR 0005](docs/adr/0005-english-for-code-and-docs.md).

- **English**: code, identifiers, file names, comments, commits, branches, PR titles and descriptions, and every doc (`README`, `docs/`, ADRs, folder READMEs, this file).
- **Neutral Spanish only for what end users read**: UI strings live in one strings file per platform layer, in neutral Spanish.
- An existing Spanish doc or identifier is translated, whole, in the change that touches it.

## Design rules

- **One responsibility per function, file and folder.** If you need "and" to describe it, split it.
- **What changes together lives together.** Code used by one case stays in that case's folder. It moves to a shared place only when two or more callers need it **and** change for the same reason, not because it looks similar.
- **Don't invent layers.** No rule to extract → no domain file. No helpers/utils drawers.
- **The domain is pure.** No IO, no network, no database, no real clock. Time comes in as a parameter (`now`) or through a `Clock` port.
- **Use cases orchestrate, they don't decide.** Fetch → ask the rule → store → notify.
- **Ports are written by the use case that needs them**, with business names (no generic CRUD). Adapters implement exactly one port and contain no business `if`s.
- **The composition root is the only place that names concrete adapters.**
- **Layer rules are enforced by tooling** (dependency-cruiser / workspace dependency test), not only by prose. A new rule goes into the tool config.
- **One source of truth** for any value or convention. If two places must stay in sync, a test fails when they don't.
- **Delete, don't shim.** Remove dead code, forwarding wrappers and extension points for things that never vary. No backwards-compat shims.
- **Special cases are design smells:** an `if` for one value, a param for one caller, an empty `catch`, a retry/sleep or a skipped test. Look for the design fix first; if the case stays, comment the external reason.
- Prefer extending an existing operation over adding a near-duplicate (`update` with optional fields, `list` with optional filters). Before creating a new route/case, search for one and say what you found.

## Errors

- Typed domain errors with a `kind` (`invalid`, `notFound`, `forbidden`, `conflict`, `tooManyRequests`, `internal`), mapped to transport status in one place.
- Never expose stack traces, SQL or internals to a client.
- No empty `catch`. No silent fallbacks except the explicit "allow and log" in clients.

## Comments and docs

- Avoid comments. Write one only for a non-obvious *why* (an external fact the code can't show), in 1–2 lines. No history, no ticket narratives, no restating the code.
- Every planned or real folder has a `README.md` with its purpose and rules. Keep it true.
- A change to a concept updates its doc (`docs/`, folder README, ADR) **in the same PR**.
- Decisions go in `docs/adr/NNNN-*.md`. Read the ADRs of an area before touching it.

## Tests

- A test must fail on a regression, and only then. Test behaviour, not internals. Delete tests that can't fail.
- Each use case: unit test with literal doubles for its ports. Each domain rule: unit test. Cross-boundary flows: e2e with fake providers.
- Never call real external services in tests. Never use real malware; fixtures use reserved domains (`*.test`, `example.com`) and hashes.

## Security

- Never put a secret in code, docs, tests, logs or commits. Never read `.env*` or key files. Config is validated at startup and fails fast.
- Malicious URLs are written defanged in any human text: `hxxps://fake-bank[.]com`.
- Security issues you notice but don't fix go into `docs/to_solve_security.md` (where, severity, date, evidence, proposal) and are mentioned in your final summary.

## Workflow

- Read the issue and the spec requirement IDs it references (e.g. `DI-3`) before coding; cite them in the PR.
- Small PRs. Conventional Commits in English (`feat:`, `fix:`, `docs:`, `refactor:`, `chore:`).
- Done means format + lint + typecheck + tests pass locally and in CI. Don't hand off with warnings.
- Every long-running process sets its own name (`condor-<role>`), never a bare `node` or binary default.
- Never mention AI tools in tags or release notes.

## Rust rules

- Edition 2021+, stable toolchain. `cargo fmt` clean and `cargo clippy --all-targets -- -D warnings` clean.
- No `unwrap`/`expect`/`panic!` outside tests and `main` setup. The hot path (`check_domain`, DNS handling) never panics and never allocates more than needed.
- `unsafe` only with a `// SAFETY:` comment and explicit approval in review.
- Errors: one `thiserror` enum per crate with typed variants; no `anyhow` in libraries.
- Ports are traits defined in `condor-engine` next to the use case that needs them. Adapters implement exactly one trait and ship a fake (`fake.rs`).
- Time through a `Clock` trait. No `SystemTime::now()` in `condor-domain` or `condor-engine`.
- `condor-domain` has no IO, no `async`, no network or file access. Enforced by a workspace test that checks each crate's dependencies.
- Minimal dependencies; each new crate justified in the PR and passing `cargo deny check` (licenses compatible with MIT, no known advisories).
- Unit tests next to the code (`#[cfg(test)]`); cross-crate flows in `tests/e2e`.
- Done = `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test && cargo deny check`.

## Structure (see `docs/architecture.md`)

```
crates/condor-service     composition root: lifecycle, wiring, sync scheduling, DNS restore on failure
crates/condor-resolver    local DNS resolver (127.0.0.1:53, ::1) using the shared core, TTL cache
crates/condor-platform    `Platform` trait + windows/, macos/, linux/ modules
crates/condor-blockpage   local HTTP block page, no external resources
packaging/                signed installers per OS (Windows MSI first)
```

- The rules, use cases and DNS protocol come from `condor-apps` (`condor-domain`, `condor-engine`, `condor-dns`, `condor-adapters`) pinned to a `core-vX.Y.Z` tag. Never copy core code here.
- OS-specific code only inside `condor-platform/<os>/`, behind the `Platform` trait. No `#[cfg(target_os)]` elsewhere.
- Always save the original DNS configuration and restore it on stop, crash or uninstall.
- Never intercept HTTPS and never install root certificates (ADR 0004).
- Process name: `condor-desktop`.
- Budget: < 20 MB RAM, < 1 % CPU idle, < 1 ms added latency per query.

## Cóndor-wide rules

From [ADR 0006](docs/adr/0006-condor-wide-working-rules.md); they apply in every Cóndor repo.

- **Honest numbers.** Every number or claim shown comes from data with a source. No estimates or placeholders; if the real figure doesn't exist, show another true one or nothing.
- **Defanged for people.** Malicious addresses in any human text are `hxxps://…[.]…`, never clickable.
- **One look.** Brand kit in `condor-web/brands/`, visual language in `condor-web/DESIGN.md`. The logo is one SVG, no tile behind it; color only with meaning.
- **See it before you hand it off.** Anything people see (every window, tray menu, notification and installer screen): render or screenshot it on phone and desktop, judge against `DESIGN.md`, fix, repeat. No help text, no decorative emoji, no exclamation marks.
- **Named processes**: the service is `condor-desktop`; helpers get their own `condor-<role>`.
- **Done**: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test && cargo deny check`, plus the packaging step you touched.
