---
id: E14-02
title: "Distinguish ownership and kinship in Plato"
type: issue
epic: E14
priority: 2
requirements: [R3, R5, R6, R7]
depends_on: [E14-01]
---

# E14-02 · Distinguish ownership and kinship in Plato

## Goal

Show exactly where the argument of Dionysodorus and Ctesippus loses support.

## Tasks

- [x] Fetch [Euthydemus 298d–e](https://classics.mit.edu/Plato/euthydemus.html). Record translator, URL, canonical locator, speakers and exact spans for the two checks. Verify the slices.
- [x] Identify the intermediate inference and disputed conclusion from the exchange. Declare typed subjects and separate senses for ownership and kinship. Document the possessive and any editorial additions.
- [x] Prepare independent reference evidence and run the linked moves through the E13 pipeline. Keep source, reconstruction and expectations separate.

## Acceptance criteria

- The intermediate derivation identifies its cited grounds. A checked countermodel preserves the intermediate result and the relevant relations while falsifying the disputed conclusion.
- The report lets a reader inspect both uses of the possessive. Investigate any discrepancy with the expected split against the words and the interpretation.

## Notes

Do not encode the disputed inference as a definition. A vocabulary error alone would not establish a countermodel.

- The run is `YourFather.hn` in [`fixtures/euthydemus/`](../../../fixtures/euthydemus/README.md), whose README has the reading of each phrase. `tests/euthydemus.rs` checks it.
- Both results are as expected: a derivation, then a countermodel. The argument loses its support at "ergo".
- No rule, checker or compiler change was needed. The run enables the eight rules that E14-01 had.
- Decided: `Owns` and `FatherOf` are separate primitives over one type, and nothing connects them. The disputed step is a claim with a countermodel, so it is neither a definition nor an error in the vocabulary.
- Decided: the disputed step cites both premises as well as the intermediate result, so the countermodel must keep all three true.
- Decided: "the puppies are your brothers" is left out. It is a further conclusion from the disputed one.
- **For the review in E14-05.** Aristotle blames this argument on accident and denies that the possessive has several meanings (*Sophistical Refutations* 24). The two relations do not decide that. On the reading "a father who is yours", the last step follows, but says nothing about kinship.
- The archive prints no Stephanus numbers, so the section letters come from the Greek text in the Perseus library.
