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

- [x] Parse an optional `hermeneutic ID VERSION` line before the first atom.
- [x] Check it against `--hermeneutic` and the version that was loaded. Decide the exit code for a mismatch and record it (AS-8).
- [x] Update AS-3, and move the construct from planned to current in `docs/language.md`.

## Acceptance criteria

- A program whose header agrees compiles as it would without the header.
- A mismatch in ID or version gives a located message, and no relationships.
- A header after an atom, or a second header, gives a located diagnostic.

## Notes

- `--hermeneutic` stays required.
- Decided: a mismatch has exit code `1`, its own status, `hermeneutic_mismatch`, and the diagnostic `H001` (AS-23).
- Decided: a misplaced or repeated header is `E010`. It is reported before the rest of the line is parsed. A malformed header is an ordinary `E001`.
- Decided: a syntax error anywhere in the program is reported instead of a mismatch, because the check needs a parsed program.
- Changed from the E2-01 plan: `hermeneutic_id` can have uppercase letters. A module's `reading` line allows them, so a lowercase-only header could not name every reading.
- Decided: `hermeneutic` is not reserved. The `(` tells an expression from a header, so no existing program changes.
- R2 is unchanged. A program with a header still compiles under the hermeneutic it names, and a program without one compiles under any.
