---
id: E2-06
title: "Program header"
type: issue
epic: E2
priority: 6
requirements: [R2, R3]
depends_on: [E2-01]
---

# E2-06 · Program header

## Goal

Let a program say which hermeneutic, and which version of it, it was written for, and refuse to compile it silently under another.

## Tasks

- [ ] Parse an optional `hermeneutic ID VERSION` line before the first atom.
- [ ] Check it against `--hermeneutic` and the version that was loaded. Decide the exit code for a mismatch and record it (AS-8).
- [ ] Update AS-3, and move the construct from planned to current in `docs/language.md`.

## Acceptance criteria

- A program whose header agrees compiles as it would without the header.
- A mismatch in ID or version gives a located message, and no relationships.
- A header after an atom, or a second header, gives a located diagnostic.

## Notes

- `--hermeneutic` stays required.
