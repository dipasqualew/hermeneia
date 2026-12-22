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

- [x] Parse the wrappers `not(…)`, `possibly(…)`, `must(…)` and `says(speaker, …)`, which can be nested.
- [x] Carry the nesting through the AST and into the report's `expression`.
- [x] Make sure a rule pattern for a plain expression never matches a wrapped one.
- [x] Move the constructs from planned to current in `docs/language.md`.

## Acceptance criteria

- Each wrapper, and a nested example, round-trips: the report keeps all the information.
- `not(loses_again(Orpheus, Eurydice))` after A1 of the reference is a leap, not a `narrative_consequence`.
- A plain expression has the same shape in the report as before.

## Notes

- The names of the wrappers become reserved, so they can no longer be ordinary predicates.
- Decided: the report gives a wrapper as an object with its name as the only key, in the style of `{"constant": …}` (AS-15). A plain expression is unchanged, so no expected report changes.
- Decided: nesting is limited to 32 wrappers, with its own diagnostic, `E008` (AS-16).
- Decided: rule patterns stay plain. A hermeneutic cannot yet have a rule for a wrapped expression, such as one about what follows from a denial. E3 can add this if it needs it.
- Nothing simplifies a nested expression: `not(not(p(X)))` does not match a rule for `p(X)`. Whether they mean the same is for a hermeneutic to say.
- `opaque(…)` is still an ordinary predicate until E2-04.
