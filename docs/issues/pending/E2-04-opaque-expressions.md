---
id: E2-04
title: "Opaque expressions"
type: issue
epic: E2
priority: 4
requirements: [R2, R3]
depends_on: [E2-03]
---

# E2-04 · Opaque expressions

## Goal

Let a translator keep a passage it cannot formalise faithfully, as `opaque("…")`, instead of forcing it into a predicate.

## Tasks

- [ ] Get the product owner's decision on FL-1 and record it in `docs/assumptions.md`.
- [ ] Parse `opaque("…")`, alone and inside a wrapper, and report it.
- [ ] Classify the moves that touch an opaque atom as FL-1 decides.
- [ ] Move the construct from planned to current in `docs/language.md`.

## Acceptance criteria

- The opaque atom survives in the report with its text and its quotation.
- Moves that touch it follow the decision on FL-1.

## Notes

- **Blocked on FL-1** for the classification. FL-1 touches the meaning of R2, so ask before acting on it.
