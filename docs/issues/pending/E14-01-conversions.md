---
id: E14-01
title: "Complete the Aristotle conversions"
type: issue
epic: E14
priority: 1
requirements: [R3, R5, R7]
depends_on: [E13-04]
---

# E14-01 · Complete the Aristotle conversions

## Goal

Exercise the same proof checker on all five conversions in the opening of Prior Analytics I.2.

## Tasks

- [ ] Locate and verify the other three exact spans in the E13 edition. Explain term order, negation, quantifiers and the modern reading.
- [ ] Review or write independent references for universal negative, particular affirmative and particular negative conversion.
- [ ] Add the three reconstructions, reusing declarations. Extend and justify only the rules the corpus needs. Run all five through the compiler.

## Acceptance criteria

- Universal negative and particular affirmative have checked derivations. A model satisfies the particular negative premise and falsifies its converse.
- The E13 pair still differs only by the existence commitment. Explain any unexpected result by examining the source and formalisation before changing expectations.

## Notes

Keep each source span, expected result and reference independent of compiler output.
