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

**Next issue · [E12-02 — Rank scope changes against the observed failures](pending/E12-02-scope-decision.md).** The classical milestone is complete: one command replays all seven checks, and [the review](../demo/E14.md) lists the decisions that need a person. The reader is complete too, and [a walkthrough](../demo/E11.md) goes through it offline. [A model's typed reconstruction](../demo/E15.md) has been reviewed, measured and saved for replay. [The blind trial](../../fixtures/blind-trial/protocol.md) has its eight attempts, reviewed one by one and [saved for replay](completed/E16-02-independent-readings.md). [Its review](../demo/E16.md) compares the two readings of each passage: 4 of 17 aligned items transfer, and most differences are about the reading. [The scope controls](../demo/E12.md) show what a narration misses when a premise is removed.

Delivery follows priority, independent of ID. E1, E2, E3, E5, E7, E8, E9, E10, E11, E13, E14, E15 and E16 are complete. [Decision 002](../decisions/002-lean-derivability.md) sets the [classical milestone](../../brief.md#milestone-requirements). [Decision 001](../decisions/001-reconstructions.md) explains the existing reconstruction path.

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
| E12 | [Test the limits of narration](pending/E12-narration-review.md) | R1, R2, R4, R7 |
| E17 | [Test a second hermeneutic on the same words](pending/E17-second-hermeneutic.md) | R1, R4–R7 |
| E4 | [Report contract and acceptance suite](pending/E4-report-and-acceptance.md) | R2, R4, R5, R7 |
| E6 | [Reproducible workflow and MVP review](pending/E6-mvp-closeout.md) | R1–R7 |
| E18 | [Run Hermeneia and review a passage in a local web app](pending/E18-webapp.md) | R1–R7 |

## After the classical milestone

The reader can now compare [Rust reconstructions](completed/E11-05-compare-readings.md) and [Lean reports](completed/E11-08-compare-verdicts.md). [The offline walkthrough](../demo/E11.md) uses both, and lists what was hard to find in the reports.

The next question is how much work it takes to learn something from an unfamiliar passage. E15 [measured the repairs needed](../demo/E15.md#4-tell-the-models-work-from-the-reviewers) on a known example. E16 froze the rules and [compared independent readings](../demo/E16.md) of fresh passages. E12 uses those findings to review narration before E17 chooses a second hermeneutic. E4 then versions the reports and E6 checks the complete workflow from a fresh clone.

Keep broad library expansion, a visual editor, general proof search and automatic countermodel discovery outside this sequence.

## Local web app

[E18-01](pending/E18-01-local-runner.md) starts with a page that runs the local binary and shows its output. Its dependencies are complete. [E18](pending/E18-webapp.md) then lets a reader select words in the original passage, follow an inference into the generated Lean, edit the reconstruction and run every CLI workflow from the browser.
