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

- [x] Make `parse` return all the syntax errors it finds, in textual order. Recover at the start of the next line.
- [x] Avoid follow-on errors: the annotation lines of a broken atom line are not reported as `E004`.
- [x] Report all of them in the JSON report and on stderr.
- [x] Review the diagnostic codes and their table in `docs/language.md`.

## Acceptance criteria

- A program with errors on three separate lines gives three located diagnostics, `status: syntax_error` and no relationships.
- One broken atom line with annotation lines gives one diagnostic.
- The parser never returns a partial program after an error.

## Notes

- This comes after the other constructs so that recovery covers the whole grammar once.
- Decided: at most one diagnostic for each line, and later lines get the benefit of the doubt after a broken one (AS-24). `docs/language.md` has the rules.
- Decided: annotation lines after a broken atom line are still checked, so a malformed one gets its own diagnostic.
- Decided: a group of adjacent annotation lines without an atom gives one `E004`, because one stray blank line causes it.
- Decided: every atom that disagrees with the first about IDs is `E007`. When the first atom is the odd one out, that is one diagnostic for each of the others.
- Changed: the `E005` message now names the line of the first `source` instead of the atom's ID, which a broken atom line may not have. No code was added or changed meaning.
- `parse` now returns `Vec<SyntaxDiagnostic>` as its error. The report's shape is unchanged, because `diagnostics` was already a list.
