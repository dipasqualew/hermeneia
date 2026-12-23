---
id: E11
title: "Explore a reading offline"
type: epic
priority: 11
requirements: [R4, R7]
depends_on: [E5, E9, E14]
---

# E11 · Explore a reading offline

## User outcome

A reader can pick a move or claim, follow its grounds and see what changes under a second reading without searching raw JSON.

## Requirements covered

R4 and R7. Present saved evidence in a small local viewer. E11-01 to E11-05, E11-07 and E11-08 are complete. Resume at E11-06.

## Dependencies

- [E14](../completed/E14-ancient-corpus.md) supplies the Lean reports and their source maps. It delivers both required report formats independently of this viewer.
- [E5](../../demo/E5.md) supplies two reviewed narrations and a separate reconstruction of the backward glance.
- [E9](../../demo/E9.md) supplies the *Ethics* proof paths and the comparison of two readings of the same work.

## Scope

Open saved `compile`, `check` and classical corpus reports locally. Label each by its checker and scope. Let a reader choose a move or claim, follow the evidence and return to the starting point. Use the existing [comparison of two readings](../../modules.md#comparing-two-readings) for pairs of successful `check` reports. Compare two saved `verify` reports separately, starting with Aristotle's existence commitment.

Keep the words, the translator's choices and the compiler's assessment distinguishable. Where the reports leave a question open, show what is missing and record the example for E4.

- The [backward glance](../../../fixtures/translations/backward-glance/review.md) has an asserted inference (“Therefore” on A3) beside a leap, and one argument checked with and without two proposed principles.
- The [*Encheiridion*](../../../fixtures/translations/encheiridion/review.md) has uncertainty notes on four atoms, two markers and only leaps. Neither passage has opaque text, so use [`fixtures/opaque`](../../../fixtures/opaque/README.md) for that.

## Acceptance tests

| Case | Observable result | Issue |
| - | - | - |
| Open a report | Identify the reading, scope, results and diagnostics from a saved file alone. | E11-01 |
| Inspect a move | See “Therefore” alongside a leap, the uncertainty about “for”, two warrants for one move and the opaque words that prevent assessment of another. | E11-02 |
| Inspect a claim | Find the source, cited grounds, formal claim and outcome. See which added principles support the backward-glance reconstruction. | E11-03 |
| Inspect a Lean result | Locate the existence commitment in one run and the checked countermodel in the other. Follow a broken application to its dependants. | E11-03, E11-04 |
| Follow a proof | Walk back from a part of P15 through P14 to the unresolved P4 and return to explore the alternatives at P11. | E11-04 |
| Switch readings | Find a changed justification with the same verdict. Follow each difference to the evidence in the relevant reading. | E11-05 |
| Compare Lean runs | Follow the added premise to the proof on one side and inspect the countermodel on the other. | E11-08 |
| Replay offline | Reproduce the walkthrough and identify what was difficult to recover from the reports for E4. | E11-06 |

## Exclusions

Hosting, a visual editor, a second inference engine and changes to the report contract.

## Open questions

None. [E11-01](../completed/E11-01-open-report.md#notes) chose a local HTML page over a terminal view.

## Issues

| ID | Title |
| - | - |
| E11-01 | [Open a saved report offline](../completed/E11-01-open-report.md) |
| E11-02 | [Inspect a move alongside the words](../completed/E11-02-inspect-move.md) |
| E11-03 | [Read a claim alongside its source](../completed/E11-03-inspect-claim.md) |
| E11-04 | [Follow required premises and alternative proofs](../completed/E11-04-proof-paths.md) |
| E11-05 | [Switch readings and trace a changed justification](../completed/E11-05-compare-readings.md) |
| E11-07 | [See a Lean verdict as a page](../completed/E11-07-view-verified.md) |
| E11-08 | [Compare two Lean reports for the same claim](../completed/E11-08-compare-verdicts.md) |
| E11-06 | [Reproduce the reader walkthrough offline](E11-06-acceptance.md) |
