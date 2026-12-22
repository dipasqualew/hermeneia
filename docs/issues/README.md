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

Delivery follows priority, independent of the ID. E2-01 through E2-03 are complete. Run E7 next, then resume E2 at E2-04. The experiment tests the existing grammar before we extend it.

| ID | Epic | Requirements |
| - | - | - |
| E1 | [Walking skeleton: the backward glance end to end](completed/E1-walking-skeleton.md) | R1 (min), R2, R4 |
| E7 | [One narration, three readings](pending/E7-three-readings.md) | R1, R2, R4 |
| E2 | [Narration language: grammar, evidence and diagnostics](pending/E2-narration-language.md) | R2, R3 |
| E3 | [Hermeneutic model: vocabulary, rules and versions](pending/E3-hermeneutic-model.md) | R1, R2 |
| E4 | [Report contract and acceptance suite](pending/E4-report-and-acceptance.md) | R2, R4 |
| E5 | [LLM translation packet and handoff](pending/E5-llm-translation.md) | R3 |
| E6 | [Reproducible workflow and MVP review](pending/E6-mvp-closeout.md) | R1–R4 |
