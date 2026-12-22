---
id: E5-05
title: "Translate and review unseen prose"
type: issue
epic: E5
priority: 5
requirements: [R3]
depends_on: [E5-04]
---

# E5-05 · Translate and review unseen prose

## Goal

Find out whether a person can use the same procedure on a new passage without giving the model a worked translation of it.

## Tasks

- [ ] Choose a short passage outside Orpheus, the reference corpus and the packet examples. Record its origin and the chosen reading. Identify a point where a translator could supply missing grounds or change who asserts a claim.
- [ ] In a fresh chat, have a person give a real model the generated packet and passage. Keep the reviewer's expectations out of the prompt. Save the [complete exchange](E5-llm-translation.md#translation-fixtures).
- [ ] Inspect the extracted program before editing. Record first-pass diagnostics, check each source mapping and review omissions and invented premises. Record each manual change or explicitly say none was needed.
- [ ] Compile the reviewed program under the recorded selection. Trace one move from the words through the translation to its assessment. Explain any remaining ambiguity in the review.

## Acceptance criteria

- A reader can establish what the model saw, what it returned and whether the first attempt compiled. The passage occurs in neither the examples nor earlier fixtures.
- The review accounts for every atom, reports any invented premise or explicitly records finding none, and distinguishes the model's choices from later edits.
- The saved program compiles offline with its evidence intact. A leap or an indeterminate move can stand without adding grounds to obtain a licensed result.

## Notes

Use the procedure established in [E5-04](../completed/E5-04-model-handoff.md). A single model can serve both trials. Keep the original packet and reply even if the trial suggests improvements to the instructions.
