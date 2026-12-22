---
id: E9-10
title: "Verify E9 through the CLI"
type: issue
epic: E9
priority: 10
requirements: [R1, R2, R4]
depends_on: [E9-09]
---

# E9-10 · Verify E9 through the CLI

## Goal

Give a reader a reproducible offline walk through the argument and a way to check every E9 acceptance case.

## Tasks

- [ ] Map the [epic acceptance tests](E9-ethics.md#acceptance-tests) to named tests in Notes. Exercise the built binary against the saved work, both readings, the cycle controls and the generated chain.
- [ ] Record the commands and checked results in `docs/demo/E9.md` and link it from the README. Walk back from P15, inspect the alternatives at P11 and show an upstream change through a downstream application.
- [ ] Summarise the evidence for distinct treatments of sameness, causation and existence. Record unresolved questions with locators and identify candidates for E10 to test against a second corpus.

## Acceptance criteria

- From one build, a reader can reproduce the walkthrough offline. Tests check the documented results, the coverage of all fifteen propositions and the expected differences without requiring every proof to verify.
- Examples distinguish verified, conditional, indeterminate and leap outcomes from invalid evidence. Every supported step replays with the same grounds on a second run.
- The E8 P1 controls and existing narration reports still pass. `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass.

## Notes

Follow the [E3 acceptance review](../completed/E3-06-acceptance.md). Keep the walkthrough short and point to the saved reports or reproduction commands for the full evidence. Leave promotion of shared definitions to E10.
