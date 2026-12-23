# Backlog

**Next issue · [E19-01 — Translate P1–P3 and open the results in the reader](pending/E19-01-first-propositions.md).**

## Epic index

Choose the lowest priority number whose dependencies are complete, first for the epic and then for its issues. Each epic lists its own issues. [Completed epics and examples](history.md) are indexed separately.

| Priority | Epic | Requirements |
| - | - | - |
| 14 | [E19 · Read Spinoza’s *Ethics* I through Lean](pending/E19-ethics-in-lean.md) · end of the [MVP](../../brief.md#mvp--read-a-complete-work) | R1, R3–R7 |
| 15 | [E18 · Run and edit CLI workflows in a local web app](pending/E18-webapp.md) | R1–R7 |
| 16 | [E12 · Test the limits of narration](pending/E12-narration-review.md) | R1, R2, R4, R7 |
| 17 | [E17 · Test a second hermeneutic](pending/E17-second-hermeneutic.md) | R1, R4–R7 |
| 18 | [E4 · Report contract and acceptance suite](pending/E4-report-and-acceptance.md) | R2, R4–R7 |
| 19 | [E6 · Replay and requirements review](pending/E6-mvp-closeout.md) | R1–R7 |

A full dialogue by Plato or Sophocles’ *Antigone* could test the workflow after the MVP.

## Template

Use `E<n>-<slug>.md` for epics and `E<n>-<nn>-<slug>.md` for issues. Keep IDs stable. The folder gives status, `pending/` or `completed/`.

```yaml
---
id: E1-03
title: Minimal narration parser
type: issue            # epic | issue
epic: E1               # issues only
priority: 1            # within the backlog or the parent epic
requirements: [R2]     # R1–R7 in brief.md
depends_on: [E1-01]
---
```

- **Epic** · User outcome, requirements covered, dependencies, acceptance tests, exclusions, open questions and links to its issues.
- **Issue** · Goal, tasks with checkboxes, acceptance criteria and notes. Link to the smallest useful example, test or section for the first task.

On completion, move the file with `git mv` in the work commit, fix links and update **Next issue**. Move the epic and its index entry once all its issues are complete.
