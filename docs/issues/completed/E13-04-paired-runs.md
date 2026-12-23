---
id: E13-04
title: "Run the pair from source to report"
type: issue
epic: E13
priority: 4
requirements: [R4, R5, R7]
depends_on: [E13-03]
---

# E13-04 · Run the pair from source to report

## Goal

Demonstrate the effect of existential import end to end before adding any other example.

## Tasks

- [x] Lower each claimed move to an inspectable Lean obligation. Map the exact goal, applications and cited grounds back to stable IDs, program locations and edition spans.
- [x] Run pinned Lean offline. Keep independent evidence separate from generated files and never import the reference proofs. Provide checked model data independently of the attempted derivation.
- [x] Emit JSON and a readable report with the selected logic, claims, interpretations, verdicts and actual dependencies. Separate proof diagnostics from backend failures.
- [x] Document both runs and compare the results using one Rust build. Test the existing commands alongside them.

## Acceptance criteria

- With existence the verified path names that premise and identifies the step consuming it. Without existence the report shows the checked countermodel and its scope.
- Removing the countermodel and leaving no proof yields unresolved. A malformed application is a rejected step. Neither alone establishes a leap.
- A reader can reproduce the comparison offline and inspect the generated obligations without an LLM. The source, target and hermeneutic stay fixed.

## Notes

Only the existence commitment changes as an input to the argument. Proof and countermodel evidence can differ between runs. Record the precise dependency in the walkthrough.

- The command is `hermeneia verify`, the code `src/modules/typed/verify/`, the walkthrough [`docs/demo/E13.md`](../../demo/E13.md) and the tests `tests/verify.rs`. [Decision 002](../../decisions/002-lean-derivability.md#from-hn-to-an-obligation) describes the generated files.
- **The dependency.** `some_B_exists` is cited by step `exists` and consumed by step `converts`, which uses `someElim`. The universal premise is consumed by `if_b`.
- Decided: a new command, so that `resolve` stays free of verdicts and usable without Lean. JSON goes to stdout as for the other commands, and `--text` writes the readable report in the same run.
- Decided: definitions are replaced by their formulas in the generated file. Otherwise a countermodel could call a claim a leap that follows from a definition.
- Decided: a derivation that uses a ground which the entry does not assume is a rejected step. One that uses an earlier claim which is not verified is not checked, and the claim stays unresolved.
- Decided: a rejected countermodel leaves the claim `unresolved`, since no application failed. `rejected_step` is for derivations.
- Decided: `not_judged` is added to the outcomes in the brief, for failures of Lean. It is not a verdict.
- `Check.lean` now also states its findings as a line of JSON. The checks and their proofs are unchanged.
- Each run compiles the checker again, which takes about a second. A cache would be one more thing to trust.
- Left for E14-04: when a derivation waits for an earlier claim, its own mistakes are not reported yet.
