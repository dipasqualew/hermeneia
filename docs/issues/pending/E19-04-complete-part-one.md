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

- [ ] Complete the [Elwes edition](../../../fixtures/ethics/source/README.md) in the typed example, preserving the original E9 fixture. Keep locators for each passage and split the Appendix into readable arguments.
- [ ] Translate P16–P36 with every demonstration, corollary, explanation and note. Reuse the existing senses and link back to earlier results. Run and view each group as it lands.
- [ ] Translate the reasoning in the Appendix into the same sequence of premises, claims and steps. Retain the surrounding prose. Mark approximations and open steps where they occur.
- [ ] Generate the Lean files and visual overview for the whole text. Compare the edition’s sections with the linked passages to find and fill omissions.

## Acceptance criteria

- All 36 propositions appear in order. Each argument, including those in the notes and Appendix, has source-linked typed claims and grounds where given. Each proposed inference has a Lean target, with the supplied evidence checked and any outstanding step identified.
- From a late proposition follow references back into P1–P15. Inspect a Lean-checked rule application in P16–P36 and another in the Appendix. The rule totals cover the entire work.
- A reader can see the difference between translated claims, moves with checked evidence, open moves and surrounding prose. No section is counted as translated solely because its text was copied.

## Notes

One working interpretation is enough. A recurring difficulty can be recorded for [E12](E12-narration-review.md) without holding up the rest of the book.
