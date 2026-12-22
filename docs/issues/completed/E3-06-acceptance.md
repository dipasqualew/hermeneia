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

- [x] Map each [E3 acceptance case](E3-hermeneutic-model.md#acceptance-tests) to a named test in Notes. Reuse the E1, E2, E7 and E8 tests and add missing cases through the built binary.
- [x] Save the participant mismatch, opposing claims and vocabulary warning cases as reusable fixtures for E4. Check the atoms and evidence as well as the classifications.
- [x] Record offline commands and results in `docs/demo/E3.md` and link from the README. Walk from `list` and `show` to a compiled warrant, then disable its rule and explain the result.

## Acceptance criteria

- Replacing Eurydice only in A2 with Persephone leaves a valid two-argument predicate. A1 → A2 gives one leap naming `orpheus` v1 and no vocabulary warning.
- Under `orpheus` v1, `loses_again(Orpheus, Eurydice)` followed by its `not(…)` form preserves both claims and gives one leap. No implicit contradiction or plain rule fires (FL-2).
- Two file readings with the same ID and different versions can be inspected and compiled separately. Matching headers succeed, crossed versions give `H001` with no assessments, and disabling a rule does not change the version.
- The demo reproduces offline, every epic case has a passing test, and `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass.

## Notes

Compare the selected reading with the report for both the reference and control. Keep the current narrative rule language. The opposing pair tests FL-2 without adding support for negated rule patterns.

- The new tests are in `tests/e3_acceptance.rs`. Every case below runs the built binary:

| Case in the epic | Test |
| - | - |
| Unrecognised but grammatical expression | `unfamiliar_terms_give_warnings_and_every_atom_survives` |
| Wrong arity | The same test, and `every_wrapper_is_looked_through_and_still_blocks_a_rule` and `declaring_the_matching_signature_clears_the_warning` (one atom) in `tests/vocabulary_warnings.rs` |
| Participant mismatch | `a_participant_mismatch_is_a_leap_without_a_warning` |
| Overlapping warrants | `two_warrants_for_one_move_keep_their_own_grounds`. Duplicate names: `a_faulty_rule_is_an_error_that_disabling_it_does_not_hide` and `enabled_rules_from_two_modules_cannot_share_a_name` in `tests/readings.rs` |
| Opposing claims | `opposing_claims_both_survive_and_give_one_leap` |
| Invalid hermeneutic | `a_faulty_rule_is_an_error_that_disabling_it_does_not_hide` in `tests/readings.rs` |
| Version traceability | `two_versions_of_a_reading_are_inspected_and_compiled_separately`, and `every_licensed_relationship_names_exactly_one_active_rule` in `tests/reading_description.rs` |
| Catalogue | `the_built_in_reading_is_listed_anywhere`, `a_directory_adds_its_readings_but_not_its_story_or_narration` and `readings_that_share_an_id_or_version_stay_separately_selectable` in `tests/catalogue.rs` |
| `show orpheus` | `the_guide_has_the_text_that_is_printed` and `json_is_the_hermeneutic_of_the_report` (reference and control) in `tests/show.rs` |
| Same condition | `motive_explains_one_condition_twice` in `tests/show.rs`, and `two_warrants_for_one_move_keep_their_own_grounds` |

- The fixtures for E4 are `participant-mismatch`, `opposing-claims` and `unfamiliar-terms`, each with a passage, a narration and a golden report. `reading-versions` has two versions of a new reading, `song`, with one golden report each.
- In `participant-mismatch` the quotation changes along with A2 ("He lost Persephone again."), so that the narration stays faithful to its passage.
- `the_recorded_demo_matches_real_output` runs every command in `docs/demo/E3.md`, so an issue that changes the report must update that page too, as for E1 (AS-12).
