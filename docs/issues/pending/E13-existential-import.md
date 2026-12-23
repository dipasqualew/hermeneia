---
id: E13
title: "Check Aristotle’s conversion with and without existential import"
type: epic
priority: 9
requirements: [R1, R3, R4, R5, R6, R7]
depends_on: [E5, E8, E9, E10]
---

# E13 · Check Aristotle’s conversion with and without existential import

## User outcome

A writer runs the same universal affirmative conversion twice under one classical hermeneutic. The report explains exactly why a witness is available in one run and shows a checked countermodel in the other.

## Requirements covered

R1, R3 and R4 keep selection, translation and inspection separate. R5–R7 add Lean verification, typed `.hn` vocabulary and evidence for each move. See [the brief](../../../brief.md) and [decision 002](../../decisions/002-lean-derivability.md).

## Dependencies

E5 supplies the offline translation workflow, E8 and E9 the explicit steps and proof paths, and E10 vocabulary reuse. Check which facilities transfer before changing them.

## Acceptance tests

- Replay two independent reference checks from the recorded edition using a pinned Lean toolchain. Save the same source span and target for both.
- From “Every S is P” and an explicit “Some S exists”, verify “Some P is S”. Trace the exact use of the existence assumption.
- With only the existence commitment removed, check a model with empty S. Show the true universal premise and false target. Without decisive evidence the result stays unresolved.
- Inspect generated obligations, source maps and both reports. Deny an undeclared rule even when the conclusion is provable by other means. Replay offline and keep Orpheus and Spinoza working.

## Exclusions

The other five checks, library search across the corpus, automatic proof or model search, a second calculus and reader redesign.

## Open questions

Which words express Aristotle's inference and which existence commitments belong to the reconstruction? Which existing Rust structures can preserve typed binders and source evidence without changing old reports?

## Issues

| ID | Title |
| - | - |
| E13-01 | [Establish the source and independent Lean pair](../completed/E13-01-reference-pair.md) |
| E13-02 | [Check permitted derivations and countermodels in Lean](../completed/E13-02-classical-checker.md) |
| E13-03 | [Resolve a typed reconstruction in Hermeneia](../completed/E13-03-typed-reconstruction.md) |
| E13-04 | [Run the pair from source to report](E13-04-paired-runs.md) |
