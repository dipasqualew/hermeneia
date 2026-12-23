---
id: E15-04
title: "Replay a reviewed translation and measure the work"
type: issue
epic: E15
priority: 4
requirements: [R3, R4, R5, R7]
depends_on: [E15-03]
---

# E15-04 · Replay a reviewed translation and measure the work

## Goal

Let another reader reproduce the Epictetus experiment and see how much of the reconstruction the writer had to supply.

## Tasks

- [ ] Document the passage-to-reader workflow in `docs/demo/E15.md`. Link it from the README and provide one offline test command for the saved exchange.
- [ ] Record first-attempt source checks, resolution and verification separately from reviewed results. Count fixes by kind and identify proof steps and commitments supplied by the reviewer.
- [ ] Change one quotation and one proof step in temporary copies. Check that the source and proof diagnostics identify different faults.

## Acceptance criteria

- After setup the command reproduces both reviewed results, their grounds and the reader comparison without model access. E5 and E14 still replay.
- A reader can distinguish model output, reviewer work and compiler findings, including rejected or unresolved evidence. The review format is reusable by E16.

## Notes

Only saved inputs and checker results are reproducible. A new model exchange can differ.
