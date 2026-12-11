# 0005 · English for code and docs, Spanish only for what people read

- **Status:** Accepted
- **Date:** 2026-12-10

## Context

Cóndor's repos started with docs in Spanish and code in English. The mix drifted: an ADR in one language, the code it describes in another, comments half translated. Contributors, search and AI agents work better with one language. `condor-web` moved to "English everywhere, Spanish only in what visitors read" in December 2026 and the result was simpler to keep true. The people we protect read Spanish, so what they read stays Spanish.

## Decision

- **English**: code, identifiers, file names, comments, commit messages, branches, PR titles and descriptions, and every doc: `README.md`, `docs/`, ADRs, specs, folder READMEs, `CLAUDE.md`.
- **Neutral Spanish, only for what end users read**: UI strings live in one strings file per platform layer, in neutral Spanish.
- Labels and keywords the public already uses (issue labels such as `falso-positivo`) keep their name.
- Transition: new docs are written in English. An existing Spanish doc is translated in the change that touches it, whole, not half.

## Rejected alternatives

- Spanish docs, English code (the previous rule): two languages to keep in sync for one concept; it drifted.
- Everything in Spanish: identifiers and tooling are English; mixing inside code is worse.

## Consequences

- One language per audience: builders read English, people read Spanish.
- Visible strings live in one place per surface, so a copy change never touches logic.
