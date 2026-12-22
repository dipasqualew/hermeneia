---
id: E9
title: "Trace Ethics I, Propositions I–XV"
type: epic
priority: 6
requirements: [R1, R2, R4]
depends_on: [E8, E3]
---

# E9 · Trace Ethics I, Propositions I–XV

## User outcome

Follow an argument back through definitions, axioms and earlier results across a whole sequence. Change the reading and see which demonstrations lose support, which gain it and which still stand on independent grounds.

## Requirements covered

- **R1** — Express the work and rival readings in `.hn`. Make each additional principle explicit.
- **R2** — Replay the supplied steps under the selected reading, preserving gaps and limits of assessment.
- **R4** — Trace each demonstration from the text to its checked grounds and compare those grounds across readings.

## Dependencies

- [E8](../completed/E8-reconstructions.md) supplies [P1 and its controls](../../demo/E8.md#the-first-move-in-the-ethics), explicit steps, alternative supports within a claim and conditional reuse of earlier claims.
- [E3](../completed/E3-hermeneutic-model.md) supplies reading validation and inspection for narrations. Keep formal assumptions visible in `check` even though the narrative catalogue describes rules.

## Scope

Use the [Part I text](https://en.wikisource.org/wiki/Ethics_(Spinoza)/Part_1) linked in [decision 001](../../decisions/001-reconstructions.md). For each proposition, show its demonstrations separately and identify the editorial steps proposed for each. A reader should be able to follow a citation even where the checker cannot reproduce the inference.

Start with the existing P1 example. Extend the corpus in three passes, then compare two readings of the same work. Use small controls to test combinations of warrants and errors that the passage itself does not supply.

## Acceptance tests

- For each proposition record text and locator, cited grounds, checked dependencies, editorial commitments and gaps. Replay every supported step offline and distinguish unsupported forms.
- Change an upstream reading and identify every affected proof path, including conditional paths. Preserve alternative demonstrations.
- Exercise a chain spanning hundreds of files. Reject circular evidence without losing unrelated claims.

## Exclusions

Completing every proof, treating one reconstruction as canonical, general proof search or implicit laws of identity, causation or existence. E10 considers reuse across traditions. E4 owns report versioning and the schema.

## Open questions

Which uses of sameness, causation and existence need distinct formal accounts? Record examples and competing interpretations in E9-03 through E9-05 and review them in E9-10.

## Issues

| ID | Title |
| - | - |
| E9-01 | [Record the text and cited grounds of P1–P15](../completed/E9-01-source-record.md) |
| E9-02 | [Keep demonstrations of one proposition separate](../completed/E9-02-demonstrations.md) |
| E9-03 | [Check P1–P6 and the corollary to P6](../completed/E9-03-substance-and-causation.md) |
| E9-04 | [Check P7–P11 and preserve the three proofs of P11](../completed/E9-04-existence.md) |
| E9-05 | [Trace P12–P15 back to earlier results](../completed/E9-05-indivisibility-and-unity.md) |
| E9-06 | [Trace the grounds of each proof path](../completed/E9-06-proof-paths.md) |
| E9-07 | [Compare proof paths under two readings](../completed/E9-07-reading-comparison.md) |
| E9-08 | [Reject circular evidence and retain independent results](../completed/E9-08-circular-evidence.md) |
| E9-09 | [Exercise a chain of hundreds of modules](../completed/E9-09-long-chain.md) |
| E9-10 | [Verify E9 through the CLI](E9-10-acceptance.md) |
