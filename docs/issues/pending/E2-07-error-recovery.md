---
id: E2-07
title: "Error recovery and multiple diagnostics"
type: issue
epic: E2
priority: 7
requirements: [R2, R3]
depends_on: [E2-02, E2-03, E2-04, E2-05, E2-06]
---

# E2-07 · Error recovery and multiple diagnostics

## Goal

Tell a writer about every broken line in one run, instead of one line at a time.

## Tasks

- [ ] Make `parse` return all the syntax errors it finds, in textual order. Recover at the start of the next line.
- [ ] Avoid follow-on errors: the annotation lines of a broken atom line are not reported as `E004`.
- [ ] Report all of them in the JSON report and on stderr.
- [ ] Review the diagnostic codes and their table in `docs/language.md`.

## Acceptance criteria

- A program with errors on three separate lines gives three located diagnostics, `status: syntax_error` and no relationships.
- One broken atom line with annotation lines gives one diagnostic.
- The parser never returns a partial program after an error.

## Notes

- This comes after the other constructs so that recovery covers the whole grammar once.
