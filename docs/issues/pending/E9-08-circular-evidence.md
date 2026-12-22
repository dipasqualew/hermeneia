---
id: E9-08
title: "Reject circular evidence and retain independent results"
type: issue
epic: E9
priority: 8
requirements: [R2, R4]
depends_on: [E8, E3]
---

# E9-08 · Reject circular evidence and retain independent results

## Goal

Reject circular evidence while still reporting claims whose grounds are independent of the cycle.

## Tasks

- [ ] Exercise a self-reference, mutually supporting claims, a definition cycle and an import cycle beside an independent branch. Distinguish citations from justification edges.
- [ ] Adapt resolution and `check` reporting so the cycle and blocked uses are identified with names and locations. Preserve independent assessments and any separately valid demonstration.
- [ ] Document the partial report and exit behaviour in `docs/modules.md` and the README. Retain existing diagnostics for ordinary forward references, malformed declarations and missing imports.

## Acceptance criteria

- Each circular case gives a nonzero exit and a located `circular_import` or `circular_justification` diagnostic identifying the loop. Rejected edges provide no support and generate no fabricated leap.
- A claim relying solely on rejected evidence cannot verify. An independent claim in the same run has the same facts, warrants and outcome as in the acyclic control.
- An independent demonstration of the same proposition remains inspectable. A cycle of citations alone creates no proof cycle and licenses no step.
- Reversing the order of independent branches does not change which claims survive. Existing narration validation stays intact.

## Notes

Today `resolve::library` returns the first cycle error and `check_file` emits an empty claims list. Limit recovery to evidence that can still be resolved safely. Preserve the entry's selection policy (AS-18).
