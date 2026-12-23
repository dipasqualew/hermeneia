---
id: E14
title: "Reproduce seven ancient inferences under one logic"
type: epic
priority: 10
requirements: [R1, R3, R4, R5, R6, R7]
depends_on: [E13]
---

# E14 · Reproduce seven ancient inferences under one logic

## User outcome

A writer can find and reuse meanings in Hermeneia, check all seven moves offline and trace the first broken step through later conclusions. The reader can distinguish a bad inference from a bad proof attempt or a translation problem.

## Requirements covered

R1, R3 and R4 preserve explicit selection, editable translation and inspection. R5–R7 require checked evidence, discoverable vocabulary and precise verdicts for the [first corpus](../../../brief.md#corpus-and-acceptance).

## Dependencies

[E13](../completed/E13-existential-import.md) supplies the working pair, the classical calculus, pinned Lean and the report path. Extend these through the same compiler.

## Acceptance tests

| Case | Evidence to inspect |
| - | - |
| Five Aristotle conversions | The E13 pair, derivations for universal negative and particular affirmative, and a checked countermodel for particular negative |
| Two Plato moves | The intermediate derivation, then a checked countermodel to the disputed conclusion keeping ownership and kinship distinct |
| Vocabulary | Look up competing senses, inspect dependencies and uses, reuse an imported definition and reject a restricted sense |
| Failure isolation | A failed proof locates the broken step. Its dependant remains unresolved. An independent proof still verifies. |
| Offline replay | One command produces both report formats. Editing a premise or rule changes the evidence without a Rust rebuild. |

Investigate disagreements with the four-derivation, three-countermodel baseline against the editions. Keep independent reference evidence out of generated proofs.

## Exclusions

A second hermeneutic, cross-system translation, general proof search, model discovery, automatic choice of interpretation and expansion beyond the vocabulary the examples need.

## Open questions

E14-02 [settled](../../../fixtures/euthydemus/README.md#editorial-decisions) how the intermediate inference in the dog exchange is quoted and formalised. Where could an alternative sense or historical reading change the outcome? Record the reasons for the choices in the corpus review.

## Issues

| ID | Title |
| - | - |
| E14-01 | [Complete the Aristotle conversions](../completed/E14-01-conversions.md) |
| E14-02 | [Distinguish ownership and kinship in Plato](../completed/E14-02-dog-passage.md) |
| E14-03 | [Find and reuse meanings across files](../completed/E14-03-vocabulary.md) |
| E14-04 | [Trace broken steps and isolate failures](../completed/E14-04-failures.md) |
| E14-05 | [Replay and review the complete corpus](E14-05-replay.md) |
