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

- [ ] Accept an atom line that starts with its expression. The atom's ID is `A<position>`.
- [ ] Report a program that gives some atoms an ID and leaves others without one.
- [ ] Give duplicate IDs their own diagnostic code, instead of `E001`.
- [ ] Move the construct from planned to current in `docs/language.md`.

## Acceptance criteria

- The reference program without its IDs gives the same IDs, expressions and relationships as the reference.
- A duplicate ID gives a located diagnostic that names the line of the first one.
- A program that mixes the two styles gives a located diagnostic.

## Notes

- The all-or-none rule comes from the E2-01 design.
