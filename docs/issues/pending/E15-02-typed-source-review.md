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

- [ ] Provide a separate source check for typed modules against explicitly supplied local editions. Check exact spans, quotes and edition references across imports. Report missing evidence on textual assertions and claims.
- [ ] Exercise a bad offset, a wrong edition, a missing passage and a correct quote attached to a reversed relation.
- [ ] Extend the [review guide](../../translation-review.md) to cover speaker, direction of support, modality, competing senses, editorial assumptions and additions to the cited grounds.

## Acceptance criteria

- A bad quotation is located by declaration and span. No remote edition is fetched. A missing file is distinguishable from a passage mismatch.
- The reversed relation passes the quotation check and is caught in the worked fidelity review. Editorial commitments are plainly labelled. Neither check changes a Lean verdict.

## Notes

Keep AS-40's distinction between checking text and judging meaning. The typed source review is independent of `verify`.
