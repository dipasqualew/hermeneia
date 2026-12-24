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

- [x] Expose `hermeneutics list` and `hermeneutics show` with local directories, reading selection, disabled rules and text or JSON where supported. Carry the selection into packet generation and compilation.
- [x] Expose `vocabulary` with multiple search terms and directories, text and JSON. Link uses to workspace declarations. Show meanings, signatures, restrictions and dependencies.
- [x] Generate, copy and save Markdown from `packet` and `packet --typed`. Keep the passage available for a manual handoff. Import or paste the returned files, preserve the original and review an editable copy using the appropriate checkers.

## Acceptance criteria

- Find the three climb readings and inspect `motive`. Disable a rule, generate a narration packet and compile with the same settings. A faulty neighbouring file leaves valid catalogue entries visible with diagnostics.
- Search for `possessive` across `library` and `fixtures/euthydemus`. Inspect the ownership and kinship senses, then open their separate uses.
- Generate the [E15 packet](../../demo/E15.md) with `classical` and `library`. Import the saved first attempt, inspect its source check and verify a reviewed copy without changing the original or contacting a model.

## Notes

A typed packet offers a calculus and vocabulary. The entry module determines which rules and grounds a verification actually uses.

- Lookups and packets run on a temporary copy of the modules in the chosen folders and are not kept as runs. Save a packet to keep it.
- `hermeneutics list` takes one folder, as in the CLI, and has only a text form. `vocabulary` takes several folders.
- The chosen reading and its disabled rules are the same settings that `compile` uses. A typed packet has its own calculus and rules.
- A reply is kept in `original/` inside the translation folder, with a copy of its modules in `reviewed/`. The server refuses to overwrite any file in a folder called `original`.
- Modules are found in a reply by the headings that the packet asks for (`### Name.hn` and a fenced block). A reply without them is kept, and its files must be made by hand.
- Left open: the list of checks for a returned translation is not rebuilt after the page is reloaded. The checker settings still reach the same files.
