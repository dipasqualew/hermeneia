---
id: E2-02
title: "Assigned and duplicate atom IDs"
type: issue
epic: E2
priority: 2
requirements: [R2, R3]
depends_on: [E2-01]
---

# E2-02 · Assigned and duplicate atom IDs

## Goal

Let a writer leave out atom IDs and have the compiler assign them by position. Give a duplicate ID its own diagnostic.

## Tasks

- [x] Accept an atom line that starts with its expression. The atom's ID is `A<position>`.
- [x] Report a program that gives some atoms an ID and leaves others without one.
- [x] Give duplicate IDs their own diagnostic code, instead of `E001`.
- [x] Move the construct from planned to current in `docs/language.md`.

## Acceptance criteria

- The reference program without its IDs gives the same IDs, expressions and relationships as the reference.
- A duplicate ID gives a located diagnostic that names the line of the first one.
- A program that mixes the two styles gives a located diagnostic.

## Notes

- The all-or-none rule comes from the E2-01 design.
- Decided: a duplicate ID is `E006` and a mixed program is `E007`. The first atom sets the style, and the error is on the first atom that differs from it. The message names the line of the first atom.
- Decided: both are reported only once the atom line itself has parsed, as the duplicate check already was. A broken line gives its own error first.
- Decided: the report does not say whether an ID was written or assigned. Only the spans differ, because the lines are shorter.
- A line that starts with a lowercase letter is now read as an expression, so a mistyped `a1 p(X)` is an `E001` after `a1`, where a `(` is expected.
