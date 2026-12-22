---
id: E10-05
title: "Trace which grounds each account can reuse"
type: issue
epic: E10
priority: 5
requirements: [R1, R2, R4]
depends_on: [E10-02, E10-03, E10-04]
---

# E10-05 · Trace which grounds each account can reuse

## Goal

Let a reader follow the argument for each successor and see what happens when a later step relies on it.

## Tasks

- [x] Write one set of claims about the repaired and reassembled ships. Link the hypotheses to the narrative and keep the principles connecting service or original material to identity in reading modules.
- [x] Replay the same steps with each account's selections. Include a later claim that applies an earlier identity claim and a separate principle for a specific consequence of identity.
- [x] Give one target two routes from different premises in a control entry. Remove one route and inspect the downstream use with `compare`.
- [x] For each kind of relationship in E10-02, record which later inference each account allows or leaves unsupported. Vary narrative rules and formal assumptions independently, including an entry that enables only narrative rules.

## Acceptance criteria

- The service account verifies the repaired ship's claim to identity and the material account verifies the reassembled ship's. In each reading the rival direct claim is a leap. Lack of a warrant yields no proof of inequality.
- The later application is verified on checked grounds and conditional when it relies on an unresolved claim. Its `inputs` and `rests_on` lead to the selected principle or the specific unresolved claim.
- The control has two separately traceable warrants. Removing one leaves the target verified. The comparison identifies the lost support, the surviving warrant and the affected downstream use.
- For the move with two warrants, show a later inference that accepts the grounds of one and rejects the other as insufficient. The report identifies the required premise and the assumption that licenses its use.
- Changing only narrative rules leaves formal outcomes and warrants unchanged. Selecting only formal assumptions licenses no narrative move. The name and substitution controls from E10-03 still hold.

## Notes

Follow [AS-30 and AS-35–36](../../assumptions.md#assumptions). A narrative kind describes a move. Express the proposed grounds separately in the formal claims. For example, continued service and continuity of registration might both explain retention of a name, while only continued service counts towards identity in one reading. If two rules match the same condition, their labels alone supply no evidence for this distinction.

- The claims are in [`Stories.Ship.Grounds.hn`](../../../fixtures/ship/Stories.Ship.Grounds.hn), the principles in [`Readings.Grounds.hn`](../../../fixtures/ship/Readings.Grounds.hn), the outcomes in the [README of the fixture](../../../fixtures/ship/README.md#what-each-account-can-build-on), and the tests in `tests/ship_reuse.rs`.
- Decided: the full accounts are new entries, `ServiceAccount.hn` and `MaterialAccount.hn`. `Readings.Service` and `Readings.Material` stay as they were, so the reports saved in E10-02 do not change.
- Decided: `EntryKeepsName` has the entry (A8) as its only premise. [`observed.md`](../../../fixtures/ship/observed.md) expected it together with the unbroken service (A9). The two routes would then share a premise, and the control needs routes from different ones.
- Decided: the material claim to identity goes through `TimberOfOriginal`, the question about timber in [`intended.md`](../../../fixtures/ship/intended.md). The claim is applied by name, so without the principles every step still has its inputs and the result is a leap, not `indeterminate`.
- Decided: `SameShipSameVoyage` covers one predicate in one direction, and both accounts select it. It leaves the substitution controls of E10-03 as they were.
- `PrinciplesOnly` selects both accounts at once. Both identity claims are then verified, and the two later ships are still not shown to be one.
- The tests also check every mix of narrative rules (none, service, material, all) and principles (none, service, material) with generated entries.
- No compiler code changed.
