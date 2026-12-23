---
id: E4-01
title: "Make unassessed pairs implicit by default"
type: issue
epic: E4
priority: 1
requirements: [R2, R4]
depends_on: [E2, E3, E17-03]
---

# E4-01 · Make unassessed pairs implicit by default

## Goal

Keep the default report proportional to the atoms and reported outcomes. Let readers reconstruct every unassessed forward pair from scope and narrative order.

## Tasks

- [ ] Remove eager enumeration from the default path through scope, compilation and JSON emission. Retain the named scope and ordered atoms.
- [ ] Offer explicit enumeration as an opt-in CLI setting. Document omission versus an empty list and the cost of requesting it.
- [ ] Test both modes, update affected goldens and fixture documentation, and re-record the E1 demo (AS-12).

## Acceptance criteria

- With `adjacent_forward`, positions i < j are unassessed exactly when j > i + 1. IDs need not be consecutive. A1 → A3 in the reference can be identified as unassessed in either mode.
- The default never calls the enumerator or emits the list. A 10,000-atom test selects 9,999 moves without building 49,985,001 omitted pairs.
- Explicit mode reproduces E1's stable pair order on small fixtures, including empty lists for zero, one or two atoms. Switching modes leaves all assessments and evidence identical.

## Notes

- Count moves from scope, never from relationship rows. Multiple warrants can share endpoints (AS-17).
