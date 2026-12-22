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

- [x] Map the [epic acceptance tests](E9-ethics.md#acceptance-tests) to named tests in Notes. Exercise the built binary against the saved work, both readings, the cycle controls and the generated chain.
- [x] Record the commands and checked results in `docs/demo/E9.md` and link it from the README. Walk back from P15, inspect the alternatives at P11 and show an upstream change through a downstream application.
- [x] Summarise the evidence for distinct treatments of sameness, causation and existence. Record unresolved questions with locators and identify candidates for E10 to test against a second corpus.

## Acceptance criteria

- From one build, a reader can reproduce the walkthrough offline. Tests check the documented results, the coverage of all fifteen propositions and the expected differences without requiring every proof to verify.
- Examples distinguish verified, conditional, indeterminate and leap outcomes from invalid evidence. Every supported step replays with the same grounds on a second run.
- The E8 P1 controls and existing narration reports still pass. `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass.

## Notes

Follow the [E3 acceptance review](E3-06-acceptance.md). Keep the walkthrough short and point to the saved reports or reproduction commands for the full evidence. Leave promotion of shared definitions to E10.

- The walkthrough is [`docs/demo/E9.md`](../../demo/E9.md), and the review is [`docs/accounts.md`](../../accounts.md). The new tests are in `tests/e9_acceptance.rs`. `src/` is unchanged.
- Every case in the epic, with tests that run the built binary unless marked:

| Case in the epic | Test |
| - | - |
| Text, locator and cited grounds of each proposition | `the_record_is_complete` and `grounds_can_be_followed_offline` in `tests/ethics_source.rs` (these read the saved record), `printed_grounds_match_the_source_record` in `tests/ethics_substance.rs`, `tests/ethics_existence.rs` and `tests/ethics_unity.rs` |
| Checked dependencies, commitments and gaps | `each_claim_has_its_expected_outcome_grounds_and_gaps` and `both_runs_cover_the_whole_source_record` in `tests/ethics_unity.rs`, `the_demo_covers_every_demonstration_of_all_fifteen_propositions` |
| Offline replay of every supported step | `every_outcome_in_the_demo_is_current` runs each entry twice, `every_link_resolves_and_every_summary_matches_its_routes` in `tests/proof_paths.rs` |
| Unsupported forms | `the_proofs_of_p11_stop_where_their_method_is_missing` in `tests/ethics_existence.rs`, `what_cannot_be_expressed_keeps_its_source_and_its_own_reason` in `tests/demonstrations.rs` |
| Upstream change, conditional paths included | `every_affected_route_is_found_and_no_other` and `a_change_in_p11_reaches_p15_through_conditional_claims` in `tests/compare.rs`, `the_demo_lists_exactly_the_claims_that_change` |
| Alternative demonstrations | `support_for_one_proof_of_p11_never_completes_another` in `tests/ethics_existence.rs`, `losing_one_of_two_warrants_is_followed_without_a_change_of_verdict` in `tests/compare.rs` |
| Chain of hundreds of files | `the_last_claim_is_verified_and_traced_to_the_first` and `losing_the_root_is_followed_to_the_end_of_the_chain` in `tests/long_chain.rs` |
| Circular evidence | `independent_claims_are_assessed_as_in_the_acyclic_control` and `mutual_claims_support_each_other_in_neither_direction` in `tests/circular_evidence.rs`, `a_cycle_deep_in_the_chain_is_named_and_contained` in `tests/long_chain.rs` |
| E8 controls for P1 | `definitions_alone_then_priority_then_removal_and_reversal`, `switching_the_import_changes_the_required_support` and `unresolved_prior_claim_remains_visible_across_files` in `tests/reconstructions.rs` |

- `the_recorded_demo_matches_real_output` runs each command of the walkthrough, except the one that runs `tests/long_chain.rs`. An issue that changes the report must update the page too (AS-12).
- Decided: the evidence for each distinction is a principle whose removal changes the outcome of a claim. `each_distinction_in_the_review_carries_weight` removes the eleven principles one at a time. This shows that the reconstruction uses the link, not that Spinoza kept the notions apart.
- Decided: move nothing to `library/`. The candidates for E10 are listed in the review.
