---
id: E10-07
title: "Verify E10 through the CLI"
type: issue
epic: E10
priority: 7
requirements: [R1, R2, R4]
depends_on: [E10-06]
---

# E10-07 · Verify E10 through the CLI

## Goal

Give a contributor a reproducible demonstration of adding a corpus and changing its readings with one existing binary.

## Tasks

- [ ] Run the built CLI against the ship modules and shared library offline. Change a selection in a temporary copy of a reading and rerun without rebuilding or changing the work.
- [ ] Record commands and checked results in `docs/demo/E10.md` and link it from the README. Follow one move with two warrants and one identity claim through a later use. Link the comparison with the *Ethics*.
- [ ] Map each [epic acceptance case](E10-library.md#acceptance-tests) to named tests in Notes. Identify the saved examples and expected evidence for [E4](E4-report-and-acceptance.md).

## Acceptance criteria

- One build reproduces both readings, the controls and the comparison. Repeating a run gives byte-identical output. Editing only the selection produces the predicted change in support with the source intact.
- Tests verify the documented outcomes and grounds, including the inverse, transitivity and non-substitution controls. A reader can find each shared declaration and follow its use in each work.
- The E7 narration, E8 controls and E9 proof comparisons still pass. `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass.

## Notes

Follow the [E9 acceptance review](../completed/E9-10-acceptance.md). Keep the contributor's inputs entirely in `.hn`. Source records, tests and saved output document and verify the example.
