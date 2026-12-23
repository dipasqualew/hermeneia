---
id: E11-03
title: "Read a claim alongside its source"
type: issue
epic: E11
priority: 3
requirements: [R4, R7]
depends_on: [E11-01, E14-05]
---

# E11-03 · Read a claim alongside its source

## Goal

Find what a reconstruction claims, which words it cites and how far the written steps go under the selected assumptions.

## Tasks

- [ ] Join each assessment to its declaration by qualified name. Show the source, module location, notes and cited grounds where available, alongside the hypotheses, target, outcome, reason and diagnostics.
- [ ] Let a reader find the demonstrations of a proposition and inspect claims that check only part of an argument. Keep citations separate from steps used as evidence.
- [ ] Show the warrants for the selected target and the grounds each summarises. Make a missing target or an empty set of warrants explicit.
- [ ] Exercise both [backward-glance reconstructions](../../../fixtures/translations/backward-glance/review.md), P15 and a [partial check after a cycle](../../modules.md#circular-evidence).
- [x] Show the two E13 reports with their source, proposition, active logic, editorial commitments and separate evidence for each verdict.

## Acceptance criteria

- The reader can point to the existence assumption used by the proof and the empty predicate extension in the countermodel. The checker and scope distinguish these outcomes from the older Rust assessments.

- The reader can find the quoted conclusion of `LoveAlwaysDestroys` and the translator's note on `LossIsDestructionByLove`. The conclusion is a leap in `Argument` and verified in `WithProposal`, resting on `LossCountsAsDestruction` and `OneCaseShowsAll`. The narration still shows its leap.
- Under `WithUnity`, `P15_dem` is indeterminate with no target and `P15_dem_mode_being` is conditional. The viewer gives no verdict to the proposition as a whole.
- The `MutualClaims` report is visibly partial. `Baker` shows rejected evidence and `Guard` retains its independent warrant and diagnostic.

## Notes

See [decision 001](../../decisions/001-reconstructions.md). A quotation, a citation and an enabled principle each tell the reader something different. [E11-04](E11-04-proof-paths.md) follows the steps behind each warrant.

[E11-07](../completed/E11-07-view-verified.md) did the task on the E13 reports and meets the first criterion. The other tasks are about `check` reports and remain open.
