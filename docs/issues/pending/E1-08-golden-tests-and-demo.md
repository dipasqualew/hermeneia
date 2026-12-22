---
id: E1-08
title: Golden tests, control experiment and recorded demo
type: issue
epic: E1
priority: 8
requirements: [R1, R2, R4]
depends_on: [E1-07]
---

# E1-08 · Golden tests, control experiment and recorded demo

## Goal

Close E1 with end-to-end tests of the acceptance cases and a recorded demonstration, as the brief's "First demonstration" asks.

## Tasks

- [ ] `tests/backward_glance.rs`, an end-to-end test that runs the built binary (`CARGO_BIN_EXE_hermeneia`) that checks:
  - the reference case: three atoms, one `narrative_consequence` via `return_condition`, one leap and `status: compiled`
  - the control case: two leaps, with `atoms` equal to the reference
  - that A1 → A3 is unassessed in both cases and is never a leap
  - determinism: two runs give byte-identical output
  - a malformed variant (`fixtures/backward-glance/malformed.hn`): exit code `1`, a located diagnostic and no relationships
- [ ] `docs/demo/E1.md`, containing the exact commands, their real output (pasted from a run) and the `cargo test` summary.
- [ ] Move E1-01 to E1-08 and E1 itself into `docs/issues/completed/`, and update the index in `docs/issues/README.md`.
- [ ] Add any assumptions made during E1 to `docs/assumptions.md`.

## Acceptance criteria

- `cargo test` is green, and `cargo clippy --all-targets -- -D warnings` is clean.
- `docs/demo/E1.md` lets a reader point to A1 → A2 and see `return_condition` with its bindings, and point to A2 → A3 and see the leap with its reason.
- Every acceptance test listed in the E1 epic is covered by a named test.
