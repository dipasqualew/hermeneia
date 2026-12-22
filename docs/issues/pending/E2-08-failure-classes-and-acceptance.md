---
id: E2-08
title: "Failure classes and E2 acceptance tests"
type: issue
epic: E2
priority: 8
requirements: [R2, R3]
depends_on: [E2-07]
---

# E2-08 · Failure classes and E2 acceptance tests

## Goal

Close E2 by showing, through the built binary, that syntax and internal errors remain distinct from successful compilations with leaps or indeterminate moves.

## Tasks

- [ ] Add a way for a test to inject a fault that users cannot trigger by accident.
- [ ] End-to-end tests for each acceptance test in the E2 epic.
- [ ] Give `docs/language.md` a final read as a short grammar for a new writer: no planned section left, and every example compiled by a test.

## Acceptance criteria

- An injected fault gives `status: internal_error`, exit code `70` and no relationships.
- An opaque move and a fully represented but unsupported move in the same program give `indeterminate` and `hermeneutical_leap` respectively, with exit code `0`.
- Every acceptance test in the E2 epic is covered by a named test.
- `cargo test` is green, and `cargo clippy --all-targets -- -D warnings` is clean.

## Notes

- A unit test in `src/cli.rs` already covers the panic handler. This issue covers the whole path.
