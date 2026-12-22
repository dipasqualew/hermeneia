---
id: E11-05
title: "Switch readings and trace a changed justification"
type: issue
epic: E11
priority: 5
requirements: [R4]
depends_on: [E11-04]
---

# E11-05 · Switch readings and trace a changed justification

## Goal

Find a claim whose outcome stayed the same and follow the change in its grounds to the principle responsible.

## Tasks

- [ ] Use the existing [comparison](../../modules.md#comparing-two-readings) of two saved `check` reports. Identify both entries, lost and added commitments and the affected claims.
- [ ] Let a reader switch sides at the same claim. Show both outcomes, lost, added and changed supports, and any unchanged warrants. Keep a missing support distinct from a missing claim.
- [ ] Link each difference to the available facts in the corresponding report and follow the change through earlier applications. For an outcome change with no warrant on either side, show the recorded reasons and diagnostics.
- [ ] Test the two *Ethics* comparisons below, [an independent warrant](../../../fixtures/reading-comparison/README.md), identical inputs and an incompatible pair.

## Acceptance criteria

- From `WithPriority` to `ReplacePriority`, P1 stays verified. The reader can follow the lost `Priority` and added `OnlyModes` supports and find the extra `Substance(s)` premise.
- From `WithUnity` to `UnityWithoutNecessity`, `P15_dem_mode_being` stays conditional. The reader can trace the change through P14 to `P11_dem1_directly`, which loses `EssenceToNecessity` and becomes a leap.
- In `Rooted`, losing `Rain` leaves the warrant by `Well` visible. The unused `Shade` commitment explains no change.
- Identical reports show no differences. A partial report or a different work gives a clear refusal to compare, never an empty comparison.

## Notes

Use the [saved P1 comparison](../../../fixtures/ethics/expected.replace-priority.comparison.json) as a control. Both supports happen to be fact 9. Each number locates evidence only within its own report and claim.
