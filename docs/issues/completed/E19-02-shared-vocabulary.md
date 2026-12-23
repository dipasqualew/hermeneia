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

- [x] Complete the opening definitions and axioms. Translate P4–P15 with their demonstrations, corollaries and arguments in the notes, including material [E9 left out](../../../fixtures/ethics/README.md). Keep P11’s three proofs separate.
- [x] Cite earlier results by ID. Show what each derivation actually uses and where it stops. Use a short note for an approximate interpretation.
- [x] Extract recurring general types, predicates or definitions into typed `Std.*` modules in [library/](../../../library). Document meaning, argument order and a working import. Keep meanings specific to Spinoza in shared Ethics modules.
- [x] Run the growing reading through Lean and open the generated results. Include the formal targets of open moves in the Lean output if they have no evidence file.

## Acceptance criteria

- P1–P15 appear in order with their supporting passages. Follow a later demonstration back to an earlier claim. Inspect P11’s alternatives separately even where a proof is incomplete.
- At least two sections import and use the same new library declaration. Its meaning is visible through `vocabulary`. The library supplies no assumptions about Spinoza’s conclusions.

## Notes

Start with E19-01’s “Write the next move” in `fixtures/ethics-lean/README.md` and `tests/ethics_lean.rs`. Work in `fixtures/ethics-lean/`. Read one passage at a time, e.g. `sed -n '70,75p' fixtures/ethics/source/part-1.txt` for P4. The Rust modules in `fixtures/ethics/` are reference material only.

For [shared vocabulary](../../typed-modules.md#shared-vocabulary), see [one typed definition](../../../library/Std.Kinship.hn). Look for reuse in dependence or causation as the proofs need it. A Lean target without evidence carries no verdict of its own.

- **The reading** is in [`fixtures/ethics-lean/`](../../../fixtures/ethics-lean/README.md), which says what each derivation uses and where the reading stops. P1–P8 and P10–P15 are `verified`. P9 and five claims from the notes and corollaries are open. The entry is now `P1toP15.hn`, and the derivations are in `Proofs.*` modules.
- **Many additions.** 26 commitments carry the reading. Some are close to what they help to prove, and each has a note on its gap. They were checked by a script, which is not kept, to be true together in a small model, so no result comes from a contradiction among them.
- **P11 is one claim with three derivations.** Lean judges each by itself, and the page shows them side by side. All three check with added principles or premises read from the proof.
- **The library** has `Std.Things`, `Std.Causation` and `Std.Parts`. `CausedFromOutside` is used by the corollary to P6 and the second note to P8, and `Divisible` by P12–P15. `In` and `ConceivedThrough` stay with Spinoza. The IDs of `Thing`, `Other` and `CauseOf` changed.
- **Open targets.** A claim without an evidence file now has `open_target` in the report and an `open-CLAIM.lean` file. Lean is not run on it. Saved E15 reports with open claims were recorded again for the new field. The packet that the model received was not.
