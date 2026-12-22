---
id: E3-01
title: "Validate reading vocabulary and rules"
type: issue
epic: E3
priority: 1
requirements: [R1, R2]
depends_on: [E2, E7, E8]
---

# E3-01 · Validate reading vocabulary and rules

## Goal

Catch an invalid reading before it can make a supported move look like a leap.

## Tasks

- [x] Extend `Hermeneutic::validate` in `src/hermeneutic/model.rs` to check unique predicate and rule names, arity against argument roles, and declared predicates with matching arities on both sides of each rule. Keep the bound-variable check.
- [x] Check the model produced by `Library::reading` before applying control flags. Reuse the resolver's located errors for invalid modules. Exercise both embedded and file-based readings.
- [x] Give hand-built test readings valid signatures. Test each failure in isolation, including two enabled rules from different modules with the same local name.

## Acceptance criteria

- An undeclared predicate, incorrect rule arity, duplicate rule name or conclusion-only variable fails validation. The diagnostic identifies the offending name and the problem.
- Running `compile` with each faulty file gives exit `1`, `hermeneutic_error`, a module and span, and no assessments. Disabling the offending rule cannot hide the error.
- The Orpheus, Icarus and E7 readings pass. Differently named rules with identical patterns remain valid. Importing a story alone enables no rules.

## Notes

E8 already checks names, arities and variables in `src/modules/resolve.rs` and rejects ambiguous or unsupported selected rules in `src/modules/reading.rs`. Before this issue, the public Rust validator checked only conclusion variables. Keep the existing file grammar and the separation of narrative rules from formal assumptions (AS-18–20).

- Decided: `Library::reading` runs `Hermeneutic::validate` on every model it builds, embedded or from a file. The module checks run first and give the located errors. A fault that only the validator finds would be a compiler bug, so it panics and is reported as an internal error (`70`), never as a fault in the reading or as a leap.
- Decided: the validator returns the first fault, looking at the vocabulary before the rules. Two predicates with the same name are a fault even when their arities differ, because a narration cannot say which it means.
- Every rule in a loaded module is checked, enabled or not. A name shared by rules of different modules is an error only when both are enabled.
- The module grammar, diagnostic codes, messages and reports are unchanged.
