---
id: E6
title: "Full workflow replay and requirements review"
type: epic
priority: 19
requirements: [R1, R2, R3, R4, R5, R6, R7]
depends_on: [E4, E5, E14, E15, E16, E17]
---

# E6 · Full workflow replay and requirements review

## User outcome

After the [Part I MVP](../completed/E19-ethics-in-lean.md), someone new to the project can reproduce the book, the classical corpus and the original examples from a fresh clone. That includes compiling the reference passage, running the control experiment, generating a translation packet and recompiling the saved model translations. They can also read an honest account of what the MVP does not yet do against R1–R7.

## Requirements covered

R1–R7 (verification and documentation).

## Dependencies

- [E14](../completed/E14-ancient-corpus.md) supplies the corpus replay and review. Integrate them into the full suite.
- E4, which supplies the acceptance suite.
- E15 supplies reviewed typed modules, E16 the blind trial and E17 two accounts of one passage. Replay the saved records without new model calls.
- E5, which supplies the translation fixtures. `cargo test --offline --test e5_acceptance` replays all of them, and [the walkthrough](../../demo/E5.md) explains the results.

## Scope

- A README with install, quick start, the workflow (passage → packet → model → edit → compile → inspect) and links to `docs/language.md` and `docs/report.md`.
- A single command that runs every acceptance test (`cargo test`, or `make acceptance`).
- CI that runs the tests and the schema validation.
- A gap review in `docs/mvp-review.md`. It records the status of each of R1–R7, the known limitations (narration scope, classical fragment, supported proof forms) and the decisions on FL-1 to FL-3.
- Link the E7 comparison and explain which differences the model could express. Reproduce E8–E10, including joint premises and reading changes without a rebuild.

## Acceptance tests

| Case | Observable result |
| - | - |
| Fresh clone | A person (or a clean container) follows the README and gets the documented output for the reference and control runs. |
| Ethics I | Reproduce the complete visual reading, its rule counts and vocabulary links from the saved modules. |
| Ancient corpus | After pinned toolchain setup, replay all seven checks offline. Match both report formats to E14 and reproduce a premise change without a Rust rebuild. |
| Research workflow | From a clean checkout, replay the Epictetus pair, reproduce the trial counts and inspect the two hermeneutics. The review separates measured results from open research questions. |
| Full suite | Every acceptance case in the brief maps to a passing test. A table in `docs/mvp-review.md` cross-references them. |
| Three readings | The documented offline command reproduces the comparison, including simultaneous warrants under one reading. |
| Gap record | `docs/mvp-review.md` covers each requirement, saying what is met, what is partial and what is missing. |

## Exclusions

- A hosted service and a visual editor. E11 covers offline inspection.

## Open questions

- Which limitation exposed by the three readings most affects what a reader can learn from the report?

## Issues

| ID | Title |
| - | - |
| E6-01 | [Replay the complete workflow from a fresh clone](E6-01-clean-replay.md) |
| E6-02 | [Review the full workflow against the brief and trial evidence](E6-02-mvp-review.md) |
