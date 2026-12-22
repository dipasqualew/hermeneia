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

- [ ] Under `fixtures/ethics/`, record the edition, translator and revision of [Part I](https://en.wikisource.org/wiki/Ethics_(Spinoza)/Part_1) used for the quotations. Check the existing P1, D3 and D5 excerpts against it.
- [ ] Index P1–P15 in order. Save the statements and relevant proof text with locators for individual demonstrations, corollaries and notes used as grounds. Include the definitions and axioms they cite.
- [ ] Record the citations as printed and their destinations. Flag uncertain references and suggested corrections separately. Add a coverage test for missing or duplicate locators and broken links.

## Acceptance criteria

- All fifteen statements can be recovered from the saved text. Each demonstration has its own locator and list of citations, including an explicit empty list where appropriate.
- P1 leads to D3 and D5. P7 leads to the corollary of P6. P11 has three separately addressable proofs. A reader can find the text of each without fetching the edition.
- The coverage test detects a missing proposition, a duplicate demonstration and an unaccounted-for reference. No citation supplies a checked step.

## Notes

Use the edition linked by [decision 001](../../decisions/001-reconstructions.md) and document any discrepancy with E8. A source locator must survive edits to the `.hn` file (AS-29).
