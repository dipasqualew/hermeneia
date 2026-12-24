---
id: E18
title: "Run Hermeneia and review a passage in a local web app"
type: epic
priority: 15
requirements: [R1, R2, R3, R4, R5, R6, R7]
depends_on: [E11, E15, E19]
---

# E18 · Run Hermeneia and review a passage in a local web app

## User outcome

I can read the original passage, pick a sentence and see how someone formalised it. I can follow an inference back to earlier words, inspect the steps Hermeneia checked in Lean, change the reading and run it again. Once the local server is running I can do everything the CLI offers from the browser.

## Requirements covered

R1–R3 cover choosing and editing readings, compiling narrations and reviewing translations. R4 and R7 connect the words to the reported grounds and outcomes. R5 and R6 let me inspect what Lean checked and which senses and assumptions the reconstruction uses.

## Dependencies

[E11](E11-reader.md) supplies the offline reader and comparisons. [E15](E15-typed-translation.md) supplies typed translation and source checks. Start after [E19](E19-ethics-in-lean.md). Reuse its complete reading, rule map and vocabulary index when opening the Ethics in the app. Use the [E4 contract](../pending/E4-report-and-acceptance.md) when available.

## Frontend and testing

Build the frontend with Vite, TypeScript and React. Use Material UI components throughout the app.

Require Playwright end-to-end tests for happy paths through critical user journeys (CUJs) only. Start with running an example in [E18-01](E18-01-local-runner.md). Cover passage review and comparing readings as those journeys become available. Use unit, component and integration tests for the remaining CLI options, edge cases and failures.

## Acceptance tests

- Start a local server, open the app and run a real example. This first delivery needs only the command result and diagnostics.
- In [Plato's dialogue](../../../fixtures/euthydemus/README.md), read the whole exchange. Within one sentence, distinguish “he is a father, and he is yours” from “ergo, he is your father” and see that the clause about the brothers has no reconstruction. Follow the two different outcomes down to the generated Lean.
- In [the climb](../../demo/E7.md), follow both warrants between two sentences. Change the reading and see which relationships change while the words stay fixed.
- In [Aristotle](../../demo/E13.md), switch between two runs at the same words. Inspect the countermodel in one and the extra premise used by the proof in the other.
- Complete the [CLI workflows](../../../README.md#usage) in the browser after setup, including preparing a translation, correcting it, replaying several entries and reopening saved results offline.

## Exclusions

Hosting, a graphical proof editor, contacting a model, guessing an author's intent, inferring new relationships in the browser and changing what any checker accepts. The standalone HTML reader continues to work without a server.

## Open questions

When several inferences share a sentence, which links should stay visible while reading? For now, those of the selected item. See [what remained difficult](../../demo/E18.md#what-remained-difficult-to-find).

## Issues

| ID | Title |
| - | - |
| E18-01 | [Run Hermeneia from a local web page](E18-01-local-runner.md) |
| E18-02 | [Edit local inputs and rerun the checkers](E18-02-workspace.md) |
| E18-03 | [Read the original passage alongside its formalisation](E18-03-passage.md) |
| E18-04 | [Trace an inference from one sentence to another](E18-04-inferences.md) |
| E18-05 | [Inspect the steps and Lean evidence for a move](E18-05-lean-evidence.md) |
| E18-06 | [Choose a reading and prepare a translation](E18-06-translation.md) |
| E18-07 | [Replay entries and compare saved readings](E18-07-replay.md) |
| E18-08 | [Test the browser workflows against the CLI](E18-08-acceptance.md) |
| E18-09 | [Import, edit and run a file in one place](E18-09-simple-run.md) |
| E18-10 | [Read a compiled text as a book](E18-10-read-as-a-book.md) |
