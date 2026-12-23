---
id: E11-04
title: "Follow required premises and alternative proofs"
type: issue
epic: E11
priority: 4
requirements: [R4, R7]
depends_on: [E11-03]
---

# E11-04 · Follow required premises and alternative proofs

## Goal

Let a reader trace a result to an unresolved claim, return to a branch and try another route without losing their place.

## Tasks

- [x] Start at a warrant and show the fact's result, step location, declaration, bindings and verification. Resolve fact numbers within the selected claim.
- [x] Present each group of `inputs` as a required premise and the facts within it as alternatives. Show what each alternative rests on.
- [x] Follow applications into earlier claims and back. Show which definitions and selected assumptions a route uses and where it reaches a hypothesis or a claim without a warrant. Keep shared proofs accessible by reference.
- [x] Test the [walk back from P15](../../demo/E9.md#2-walk-back-from-p15) and the smaller [joint proof](../../../fixtures/proof-paths/README.md). Exercise a broken link in a temporary copy.
- [x] Follow the E14 failure controls from the rejected application through the unresolved conclusions to an independent proof.

## Acceptance criteria

- A reader can distinguish the first broken step from a downstream dependency and find the cited grounds and locations in the saved Lean report.

- Under `WithUnity`, follow `P15_dem_mode_being` through `P14_dem_granted` and `P5_dem` to `P4_dem`. Its diagnostic explains why this route stops.
- Back at P14, one required premise has three alternatives. `P11_dem1_directly` is verified, while `P11_dem1` and `P11_dem2` are indeterminate. The verified alternative satisfies that premise. The separate dependency on P5 still leaves P14 conditional.
- `Joint` shows two required premises with two supports apiece. The reader can follow a verified route and one ending at `Gap` without enumerating every combination. Unused steps and citations add no support.
- A missing fact is identified in its claim. The reader never follows the same number in another claim by mistake.

## Notes

[`rests_on`](../../modules.md#following-a-proof-path) pools the grounds of all alternatives. Reading every unresolved name there as a necessary obstacle would misrepresent P11.

- Each claim on the page has a section with one block for each fact. A block gives the result, the step and its place, the bindings, the required premises with their alternatives, the earlier claim that it applies, and the facts that use it. A fact on no route to the target says so.
- The way back has three forms: **Used by** within a claim, **Applied by** from an earlier claim to the facts that apply it, and the browser's Back button.
- Each alternative shows its own assumptions, definitions and unresolved claims. They are still pooled over the routes behind that alternative, so follow the link to tell those apart.
- On the page for a `verify` report, a claim that is held up names the evidence and step with the problem. A claim also lists the evidence that waits for it, so a reader can go from the broken step to its dependants, and on to a claim settled by other evidence.
- For E4: `rests_on` leaves out the definitions, so the page collects them from the links ([AS-58](../../assumptions.md)). Nothing links an input group to the hypothesis it supports, except their order.
- The code is in `src/view/proof.rs`, and `src/view/verdict.rs` for Lean reports. No report changed.
