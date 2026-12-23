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

- [ ] Create controls for an undeclared rule, disallowed predicate sense, unfinished proof, undeclared axiom, cycle and incorrect application. Check diagnostic categories and locations.
- [ ] Follow a required broken step through later moves across files. Include independent results and an alternative route with a verified proof.
- [ ] Exercise a missing proof, an invalid countermodel and a missing or failing Lean executable. Check that proof attempts and final move outcomes stay distinct.

## Acceptance criteria

- The first mismatch reports expected and actual evidence at its source. A dependant without another proof stays unresolved and names the broken move. An unrelated conclusion and an independent route still verify.
- No failed attempt, missing backend, malformed input or incompatible sense is reported as a leap. A verified countermodel names the exact scope and grounds.

## Notes

Use stable move IDs for dependencies. Do not infer support from textual proximity.
