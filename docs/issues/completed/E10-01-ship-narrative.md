---
id: E10-01
title: "Record the ship narrative and the rival predictions"
type: issue
epic: E10
priority: 1
requirements: [R1, R4]
depends_on: [E7, E9]
---

# E10-01 · Record the ship narrative and the rival predictions

## Goal

Give both readings the same evidence and make their disagreements explicit before running either.

## Tasks

- [x] Save a short original Ship of Theseus retelling in `fixtures/ship/`. Identify it as a project fixture, give its sentences stable locators and record which parts of the story are editorial choices.
- [x] Write one headerless narration with source quotations and a vocabulary module. Give the original, repaired and reassembled ships separate identifiers and record their shared name as a fact.
- [x] Predict the moves and identity claims each account should support. Include a move with two proposed explanations and a question that needs more than one premise.
- [x] Test the source mapping and record any ambiguity in the choice of atoms or referents.

## Acceptance criteria

- A reader can recover the passage in order from the saved evidence and locate each atom in it. A missing or duplicated locator fails the check.
- The passage identifies which ship stayed in service and where the old planks went. It supplies a part, an intermediate whole and a ship at one point in time.
- The predictions pick different successors to the original. Neither criterion of identity has been added to the narration as an unstated premise.

## Notes

Follow [E7's experiment](../../demo/E7.md#intended-and-observed) and AS-29. Include an adjacent pair such as a vessel continuing in service and retaining its name. Each participant in the second atom must already occur in the first for a rule to match. Keep the predictions when recording the results, including any that the language cannot express.

- The work is in [`fixtures/ship/`](../../../fixtures/ship/README.md). The predictions are in `intended.md`, and the tests in `tests/ship.rs`.
- Decided: number the sentences `S1` to `S11` in `passage.txt` itself. A span ties each atom to its sentence, so the narration needs no new syntax (AS-38).
- Decided: `continues_service`, `shares_entry` and `shares_name` relate two descriptions of a ship and never say that they are one. The service and material criteria appear only in `intended.md`.
- The two explanations are for A9 → A10, from service to name. Both rules will have the same premise, so they will be one condition under two names, as in E7. The entry in the roll is a separate atom, A8, for E10-05 to use as a ground of its own.
- The question that needs several premises is whether the reassembled ship is made of the original's timber (A5 and A12).
- Not expressible as narrative rules: three moves that an account would want (A5 → A6, A11 → A12, A12 → A13), because the second atom brings in something new. A test computes the new participants of every move and compares them with the predictions.
- The final question is `opaque`, so A14 → A15 will be `indeterminate` in every reading. That leaves 13 assessable moves for the import-only entry in E10-02.
- Ambiguities in the choice of atoms and referents are listed in the README of the fixture, and marked with `uncertain` in the narration.
