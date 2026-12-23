---
id: E19-04
title: "Complete P16–P36 and the Appendix"
type: issue
epic: E19
priority: 4
requirements: [R1, R3, R4, R5, R6, R7]
depends_on: [E19-03]
---

# E19-04 · Complete P16–P36 and the Appendix

## Goal

Read all of Part I as one narrative, including the arguments Spinoza makes outside numbered proofs.

## Tasks

- [x] Complete the [Elwes edition](../../../fixtures/ethics/source/README.md) in the typed example, preserving the original E9 fixture. Keep locators for each passage and split the Appendix into readable arguments.
- [x] Translate P16–P36 with every demonstration, corollary, explanation and note. Reuse the existing senses and link back to earlier results. Run and view each group as it lands.
- [x] Translate the reasoning in the Appendix into the same sequence of premises, claims and steps. Retain the surrounding prose. Mark approximations and open steps where they occur.
- [x] Generate the Lean files and visual overview for the whole text. Compare the edition’s sections with the linked passages to find and fill omissions.

## Acceptance criteria

- All 36 propositions appear in order. Each argument, including those in the notes and Appendix, has source-linked typed claims and grounds where given. Each proposed inference has a Lean target, with the supplied evidence checked and any outstanding step identified.
- From a late proposition follow references back into P1–P15. Inspect a Lean-checked rule application in P16–P36 and another in the Appendix. The rule totals cover the entire work.
- A reader can see the difference between translated claims, moves with checked evidence, open moves and surrounding prose. No section is counted as translated solely because its text was copied.

## Notes

One working interpretation is enough. A recurring difficulty can be recorded for [E12](../pending/E12-narration-review.md) without holding up the rest of the book.

- **The entry** is now [`PartOne.hn`](../../../fixtures/ethics-lean/PartOne.hn). One `verify` covers all 132 claims: 87 are `verified`, 5 are `unwarranted_in_scope` and 40 are open. Every proposition but P9 is verified.
- **Added principles.** The new derivations add 39 commitments to `Readings.Commitments.hn`. Most supply a step that the text takes for granted, and some are close to what they help to prove. Whether all the premises and commitments are consistent together was not checked.
- **`App6_perfection` needed one too.** Its two premises make each thing more perfect than the other, and `more_perfect_one_way` says that this cannot be.
- **`App2_opinion`** is declared and not assumed, because Spinoza rejects it. `App2_goal` stays open for that reason.
- **Left open** are claims in corollaries, notes and the Appendix, either because the text gives too little or because the principle needed would only repeat the claim.
- **Coverage.** Each of the 135 passages in the edition has at least one claim, premise or definition linked to it. That does not show that every remark in a passage is translated.
