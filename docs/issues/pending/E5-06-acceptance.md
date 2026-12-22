---
id: E5-06
title: "Replay every translation offline"
type: issue
epic: E5
priority: 6
requirements: [R3]
depends_on: [E5-05]
---

# E5-06 · Replay every translation offline

## Goal

Let another person reproduce both reviewed translations and inspect the original exchanges without contacting a model.

## Tasks

- [ ] Discover every fixture under `fixtures/translations/`. Check the required files and replay the recorded reading, import paths and control settings through the built CLI. Require both the reference and unseen cases.
- [ ] Compare each `compile` report with `report.json` byte for byte. Replay the reconstruction with and without the proposal and check the saved outcomes and grounds. Exercise a missing input and a changed expectation in temporary copies.
- [ ] Write `docs/demo/E5.md` and link it from the README. Separate instructions for a new chat from offline replay. Show the original reply, one review decision and its effect on the saved result.
- [ ] Map each [epic acceptance case](E5-llm-translation.md#acceptance-tests) to named tests or specific human review evidence in Notes. Point E11 to the reviewed passages and E6 to the replay command.

## Acceptance criteria

- One offline test command after building reproduces every saved report without credentials, a network connection or a model. Missing or changed evidence required for replay fails with the fixture and file identified.
- The walkthrough reproduces the documented results. A reader can distinguish what compiled on the first attempt, what a person repaired and what remains uncertain.
- The packet snapshot tests the current generator. Replaying an older exchange leaves its original packet and response intact.
- The reference passage comparisons still pass. `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass.

## Notes

Follow [E10's acceptance review](../completed/E10-07-acceptance.md). Automated replay verifies the saved results. The human judgement of fidelity stays with the passage and reply.
