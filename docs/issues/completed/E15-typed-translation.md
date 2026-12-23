---
id: E15
title: "From prose to a reviewed Lean reconstruction"
type: epic
priority: 12
requirements: [R3, R4, R5, R6, R7]
depends_on: [E5, E11, E14]
---

# E15 · From prose to a reviewed Lean reconstruction

## User outcome

A reader gives a passage and a selected logic to a model, reviews the resulting typed `.hn` files, and can see how a proposed extra premise changes what follows.

## Requirements covered

R3 extends the model handoff to typed modules. R4–R7 keep the words, senses, grounds, checked evidence and reviewer edits inspectable.

## Dependencies

E5 supplies the translation record, E11 the offline comparisons and E14 the classical checker and vocabulary.

## Acceptance tests

- A generated packet teaches only the selected rules and available vocabulary. The narration workflow still replays.
- A source check catches a false quotation. Human review catches a false interpretation that passes that check.
- One real exchange about Epictetus yields two reviewed runs. Preserve the first attempt, including failures, and measure the changes needed to produce both runs.
- One offline command replays the saved results and exposes the editorial premise in the reader.

## Exclusions

Model API integration, automatic selection of a reading, automatic repair, general proof search and countermodel discovery by the compiler.

## Open questions

None. Which part of the work still falls to a person? [The walkthrough](../../demo/E15.md#6-what-still-falls-to-a-person) answers for one known passage: choosing the question and its grounds, judging an added premise, and saying what a formula loses. E16 asks it of unfamiliar ones.

## Issues

| ID | Title |
| - | - |
| E15-01 | [Generate a packet for typed reconstructions](E15-01-typed-packet.md) |
| E15-02 | [Check typed quotations and review interpretation](E15-02-typed-source-review.md) |
| E15-03 | [Reconstruct Epictetus with and without an added premise](E15-03-epictetus.md) |
| E15-04 | [Replay a reviewed translation and measure the work](E15-04-typed-replay.md) |
