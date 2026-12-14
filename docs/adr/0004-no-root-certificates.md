# 0004 · Do not intercept HTTPS or install root certificates

- **Status:** Accepted
- **Date:** 2026-12-07

## Context

Showing a nice block page on HTTPS sites would require installing our own root certificate and intercepting encrypted traffic.

## Decision

We do not do it. On HTTPS the user will see a browser error instead of the Cóndor page.

## Rejected alternatives

- **Own root certificate**: if the key leaks, anyone could spy on all Cóndor users. Unacceptable.

## Consequences

- The block page is only shown on HTTP. Blocking works the same in both cases.
