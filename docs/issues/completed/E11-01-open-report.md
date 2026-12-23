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

- [x] Compare terminal and local HTML navigation for picking a move, returning from a proof branch and switching readings. Choose one, record the trade-offs in Notes and document how to open a file.
- [x] Show the report status, scope and diagnostics. For a narration show the reading ID, version and disabled rules. For a reconstruction show the entry module and enabled assumptions.
- [x] Offer an ordered list of atoms and moves or a list of claims with their outcomes. Let the reader select an item and return to the list.
- [x] Test a report in isolation, a compiler error, malformed JSON and an unrelated file. Escape markup or terminal control sequences so report text cannot change the viewer's behaviour.

## Acceptance criteria

- With only the saved reports from the [backward glance](../../../fixtures/translations/backward-glance/), a reader can select A2 → A3 in the narration and `LoveAlwaysDestroys` in the reconstruction. The files stay unchanged.
- A single atom remains inspectable when there are no moves. A syntax error shows its diagnostic and location without inventing an assessment.
- An unreadable or unsupported file gives an actionable message identifying the input. No network, model, source tree or running service is needed to read a report.

## Notes

Both successful report types say `compiled`. Their scopes distinguish `adjacent_forward` from `explicit_steps`. Error reports can lack a scope or reading. [E4](../pending/E4-report-and-acceptance.md) owns the future schema.

**Chosen: a local HTML page**, made by `hermeneia view REPORT.json -o PAGE.html`. The [README](../../../README.md#usage) says how to open it.

| Interaction | Terminal | Local HTML |
| - | - | - |
| Pick a move or claim | Type a number or name, or build a full-screen interface with a new dependency. | Follow a link in the list. |
| Return from a proof branch | The viewer must keep its own history. | The browser's Back button, or a link to the row the reader left. |
| Switch readings | One reading at a time, or a split screen. | Links between the two sides, or two tabs. |
| Read long quotations and glosses | Wrapping and right-to-left text depend on the terminal. | The browser handles both, and can search and zoom. |
| Cost | No file to make, and works over SSH. | One extra file, which goes out of date if the report is saved again. |

Following and returning are most of E11-04 and E11-05, so the browser's own history decided it.

- The page has no script. The tests can follow every link in the HTML without a browser, and report text has nothing to run in. A content security policy also blocks scripts and requests.
- A page that opens reports through a file picker would need a script and a second parser, so the binary makes the page instead. The page then works without the binary.
- Relationships with the same endpoints are one row, so a move with two warrants is selected once.
- A successful view of a failed report exits with `0`. An unsupported file exits with `2` and names the input. `-o` refuses to overwrite the report.
- Markers, uncertainties, glosses and bindings are not shown yet ([E11-02](../pending/E11-02-inspect-move.md)). Nor are sources, notes and warrants ([E11-03](../pending/E11-03-inspect-claim.md)).
- For E4: a `hermeneutic_error` report does not name the reading, and no report names its input file. The page says the first and takes its title from the report's file name. `check-translation` also uses the status `syntax_error`, so only the missing lists tell its report from one by `compile`.
