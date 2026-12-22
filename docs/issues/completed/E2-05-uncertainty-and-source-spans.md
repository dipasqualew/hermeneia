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

- [x] Parse `uncertain segmentation|reference|meaning "note"` lines. An atom can have several.
- [x] Parse the optional `at START..END` after a `source` string.
- [x] Report both.
- [x] Move the constructs from planned to current in `docs/language.md`.

## Acceptance criteria

- Each kind of uncertainty appears in the report with its note.
- A source span appears in the report. A span that ends before it starts gives a located diagnostic.
- Neither changes any classification.

## Notes

- The compiler does not read the passage. Checking quotations and spans against it belongs to E5.
- Decided: the report shape is AS-22.
- Decided: a bad span is `E009`. It also covers an offset over 32 bits. An unknown kind of uncertainty is an ordinary `E001`.
- Decided: an empty span, such as `4..4`, is accepted. The compiler does not compare the length of a span with its quotation, because that belongs with the other source checks in E5.
- Decided: offsets still count from 0, as E2-01 proposed.
- The fixture is `fixtures/uncertainty/`. A test checks its spans against its passage, so the example is right even though the compiler does not check it.
