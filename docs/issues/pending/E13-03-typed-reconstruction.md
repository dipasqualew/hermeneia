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

- [ ] Document and parse the minimum syntax for subjects, predicate senses, definitions, typed quantifiers, named propositions, claimed moves and supplied evidence. Preserve source citations and interpretive notes.
- [ ] Resolve qualified names, signatures, variable scope, definition dependencies and sense permissions. Distinguish imports from explicit hermeneutic selection and rule enablement.
- [ ] Support multiple earlier grounds across modules and intervening propositions. Keep premises, editorial commitments and derived results distinct. Reject cycles and forward justifications.
- [ ] Write the pair using shared narrative and vocabulary. Permit a claimed move with no proof. Keep trusted Lean source out of user expressions.

## Acceptance criteria

- Both inputs resolve to the same IDs, source, universal premise, target and rule selection. The only difference in available grounds is the named existence commitment.
- Malformed syntax, an unavailable definition, a type mismatch, a restricted sense and a circular justification have distinct located diagnostics. An unproved claim remains visible.
- Existing Orpheus and Spinoza fixtures replay unchanged.

## Notes

Reuse the existing module and evidence machinery where possible. Document any syntax or command migration before changing an existing interface.
