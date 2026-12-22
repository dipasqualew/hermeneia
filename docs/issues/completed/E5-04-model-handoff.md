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

- [x] Have a person send the `orpheus` packet and [original passage](../../../fixtures/backward-glance/passage.txt) to a model in a separate chat. Request a narration and a separate reconstruction of the move from loss to the universal claim, with any proposed warrant clearly labelled.
- [x] Save the [exchange and replay inputs](../pending/E5-llm-translation.md#translation-fixtures) before editing. Record whether the extracted narration compiled on the first attempt, every repair and the reason for it. Preserve failures and any follow-up messages.
- [x] Complete the [fidelity review](../../translation-review.md), compile the reviewed program and compare the evidence and classifications with E1 and the [marker fixture](../../../fixtures/inference-marker/README.md).
- [x] Save and `check` the reviewed reconstruction separately. Trace the conclusion with the proposed principle omitted, then explicitly enabled in a separate entry. Keep the work and narration fixed.

## Acceptance criteria

- The saved exchange distinguishes the model's words from human edits, including a record when no repairs were needed. The reviewer can trace each atom to the passage and identify any unstated premise in the raw response.
- The comparison accounts for the three atoms, `return_condition`, “Therefore” and the unsupported generalisation. Explain any departure from the reference in `edits.md`.
- The default run uses no proposed premise. A citation alone cannot close the gap. The two saved `check` results show which grounds change on adoption and why. Neither selection changes the narration report.

## Notes

The packet already teaches the backward glance. This run checks the handoff procedure. [E5-05](../pending/E5-05-unseen-prose.md) tests transfer to new prose. Use [decision 001](../../decisions/001-reconstructions.md) to distinguish an editorial principle from the source claim.

- [The exchange](../../../fixtures/translations/backward-glance/edits.md) was run on 22 December 2026 with `claude -p` in an empty directory, with no tools or customizations, instead of a chat window. [`model.txt`](../../../fixtures/translations/backward-glance/model.txt) records the settings.
- The narration compiled on the first attempt and needed no edits. It differs from E1 only by the marker and line numbers.
- [The review](../../../fixtures/translations/backward-glance/review.md) was drafted by Claude, as was the translation. William Di Pasquale confirmed it.
- The model proposed two premises, both labelled and enabled only in `LoveDestroys.WithProposal`. Without them both claims are leaps. With them both are verified.
- The packet does not mention `-I library`, which `check` needs when a module imports the built-in story. The sent packet stays as it is.
- `tests/model_handoff.rs` replays the exchange, and checks that a citation or an import alone leaves both leaps.
