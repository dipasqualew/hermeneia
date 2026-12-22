---
id: E2-03
title: "Negation, modality and speaker attribution"
type: issue
epic: E2
priority: 3
requirements: [R2, R3]
depends_on: [E2-01]
---

# E2-03 · Negation, modality and speaker attribution

## Goal

Let an atom say that something did not happen, may have happened, must happen or was said by someone, without a rule mistaking it for the plain statement.

## Tasks

- [ ] Parse the wrappers `not(…)`, `possibly(…)`, `must(…)` and `says(speaker, …)`, which can be nested.
- [ ] Carry the nesting through the AST and into the report's `expression`.
- [ ] Make sure a rule pattern for a plain expression never matches a wrapped one.
- [ ] Move the constructs from planned to current in `docs/language.md`.

## Acceptance criteria

- Each wrapper, and a nested example, round-trips: the report keeps all the information.
- `not(loses_again(Orpheus, Eurydice))` after A1 of the reference is a leap, not a `narrative_consequence`.
- A plain expression has the same shape in the report as before.

## Notes

- The names of the wrappers become reserved, so they can no longer be ordinary predicates.
