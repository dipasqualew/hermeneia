---
id: E5-03
title: "Review the translation against the passage"
type: issue
epic: E5
priority: 3
requirements: [R3]
depends_on: [E5-02]
---

# E5-03 · Review the translation against the passage

## Goal

Help a reviewer identify both inaccurate quotations and faithful quotations attached to claims the passage never makes.

## Tasks

- [x] Provide a documented checklist or `check-translation` command. Identify missing evidence, quotations absent from the passage, incorrect spans and markers missing from the quoted words by atom ID.
- [x] Check supplied [source spans](../../language.md#source-spans) against the exact passage, counting Unicode scalar values from zero with an exclusive end. Include repeated text, a non-ASCII character and an out-of-range span. Allow quotations without spans.
- [x] Give reviewers a format for `review.md`. Check omissions, segmentation, referents, speaker, negation, modality, inference markers, uncertainties and invented premises. For a reconstruction, distinguish cited words from editorial assumptions and supplied steps.
- [x] Apply the procedure to a passage from [E5-01](../../demo/reference-passages.md) and to controls with a bad quotation, missing evidence and an invented assertion that compiles with a genuine quotation.

## Acceptance criteria

- A second reviewer can reproduce each source check and locate each defect. An exact quotation at a different occurrence cannot excuse an incorrect supplied span.
- The invented assertion compiles and passes the quotation check. The human review names the unsupported claim, cites the relevant words and explains the discrepancy.
- The review distinguishes the original reply, repairs and remaining doubts. The compiler report remains independently reproducible and its classifications are unchanged by the review.

## Notes

For example, Job's blessing can be quoted accurately while adding a reason the verse leaves open. [The paired readings](../../../fixtures/job/README.md) show where that reason enters. The reference test uses consecutive excerpts separated by one character. A general review must also allow gaps and overlapping quotations.

- The command is `check-translation PROGRAM.hn --passage PASSAGE.txt`. [Reviewing a translation](../../translation-review.md) has its codes, the human checklist and the format for `review.md`. It is separate from `compile` (AS-40).
- [The controls](../../../fixtures/translation-review/README.md) use the Job passage, and a short passage written for the span cases. [The worked review](../../../fixtures/translation-review/review.md) covers the invented reason. The controls were written by hand, so no model reply has been reviewed yet. That is E5-04.
- A span that selects an identical phrase at the wrong occurrence passes, because the text is the same. `occurrences` lists every place, and the checklist asks the reviewer to confirm the right one.
- Words that no atom quotes are not reported. Omissions are left to the reviewer.
- `tests/check_translation.rs` replays the controls and shows that the invented reason gives the same relationships as the reviewed program under Parallel.
