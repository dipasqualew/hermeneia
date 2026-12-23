---
id: E19-02
title: "Reach P15 and extract a small standard library"
type: issue
epic: E19
priority: 2
requirements: [R1, R3, R5, R6, R7]
depends_on: [E19-01]
---

# E19-02 · Reach P15 and extract a small standard library

## Goal

Read the first fifteen propositions as one argument and reuse the concepts that recur in it.

## Tasks

- [ ] Complete the opening definitions and axioms. Translate P4–P15 with their demonstrations, corollaries and arguments in the notes, including material [E9 left out](../../../fixtures/ethics/README.md). Keep P11’s three proofs separate.
- [ ] Cite earlier results by ID. Show what each derivation actually uses and where it stops. Use a short note for an approximate interpretation.
- [ ] Extract recurring general types, predicates or definitions into typed `Std.*` modules in [library/](../../../library). Document meaning, argument order and a working import. Keep meanings specific to Spinoza in shared Ethics modules.
- [ ] Run the growing reading through Lean and open the generated results. Include the formal targets of open moves in the Lean output if they have no evidence file.

## Acceptance criteria

- P1–P15 appear in order with their supporting passages. Follow a later demonstration back to an earlier claim. Inspect P11’s alternatives separately even where a proof is incomplete.
- At least two sections import and use the same new library declaration. Its meaning is visible through `vocabulary`. The library supplies no assumptions about Spinoza’s conclusions.

## Notes

Look for reuse in relations such as dependence or causation as the proofs need them. [Typed library conventions](../../typed-modules.md#shared-vocabulary) already support definitions and imports. A Lean target without evidence carries no verdict of its own.
