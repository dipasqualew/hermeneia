---
id: E18-07
title: "Replay entries and compare saved readings"
type: issue
epic: E18
priority: 7
requirements: [R1, R4, R5, R7]
depends_on: [E18-05]
---

# E18-07 · Replay entries and compare saved readings

## Goal

Change a premise, rule or interpretation and see what changed at the same point in the original text.

## Tasks

- [ ] Run `replay` on selected entries with an optional library. Give each batch a fresh output directory. Open the summary, individual results and their downloadable files, including partial failures.
- [ ] Open workspace or imported JSON with `view` for single reports and supported pairs. Offer the standalone HTML for offline use. Use `compare` for the machine-readable difference between two Rust reconstructions.
- [ ] Switch between runs while retaining the selected passage where editions and spans agree. For narration show the selected moves in each reading. For typed claims use the reader's comparison of the question, assumptions, evidence and verdicts. Explain when alignment is uncertain.

## Acceptance criteria

- Replay [all seven checks](../../demo/E14.md). Inspect four derivations and three countermodels. A separate batch with a faulty entry retains the other results and reports the CLI's exit code.
- At Aristotle's `some_A_is_B`, switch from `WithoutExistence` to `WithExistence`. Find `some_B_exists` as an editorial addition, follow its use and return to the first run's countermodel.
- Compare the Ethics entries `WithPriority` and `ReplacePriority` and download the CLI difference. Switch between two climb readings at A3 → A4. Reject incompatible report pairs with the CLI explanation.
- Reopen an exported HTML page with the server stopped. Opening saved reports never starts Lean.

## Notes

Reuse [E11's comparison rules](../../demo/E11.md). Same words alone do not establish the same formal question. Never use a fact number from one run to find a fact in another.
