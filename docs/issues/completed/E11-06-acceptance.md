---
id: E11-06
title: "Reproduce the reader walkthrough offline"
type: issue
epic: E11
priority: 7
requirements: [R4, R7]
depends_on: [E11-02, E11-05, E11-08]
---

# E11-06 · Reproduce the reader walkthrough offline

## Goal

Give another reader a reproducible route from words to assessment and from a changed proof to its grounds. Record where the reports made that difficult.

## Tasks

- [x] Write `docs/demo/E11.md` and link it from the README. Separate preparing the saved reports from opening them. Use the [E5 translations](../../demo/E5.md) and the [E9 commands](../../demo/E9.md) for the *Ethics*.
- [x] Walk through a marked leap, an uncertainty, opaque text and multiple warrants. Follow P15 to P4, return to the P11 alternatives and switch readings at P15.
- [x] Exercise the documented reader actions offline. Check displayed results and evidence against the reports. Map every [epic acceptance case](E11-reader.md#acceptance-tests) to named tests and any manual checks in Notes.
- [x] Record concrete examples for [E4](../pending/E4-report-and-acceptance.md) in the walkthrough. For each difficult question, give the report, fields or links followed, and what remained ambiguous or unavailable. Direct questions about inference scope to [E12](../pending/E12-narration-review.md).
- [x] Compare the Aristotle pair on one page using E11-08 and inspect Plato's disputed inference. Check the displayed evidence against E14's machine-readable reports.

## Acceptance criteria

- The reader can reproduce the change from the existence premise and identify the distinct senses in the dog passage without running Lean again.

- After setup, a reader can repeat the walkthrough without a network connection, model or JSON queries. Every documented selection leads to the stated words, outcome and grounds.
- One documented offline test command checks the examples and catches a broken evidence link or an incorrect displayed result. The original reports remain unchanged.
- The review distinguishes information already present but hard to find from information the report does not supply. It proposes no change to the meaning of a move.
- `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass.

## Notes

Follow the [E5 acceptance review](E5-06-acceptance.md). Include how the reader distinguished an alternative from a required premise and what evidence was needed to explain a changed justification.

- The walkthrough is [`docs/demo/E11.md`](../../demo/E11.md), and the offline command is `cargo test --offline --test e11_acceptance`. `src/` is unchanged.
- Decided: the walkthrough's tables are what the test follows. Each row names a link, and the test takes it from the place that the row before reached, then looks for the quoted words there. So a step that no longer works fails the test (AS-12).
- The test runs the documented commands. `view` runs in a directory with only the saved reports and an empty `PATH`, so it can use neither Lean nor the modules. The reports are compared byte for byte before and after.
- **Alternative or required premise.** At P14 the entries under **Required premises** are all needed, and the facts inside one entry are alternatives. `P11_dem1_directly` satisfies its entry, so the other two proofs of P11 hold nothing up. `rests_on` alone suggests that they do.
- **Explaining a changed justification.** The outcome of P15 is the same twice. It took the claims waited for on each side, the changed support in P14 and the lost assumption at P11.
- The review is in [the walkthrough](../../demo/E11.md#7-what-was-hard-to-find): five questions whose answer is in the reports but hard to find, four that the reports do not answer, and three about scope for E12.
- Manual checks on 23 December 2026, on macOS. The documented commands ran with network access blocked by `sandbox-exec`. Then a script made headless Chrome, without network access, click through all 49 steps, with its own Back button. Every step showed the quoted words, and the place selected was in view. The three Lean reports were identical to those of the full E14 replay.
- Every case in the epic:

| Case in the epic | Evidence |
| - | - |
| Open a report | `the_leap_can_be_selected_in_the_narration`, `the_claim_can_be_selected_in_the_reconstruction` and `a_syntax_error_is_shown_without_an_assessment` in `tests/view.rs` |
| Inspect a move | `a_marked_leap_and_a_licensed_move_show_their_evidence`, `doubts_and_warnings_stay_with_their_atoms`, `a_move_with_two_warrants_is_one_item` and `opaque_words_explain_an_indeterminate_move` in `tests/view.rs`. Section 3 of the walkthrough. |
| Inspect a claim | `a_claim_shows_its_words_and_the_principles_behind_its_warrant` and `a_proposition_leads_to_its_demonstrations_and_has_no_verdict` in `tests/view.rs`. Section 3. |
| Inspect a Lean result | `existence_can_be_followed_to_the_verified_claim` and `without_existence_one_thing_shows_the_leap` in `tests/view_verified.rs`, and `the_page_leads_from_the_broken_step_to_an_independent_proof` in `tests/broken_steps.rs`. Section 6 for the first two. |
| Follow a proof | `a_part_of_p15_is_followed_to_p4_and_back_to_the_alternatives` in `tests/view.rs`. Section 4. |
| Switch readings | `a_replaced_principle_is_found_behind_the_same_verdict` and `a_changed_ground_of_p15_is_followed_to_the_principle` in `tests/view.rs`. Section 5. |
| Compare Lean runs | `existence_is_added_to_a_fixed_question_and_premise` in `tests/view_verdicts.rs`. Section 6. |
| Replay offline | `every_documented_selection_leads_to_what_the_page_says`, `the_pages_agree_with_the_reports`, `a_broken_link_and_a_wrong_result_are_caught` and `the_review_describes_the_reports` in `tests/e11_acceptance.rs`. Section 7 and the manual checks above. |
