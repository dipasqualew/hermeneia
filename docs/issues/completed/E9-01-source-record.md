---
id: E9-01
title: "Record the text and cited grounds of P1–P15"
type: issue
epic: E9
priority: 1
requirements: [R1, R4]
depends_on: [E8, E3]
---

# E9-01 · Record the text and cited grounds of P1–P15

## Goal

Let a reader check the text and citations offline, including passages that resist formalisation.

## Tasks

- [x] Under `fixtures/ethics/`, record the edition, translator and revision of [Part I](https://en.wikisource.org/wiki/Ethics_(Spinoza)/Part_1) used for the quotations. Check the existing P1, D3 and D5 excerpts against it.
- [x] Index P1–P15 in order. Save the statements and relevant proof text with locators for individual demonstrations, corollaries and notes used as grounds. Include the definitions and axioms they cite.
- [x] Record the citations as printed and their destinations. Flag uncertain references and suggested corrections separately. Add a coverage test for missing or duplicate locators and broken links.

## Acceptance criteria

- All fifteen statements can be recovered from the saved text. Each demonstration has its own locator and list of citations, including an explicit empty list where appropriate.
- P1 leads to D3 and D5. P7 leads to the corollary of P6. P11 has three separately addressable proofs. A reader can find the text of each without fetching the edition.
- The coverage test detects a missing proposition, a duplicate demonstration and an unaccounted-for reference. No citation supplies a checked step.

## Notes

Use the edition linked by [decision 001](../../decisions/001-reconstructions.md) and document any discrepancy with E8. A source locator must survive edits to the `.hn` file (AS-29).

- The record is in [`fixtures/ethics/source/`](../../../fixtures/ethics/source/README.md): the text in `part-1.txt`, the citations in `citations.json`. The tests are in `tests/ethics_source.rs`.
- Decided: save all of P1–P15 with every note, and all the definitions and axioms, not only those cited. Nobody then has to judge which notes count as grounds.
- Decided: the locators are those of the existing `source` lines, extended with `dem`, `C`, `n` and `exp` (AS-29).
- Decided: divide the corollary of P6 into its statement and two demonstrations. The edition prints one paragraph, but E9-03 needs the alternative argument on its own.
- P9 has no demonstration in this edition. The record says so explicitly. Its statement cites D4.
- Decided: compare the references with the Latin on Wikisource and keep the differences in `flags`, apart from the citations as printed. Two references look wrong: P4 cites A4 where the Latin has D4, and P5 cites D6 where the Latin has A6. P6, P7, P8 and the first proof of P11 each leave out a reference, to P5, D1, P5 and A7. E9-03 and E9-04 should decide which to follow.
- No discrepancy with E8. The quotations of P1, D3 and D5 agree with this revision. Those of D3 and D5 are excerpts.
- The coverage test recognises references by their abbreviations and Roman numerals. It cannot notice a missing reference in plain words, such as "the first part of this proof" in P14.
