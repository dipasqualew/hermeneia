---
id: E15-02
title: "Check typed quotations and review interpretation"
type: issue
epic: E15
priority: 2
requirements: [R3, R6, R7]
depends_on: [E15-01]
---

# E15-02 · Check typed quotations and review interpretation

## Goal

Catch a quotation error even in a formally valid reconstruction, and help a reviewer catch a misleading formula with an accurate quotation.

## Tasks

- [x] Provide a separate source check for typed modules against explicitly supplied local editions. Check exact spans, quotes and edition references across imports. Report missing evidence on textual assertions and claims.
- [x] Exercise a bad offset, a wrong edition, a missing passage and a correct quote attached to a reversed relation.
- [x] Extend the [review guide](../../translation-review.md) to cover speaker, direction of support, modality, competing senses, editorial assumptions and additions to the cited grounds.

## Acceptance criteria

- A bad quotation is located by declaration and span. No remote edition is fetched. A missing file is distinguishable from a passage mismatch.
- The reversed relation passes the quotation check and is caught in the worked fidelity review. Editorial commitments are plainly labelled. Neither check changes a Lean verdict.

## Notes

Keep AS-40's distinction between checking text and judging meaning. The typed source review is independent of `verify`.

- `hermeneia check-sources ENTRY.hn --edition NAME=PASSAGE.txt... [-I LIBRARY]` is the check ([AS-62](../../assumptions.md)). It shares its comparison and the codes `T001` to `T004` with `check-translation`. `T006` and `T007` say that there was no text to compare with.
- **More than the task asked.** It settles only imports and editions, so it also works on modules that `resolve` refuses. E15-04 can then record the source check of a first attempt that does not resolve. A syntax error still stops it. `T002` names another supplied edition that has the words.
- **Not checked:** locators, and whether the local file is the published text. The report repeats the file names it was given.
- [The controls](../../../fixtures/typed-review/README.md) put the faults in an imported module, and the claim they concern is still `verified`. In [the worked review](../../../fixtures/typed-review/review.md), “every B is A” is written as `A(x) implies B(x)`. The source check passes and the claim is `verified`. Only the review finds it.
- [The review guide](../../translation-review.md#4-reviewing-typed-modules) has the questions for typed modules and the changes to the review format. E15-03 is its first use on a model's reply.
- The packet of E15-01 now mentions the command at its end.
- Tests are in `tests/check_sources.rs`.
