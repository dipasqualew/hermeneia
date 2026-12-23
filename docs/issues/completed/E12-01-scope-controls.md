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

- [x] Remove the prohibition in the [Orpheus example](../../demo/E7.md#a-joint-premise). Compare the remaining `broken_command` match with both claims in `Limits.JointPremises.hn`.
- [x] Test an example each from Plato, Job and Nietzsche, the direction of “for” in E15 and relevant cases from E16. Preserve the words, intended grounds, observed result and smallest missing capability.
- [x] Contrast an absent adjacent warrant with a rejected step, unresolved evidence and a checked countermodel in E14.

## Acceptance criteria

- Reproducible controls explain why the adjacent rule still fires without the prohibition while the explicit claim needs both grounds.
- Each example identifies the question actually assessed. The review separates unsupported direction, missing context, translation mistakes and evidence of a logical gap.

## Notes

The cases and questions from E16 are in [its review](../../demo/E16.md#8-questions-for-e12). Record predictions before running controls. Leave the frozen E16 records untouched.

- **The review** is [`docs/demo/E12.md`](../../demo/E12.md), and the controls are in [`fixtures/scope-controls/`](../../../fixtures/scope-controls/README.md). `cargo test --offline --test scope_controls` runs them.
- **Result:** all four adjacent rules still fire without the removed atom. The explicit claim about the broken command needs both grounds. All ten predictions held.
- **Not every case needs a joint ground.** Orpheus and Job do. For Plato one atom for the whole question would do, and for Nietzsche the removed atom was never a ground of the move.
- **Direction:** a rule from the reason to the statement never applies to Epictetus's order of words. It applies when the clauses are exchanged.
- **E16's records are untouched.** Its cases are read from the saved reports. The kinds of limit are judgements by one Claude session, and no person has confirmed them.
