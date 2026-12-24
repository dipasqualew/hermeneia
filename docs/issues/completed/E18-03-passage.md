---
id: E18-03
title: "Read the original passage alongside its formalisation"
type: issue
epic: E18
priority: 3
requirements: [R3, R4, R6, R7]
depends_on: [E18-02]
---

# E18-03 · Read the original passage alongside its formalisation

## Goal

Pick a sentence or clause and see exactly what was made of it, including what the translator left out.

## Tasks

- [x] Display the complete local edition in reading order with its attribution. Let me show or hide annotations. Selecting words opens every overlapping atom, premise, claim or vocabulary declaration. Selecting an item highlights all its quotations and opens its actual `.hn` lines.
- [x] Join source checks and reports for the same inputs by edition, spans and stable IDs. Use zero-based Unicode scalar offsets with exclusive ends for the passage. Treat module line and column locations separately.
- [x] Offer a continuous reading with expressions and formulas beside their source clauses in passage order. Show each item's role, locator, interpretation notes, uncertainties and links to the senses used. List editorial additions and other items without source words separately.
- [x] For a quotation without a span, show the occurrences found by the source check. Distinguish a unique match from an explicit span. Surface ambiguity, missing text and mismatches. Keep locator-only references usable without inventing highlights.

## Acceptance criteria

- Select the sentence starting “Then he is a father” in [Jowett](../../../fixtures/euthydemus/passage.txt). Open either of its two claims independently. The brothers clause remains readable and unassigned. Selecting `dog_is_yours` reveals all three quotations, including the earlier “You say that you have a dog.”
- From “ergo, he is your father” reach `FatherOf(the_dog, ctesippus)`, its note, the kinship definition or primitive declaration and the [module](../../../fixtures/euthydemus/Euthydemus.Dog.hn). Returning restores the selection.
- Tests cover overlapping spans, repeated words, multiple editions, an emoji such as 🐕 before a quote and an incorrect span. No ambiguous or defective match silently selects the first occurrence. An uncited sentence receives no verdict.

## Notes

Sentence boundaries help navigation. The source evidence determines the alignment. A quotation for a claim alone cannot locate individual predicates within it. See [E11's open questions](../../demo/E11.md#7-what-was-hard-to-find).

- **Read the passage** runs the chosen report and the source check, and joins them only if they read the same copies of the files. `verify` stays `verify`, and other typed runs use `resolve`. A narration uses `compile` and `check-translation`.
- Clicking takes a sentence, and dragging takes exact words. Both list what quotes them, and the words that nothing quotes.
- An unsettled quotation is underlined wherever it could be, and is never highlighted as settled. That covers a repeated quotation without a span, and one with a wrong span.
- Formulas are shown as their lines in the `.hn` file.
- Left open: `check` names no edition, so its references are listed with their locators and no text. A joined reading is made anew each time, although both its runs are kept.
