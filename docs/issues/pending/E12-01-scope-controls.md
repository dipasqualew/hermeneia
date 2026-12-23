---
id: E12-01
title: "Test what disappears when a premise is removed"
type: issue
epic: E12
priority: 1
requirements: [R1, R2, R4, R7]
depends_on: [E16-03]
---

# E12-01 · Test what disappears when a premise is removed

## Goal

Show which intended inferences adjacent narration actually assesses and what explicit reconstruction adds.

## Tasks

- [ ] Remove the prohibition in the [Orpheus example](../../demo/E7.md#a-joint-premise). Compare the remaining `broken_command` match with both claims in `Limits.JointPremises.hn`.
- [ ] Test an example each from Plato, Job and Nietzsche, the direction of “for” in E15 and relevant cases from E16. Preserve the words, intended grounds, observed result and smallest missing capability.
- [ ] Contrast an absent adjacent warrant with a rejected step, unresolved evidence and a checked countermodel in E14.

## Acceptance criteria

- Reproducible controls explain why the adjacent rule still fires without the prohibition while the explicit claim needs both grounds.
- Each example identifies the question actually assessed. The review separates unsupported direction, missing context, translation mistakes and evidence of a logical gap.

## Notes

The cases and questions from E16 are in [its review](../../demo/E16.md#8-questions-for-e12). Record predictions before running controls. Leave the frozen E16 records untouched.
