---
id: E10-06
title: "Share only what both works use"
type: issue
epic: E10
priority: 6
requirements: [R1, R2, R4]
depends_on: [E10-05]
---

# E10-06 · Share only what both works use

## Goal

Decide which declarations belong in `Std` by examining their meaning and use in the ship narrative and *Ethics* I.

## Tasks

- [ ] Extend [the E9 review](../../accounts.md#candidates-for-e10) with a decision for each candidate. Cite a locator, declaration and checked use in each work where available. Record differences in roles, meaning and required assumptions.
- [ ] Trace the existing use of `Std.Identity` in P1 and the ship controls. Compare physical parthood with P12–P13 and distinguish a true inverse from the proposed link between cause and production in P6.
- [ ] Extract any further definitions or schemas justified by both works into ordinary `library/Std.*.hn` modules. Update both consumers and preserve work-specific evidence and reading selections.
- [ ] Replay both corpora and the import-only controls. Account for any changes to qualified names, spans or saved reports.

## Acceptance criteria

- Each candidate has a documented decision to share, retain locally or defer for lack of evidence. Each shared declaration has two identifiable uses with matching meanings. A similar spelling or argument order alone is insufficient.
- Both works load the same shared declarations through `-I library` without importing one another. Each shared assumption still requires explicit selection by the entry.
- The same claims retain their outcomes, alternative paths and underlying commitments before and after extraction. Ship principles confer no new grounds on the *Ethics*, including P6 and P12–P15.
- The review names at least one tempting analogy that fails and shows why. If `Std.Identity` is the only justified overlap, the review records that result.

## Notes

E9 left [`NoCauseNoProduction`](../../../fixtures/ethics/Readings.SubstanceBridges.hn) in a reading. Its negative literals and exchanged roles matter. The inverse tested in E10-04 gives no reason by itself to generalise that principle.
