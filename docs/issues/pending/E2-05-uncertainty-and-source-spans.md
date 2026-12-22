---
id: E2-05
title: "Uncertainty annotations and source spans"
type: issue
epic: E2
priority: 5
requirements: [R2, R3]
depends_on: [E2-01]
---

# E2-05 · Uncertainty annotations and source spans

## Goal

Let a translator say where it is unsure, and say exactly where in the passage a quotation comes from.

## Tasks

- [ ] Parse `uncertain segmentation|reference|meaning "note"` lines. An atom can have several.
- [ ] Parse the optional `at START..END` after a `source` string.
- [ ] Report both.
- [ ] Move the constructs from planned to current in `docs/language.md`.

## Acceptance criteria

- Each kind of uncertainty appears in the report with its note.
- A source span appears in the report. A span that ends before it starts gives a located diagnostic.
- Neither changes any classification.

## Notes

- The compiler does not read the passage. Checking quotations and spans against it belongs to E5.
