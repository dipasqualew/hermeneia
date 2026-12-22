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
requirements: [R2]     # from brief.md
depends_on: [E1-01]
---
```

The folder records an item's status, so the front matter has no status field.

## Epic template

Each epic states its **user outcome**, **requirements covered**, **dependencies**, **acceptance tests**, **exclusions** and **open questions**.

## Issue template

Each issue states its **goal**, **tasks**, **acceptance criteria** and **notes**. Notes record decisions made during the work. Add any assumption that holds beyond the issue to `docs/assumptions.md`.

## Index

Delivery follows priority, independent of the ID. E1, E2, E3, E7, E8 and E9 are complete. [E10](pending/E10-library.md#issues) is in progress, and [E10-06](pending/E10-06-shared-library.md) is next. [Decision 001](../decisions/001-reconstructions.md) put E8 ahead of it.

| ID | Epic | Requirements |
| - | - | - |
| E1 | [Walking skeleton: the backward glance end to end](completed/E1-walking-skeleton.md) | R1 (min), R2, R4 |
| E8 | [Check the first move in the Ethics](completed/E8-reconstructions.md) | R1, R2, R4 |
| E7 | [One narration, three readings](completed/E7-three-readings.md) | R1, R2, R4 |
| E2 | [Narration language: grammar, evidence and diagnostics](completed/E2-narration-language.md) | R2, R3 |
| E3 | [Hermeneutic model: vocabulary, rules and versions](completed/E3-hermeneutic-model.md) | R1, R2 |
| E9 | [Trace Ethics I, Propositions I–XV](completed/E9-ethics.md) | R1, R2, R4 |
| E10 | [Grow the library across traditions](pending/E10-library.md) | R1, R2, R4 |
| E5 | [LLM translation packet and handoff](pending/E5-llm-translation.md) | R3 |
| E11 | [Explore a reading offline](pending/E11-reader.md) | R4 |
| E12 | [Test the limits of narration](pending/E12-narration-review.md) | R1, R2, R4 |
| E4 | [Report contract and acceptance suite](pending/E4-report-and-acceptance.md) | R2, R4 |
| E6 | [Reproducible workflow and MVP review](pending/E6-mvp-closeout.md) | R1–R4 |

Finish the ship work in E10 first. Then test the translation handoff and let readers explore the results before deciding which narrative inferences to add and finalising the report contract.
