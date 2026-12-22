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

A person runs `hermeneia packet --hermeneutic orpheus`, pastes the packet and a passage into a separate chat, then inspects and edits the returned narration before compiling it. Another reader can trace each atom to the passage, see where the translator supplied an interpretation and reproduce the report offline.

## Requirements covered

**R3** — Given the selected hermeneutic, its syntax and a passage, a model produces an editable narration program the compiler can read.

## Dependencies

- [E2](../../language.md) supplies the narration grammar and evidence annotations.
- [E3](../../modules.md#the-reading-in-a-report) supplies the selected reading's vocabulary, rules and settings.
- [E8](../../demo/E8.md) supplies separate checks for explicit reconstructions.

## Scope

Generate a reusable Markdown packet for an embedded reading or a local reading file. Teach the [three product decisions](../../assumptions.md#product-decisions) through worked examples. Preserve opposing claims, attribution, negation, modality and asserted inferences. Keep proposed premises separate from source atoms. Explain how to import prior work, introduce definitions, cite grounds and leave a step unresolved.

Use the [six readings from E5-01](../../demo/reference-passages.md) to practise reviewing translations. Run two real model exchanges. The backward glance is already in the packet, so it tests the procedure and includes a separate reconstruction. A fresh passage tests how the instructions work without a supplied answer.

### Translation fixtures

Keep each exchange in `fixtures/translations/<name>/`. Save the original inputs and reply before recording any repairs.

| Files | Evidence |
| - | - |
| `passage.txt`, `packet.md` | Exact passage and packet sent to the model. |
| `model.txt`, `raw_response.txt` | Model name, visible settings, any extra instructions and the unedited response. Mark unavailable settings as unknown. Preserve follow-up turns in order if used. |
| `program.hn`, `edits.md` | Reviewed narration, first-attempt result, edits and reasons, plus the exact replay command with reading, imports and disabled rules. Include any local modules needed for replay. |
| `review.md`, `report.json` | Human assessment of fidelity and the separate compiler output for the reviewed program. |
| Reconstruction modules and `check` reports | For the reference exchange, keep the same work under two entries, one with the proposed principle enabled. Record both commands. |

## Acceptance tests

| Case | Observable result | Issue |
| - | - | - |
| Packet is complete | A snapshot covers the selected reading, grammar, worked examples and reply instructions. Local and embedded selections agree with `show --json`. | E5-02 |
| Evidence and limits | The opaque image produces indeterminate moves. The marked conclusion remains a leap. Both examples preserve the words. | E5-02 |
| Separate judgements | The source check finds a bad quotation and missing evidence. A human reviewer detects an invented claim that compiles with a genuine quotation. | E5-03 |
| Reference handoff | The saved model translation retains “Therefore”. Compare the reviewed report with E1 and explain any differences in `edits.md`. | E5-04 |
| Proposed additions stay optional | The narration compiles without the proposal. A separate reconstruction shows the effect of explicitly enabling it. | E5-04 |
| Unseen prose | A fresh non-Orpheus passage compiles after review. The record covers source mapping, invented premises and any manual repairs. | E5-05 |
| No model on recompile | The suite replays every saved translation and reconstruction offline and checks the reports against the saved results. | E5-06 |

## Exclusions

Model API integration, automatic repairs, comparisons of model quality, changes to inference scope and report versioning.

## Open questions

How should a reviewer compare two plausible reconstructions when they differ in the claims they formalise? For the E5 control, hold the work fixed and vary only the selection of an editorial principle.

## Issues

| ID | Title |
| - | - |
| E5-01 | [Compare readings of Plato, Job and Nietzsche](../completed/E5-01-reference-passages.md) |
| E5-02 | [Generate a translation packet](../completed/E5-02-translation-packet.md) |
| E5-03 | [Review the translation against the passage](../completed/E5-03-fidelity-review.md) |
| E5-04 | [Record the backward-glance model handoff](../completed/E5-04-model-handoff.md) |
| E5-05 | [Translate and review unseen prose](../completed/E5-05-unseen-prose.md) |
| E5-06 | [Replay every translation offline](E5-06-acceptance.md) |
