---
id: E18-08
title: "Test the browser workflows against the CLI"
type: issue
epic: E18
priority: 8
requirements: [R1, R2, R3, R4, R5, R6, R7]
depends_on: [E18-06, E18-07]
---

# E18-08 · Test the browser workflows against the CLI

## Goal

Demonstrate that a reader can do a complete review in the browser and reproduce every result with Hermeneia.

## Tasks

- [ ] Map each public command and option in `hermeneia --help` to a browser action and test. Make help and version visible. Cover repeatable arguments, supported output formats, saving and reopening files. Flag missing coverage when the CLI grows.
- [ ] Exercise the real local server, binary and pinned Lean in browser tests. Compare outputs, diagnostics, exit codes and saved artefacts with direct CLI runs on identical inputs.
- [ ] Document setup, startup, shutdown, file locations and one offline test command. Link a walkthrough from the README that follows the [epic's examples](E18-webapp.md#acceptance-tests). Record what remained difficult to find.

## Acceptance criteria

- After setup and launch, complete the walkthrough with no terminal steps, network access beyond loopback or live model. Start from a passage, inspect both a proof and a countermodel, edit a copy, rerun and compare.
- Using only the keyboard, reach a premise from a selected clause, follow its use into Lean and return. The outcomes and direction of support remain legible without colour or hover.
- Exercise exits 0, 1, 2, 3 and 70. Include partial results, malformed input, unavailable Lean, attempted access outside the workspace and markup in a quotation. No failure presents an earlier result as current or executes supplied markup.

## Notes

Use the [CLI exit codes](../../../README.md#usage) and existing offline acceptance cases as references. Keep the offline reader and direct CLI tests runnable independently.
