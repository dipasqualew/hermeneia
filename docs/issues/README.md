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

**Next issue · [E19-01 — Translate P1–P3 and open the results in the reader](pending/E19-01-first-propositions.md).**

## MVP · Read a complete work

[Spinoza’s *Ethics*, Part I](pending/E19-ethics-in-lean.md) is the first full text. Start with the [existing Elwes passages](../../fixtures/ethics/source/README.md). Translate them into a narrative of typed claims under named rules, run Lean and open the results. One provisional reading is enough. Keep translating when a proof stays open.

| Order | What the reader gets |
| - | - |
| [E19-01](pending/E19-01-first-propositions.md) | P1–P3 from the original words to a drawn proof and the generated Lean. |
| [E19-02](pending/E19-02-shared-vocabulary.md) | P1–P15 and a small standard library drawn from recurring concepts. |
| [E19-03](pending/E19-03-rule-map.md) | A map of dependencies and a chart of rule use linked to individual steps. |
| [E19-04](pending/E19-04-complete-part-one.md) | The complete reading through P36, including the notes, corollaries and Appendix. |
| [E19-05](pending/E19-05-discovery.md) | One command to see the whole work, find a library concept by name or meaning and follow it into a proof. |

**The MVP ends with E19.** The [brief](../../brief.md) sets the goal. A complete dialogue by Plato or Sophocles’ *Antigone* would be a natural next text for trying the same workflow.

## After the MVP

Delivery follows priority, independent of ID. All remaining epics wait for E19, directly or through their dependencies.

| Priority | Epic | Work deferred |
| - | - | - |
| 15 | [E18](pending/E18-webapp.md) | Run and edit every CLI workflow in a local web app. Reuse the Part I views. |
| 16 | [E12](pending/E12-narration-review.md) | Revisit translation accuracy and narration limits using the full reading and the [completed controls](../demo/E12.md). |
| 17 | [E17](pending/E17-second-hermeneutic.md) | Specify and test a second hermeneutic on unfamiliar passages. |
| 18 | [E4](pending/E4-report-and-acceptance.md) | Version the report schema and cover the wider acceptance matrix. |
| 19 | [E6](pending/E6-mvp-closeout.md) | Replay all experiments from a clean checkout and audit the requirements. |

## Epic index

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
| E14 | [Reproduce seven ancient inferences under one logic](completed/E14-ancient-corpus.md) | R1, R3–R7 |
| E11 | [Explore a reading offline](completed/E11-reader.md) | R4, R7 |
| E15 | [From prose to a reviewed Lean reconstruction](completed/E15-typed-translation.md) | R3–R7 |
| E16 | [Test the same rules on unfamiliar arguments](completed/E16-blind-trial.md) | R1, R3–R7 |
| E19 | [Read all of Spinoza’s Ethics I through Lean](pending/E19-ethics-in-lean.md) | R1, R3–R7 |
| E18 | [Run Hermeneia and review a passage in a local web app](pending/E18-webapp.md) | R1–R7 |
| E12 | [Test the limits of narration](pending/E12-narration-review.md) | R1, R2, R4, R7 |
| E17 | [Test a second hermeneutic on the same words](pending/E17-second-hermeneutic.md) | R1, R4–R7 |
| E4 | [Report contract and acceptance suite](pending/E4-report-and-acceptance.md) | R2, R4, R5, R7 |
| E6 | [Full workflow replay and requirements review](pending/E6-mvp-closeout.md) | R1–R7 |

## Existing results

[E9](../demo/E9.md) traces P1–P15 in the [Rust checker](../decisions/001-reconstructions.md). [E14](../demo/E14.md) replays seven ancient inferences under [one declared logic in Lean](../decisions/002-lean-derivability.md). [E11](../demo/E11.md) displays both kinds of report offline. [E15](../demo/E15.md) shows a model-assisted translation. [E16](../demo/E16.md) compares independent readings under a [frozen protocol](../../fixtures/blind-trial/protocol.md).
