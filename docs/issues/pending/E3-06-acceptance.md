---
id: E3-06
title: "Verify E3 through the CLI"
type: issue
epic: E3
priority: 6
requirements: [R1, R2]
depends_on: [E3-02, E3-05]
---

# E3-06 · Verify E3 through the CLI

## Goal

Show how to reproduce a judgement from a saved narration, the selected reading and its control settings.

## Tasks

- [ ] Map each [E3 acceptance case](E3-hermeneutic-model.md#acceptance-tests) to a named test in Notes. Reuse the E1, E2, E7 and E8 tests and add missing cases through the built binary.
- [ ] Save the participant mismatch, opposing claims and vocabulary warning cases as reusable fixtures for E4. Check the atoms and evidence as well as the classifications.
- [ ] Record offline commands and results in `docs/demo/E3.md` and link from the README. Walk from `list` and `show` to a compiled warrant, then disable its rule and explain the result.

## Acceptance criteria

- Replacing Eurydice only in A2 with Persephone leaves a valid two-argument predicate. A1 → A2 gives one leap naming `orpheus` v1 and no vocabulary warning.
- Under `orpheus` v1, `loses_again(Orpheus, Eurydice)` followed by its `not(…)` form preserves both claims and gives one leap. No implicit contradiction or plain rule fires (FL-2).
- Two file readings with the same ID and different versions can be inspected and compiled separately. Matching headers succeed, crossed versions give `H001` with no assessments, and disabling a rule does not change the version.
- The demo reproduces offline, every epic case has a passing test, and `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass.

## Notes

Compare the selected reading with the report for both the reference and control. Keep the current narrative rule language. The opposing pair tests FL-2 without adding support for negated rule patterns.
