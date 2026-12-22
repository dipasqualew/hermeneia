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

- [x] Use a small `.hn` example to link a proposition to its demonstrations and their source locators, cited grounds and editorial notes. Document the convention in `docs/modules.md`.
- [x] Give each demonstration its own hypotheses, steps, warrants, diagnostics and outcome in `check` JSON. Keep links to the source even when a target or method cannot be expressed.
- [x] Test reuse from a later claim. Identify which demonstration supports the application and require the actual premises of that reconstruction.

## Acceptance criteria

- Two incomplete demonstrations whose pooled steps would reach the target remain incomplete. Completing one leaves the other's facts, gaps and diagnostics intact.
- A verified route and a conditional route to the same target are both inspectable. A later application relying only on the conditional route stays conditional.
- A method outside the checker and an opaque translation retain distinct reasons. A wholly unrepresentable statement needs no invented hypothesis or tautological target.
- The existing single-claim modules and all E8 controls still work.

## Notes

Start with separate named claims and the existing annotations. E8's `warrants` already preserves multiple ways to derive a fact within one claim. Distinguish those alternatives from separate demonstrations in the text.

- The example is [`fixtures/demonstrations/`](../../../fixtures/demonstrations/README.md), a short invented text. The three proofs of P11 are left to E9-04. The tests are in `tests/demonstrations.rs`, and the convention is in [Modules](../../modules.md#propositions-and-their-demonstrations).
- Separate named claims already kept hypotheses, facts, diagnostics and outcomes apart, and an application already named its claim. Two things had no form in the grammar: the link from a proposition to its demonstrations, and a statement with no formula.
- Decided: add `proposition NAME` for a statement of the work, and `demonstrates NAME` on a claim. Neither grants a step. A proposition can be cited, so a reference such as "Prop. xi." need not pick one of three proofs. It cannot be applied, so every application says which demonstration it uses.
- Decided: `claim NAME` with no formula records a demonstration that cannot be translated. It needs an `opaque` or `unsupported` line, is always `indeterminate`, and cannot be applied.
- Decided: `check` lists each proposition with the names of its demonstrations, and gives no outcome for the proposition as a whole. The list is left out when no module declares a proposition, so the E8 reports are unchanged.
- The checker does not compare the formulas of two demonstrations. One may need more hypotheses than another, as `P2_dem1` does.
- Limit: a claim with a formula for its hypotheses but not for its target has no form. Record it as untranslated, or add one if E9-03 to E9-05 need it.
