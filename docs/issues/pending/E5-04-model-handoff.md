---
id: E5-04
title: "Record the backward-glance model handoff"
type: issue
epic: E5
priority: 4
requirements: [R3]
depends_on: [E5-03]
---

# E5-04 · Record the backward-glance model handoff

## Goal

Show what a real model returns for the reference passage, what a person has to change and where a proposed explanation would enter a reconstruction.

## Tasks

- [ ] Have a person send the `orpheus` packet and [original passage](../../../fixtures/backward-glance/passage.txt) to a model in a separate chat. Request a narration and a separate reconstruction of the move from loss to the universal claim, with any proposed warrant clearly labelled.
- [ ] Save the [exchange and replay inputs](E5-llm-translation.md#translation-fixtures) before editing. Record whether the extracted narration compiled on the first attempt, every repair and the reason for it. Preserve failures and any follow-up messages.
- [ ] Complete the [fidelity review](../../translation-review.md), compile the reviewed program and compare the evidence and classifications with E1 and the [marker fixture](../../../fixtures/inference-marker/README.md).
- [ ] Save and `check` the reviewed reconstruction separately. Trace the conclusion with the proposed principle omitted, then explicitly enabled in a separate entry. Keep the work and narration fixed.

## Acceptance criteria

- The saved exchange distinguishes the model's words from human edits, including a record when no repairs were needed. The reviewer can trace each atom to the passage and identify any unstated premise in the raw response.
- The comparison accounts for the three atoms, `return_condition`, “Therefore” and the unsupported generalisation. Explain any departure from the reference in `edits.md`.
- The default run uses no proposed premise. A citation alone cannot close the gap. The two saved `check` results show which grounds change on adoption and why. Neither selection changes the narration report.

## Notes

The packet already teaches the backward glance. This run checks the handoff procedure. [E5-05](E5-05-unseen-prose.md) tests transfer to new prose. Use [decision 001](../../decisions/001-reconstructions.md) to distinguish an editorial principle from the source claim.
