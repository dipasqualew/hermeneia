---
id: E16-03
title: "Report disagreement and limits of transfer"
type: issue
epic: E16
priority: 3
requirements: [R1, R3, R4, R5, R6, R7]
depends_on: [E16-02]
---

# E16-03 · Report disagreement and limits of transfer

## Goal

Identify which inferences the existing rules settle and where interpretations or formal tools diverge.

## Tasks

- [x] Align claims by quotation, sense, direction and grounds. Record omissions, incompatible targets and competing readings explicitly. Compare verdicts only for comparable questions.
- [x] Publish per-passage results and totals with denominators for every registered attempt. Separate original and reviewed outcomes, new vocabulary, implicit assumptions, proof errors, countermodels and unresolved cases.
- [x] Trace a disagreement or an agreement to its evidence. List surprises, deviations and limitations, then send concrete scope questions to E12.

## Acceptance criteria

- The review in `docs/demo/E16.md` accounts for the whole sample and links each finding to saved evidence. Another reader can reproduce the counts offline.
- The review distinguishes formal success from agreement on interpretation. A low success rate or no disagreements is a publishable result. No passage is silently replaced.

## Notes

Preserve the baseline if a later experiment changes a rule. Keep later runs separate.

- **The review** is [`docs/demo/E16.md`](../../demo/E16.md). `cargo test --offline --test e16_acceptance` recounts its tables from the saved attempts.
- **Result:** 7 of 8 first attempts succeeded formally. 13 of 17 aligned items differ in the reading and 4 transfer, all as shared leaps.
- **The labels are judgements** by one Claude session, which had both readings before it. The test checks everything around them, but not the labels. **No person has confirmed them.** Look first at `desire_is_evidence`, the closest call.
- **A tie in the alignment** of `thoughts` is logged as a [deviation](../../../fixtures/blind-trial/deviations.md). It does not affect the totals.
- **For E12:** five questions, in [part 8](../../demo/E16.md#8-questions-for-e12) of the review.
