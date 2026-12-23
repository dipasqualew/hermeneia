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

- [x] Locate and verify the other three exact spans in the E13 edition. Explain term order, negation, quantifiers and the modern reading.
- [x] Review or write independent references for universal negative, particular affirmative and particular negative conversion.
- [x] Add the three reconstructions, reusing declarations. Extend and justify only the rules the corpus needs. Run all five through the compiler.

## Acceptance criteria

- Universal negative and particular affirmative have checked derivations. A model satisfies the particular negative premise and falsifies its converse.
- The E13 pair still differs only by the existence commitment. Explain any unexpected result by examining the source and formalisation before changing expectations.

## Notes

Keep each source span, expected result and reference independent of compiler output.

- The runs are `UniversalNegative.hn`, `ParticularAffirmative.hn` and `ParticularNegative.hn` in [`fixtures/aristotle/`](../../../fixtures/aristotle/README.md), whose README has the reading of each. The page of the edition was fetched again and its checksum still matches `source.json`.
- All five results are as expected. The files of the E13 pair are unchanged, and so are its reports.
- **Rules added.** `andElimLeft`, `andElimRight` and `notIntro`, each with its case in the soundness proof ([decision 002](../../decisions/002-lean-derivability.md#the-fragment-as-implemented)). They are what Aristotle's own argument at 25a15–17 uses.
- Decided: "no B is A" is `not some x, B(x) and A(x)`. As `every x, B(x) implies not A(x)` it would need rules for introducing `every` and `implies`. The reference proves that the two are true in the same models.
- Decided: the particular affirmative is derived directly. Aristotle goes through the universal negative, which would need a rule from ¬¬φ to φ that no result depends on.
- Decided: three runs instead of one, because the premises "no B is A" and "some B is A" contradict each other. All three enable the same eight rules.
- Aristotle denies the particular negative conversion, so its claim is a move that the text considers and rejects. A note on the claim says so, because the report calls it a leap.
