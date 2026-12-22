---
id: E5
title: "LLM translation packet and handoff"
type: epic
priority: 8
requirements: [R3]
depends_on: [E2, E3, E8]
---

# E5 · LLM translation packet and handoff

## User outcome

A person runs `hermeneia packet --hermeneutic orpheus`. They paste the result and a new passage into a separate chat with a model, and save the model's reply as a `.hn` file. They inspect and edit the file, then compile it. The whole exchange is saved as a fixture that recompiles without calling a model. The person can check that the model kept "Therefore", did not add a universal premise and mapped each atom back to its source.

## Requirements covered

- **R3:** given the hermeneutic, its syntax and a passage, an LLM produces a program the compiler can read. A person can inspect and edit it before compilation.

## Dependencies

- E8 supplies checkable reconstructions.
- E2, which supplies the grammar the packet teaches.
- E3, which supplies the vocabulary and rules that are serialised into the packet.

## Scope

- Teach importing prior work, introducing definitions, labelling editorial additions, citing grounds and preserving unresolved moves. Include a reconstruction in the handoff.

- `hermeneia packet --hermeneutic <id>` emits a reusable translation packet (markdown). It contains the hermeneutic's vocabulary and rules, a grammar summary, worked examples (including the backward glance), guidance on ambiguity, opaque expressions and uncertainty, and output instructions.
- Explicit instructions in the packet: preserve negation, modality, speaker attribution and claims of inference. Keep implicit premises out of the source atoms. Put any proposed additions in a separate, optional, clearly marked section that the compiler ignores unless the person adopts them.
- Teach the distinction between explicit opacity (FL-1), uncertainty about a formal expression and an unfamiliar predicate. Preserve opposing claims without resolving them (FL-2). Quote an asserted inference without supplying missing grounds or inferring an unstated premise from a marker (FL-3).
- A translation fixture format in `fixtures/translations/<name>/`: `passage.txt`, `packet.md` (exactly as sent), `model.txt` (model name and settings), `raw_response.txt`, `program.hn` (after human edits), `edits.md` (or a diff of the edits) and `report.json`.
- `hermeneia check-translation` (or a documented manual checklist). It checks that each atom's quotation appears in the passage and lists atoms that have no source evidence.
- An unseen-passage run, done by a person with a real model in a separate chat. No API integration is needed.

## Acceptance tests

| Case | Observable result |
| - | - |
| Separate judgements | Retain a human fidelity review alongside the compiler report. Include a formally valid addition absent from the text as a negative control. |
| Packet is complete | The packet contains the vocabulary, the rules, the grammar, at least two worked examples and the instructions on implicit premises. A snapshot test covers it. |
| Evidence and limits | Worked examples show an opaque passage producing an indeterminate move and a marked but unsupported inference producing a leap. Both retain the source words. |
| Reference handoff | The backward-glance passage is translated by a real model and saved as a fixture. The compiled report matches the E1 classifications, or any differences are explained in `edits.md`. |
| Unseen prose | A new passage (not about Orpheus) is translated and saved. The source mapping is checked, invented premises are looked for and reported, and the program compiles. Manual repairs are recorded. |
| No model on recompile | The test suite recompiles every translation fixture offline and checks it against `report.json`. |
| Proposed additions stay optional | A model reply that contains proposed premises compiles without them by default. |

## Exclusions

- Calling a model API from the compiler.
- Automatic repair of model output.
- Evaluating model quality across several models (one real example is enough).

## Open questions

- How should a reviewer compare two plausible reconstructions? Proposed principles live in separate opt-in modules.

## Issues

| ID | Title |
| - | - |
| E5-01 | [Compare readings of Plato, Job and Nietzsche](../completed/E5-01-reference-passages.md) |
| E5-02 | [Generate a translation packet](E5-02-translation-packet.md) |
| E5-03 | [Review the translation against the passage](E5-03-fidelity-review.md) |
| E5-04 | [Replay a real model handoff](E5-04-model-handoff.md) |
