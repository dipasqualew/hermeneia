---
id: E2-04
title: "Opaque expressions"
type: issue
epic: E2
priority: 4
requirements: [R2, R3]
depends_on: [E2-03, E7-02]
---

# E2-04 · Opaque expressions

## Goal

Let a translator preserve a passage it cannot formalise and show where that limits assessment.

## Tasks

- [x] Record the product owner's FL-1 decision in `docs/assumptions.md` and R2.
- [x] Reserve and parse `opaque("…")`, alone and inside wrappers. Preserve its text, wrappers and source evidence.
- [x] For each selected move, check both expressions for opaque content before matching. Emit one `indeterminate` result identifying the affected atom IDs and the reason.
- [x] Test opacity at either end, at both ends and inside a wrapper. Update `docs/language.md` and the report examples.

## Acceptance criteria

- A valid program with an opaque middle atom compiles successfully. Both adjacent moves are indeterminate, with no leap, rule or invented support. The non-adjacent pair remains unassessed.
- Two opaque endpoints give one result naming both. An out-of-scope pair touching opaque text remains unassessed.
- A grammatical, unfamiliar predicate still produces a leap on an assessable move with no match. Malformed opaque syntax gives a located syntax error.

## Notes

- FL-1 is resolved. Opacity is explicit in the expression. A wrapper, an uncertainty note or an unknown predicate alone does not prevent assessment.
- From [E7-02](../../demo/E7.md#recommendations): `opaque` is for words that cannot be formalised. A ground that a reading cannot express stays a leap, and the narration should not be made opaque to signal it.
- Decided: the report shape is AS-21. `opaque_atoms` carries the IDs, so a tool does not have to read them out of the reason.
- Decided: an opaque atom may have empty text, as any other string may. The parser asks only for one string.
- A reading may declare a predicate called `opaque`, but an enabled rule cannot use it, as with the wrappers (AS-19). The narration parser already decides this, so no new check was needed.
- The report example is `fixtures/opaque/`. The recorded demos have no opaque text and did not change.
