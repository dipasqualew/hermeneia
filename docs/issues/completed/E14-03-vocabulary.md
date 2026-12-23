---
id: E14-03
title: "Find and reuse meanings across files"
type: issue
epic: E14
priority: 3
requirements: [R1, R3, R6]
depends_on: [E14-02]
---

# E14-03 · Find and reuse meanings across files

## Goal

Let a writer discover and extend the vocabulary used in the corpus from Hermeneia alone.

## Tasks

- [x] Collect the reusable corpus vocabulary in a small standard library of `.hn` modules. Keep source-specific premises with the work.
- [x] Provide lookup by name or sense. Show qualified ID, signature, definition or primitive status, source, dependencies, permitted contexts and uses.
- [x] Demonstrate a new sense, ambiguity resolution, restricted use through a definition and reuse across files without Rust or Lean edits.

## Acceptance criteria

- A writer can find both senses of the possessive, trace their uses and find a shared declaration from two files.
- A forbidden sense cannot be smuggled in by qualification or an alias. Importing vocabulary cannot enable a rule. The seven checks remain reproducible.

## Notes

Use the one selected classical logic for permission tests. A restriction fixture needs no second implemented calculus.

- The library is `Std.Kinds`, `Std.Ownership` and `Std.Kinship` in [`library/`](../../../library). The lookup is `hermeneia vocabulary` ([guide](../../typed-modules.md#shared-vocabulary)). The demonstration is [`fixtures/vocabulary/`](../../../fixtures/vocabulary/README.md), and `tests/vocabulary.rs` checks it.
- All seven results are unchanged. The Plato run now needs `-I library`, and the full names of `Owns`, `FatherOf`, `IsAFather` and `Creature` have changed.
- Decided: the library has no quotations, because a shared sense belongs to no edition. The quotations that E14-02 had on `Owns`, `FatherOf` and `IsAFather` are gone. The claims and premises that use these senses quote the same words, and the lookup shows them under each use.
- Decided: Aristotle's `A`, `B` and `Thing` stay with the work. They are letters of that text and have no meaning to reuse.
- Decided: a lookup lists a sense with exactly the given name first, and never lets it hide others. Otherwise `father` would have found only the restricted sense.
- Decided: the lookup shows a restriction and does not enforce it, since it selects no hermeneutic. The permission check in `resolve` was already right for aliases and full names, so it is unchanged.
- An `ambiguous_name` error now lists the full names to choose from. No rule or checker change was needed.
- The lookup covers typed modules only. The older modules that `check` reads, such as `Std.Identity`, are not searched.
