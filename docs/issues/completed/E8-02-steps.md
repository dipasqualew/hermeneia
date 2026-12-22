---
id: E8-02
title: "Check explicit steps and report the Ethics example"
type: issue
epic: E8
priority: 2
requirements: [R1, R2, R4]
depends_on: [E8-01]
---

# E8-02 · Check explicit steps and report the Ethics example

## Goal

Compare reconstructions of one saved proposition offline.

## Tasks

- [x] Check unfolding, joint premises and applications of enabled assumptions and prior results.
- [x] Expose alternative paths, gaps and conditional results in deterministic CLI JSON.
- [x] Write the standard definition, work and readings. Test all four runs and swap the imported principle.

## Acceptance criteria

The four observations in E8 are reproducible. A later claim relying on a gap stays conditional. Diagnostics distinguish incomplete assessment. The kernel contains no author-specific logic.

## Notes

See [decision 001](../../decisions/001-reconstructions.md).

Use a finite list of explicit steps. A wildcard application checks every enabled assumption against one ordered tuple. A named application also accepts an earlier claim. Each fact links to alternative supports for each input, avoiding duplication across proof paths. Earlier claims are checked again under the entry reading. All five CLI tests in `tests/reconstructions.rs` pass, including a replacement principle requiring an extra premise.
