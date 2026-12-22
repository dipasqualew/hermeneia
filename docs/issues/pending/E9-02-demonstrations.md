---
id: E9-02
title: "Keep demonstrations of one proposition separate"
type: issue
epic: E9
priority: 2
requirements: [R1, R2, R4]
depends_on: [E9-01]
---

# E9-02 · Keep demonstrations of one proposition separate

## Goal

Let a reader inspect two demonstrations of the same proposition without letting one borrow facts from the other.

## Tasks

- [ ] Use a small `.hn` example to link a proposition to its demonstrations and their source locators, cited grounds and editorial notes. Document the convention in `docs/modules.md`.
- [ ] Give each demonstration its own hypotheses, steps, warrants, diagnostics and outcome in `check` JSON. Keep links to the source even when a target or method cannot be expressed.
- [ ] Test reuse from a later claim. Identify which demonstration supports the application and require the actual premises of that reconstruction.

## Acceptance criteria

- Two incomplete demonstrations whose pooled steps would reach the target remain incomplete. Completing one leaves the other's facts, gaps and diagnostics intact.
- A verified route and a conditional route to the same target are both inspectable. A later application relying only on the conditional route stays conditional.
- A method outside the checker and an opaque translation retain distinct reasons. A wholly unrepresentable statement needs no invented hypothesis or tautological target.
- The existing single-claim modules and all E8 controls still work.

## Notes

Start with separate named claims and the existing annotations. E8's `warrants` already preserves multiple ways to derive a fact within one claim. Distinguish those alternatives from separate demonstrations in the text.
