---
id: E14-05
title: "Replay and review the complete corpus"
type: issue
epic: E14
priority: 5
requirements: [R3, R4, R5, R6, R7]
depends_on: [E14-04]
---

# E14-05 · Replay and review the complete corpus

## Goal

Let another reader reproduce the full milestone from saved reconstructions after setup.

## Tasks

- [ ] Provide one documented offline command from `.hn` through pinned Lean to human-readable and machine-readable reports. Retain inspectable obligations and source maps.
- [ ] Run all seven cases against independent references. Edit a premise and a cited rule separately using the same Rust binary. Check that outcomes change and revert as expected.
- [ ] Run the existing tests, formatting and lint checks. Record any migration, including how to replay Orpheus and Spinoza.
- [ ] Write the milestone review with changed files, commands, results by source passage, limitations and historical or philosophical decisions requiring review.

## Acceptance criteria

- One replay yields five Aristotle and two Plato results. Compare against the expected four derivations and three countermodels, resolving or documenting every discrepancy.
- No reference answers, network, LLM or Rust rebuild are required to assess edited programs. Both report formats agree on the evidence and failures.

## Notes

This completes the classical milestone. Reader improvements, a final schema and wider research questions remain separate work.
