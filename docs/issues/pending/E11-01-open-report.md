---
id: E11-01
title: "Open a saved report offline"
type: issue
epic: E11
priority: 1
requirements: [R4]
depends_on: [E5, E9]
---

# E11-01 · Open a saved report offline

## Goal

Open one saved report, identify the reading and select a result without searching JSON or rerunning the compiler.

## Tasks

- [ ] Compare terminal and local HTML navigation for picking a move, returning from a proof branch and switching readings. Choose one, record the trade-offs in Notes and document how to open a file.
- [ ] Show the report status, scope and diagnostics. For a narration show the reading ID, version and disabled rules. For a reconstruction show the entry module and enabled assumptions.
- [ ] Offer an ordered list of atoms and moves or a list of claims with their outcomes. Let the reader select an item and return to the list.
- [ ] Test a report in isolation, a compiler error, malformed JSON and an unrelated file. Escape markup or terminal control sequences so report text cannot change the viewer's behaviour.

## Acceptance criteria

- With only the saved reports from the [backward glance](../../../fixtures/translations/backward-glance/), a reader can select A2 → A3 in the narration and `LoveAlwaysDestroys` in the reconstruction. The files stay unchanged.
- A single atom remains inspectable when there are no moves. A syntax error shows its diagnostic and location without inventing an assessment.
- An unreadable or unsupported file gives an actionable message identifying the input. No network, model, source tree or running service is needed to read a report.

## Notes

Both successful report types say `compiled`. Their scopes distinguish `adjacent_forward` from `explicit_steps`. Error reports can lack a scope or reading. [E4](E4-report-and-acceptance.md) owns the future schema.
