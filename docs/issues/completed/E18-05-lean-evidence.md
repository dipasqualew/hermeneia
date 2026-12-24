---
id: E18-05
title: "Inspect the steps and Lean evidence for a move"
type: issue
epic: E18
priority: 5
requirements: [R4, R5, R6, R7]
depends_on: [E18-04]
---

# E18-05 · Inspect the steps and Lean evidence for a move

## Goal

Walk through how a claim was reconstructed, operation by operation, and see exactly what Lean checked.

## Tasks

- [x] Open a claim's evidence from the passage or claim list. Show the selected calculus, enabled rules, premises, definitions, added commitments and target. Distinguish available grounds from those used.
- [x] Step through a derivation. At each step highlight its input facts and their source words where available, the rule application and the resulting formula. Keep each attempt's status and diagnostics alongside the overall verdict.
- [x] For a checked countermodel show its domain, denotations, facts, granted grounds and the conclusion it refutes within that scope. Link back to the words and senses at issue.
- [x] Use `obligation.map` to navigate between mapped `.hn` locations, source evidence and numbered lines of the actual `.lean` file saved by this run. Show the reported Lean version. Explain unavailable files or mappings without substituting another run's output.

## Acceptance criteria

- For Plato follow `by_a_puppy` to `andIntro` and both inputs. The intermediate result is `verified`. For `your_father` inspect `an_ordinary_household`, see ownership and kinship separately and find the checked evidence for `unwarranted_in_scope`. Open the mapped Lean lines for both and return to the same clauses.
- In [Voyage](../../../fixtures/broken-steps/README.md), find the rejected step in `away` from unresolved `sought` via `missed`. See why `equipped` still verifies and why one waiting route leaves `sung` verified.
- A rejected attempt alone never displays a leap. A backend failure leaves affected claims `not_judged`. Opening a report without its Lean files preserves the reported verdict and identifies the missing artefact.

## Notes

Follow [the obligation and audit design](../../decisions/002-lean-derivability.md#obligations-and-the-audit). Display the reported judgement. Stepping through recorded evidence neither reruns Lean nor certifies the translator's interpretation.

- Selecting a claim opens its evidence below its links. Selecting a step, fact or mapped Lean line outlines the words of the grounds behind it, and **Back** returns. For Voyage, which has no passage, start from the **Claims** list.
- Steps are shown as written in the `.hn` file. Only the whole attempt has a result from Lean, so an accepted step is not given a status of its own. A rejected one is marked.
- Lean files are read from the run that made the report. If one is missing, the page names it and keeps the judgement.
- A countermodel's facts link to their senses. The map does not tie a fact to particular words, so none are outlined for it.
