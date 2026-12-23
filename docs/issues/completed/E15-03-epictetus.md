---
id: E15-03
title: "Reconstruct Epictetus with and without an added premise"
type: issue
epic: E15
priority: 3
requirements: [R3, R5, R6, R7]
depends_on: [E15-02]
---

# E15-03 · Reconstruct Epictetus with and without an added premise

## Goal

Take the [saved Epictetus passage](../../../fixtures/translations/encheiridion/passage.txt) from a real model reply to two reviewable Lean judgements.

## Tasks

- [x] Save the typed packet, model and visible settings, unedited turns, extracted files, first-run diagnostics, review, repairs and reasons. Preserve E5's narration separately.
- [x] Read the clause about Socrates as a reason for the earlier conclusion. Discuss the loss in treating “would have” as material implication.
- [x] Hold the quoted conditional, target, senses and rules fixed. Supply a countermodel with the conditional alone and a derivation adding “Death did not seem terrible to Socrates” as an editorial commitment.
- [x] Review the text and compare the saved runs in the reader. Attribute every addition to the model or reviewer.

## Acceptance criteria

- The reader can locate the unstated premise, see why the conditional alone permits a countermodel and follow the proof with it. No extra premise is attributed to Epictetus.
- The review explains why the adjacent narration assesses A3 → A4 while the reconstruction uses A4 to support A3. The first attempt survives even if the reviewer supplied all the evidence.

## Notes

This is a worked control. Its expected answer is known, so it cannot count as an unseen case in E16.

- **The exchange** is in [`fixtures/typed-translations/encheiridion/`](../../../fixtures/typed-translations/encheiridion/review.md) ([AS-63](../../assumptions.md)). It was run once with `claude -p`, as in E5-04. The expectations were written before it, and kept out of the prompt.
- **The first attempt worked.** Every span was right, both entries resolved, and Lean accepted all the evidence. The model supplied the commitment, the derivation and the countermodels.
- **One change in review**, which corrects nothing. The model also cited the last clause of the sentence for the claim about death. The reviewed claim cites the conditional alone, as this issue asks, and the countermodel lost the facts about the opinion. No verdict changed.
- **More than the task asked.** The model also made the opening statement a claim, and showed with countermodels that it does not follow. E5's review reads “for example” as no inference. The reviewed version keeps the model's choice, and the review lists it as a doubt.
- **For a person:** Claude wrote the review, and nobody has confirmed it yet.
- **For E15-04:** there were no failures to preserve, so the controls with a changed quotation and proof step have to supply them. The reports are saved beside the modules, and an issue that changes the report must re-record them.
- Tests are in `tests/typed_translation.rs`.
