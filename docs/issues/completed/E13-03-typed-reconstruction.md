---
id: E13-03
title: "Resolve a typed reconstruction in Hermeneia"
type: issue
epic: E13
priority: 3
requirements: [R1, R3, R5, R6]
depends_on: [E13-02]
---

# E13-03 · Resolve a typed reconstruction in Hermeneia

## Goal

Let a writer express the pair and its proposed grounds in editable modules without authoring Lean.

## Tasks

- [x] Document and parse the minimum syntax for subjects, predicate senses, definitions, typed quantifiers, named propositions, claimed moves and supplied evidence. Preserve source citations and interpretive notes.
- [x] Resolve qualified names, signatures, variable scope, definition dependencies and sense permissions. Distinguish imports from explicit hermeneutic selection and rule enablement.
- [x] Support multiple earlier grounds across modules and intervening propositions. Keep premises, editorial commitments and derived results distinct. Reject cycles and forward justifications.
- [x] Write the pair using shared narrative and vocabulary. Permit a claimed move with no proof. Keep trusted Lean source out of user expressions.

## Acceptance criteria

- Both inputs resolve to the same IDs, source, universal premise, target and rule selection. The only difference in available grounds is the named existence commitment.
- Malformed syntax, an unavailable definition, a type mismatch, a restricted sense and a circular justification have distinct located diagnostics. An unproved claim remains visible.
- Existing Orpheus and Spinoza fixtures replay unchanged.

## Notes

Reuse the existing module and evidence machinery where possible. Document any syntax or command migration before changing an existing interface.

- The syntax is in [Typed modules](../../typed-modules.md), the implementation in `src/modules/typed/` and the pair in [`fixtures/aristotle/`](../../../fixtures/aristotle/README.md). The tests are in `tests/typed_reconstruction.rs` and `src/modules/typed/tests.rs`.
- Decided: a separate kind of module, `typed module NAME`, with its own command, `hermeneia resolve`. The syntax that `compile` and `check` read is unchanged, so no file has to migrate. Loading, import lookup, cycle detection and diagnostics are shared with the existing modules.
- Decided: `resolve` gives no verdict. The status `resolved` means well formed, and each claim is listed with its grounds and the evidence offered, which can be none.
- Decided: the entry selects the hermeneutic (`hermeneutic`), its rules (`enable`) and the grounds (`assume`) on separate lines. A premise of the text must be assumed too, because import grants nothing (AS-44).
- Decided: the claim cites only what the text gives, the universal premise. A derivation names the existence commitment in `adds`, so the extra ground belongs to the evidence and not to Aristotle. Both runs load the same shared modules, and their selections differ by the one line `assume some_B_exists`.
- Decided: evidence that cites a ground which the entry does not assume is well formed, and the ground is reported as `not_assumed`. A rule that is not enabled is accepted without comment. Refusing either is a judgement on an attempt, so it is left to E13-04.
- Decided: a commitment has no place in the order of the text. A premise or claim cannot be cited before it occurs.
- Left for E13-04: definitions are checked but not expanded, and the calculus has no rule that unfolds one. The pair needs none.
- Left for E13-04: a claim cannot cite itself by any route. A premise with the same formula as the claim under another name is still accepted, since that does follow in this logic. The report should make it easy to see.
- Left for E14-04: the first fault stops the run, as for other errors in modules. A cycle gives no partial result here.
