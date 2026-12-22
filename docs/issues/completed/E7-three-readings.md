---
id: E7
title: "One narration, three readings"
type: epic
priority: 3
requirements: [R1, R2, R4]
depends_on: [E2-03, E8]
---

# E7 · One narration, three readings

## User outcome

A reader can compare narrative causality, psychological interpretation and religious symbolism over the same passage. For each move they can inspect what each reading licenses, which grounds coexist within a reading and where the current model fails to express a proposed interpretation.

## Requirements covered

- **R1** — Test whether the rule model can express different grounds for interpretation.
- **R2** — Keep every warranted relationship between the same two atoms.
- **R4** — Make each difference traceable to the rules and the unchanged source evidence.

## Dependencies

E8 supplies file-based readings. E2-03 is complete. Run this experiment with the grammar already available, before extending it in E2-04 or fixing the vocabulary model in E3.

## Acceptance tests

| Case | Observable result |
| - | - |
| Two rules in one reading | Both relationships survive with separate grounds. Disabling one leaves the other. Disabling both gives one leap on an assessable move. |
| Three readings | One saved program, identical atoms, evidence and scope, three named and versioned test hermeneutics. A comparison explains a difference in which moves are licensed. |
| Limits of expression | A worked example distinguishes what the engine actually derived from what a reader wanted to express. The review records what to keep, change or defer in E2 and E3. |
| Control | The original `orpheus` v1 result and the disabled-rule result still hold. |

## Exclusions

- Automatic discovery of interpretations or new kernel features.
- Adding interpretive premises to the passage, extending the grammar during the experiment or implementing multi-premise inference.

## Open questions

- Which differences can rules express beyond giving the same pattern a different name? **Answered in E7-02:** only which pairs of predicates are connected. See [the review](../../demo/E7.md#real-differences-and-new-names).
- When does an interpretation need several supporting atoms, a wider scope or an expression the translator cannot faithfully encode? **Answered in E7-02:** see [what the model cannot represent](../../demo/E7.md#what-the-model-cannot-represent).

## Issues

| ID | Title |
| - | - |
| E7-01 | [Keep every warrant for a move](E7-01-all-warrants.md) |
| E7-02 | [Compare three readings of one passage](E7-02-compare-readings.md) |
