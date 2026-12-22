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

- [x] Run the built CLI against the ship modules and shared library offline. Change a selection in a temporary copy of a reading and rerun without rebuilding or changing the work.
- [x] Record commands and checked results in `docs/demo/E10.md` and link it from the README. Follow one move with two warrants and one identity claim through a later use. Link the comparison with the *Ethics*.
- [x] Map each [epic acceptance case](E10-library.md#acceptance-tests) to named tests in Notes. Identify the saved examples and expected evidence for [E4](../pending/E4-report-and-acceptance.md).

## Acceptance criteria

- One build reproduces both readings, the controls and the comparison. Repeating a run gives byte-identical output. Editing only the selection produces the predicted change in support with the source intact.
- Tests verify the documented outcomes and grounds, including the inverse, transitivity and non-substitution controls. A reader can find each shared declaration and follow its use in each work.
- The E7 narration, E8 controls and E9 proof comparisons still pass. `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass.

## Notes

Follow the [E9 acceptance review](E9-10-acceptance.md). Keep the contributor's inputs entirely in `.hn`. Source records, tests and saved output document and verify the example.

- The walkthrough is [`docs/demo/E10.md`](../../demo/E10.md), and the new tests are in `tests/e10_acceptance.rs`. `src/` is unchanged.
- Every case in the epic, with tests that run the built binary:

| Case in the epic | Test |
| - | - |
| Rival readings | `the_binary_reproduces_every_report` and `the_evidence_and_scope_are_the_same_in_every_report` in `tests/ship_readings.rs`, `each_account_supports_its_own_identity_claim_and_no_denial` in `tests/ship_reuse.rs`, `every_result_in_the_tables_is_current` |
| Names and warrants | `every_control_has_its_documented_outcome` and `a_supplied_equality_transfers_a_fact_only_by_a_selected_principle` in `tests/ship_identity.rs`, `removing_an_explanation_leaves_the_other_and_removing_both_leaves_one_leap` in `tests/ship_readings.rs`, `editing_only_the_selection_changes_only_the_predicted_support` |
| Inverse and transitivity | `every_control_has_its_documented_outcome_under_every_selection`, `every_successful_application_binds_the_right_roles_in_order` and `removing_either_principle_breaks_the_two_step_path` in `tests/ship_parthood.rs` |
| Reuse | `a_later_use_leads_to_the_principle_or_to_the_unresolved_claim`, `removing_either_ground_of_the_name_leaves_the_other_and_reaches_the_later_use` and `narrative_rules_and_formal_principles_vary_independently` in `tests/ship_reuse.rs` |
| Shared library | `each_shared_declaration_has_its_documented_uses_in_both_works`, `both_works_load_the_same_module_and_nothing_else_in_common` and `the_principles_of_one_work_give_no_grounds_to_the_other` in `tests/shared_library.rs`, `each_shared_declaration_can_be_followed_into_both_works` |

- `the_recorded_demo_matches_real_output` runs every command of the walkthrough and runs the compiler twice for each, comparing the output byte for byte. An issue that changes the report must update the page too (AS-12).
- Decided: the walkthrough edits a copy with `sed`, so that the test can make the same edit as a reader. It removes a principle and then, from the original again, a narrative rule. The first changes two claims and no move. The second changes one move and no claim.
- Evidence for E4, by case in [its table](../pending/E4-report-and-acceptance.md#acceptance-tests):

| Case in E4 | Example | Expected evidence |
| - | - | - |
| Multiple warrants | `fixtures/ship/expected.service.report.json` | A9 → A10 has two relationships, with separate rules and kinds and the same bindings and supporting atom. There is no leap beside them. |
| Rule removed | `fixtures/ship/expected.imports-only.report.json`, against the other two | The atoms and scope are identical. A9 → A10 and A13 → A14 are one leap each. |
| Opaque content | A14 → A15 in all three saved reports | `indeterminate`, because A15 is opaque |
| Repeat compilation | Every command in the walkthrough | Two runs give the same bytes. |
| Reconstructions: alternatives | `RepairedKeepsName` in `ServiceAccount` | Two warrants with different `inputs` |
| Reconstructions: transitive commitments | `SailedInRepaired` in `ServiceAccount` and `MaterialAccount` | `rests_on` ends in an assumption in one and in an unresolved claim in the other. |
| Reconstructions: a leap apart from a missing premise | `ShipHasPlank` in `WithTransitivity` and `PartsImportsOnly` | `hermeneutical_leap` with no diagnostic, and `indeterminate` with `missing_premise` |

- The ship has saved reports for `compile` only. Its `check` reports are compared field by field in the tests, so E4 has to generate them from the entry modules to validate them against the schema.
