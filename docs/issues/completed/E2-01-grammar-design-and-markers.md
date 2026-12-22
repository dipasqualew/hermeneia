---
id: E2-01
title: "Grammar design and inference markers"
type: issue
epic: E2
priority: 1
requirements: [R2, R3]
depends_on: [E1-08]
---

# E2-01 · Grammar design and inference markers

## Goal

Decide the syntax of every E2 construct before building any of them, so that the later issues fit together. Then build the first one: several annotation lines under an atom, with `marker` recording an inference word such as "Therefore" as evidence.

## Tasks

- [x] Decide whether speaker attribution is a wrapper expression or an annotation, and record why.
- [x] Write the planned E2 grammar in `docs/language.md`, kept apart from what the parser accepts today.
- [x] Let an atom have several annotation lines, in any order: at most one `source`, and any number of `marker` lines.
- [x] Report an atom's markers in the JSON report.
- [x] A fixture, `fixtures/inference-marker/`: the backward glance with `marker "Therefore"` on A3, and its expected report.
- [x] Unit tests for the new lines and their errors, and an end-to-end test of the fixture.

## Acceptance criteria

- `docs/language.md` gives a syntax for every construct in the E2 scope, and says which are not built yet.
- In the fixture's report, "Therefore" appears in A3's evidence, and the relationships are identical to those of the reference report.
- The E1 fixtures and their expected reports are unchanged.

## Notes

- Building the other constructs is left to E2-02 to E2-07.
- Decided: speaker attribution is a **wrapper expression**, `says(speaker, …)`, and so are negation and modality (AS-13). As annotations, they would leave the expression looking like a plain statement, and a rule could license a move from something that was only said or denied. As wrappers, they fail to match unless a rule asks for them. They also nest, so "she said he might not come" keeps its order.
- Decided: evidence goes in annotation lines: `source`, `marker` and, later, `uncertain`.
- Decided: a second `source` line is now `E005` (repeated annotation). In E1 it was `E004`, which said that the line had no atom. That is no longer true now that an atom can have several annotation lines. `E004` covers any annotation line without an atom.
- Decided: `markers` is left out of the report for an atom that has none (AS-14), so the E1 reports do not change. The reference program stays without a marker, because E4 expects its report to be unchanged from E1. The marker has its own fixture instead.
- Decided: the compiler does not check that a marker occurs in the quotation. That fits with the source checks in E5.
- Offsets in `at START..END` count from 0, unlike the 1-based lines and columns of AS-9. They index the passage file as a whole, not a place in the program. E2-05 can revisit this.
- The all-or-none rule for atom IDs avoids an assigned ID colliding with a written one.
