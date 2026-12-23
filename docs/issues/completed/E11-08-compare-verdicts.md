---
id: E11-08
title: "Compare two Lean reports for the same claim"
type: issue
epic: E11
priority: 6
requirements: [R4, R7]
depends_on: [E11-05, E11-07, E14-05]
---

# E11-08 · Compare two Lean reports for the same claim

## Goal

Read the [Aristotle pair](../../demo/E13.md) side by side and find exactly what the writer supplied in each run.

## Tasks

- [x] Add an offline comparison of two saved `verify` reports to the reader. Keep the existing `check` comparison intact.
- [x] Match claims by qualified ID. Check the calculus, source, target and meanings available in the reports before treating a pair as the same question. Surface differences or missing information.
- [x] Show changes in enabled rules, assumed grounds, grounds actually used, attempts and outcomes. Link each side to its quotation, notes, steps or countermodel.
- [x] Test the Aristotle pair, a change in support with the same verdict, identical inputs, an altered target, mixed checkers and a backend failure.

## Acceptance criteria

- A reader sees that the target and universal premise are fixed, the editor adds `some_B_exists`, and the two runs offer different evidence. Both the witness and the empty B class are reachable.
- An unchanged verdict can have changed support. An unused selection is never credited with a proof. A changed question or absent verdict cannot appear as a successful comparison with no differences.
- One local page uses only saved reports. It neither reruns Lean nor infers a verdict from a failed attempt.

## Notes

E11-05 handles Rust reconstructions. Reuse its navigation. If a report cannot establish equivalence, describe the limit for E4. Do not infer that one edit caused a result when several inputs changed.

- `hermeneia view BEFORE.json AFTER.json` now also takes two reports from `verify` ([AS-60](../../assumptions.md)). A pair from `check` gives the same page as before, and `compare` still reads only `check` reports.
- **Same question** means the same qualified ID, calculus, formula, quoted words and edition, and the same declaration of every type, subject and predicate that the formula reaches through definitions. A different formula is reported as written differently, without deciding whether the two are equivalent.
- A note on a predicate is part of its meaning, so a changed one changes the question. A changed note on the claim itself is shown beside the question.
- A pair is refused if only one report is from `verify`, if a run stopped before judging, or if no claim is in both. Claims that only one report has are listed apart.
- A changed ground reaches later claims: one that relies on a changed claim says so, even if its own steps are the same.
- Evidence is matched by content, because a derivation in each entry module has a different full name.
- In the Aristotle pair two inputs change, the assumed grounds and the evidence, so the page puts the result down to neither.
- For E4: the report names the passage file but has no digest of it, so equal spans in two versions of a passage cannot be told apart. A primitive has no meaning beyond its name, note and quoted words, and some have only a name, which the page says. The text of the Lean files is not in the report.
- Tests are in `tests/view_verdicts.rs` and the code in `src/view/verdicts.rs`.
