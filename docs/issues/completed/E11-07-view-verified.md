---
id: E11-07
title: "See a Lean verdict as a page"
type: issue
epic: E11
priority: 3
requirements: [R4, R7]
depends_on: [E11-02, E13-04]
---

# E11-07 · See a Lean verdict as a page

## Goal

Open a saved `verify` report in a browser and see how the words, the formulas, the evidence and the verdict of each claim fit together.

## Tasks

- [x] Extend `hermeneia view` to reports with the status `checked` or `backend_error`. Label the page with the checker, the calculus, the enabled rules and the assumed grounds.
- [x] For each claim, show the outcome and reason beside the quoted words, the formula, the notes and the place in the `.hn` file. Show the scope, and any grounds that were cited but not assumed or not considered.
- [x] Draw a derivation as a graph from its grounds through its steps to the claim. Tell premises, editorial commitments, earlier claims and suppositions apart. Mark a rejected step with its problem, and what was expected and found.
- [x] Draw a countermodel as its things and what is true of each. Show that every ground in the scope is true in it and the claim false.
- [x] Link each step to its line in the generated Lean file and its place in the `.hn` file, using the report's `obligation.map`.
- [x] Test the E13 pair, a rejected step, a rejected countermodel, a claim without evidence, one that waits for an earlier claim, and a failure of Lean. Document the command in the README.

## Acceptance criteria

- With existence, a reader can follow `some_B_exists` through `exists` to `converts`, and see that the editor added it. Without it, the page shows one thing that is A and not B, and names the premise as the only ground in scope.
- Nothing but `unwarranted_in_scope` is presented as a leap. `not_judged` is presented as no verdict.
- The page is one file made from the saved report alone. It has no script, loads nothing and does not run Lean. It has the same facts as the report, and the graph's content can also be read as text.
- Pages for `compile` and `check` reports are unchanged.

## Notes

- Both dependencies are complete, so this can be done before E14. The epic as a whole still depends on E14.
- [E11-03](../pending/E11-03-inspect-claim.md) also has a task to show the two E13 reports. That task is now done, and the others there remain.
- The report has the names of the Lean files and line numbers, but not the Lean text. **Decided: show only the reference.** The epic excludes changes to the report, and `verify --obligations` saves the text. Each step links to a row for its line in a table on the page.
- [AS-42](../../assumptions.md) sets the rules for pages: no script, numbered anchors and escaped text. The fields are in [Typed modules](../../typed-modules.md#verifying).
- A derivation is drawn in layers as inline SVG. The numbered list under it has the same content. Over 100 steps, only the list is shown.
- The page takes “true” for the grounds and “false” for the claim from Lean's acceptance of a countermodel. It says neither of a rejected one. A thing lacks a predicate when no fact states it, and only predicates that the claim or scope uses are listed.
- Added on request: `verify --html PAGE.html` writes the same page as `view` in the same run. After a failure to load the modules, the page shows the diagnostics. `view` opens those reports too.
- A report that does not declare a claim, its evidence or a ground in scope is refused.
- The code is in `src/view/verified.rs` (what is read), `verdict.rs` (the page) and `graph.rs` (the drawing). Pages for the saved `compile` and `check` fixtures were byte-identical before and after.
