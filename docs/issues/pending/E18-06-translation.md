---
id: E18-06
title: "Choose a reading and prepare a translation"
type: issue
epic: E18
priority: 6
requirements: [R1, R3, R4, R6]
depends_on: [E18-02]
---

# E18-06 · Choose a reading and prepare a translation

## Goal

Discover the readings and senses available for my text, generate the right instructions and review a returned translation in the same workspace.

## Tasks

- [ ] Expose `hermeneutics list` and `hermeneutics show` with local directories, reading selection, disabled rules and text or JSON where supported. Carry the selection into packet generation and compilation.
- [ ] Expose `vocabulary` with multiple search terms and directories, text and JSON. Link uses to workspace declarations. Show meanings, signatures, restrictions and dependencies.
- [ ] Generate, copy and save Markdown from `packet` and `packet --typed`. Keep the passage available for a manual handoff. Import or paste the returned files, preserve the original and review an editable copy using the appropriate checkers.

## Acceptance criteria

- Find the three climb readings and inspect `motive`. Disable a rule, generate a narration packet and compile with the same settings. A faulty neighbouring file leaves valid catalogue entries visible with diagnostics.
- Search for `possessive` across `library` and `fixtures/euthydemus`. Inspect the ownership and kinship senses, then open their separate uses.
- Generate the [E15 packet](../../demo/E15.md) with `classical` and `library`. Import the saved first attempt, inspect its source check and verify a reviewed copy without changing the original or contacting a model.

## Notes

A typed packet offers a calculus and vocabulary. The entry module determines which rules and grounds a verification actually uses.
