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

- [ ] Write `docs/demo/E11.md` and link it from the README. Separate preparing the saved reports from opening them. Use the [E5 translations](../../demo/E5.md) and the [E9 commands](../../demo/E9.md) for the *Ethics*.
- [ ] Walk through a marked leap, an uncertainty, opaque text and multiple warrants. Follow P15 to P4, return to the P11 alternatives and switch readings at P15.
- [ ] Exercise the documented reader actions offline. Check displayed results and evidence against the reports. Map every [epic acceptance case](E11-reader.md#acceptance-tests) to named tests and any manual checks in Notes.
- [ ] Record concrete examples for [E4](E4-report-and-acceptance.md) in the walkthrough. For each difficult question, give the report, fields or links followed, and what remained ambiguous or unavailable. Direct questions about inference scope to [E12](E12-narration-review.md).
- [ ] Compare the Aristotle pair on one page using E11-08 and inspect Plato's disputed inference. Check the displayed evidence against E14's machine-readable reports.

## Acceptance criteria

- The reader can reproduce the change from the existence premise and identify the distinct senses in the dog passage without running Lean again.

- After setup, a reader can repeat the walkthrough without a network connection, model or JSON queries. Every documented selection leads to the stated words, outcome and grounds.
- One documented offline test command checks the examples and catches a broken evidence link or an incorrect displayed result. The original reports remain unchanged.
- The review distinguishes information already present but hard to find from information the report does not supply. It proposes no change to the meaning of a move.
- `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass.

## Notes

Follow the [E5 acceptance review](../completed/E5-06-acceptance.md). Include how the reader distinguished an alternative from a required premise and what evidence was needed to explain a changed justification.
