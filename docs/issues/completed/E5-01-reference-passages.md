---
id: E5-01
title: "Compare readings of Plato, Job and Nietzsche"
type: issue
epic: E5
priority: 1
requirements: [R1, R2, R3, R4]
depends_on: [E2, E3, E8]
---

# E5-01 · Compare readings of Plato, Job and Nietzsche

## Goal

Give reviewers three small, inspectable examples where changing an interpretation affects what follows.

## Tasks

- [x] Record a short passage from each work with its edition, locator, quotations, spans and interpretive uncertainties.
- [x] Write one narration and two selectable readings per passage. Check an explicit inference separately from the narrative relationship.
- [x] Document the contrasts and test the source mapping, warrants, controls and comparisons offline.

## Acceptance criteria

- One binary runs both readings of each unchanged passage. At least one move and one formal claim differ per pair.
- A reader can identify the interpretive choice, an inference neither account supports and the limits of the source evidence.

## Notes

These examples are reference material for translation review. Reserve fresh prose for E5-04.

- The requested examples were prepared ahead of the rest of E5 while E10 continued. They use the existing compiler and make no changes to the ship corpus or narration scope.
- [Three passages, six readings](../../demo/reference-passages.md) links to the editions, programs and controls. Record speech acts as events so that a question or attribution cannot be mistaken for the truth of its content.
- Save the small comparison for each pair. `tests/reference_passages.rs` replays both commands, checks the quotations and spans, and verifies the narrative rules, formal outcomes and comparison against that record.
