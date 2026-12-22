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

- [x] Discover every fixture under `fixtures/translations/`. Check the required files and replay the recorded reading, import paths and control settings through the built CLI. Require both the reference and unseen cases.
- [x] Compare each `compile` report with `report.json` byte for byte. Replay the reconstruction with and without the proposal and check the saved outcomes and grounds. Exercise a missing input and a changed expectation in temporary copies.
- [x] Write `docs/demo/E5.md` and link it from the README. Separate instructions for a new chat from offline replay. Show the original reply, one review decision and its effect on the saved result.
- [x] Map each [epic acceptance case](E5-llm-translation.md#acceptance-tests) to named tests or specific human review evidence in Notes. Point E11 to the reviewed passages and E6 to the replay command.

## Acceptance criteria

- One offline test command after building reproduces every saved report without credentials, a network connection or a model. Missing or changed evidence required for replay fails with the fixture and file identified.
- The walkthrough reproduces the documented results. A reader can distinguish what compiled on the first attempt, what a person repaired and what remains uncertain.
- The packet snapshot tests the current generator. Replaying an older exchange leaves its original packet and response intact.
- The reference passage comparisons still pass. `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass.

## Notes

Follow [E10's acceptance review](E10-07-acceptance.md). Automated replay verifies the saved results. The human judgement of fidelity stays with the passage and reply.

- The walkthrough is [`docs/demo/E5.md`](../../demo/E5.md), and the new tests are in `tests/e5_acceptance.rs`. `src/` is unchanged. The offline command is `cargo test --offline --test e5_acceptance`.
- Decided: the test runs the commands recorded in each `edits.md`, not a second list of its own. Each command with a saved report now ends in `| diff $d/REPORT.json -`, so a reader who pastes the block makes the same comparison. A `.json` file that no command is compared with fails the test.
- A changed input shows up as a report that differs, so the failure names the report and the command that produced it. A missing import is named in the compiler's message.
- The packet and the reply are required but not compared with anything during a replay. `tests/model_handoff.rs` checks that the saved programs are the code blocks of the reply.
- Neither exchange needed a repair, so the walkthrough says that they do not show one and links the worked review from E5-03.
- Every case in the epic:

| Case in the epic | Evidence |
| - | - |
| Packet is complete | `the_packet_is_the_one_recorded`, `the_packet_agrees_with_show_and_repeats_exactly` and `the_grammar_is_the_one_documented` in `tests/packet.rs` |
| Evidence and limits | `the_worked_programs_compile_as_described` in `tests/packet.rs` |
| Separate judgements | `each_control_locates_its_defects_by_atom` and `an_invented_reason_passes_and_compiles` in `tests/check_translation.rs`. A person finds the invented claim in [the worked review](../../../fixtures/translation-review/review.md). |
| Reference handoff | `the_saved_files_are_the_models_words` and `the_narration_agrees_with_the_reference` in `tests/model_handoff.rs`. The differences are explained in [`edits.md`](../../../fixtures/translations/backward-glance/edits.md#compared-with-the-reference). |
| Proposed additions stay optional | `only_the_enabled_proposal_closes_the_gap` and `neither_a_citation_nor_an_import_closes_the_gap` in `tests/model_handoff.rs` |
| Unseen prose | `the_unseen_passage_replays_with_its_leaps` in `tests/model_handoff.rs`. Source mapping, invented premises and repairs are in [the review](../../../fixtures/translations/encheiridion/review.md). |
| No model on recompile | `every_saved_translation_replays_offline`, `missing_or_changed_evidence_is_named` and `the_recorded_settings_are_the_ones_replayed` in `tests/e5_acceptance.rs` |
