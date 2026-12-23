---
id: E6-01
title: "Replay the complete workflow from a fresh clone"
type: issue
epic: E6
priority: 1
requirements: [R1, R2, R3, R4, R5, R6, R7]
depends_on: [E4-03]
---

# E6-01 · Replay the complete workflow from a fresh clone

## Goal

Let someone new reproduce the original examples and the research experiments after one documented setup.

## Tasks

- [ ] Update the README with setup, the narration and typed handoffs, the review steps, the offline reader and report documentation.
- [ ] Provide one acceptance command and run it in CI with schema validation and pinned Lean. Test the documented path in a clean clone or container.
- [ ] Reproduce [the Part I reading](../completed/E19-ethics-in-lean.md) and its visual overview.
- [ ] Replay E1 and its control, E5 and E7–E10, the seven classical checks, E11 comparisons, E15 translations, E16 counts and the E17 contrast. Exercise a premise change without a Rust rebuild.

## Acceptance criteria

- After setup, saved examples need no network, credentials or model. Document any live translation separately. Missing tools or broken reports fail visibly.
- The clean run reproduces the documented classifications, evidence and counts. Record the platform, commands and any setup corrections.

## Notes

Reuse existing acceptance tests. Include both original and reviewed results where E16 reports them separately.
