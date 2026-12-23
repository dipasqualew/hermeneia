---
id: E14-04
title: "Trace broken steps and isolate failures"
type: issue
epic: E14
priority: 4
requirements: [R4, R5, R7]
depends_on: [E14-03]
---

# E14-04 · Trace broken steps and isolate failures

## Goal

Keep a local proof failure visible without discarding unrelated results or silently granting its conclusion.

## Tasks

- [x] Create controls for an undeclared rule, disallowed predicate sense, unfinished proof, undeclared axiom, cycle and incorrect application. Check diagnostic categories and locations.
- [x] Follow a required broken step through later moves across files. Include independent results and an alternative route with a verified proof.
- [x] Exercise a missing proof, an invalid countermodel and a missing or failing Lean executable. Check that proof attempts and final move outcomes stay distinct.

## Acceptance criteria

- The first mismatch reports expected and actual evidence at its source. A dependant without another proof stays unresolved and names the broken move. An unrelated conclusion and an independent route still verify.
- No failed attempt, missing backend, malformed input or incompatible sense is reported as a leap. A verified countermodel names the exact scope and grounds.

## Notes

Use stable move IDs for dependencies. Do not infer support from textual proximity.

- The fixture is [`fixtures/broken-steps/`](../../../fixtures/broken-steps/README.md), and `tests/broken_steps.rs` checks it and altered copies of it. A missing Lean, an old one and one that lies are in `tests/verify.rs`. A Lean axiom behind a proof is refused in `tests/classical_checker.rs`.
- Added `held_up_by` to each move. Before, a claim named only the one directly before it, so a reader had to follow the chain to find the broken step.
- Added `not_verified` to each piece of evidence. An accepted countermodel can have an unverified claim in its scope, and the report did not say that this was granted.
- Fixed: a derivation waited for an open claim even if its conclusion did not depend on the step that cites it. It is now judged.
- Decided: an undeclared rule, name or ground, a restricted sense, a circle and a syntax error still refuse the whole program, with a place and no moves. It is then unclear what is claimed or offered. A rule that exists but is not enabled is a rejected step.
- Reports saved before this issue lack the new fields, and `view` still opens them. The rules and the checker are unchanged.
