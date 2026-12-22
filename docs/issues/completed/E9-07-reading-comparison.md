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

- [x] Provide and document a repeatable offline comparison of two `check` runs over the same work. Identify the entries, enabled assumptions and changed commitments. Match demonstrations and steps independently of report order and local fact numbers.
- [x] Follow the change through direct and transitive uses. Show added, lost and changed support with before and after outcomes, including paths that remain conditional or keep the same final verdict.
- [x] Save expected differences for the two Ethics readings and a small branching example. Include an independent warrant, an unrelated claim, a citation-only reference and an unused assumption.

## Acceptance criteria

- The comparison identifies exactly the affected routes in both examples. Each difference leads back to the changed ground in the two reports.
- Removing one of two warrants leaves the independent path verified. A downstream use still exposes the lost route. A path through a second unresolved claim can change grounds while remaining conditional.
- Replacing Priority with OnlyModes changes P1's required inputs even though both verify P1. Renumbering unrelated facts creates no differences.
- Reversing the comparison reverses gains and losses. Comparing a reading with itself yields no changes. Repeating the comparison gives identical output.

## Notes

AS-30 concerns evidence, including alternatives. Use the existing [E8 entries](../../demo/E8.md#the-first-move-in-the-ethics) as controls. A documented comparison of saved reports suffices. No incremental compiler is required.

- The guide is [Comparing two readings](../../modules.md#comparing-two-readings). The examples are [`fixtures/reading-comparison/`](../../../fixtures/reading-comparison/README.md) and P1 under `WithPriority` and `ReplacePriority`, each with a saved comparison. The tests are in `tests/compare.rs`.
- Decided: the comparison is a command, `hermeneia compare`, over two saved reports (AS-36). `check` and its report did not change.
- Decided: match supports by step, declaration and result. The steps must be the same in both reports, so a step's position identifies it even if its line moved.
- Decided: refuse reports that check different claims or declare a name in two ways. A difference could then come from the work, with no changed commitment to lead back to.
- Decided: when both reports have a support in the same form and only one uses it, list only the support that uses it. P1 therefore has two changes. `Substance(s)` appears as a required input of `OnlyModes`.
- Decided: also list a claim whose outcome changes without a route in either report, with empty `changes`. `P6_C_dem2` does this between `AxiomsOnly` and `WithoutProduction`.
- The command finds changes by comparing `rests_on`. The tests check this against a separate walk of the links, for 11 pairs of entry modules in both directions.
