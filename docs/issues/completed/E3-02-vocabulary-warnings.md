---
id: E3-02
title: "Warn about unfamiliar predicates and wrong arity"
type: issue
epic: E3
priority: 2
requirements: [R2]
depends_on: [E3-01]
---

# E3-02 · Warn about unfamiliar predicates and wrong arity

## Goal

Tell a writer where a grammatical expression falls outside the selected vocabulary while preserving the narration and every move outcome.

## Tasks

- [x] Check each atom once in narrative order, independently of scope and matching. Inspect the predicate inside `not`, `possibly`, `must` and `says`. Skip opaque content and the speaker argument.
- [x] Emit distinct stable warning codes through `CompileResult.diagnostics`. Include the predicate, a program span and, for wrong arity, the expected and actual counts.
- [x] Exercise the JSON output through the binary. Update [the language reference](../../language.md) and replace the temporary limit in [Modules](../../modules.md#limits).

## Acceptance criteria

- Under `orpheus` v1, `says(Eurydice, not(leaves(Orpheus)))` and `loses_again(Orpheus)` give two ordered warnings. The second says two arguments were expected and one was given. Both atoms and their evidence survive, with one leap, status `compiled` and exit `0`.
- A lone unfamiliar atom warns even with no moves. An unfamiliar middle atom warns once even with two moves. A neighbouring opaque atom still makes its move `indeterminate`.
- A reading declaring the matching signature clears that warning. Disabling a rule leaves vocabulary warnings unchanged. A wrapped known predicate remains wrapped for matching.
- Syntax errors and header mismatches keep their existing failure reports without vocabulary warnings.

## Notes

The same arity mistake in a rule is a reading error (E3-01). An atom's unfamiliar vocabulary alone never prevents assessment. See [move outcomes](../../assumptions.md#how-to-read-a-move).

- Decided: `W001` is an undeclared predicate and `W002` is the wrong number of arguments. The counts are in the message. The span is the atom's, so a warning can be matched to its atom in the report (AS-28).
- Decided: warnings also go to stderr, in the same form as other diagnostics, so that a writer who uses `-o` sees them.
- The [uncertainty fixture](../../../fixtures/uncertainty/README.md) uses `forgives`, which `orpheus` does not declare, so its golden report now has a warning. No other golden report changed.
- The tests are in `tests/vocabulary_warnings.rs`.
