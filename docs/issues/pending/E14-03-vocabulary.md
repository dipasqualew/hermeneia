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

- [ ] Collect the reusable corpus vocabulary in a small standard library of `.hn` modules. Keep source-specific premises with the work.
- [ ] Provide lookup by name or sense. Show qualified ID, signature, definition or primitive status, source, dependencies, permitted contexts and uses.
- [ ] Demonstrate a new sense, ambiguity resolution, restricted use through a definition and reuse across files without Rust or Lean edits.

## Acceptance criteria

- A writer can find both senses of the possessive, trace their uses and find a shared declaration from two files.
- A forbidden sense cannot be smuggled in by qualification or an alias. Importing vocabulary cannot enable a rule. The seven checks remain reproducible.

## Notes

Use the one selected classical logic for permission tests. A restriction fixture needs no second implemented calculus.
