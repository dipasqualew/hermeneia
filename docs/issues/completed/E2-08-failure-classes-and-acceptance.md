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

- [x] Add a way for a test to inject a fault that users cannot trigger by accident.
- [x] End-to-end tests for each acceptance test in the E2 epic.
- [x] Give `docs/language.md` a final read as a short grammar for a new writer: no planned section left, and every example compiled by a test.

## Acceptance criteria

- An injected fault gives `status: internal_error`, exit code `70` and no relationships.
- An opaque move and a fully represented but unsupported move in the same program give `indeterminate` and `hermeneutical_leap` respectively, with exit code `0`.
- Every acceptance test in the E2 epic is covered by a named test.
- `cargo test` is green, and `cargo clippy --all-targets -- -D warnings` is clean.

## Notes

- A unit test in `src/cli.rs` already covers the panic handler. This issue covers the whole path.
- Decided: the environment variable `HERMENEIA_TEST_FAULT` injects the fault, and only with the exact value `panic-after-assessment` (AS-25). The panic comes after the moves are classified, so the test shows that finished classifications do not leak into an `internal_error` report.
- The acceptance tests are in `tests/e2_acceptance.rs`:

| Case in the epic | Test |
| - | - |
| Malformed syntax | `malformed_syntax_gives_located_diagnostics_and_no_relationships` |
| Duplicate atom ID | `a_duplicate_atom_id_gives_a_located_diagnostic` |
| Opaque atom | `an_opaque_atom_survives_and_its_moves_are_indeterminate_even_under_wrappers` |
| Inference marker | `an_inference_marker_is_evidence_and_changes_no_classification` |
| Negation, modality and attribution | `negation_modality_and_attribution_reach_the_report` |
| Internal error | `an_injected_fault_is_an_internal_error_and_never_a_leap` |

- `tests/language_docs.rs` compiles every `hn` block in `docs/language.md`, and checks each `json` block against the report of the program before it and each `text` block against a printed diagnostic. A new example needs the right block language.
- Changed in `docs/language.md`: a short introduction to predicates, arguments and compiling. **Limits** replaces the planned section. The grammar's `string` rule now shows the `\\` escape, which the parser already accepted.
