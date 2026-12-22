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

- [x] `tests/backward_glance.rs`, an end-to-end test that runs the built binary (`CARGO_BIN_EXE_hermeneia`) that checks:
  - the reference case: three atoms, one `narrative_consequence` via `return_condition`, one leap and `status: compiled`
  - the control case: two leaps, with `atoms` equal to the reference
  - that A1 → A3 is unassessed in both cases and is never a leap
  - determinism: two runs give byte-identical output
  - a malformed variant (`fixtures/backward-glance/malformed.hn`): exit code `1`, a located diagnostic and no relationships
- [x] `docs/demo/E1.md`, containing the exact commands, their real output (pasted from a run) and the `cargo test` summary.
- [x] Move E1-01 to E1-08 and E1 itself into `docs/issues/completed/`, and update the index in `docs/issues/README.md`.
- [x] Add any assumptions made during E1 to `docs/assumptions.md`.

## Acceptance criteria

- `cargo test` is green, and `cargo clippy --all-targets -- -D warnings` is clean.
- `docs/demo/E1.md` lets a reader point to A1 → A2 and see `return_condition` with its bindings, and point to A2 → A3 and see the leap with its reason.
- Every acceptance test listed in the E1 epic is covered by a named test.

## Notes

- Decided: `malformed.hn` is the reference program without the closing parenthesis of A2. The error comes after a valid atom, so the test also shows that no partial program is reported.
- Decided: the control test compares the `atoms` array as printed text, because the epic asks for byte-identical atoms.
- Decided: `recorded_demo_matches_real_output` checks that the reports and the error message in `docs/demo/E1.md` are what the binary prints (AS-12). It does not check the `cargo test` summary, which is a record of one run.
