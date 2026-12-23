---
id: E14-05
title: "Replay and review the complete corpus"
type: issue
epic: E14
priority: 5
requirements: [R3, R4, R5, R6, R7]
depends_on: [E14-04]
---

# E14-05 · Replay and review the complete corpus

## Goal

Let another reader reproduce the full milestone from saved reconstructions after setup.

## Tasks

- [x] Provide one documented offline command from `.hn` through pinned Lean to human-readable and machine-readable reports. Retain inspectable obligations and source maps.
- [x] Run all seven cases against independent references. Edit a premise and a cited rule separately using the same Rust binary. Check that outcomes change and revert as expected.
- [x] Run the existing tests, formatting and lint checks. Record any migration, including how to replay Orpheus and Spinoza.
- [x] Write the milestone review with changed files, commands, results by source passage, limitations and historical or philosophical decisions requiring review.

## Acceptance criteria

- One replay yields five Aristotle and two Plato results. Compare against the expected four derivations and three countermodels, resolving or documenting every discrepancy.
- No reference answers, network, LLM or Rust rebuild are required to assess edited programs. Both report formats agree on the evidence and failures.

## Notes

This completes the classical milestone. Reader improvements, a final schema and wider research questions remain separate work.

- The command is `hermeneia replay`, in `src/replay.rs` and `src/cli.rs`. The review is [`docs/demo/E14.md`](../../demo/E14.md), and `tests/corpus.rs` runs the command as the page gives it.
- All seven results are as expected: four derivations and three countermodels. There was no discrepancy to resolve. `AncientFixtures.lean`, which the brief mentions, is not in the repository.
- The test copies only the `.hn` files, so the results cannot depend on a reference or an expected result. The replay was also run once with network access blocked.
- Decided: a command instead of a script, so that a reader needs only the binary and any entries can be replayed together. It knows nothing of this corpus, and does not compare with expected results.
- Decided: results go to a new or empty directory. Otherwise a report left by an earlier run could pass for a new one.
- Decided: a faulty entry does not stop the others. The exit code is the highest of them all.
- `verify`, its reports, the rules and the checker are unchanged. Nothing has to be migrated.
