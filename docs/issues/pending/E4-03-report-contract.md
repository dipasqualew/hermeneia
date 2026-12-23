---
id: E4-03
title: "Version the report and verify the acceptance fixtures"
type: issue
epic: E4
priority: 3
requirements: [R2, R4, R5, R7]
depends_on: [E4-02]
---

# E4-03 · Version the report and verify the acceptance fixtures

## Goal

Give readers and downstream tools a reproducible contract for every move outcome and compilation failure.

## Tasks

- [ ] Write the versioned JSON Schema and field reference specified in E4. Explain repeated endpoints, implicit scope and E8 proof dependencies, including conditional paths.
- [ ] Cover every case in the epic table with fixtures and named tests. Refresh the recorded demo and validate all golden reports in CI.
- [ ] Check deterministic output and reject contradictory outcomes for the same move in acceptance tests.
- [ ] Version the E14 report variant. Include the selected logic, permitted grounds, actual dependencies, proof diagnostics, checked countermodels and source maps.
- [ ] Describe E17's distinct judgement and validate its controls. Test the reader and comparisons against supported versions and document handling of older reports. Preserve E15 and E16 originals when generating versioned copies.

## Acceptance criteria

- The schema distinguishes the four Lean outcomes and separates backend and translation diagnostics. A rejected attempt alone cannot support an unwarranted verdict.

- Every golden report validates. Repeated runs with identical settings are byte-identical.
- Tests distinguish a move with several warrants, a leap, an indeterminate move and an unassessed pair. Error reports contain no invented assessments.
- Tests reject evidence attributed to the wrong system. Original trial results can be reconciled with the new reports by stable IDs and recorded settings.

## Notes

- E5 owns the real model handoff. E6 checks the complete suite including those fixtures.
