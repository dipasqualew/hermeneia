---
id: E2
title: "Narration language: grammar, evidence and diagnostics"
type: epic
priority: 4
requirements: [R2, R3]
depends_on: [E1, E7-02]
---

# E2 · Narration language: grammar, evidence and diagnostics

## User outcome

A person or a model can write a narration program from a short documented grammar, and the program says everything the passage says. That includes negation, modality, speaker attribution, inference words such as "Therefore", passages that cannot be formalised and stated uncertainty. When the program is malformed, the writer gets a precise, located diagnostic. A narration program is never silently changed, and errors never turn into leaps.

## Requirements covered

- **R2:** every syntactically valid program compiles. The grammar is the definition of "syntactically valid".
- **R3:** this epic produces the grammar that the translation packet (E5) teaches, and makes programs easy for a person to read and edit.

## Dependencies

- E1, which supplies the parser skeleton, the AST and the report pipeline.
- After E2-03, [E7](../completed/E7-three-readings.md) tested the current grammar against three readings. [Its review](../../demo/E7.md#recommendations) recommends no change to the grammar plan. E2-04 resumes grammar work.

## Scope

- A grammar reference in `docs/language.md`, with examples, in EBNF or similar.
- Stable atom IDs. Positions are assigned by the compiler when IDs are omitted. Duplicate IDs are diagnosed.
- Source evidence: a quotation for each atom, with an optional character span into a passage file.
- Inference markers (such as `marker "Therefore"`), kept as evidence and never used as a warrant.
- Negation, modality (such as `possibly`, `must`) and speaker attribution (`says(speaker, …)` or an annotation).
- `opaque("…")` expressions for content the translator cannot formalise faithfully.
- Uncertainty annotations covering segmentation, reference and meaning, each with a free-text note.
- An optional program header (`hermeneutic orpheus 1`) that must agree with the CLI flag (AS-3).
- Diagnostics with a code, a severity, a line and column span and a message. The parser recovers and reports several errors where it can.
- Separate syntax and internal errors from successful compilations, including leaps and indeterminate moves.

## Acceptance tests

| Case | Observable result |
| - | - |
| Malformed syntax | Each error gets a located diagnostic (code, line, column). `status: syntax_error`. There are no relationships. |
| Duplicate atom ID | A located diagnostic, with no crash. |
| Opaque atom | The atom survives in the report with its quotation. In-scope moves touching it are `indeterminate` with reasons, even under wrappers (FL-1). |
| Inference marker | "Therefore" appears in A3's evidence. The classification of A2 → A3 is unchanged. |
| Negation, modality and attribution | Each round-trips: parsing it and emitting it in the report keeps the information. |
| Internal error | An injected fault gives `status: internal_error` and exit code `70`, never a leap. |

## Exclusions

- Formatter or pretty-printer (nice to have, not required).
- Editor support and syntax highlighting.
- E8 already handles joint premises and explicit links in modules. Keep the narration grammar separate.

## Open questions

- FL-1 is resolved. See [the move outcomes](../../assumptions.md#how-to-read-a-move).
- Attribution as a wrapper expression or as an annotation. **Decided in E2-01:** a wrapper expression (AS-13).

## Issues

| ID | Title |
| - | - |
| E2-01 | [Grammar design and inference markers](../completed/E2-01-grammar-design-and-markers.md) |
| E2-02 | [Assigned and duplicate atom IDs](../completed/E2-02-atom-ids.md) |
| E2-03 | [Negation, modality and speaker attribution](../completed/E2-03-negation-modality-attribution.md) |
| E2-04 | [Opaque expressions](../completed/E2-04-opaque-expressions.md) |
| E2-05 | [Uncertainty annotations and source spans](../completed/E2-05-uncertainty-and-source-spans.md) |
| E2-06 | [Program header](../completed/E2-06-program-header.md) |
| E2-07 | [Error recovery and multiple diagnostics](../completed/E2-07-error-recovery.md) |
| E2-08 | [Failure classes and E2 acceptance tests](E2-08-failure-classes-and-acceptance.md) |
