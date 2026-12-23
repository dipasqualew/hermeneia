# Backlog

The project backlog lives in this folder as markdown files.

- `pending/` holds open epics and issues.
- `completed/` holds finished ones. When the work is done, move the file with `git mv` in the same commit that completes it.

An epic stays in `pending/` until every one of its issues is completed.

## Naming

| Kind | File name | Example |
| - | - | - |
| Epic | `E<n>-<slug>.md` | `E1-walking-skeleton.md` |
| Issue | `E<n>-<nn>-<slug>.md` | `E1-03-minimal-parser.md` |

The prefix is the ID. IDs stay the same when a file moves between folders.

## Front matter

```yaml
---
id: E1-03
title: Minimal narration parser
type: issue            # epic | issue
epic: E1               # issues only
priority: 1            # epics: order of delivery. Issues: order within the epic
requirements: [R2]     # from brief.md, R1–R4 or R5–R7
depends_on: [E1-01]
---
```

The folder records an item's status, so the front matter has no status field.

## Epic template

Each epic states its **user outcome**, **requirements covered**, **dependencies**, **acceptance tests**, **exclusions** and **open questions**.

## Issue template

Each issue states its **goal**, **tasks**, **acceptance criteria** and **notes**. Notes record decisions made during the work. Add any assumption that holds beyond the issue to `docs/assumptions.md`.

## Index

**Next issue · [E14-05 — Replay and review the complete corpus](pending/E14-05-replay.md).** All seven checks of the corpus, five from [Aristotle](../../fixtures/aristotle/README.md) and two from [Plato](../../fixtures/euthydemus/README.md), run from `.hn` through Lean to a report. A broken step is [traced through later claims](../../fixtures/broken-steps/README.md), and the rest is still judged. Provide one offline command for the whole corpus and write the milestone review.

Delivery follows priority, independent of ID. E1, E2, E3, E5, E7, E8, E9, E10 and E13 are complete. [Decision 002](../decisions/002-lean-derivability.md) sets the [next milestone](../../brief.md#milestone-requirements). [Decision 001](../decisions/001-reconstructions.md) explains the existing reconstruction path.

| ID | Epic | Requirements |
| - | - | - |
| E1 | [Walking skeleton: the backward glance end to end](completed/E1-walking-skeleton.md) | R1 (min), R2, R4 |
| E8 | [Check the first move in the Ethics](completed/E8-reconstructions.md) | R1, R2, R4 |
| E7 | [One narration, three readings](completed/E7-three-readings.md) | R1, R2, R4 |
| E2 | [Narration language: grammar, evidence and diagnostics](completed/E2-narration-language.md) | R2, R3 |
| E3 | [Hermeneutic model: vocabulary, rules and versions](completed/E3-hermeneutic-model.md) | R1, R2 |
| E9 | [Trace Ethics I, Propositions I–XV](completed/E9-ethics.md) | R1, R2, R4 |
| E10 | [Grow the library across traditions](completed/E10-library.md) | R1, R2, R4 |
| E5 | [LLM translation packet and handoff](completed/E5-llm-translation.md) | R3 |
| E13 | [Check Aristotle’s conversion with and without existential import](completed/E13-existential-import.md) | R1, R3–R7 |
| E14 | [Reproduce seven ancient inferences under one logic](pending/E14-ancient-corpus.md) | R1, R3–R7 |
| E11 | [Explore a reading offline](pending/E11-reader.md) | R4, R7 |
| E12 | [Test the limits of narration](pending/E12-narration-review.md) | R1, R2, R4, R7 |
| E4 | [Report contract and acceptance suite](pending/E4-report-and-acceptance.md) | R2, R4, R5, R7 |
| E6 | [Reproducible workflow and MVP review](pending/E6-mvp-closeout.md) | R1–R7 |

E11-01, E11-02 and E11-07 are complete. Resume the reader at [E11-03](pending/E11-03-inspect-claim.md) after E14. E12 then reviews scope, E4 versions the reports and E6 checks the full workflow. The classical milestone includes its own readable and machine-readable results and offline replay.
