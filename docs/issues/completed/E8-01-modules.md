---
id: E8-01
title: "Resolve declarations across files"
type: issue
epic: E8
priority: 1
requirements: [R1, R2, R4]
depends_on: [E7-01]
---

# E8-01 · Resolve declarations across files

## Goal

Give library authors scoped names and inspectable commitments.

## Tasks

- [x] Parse modules, declarations, annotations and proof instructions with locations.
- [x] Load imports, resolve qualified names and citations, and validate signatures and scope.
- [x] Test invalid references, ambiguity and cycles.

## Acceptance criteria

Competing definitions coexist. Missing imports, undeclared variables, arity errors and circular imports, definitions or justifications yield located diagnostics. Import alone activates nothing.

## Notes

See [decision 001](../../decisions/001-reconstructions.md).

Dotted names map to literal sibling filenames with one optional library directory. Resolve through direct imports only. Use iterative graph traversal, reject cyclic expansions and require earlier results in the same file. Labels are citation aliases for qualified declarations. Module tests cover both resolution and diagnostics.
