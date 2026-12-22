---
id: E9-07
title: "Compare proof paths under two readings"
type: issue
epic: E9
priority: 7
requirements: [R1, R2, R4]
depends_on: [E9-05, E9-06]
---

# E9-07 · Compare proof paths under two readings

## Goal

Answer which proof paths change when a reader adds, removes or replaces an upstream principle.

## Tasks

- [ ] Provide and document a repeatable offline comparison of two `check` runs over the same work. Identify the entries, enabled assumptions and changed commitments. Match demonstrations and steps independently of report order and local fact numbers.
- [ ] Follow the change through direct and transitive uses. Show added, lost and changed support with before and after outcomes, including paths that remain conditional or keep the same final verdict.
- [ ] Save expected differences for the two Ethics readings and a small branching example. Include an independent warrant, an unrelated claim, a citation-only reference and an unused assumption.

## Acceptance criteria

- The comparison identifies exactly the affected routes in both examples. Each difference leads back to the changed ground in the two reports.
- Removing one of two warrants leaves the independent path verified. A downstream use still exposes the lost route. A path through a second unresolved claim can change grounds while remaining conditional.
- Replacing Priority with OnlyModes changes P1's required inputs even though both verify P1. Renumbering unrelated facts creates no differences.
- Reversing the comparison reverses gains and losses. Comparing a reading with itself yields no changes. Repeating the comparison gives identical output.

## Notes

AS-30 concerns evidence, including alternatives. Use the existing [E8 entries](../../demo/E8.md#the-first-move-in-the-ethics) as controls. A documented comparison of saved reports suffices. No incremental compiler is required.
