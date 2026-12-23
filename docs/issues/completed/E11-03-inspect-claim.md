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

- [x] Join each assessment to its declaration by qualified name. Show the source, module location, notes and cited grounds where available, alongside the hypotheses, target, outcome, reason and diagnostics.
- [x] Let a reader find the demonstrations of a proposition and inspect claims that check only part of an argument. Keep citations separate from steps used as evidence.
- [x] Show the warrants for the selected target and the grounds each summarises. Make a missing target or an empty set of warrants explicit.
- [x] Exercise both [backward-glance reconstructions](../../../fixtures/translations/backward-glance/review.md), P15 and a [partial check after a cycle](../../modules.md#circular-evidence).
- [x] Show the two E13 reports with their source, proposition, active logic, editorial commitments and separate evidence for each verdict.

## Acceptance criteria

- The reader can point to the existence assumption used by the proof and the empty predicate extension in the countermodel. The checker and scope distinguish these outcomes from the older Rust assessments.

- The reader can find the quoted conclusion of `LoveAlwaysDestroys` and the translator's note on `LossIsDestructionByLove`. The conclusion is a leap in `Argument` and verified in `WithProposal`, resting on `LossCountsAsDestruction` and `OneCaseShowsAll`. The narration still shows its leap.
- Under `WithUnity`, `P15_dem` is indeterminate with no target and `P15_dem_mode_being` is conditional. The viewer gives no verdict to the proposition as a whole.
- The `MutualClaims` report is visibly partial. `Baker` shows rejected evidence and `Guard` retains its independent warrant and diagnostic.

## Notes

See [decision 001](../../decisions/001-reconstructions.md). A quotation, a citation and an enabled principle each tell the reader something different. [E11-04](../pending/E11-04-proof-paths.md) follows the steps behind each warrant.

[E11-07](E11-07-view-verified.md) did the task on the E13 reports and meets the first criterion. The other tasks are about `check` reports.

- A claim is read in this order: the words, note and citations, then the formal claim, the assessment, the warrants and the written steps. Each step shows the facts it gave or why it gave none.
- Citations have their own field, which says that they support nothing. The steps never mention them.
- A warrant lists the assumptions and unresolved claims from `rests_on`. The page says that these pool all routes, so that none is read as necessary. E11-04 will tell the routes apart.
- Assumptions, vocabulary and narrative rules have their own lists, so that a reader can go from a warrant to the note on a principle. An assumption that is declared but not enabled says so.
- For E4: a claim that checks part of an argument has no link to its proposition. The page finds it by locator ([AS-57](../../assumptions.md)). A fact names its step only by line, and a diagnostic only by span.
- The code is in `src/view/claims.rs`. The report is unchanged, and so are the pages for `compile` and `verify`.
