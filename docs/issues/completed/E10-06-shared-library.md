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

- [x] Extend [the E9 review](../../accounts.md#candidates-for-e10) with a decision for each candidate. Cite a locator, declaration and checked use in each work where available. Record differences in roles, meaning and required assumptions.
- [x] Trace the existing use of `Std.Identity` in P1 and the ship controls. Compare physical parthood with P12–P13 and distinguish a true inverse from the proposed link between cause and production in P6.
- [x] Extract any further definitions or schemas justified by both works into ordinary `library/Std.*.hn` modules. Update both consumers and preserve work-specific evidence and reading selections.
- [x] Replay both corpora and the import-only controls. Account for any changes to qualified names, spans or saved reports.

## Acceptance criteria

- Each candidate has a documented decision to share, retain locally or defer for lack of evidence. Each shared declaration has two identifiable uses with matching meanings. A similar spelling or argument order alone is insufficient.
- Both works load the same shared declarations through `-I library` without importing one another. Each shared assumption still requires explicit selection by the entry.
- The same claims retain their outcomes, alternative paths and underlying commitments before and after extraction. Ship principles confer no new grounds on the *Ethics*, including P6 and P12–P15.
- The review names at least one tempting analogy that fails and shows why. If `Std.Identity` is the only justified overlap, the review records that result.

## Notes

E9 left [`NoCauseNoProduction`](../../../fixtures/ethics/Readings.SubstanceBridges.hn) in a reading. Its negative literals and exchanged roles matter. The inverse tested in E10-04 gives no reason by itself to generalise that principle.

- The review is in [`docs/accounts.md`](../../accounts.md#what-the-two-works-share), and the tests are in `tests/shared_library.rs`.
- Decided: `Std.Identity` is the only justified overlap. No declaration moved, so qualified names, spans and saved reports are as they were, and neither consumer changed.
- The ship uses `Distinct` only in controls. It stays shared because it abbreviates `not Equal` and adds no assumption.
- Decided: each work keeps its own `PartOf`. The *Ethics* argues about parts that a division would produce, and the ship about components in place. `PartNotFromWhole` in [`Analogies.hn`](../../../fixtures/ethics/Analogies.hn) shows what one shared predicate would lead to.
- Decided: the laws of equality are deferred. Both works show where one is missing, and neither has a checked use.
- `the_principles_of_one_work_give_no_grounds_to_the_other` generates an entry with every selection of `WithUnity` and every principle of the ship, and compares each claim whole. The enabled principles keep the order of their entries, because the order of the facts follows it.
- No compiler code changed.
