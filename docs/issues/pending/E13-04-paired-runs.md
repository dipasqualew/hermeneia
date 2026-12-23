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

- [ ] Lower each claimed move to an inspectable Lean obligation. Map the exact goal, applications and cited grounds back to stable IDs, program locations and edition spans.
- [ ] Run pinned Lean offline. Keep independent evidence separate from generated files and never import the reference proofs. Provide checked model data independently of the attempted derivation.
- [ ] Emit JSON and a readable report with the selected logic, claims, interpretations, verdicts and actual dependencies. Separate proof diagnostics from backend failures.
- [ ] Document both runs and compare the results using one Rust build. Test the existing commands alongside them.

## Acceptance criteria

- With existence the verified path names that premise and identifies the step consuming it. Without existence the report shows the checked countermodel and its scope.
- Removing the countermodel and leaving no proof yields unresolved. A malformed application is a rejected step. Neither alone establishes a leap.
- A reader can reproduce the comparison offline and inspect the generated obligations without an LLM. The source, target and hermeneutic stay fixed.

## Notes

Only the existence commitment changes as an input to the argument. Proof and countermodel evidence can differ between runs. Record the precise dependency in the walkthrough.
