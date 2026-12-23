---
id: E11-08
title: "Compare two Lean reports for the same claim"
type: issue
epic: E11
priority: 6
requirements: [R4, R7]
depends_on: [E11-05, E11-07, E14-05]
---

# E11-08 · Compare two Lean reports for the same claim

## Goal

Read the [Aristotle pair](../../demo/E13.md) side by side and find exactly what the writer supplied in each run.

## Tasks

- [ ] Add an offline comparison of two saved `verify` reports to the reader. Keep the existing `check` comparison intact.
- [ ] Match claims by qualified ID. Check the calculus, source, target and meanings available in the reports before treating a pair as the same question. Surface differences or missing information.
- [ ] Show changes in enabled rules, assumed grounds, grounds actually used, attempts and outcomes. Link each side to its quotation, notes, steps or countermodel.
- [ ] Test the Aristotle pair, a change in support with the same verdict, identical inputs, an altered target, mixed checkers and a backend failure.

## Acceptance criteria

- A reader sees that the target and universal premise are fixed, the editor adds `some_B_exists`, and the two runs offer different evidence. Both the witness and the empty B class are reachable.
- An unchanged verdict can have changed support. An unused selection is never credited with a proof. A changed question or absent verdict cannot appear as a successful comparison with no differences.
- One local page uses only saved reports. It neither reruns Lean nor infers a verdict from a failed attempt.

## Notes

E11-05 handles Rust reconstructions. Reuse its navigation. If a report cannot establish equivalence, describe the limit for E4. Do not infer that one edit caused a result when several inputs changed.
