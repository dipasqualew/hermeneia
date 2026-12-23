---
id: E15-04
title: "Replay a reviewed translation and measure the work"
type: issue
epic: E15
priority: 4
requirements: [R3, R4, R5, R7]
depends_on: [E15-03]
---

# E15-04 · Replay a reviewed translation and measure the work

## Goal

Let another reader reproduce the Epictetus experiment and see how much of the reconstruction the writer had to supply.

## Tasks

- [x] Document the passage-to-reader workflow in `docs/demo/E15.md`. Link it from the README and provide one offline test command for the saved exchange.
- [x] Record first-attempt source checks, resolution and verification separately from reviewed results. Count fixes by kind and identify proof steps and commitments supplied by the reviewer.
- [x] Change one quotation and one proof step in temporary copies. Check that the source and proof diagnostics identify different faults.

## Acceptance criteria

- After setup the command reproduces both reviewed results, their grounds and the reader comparison without model access. E5 and E14 still replay.
- A reader can distinguish model output, reviewer work and compiler findings, including rejected or unresolved evidence. The review format is reusable by E16.

## Notes

Only saved inputs and checker results are reproducible. A new model exchange can differ.

- **One command**, `cargo test --offline --test e15_acceptance`, replays the exchange, recounts the work and follows [the walkthrough](../../demo/E15.md). E5 and E14 keep their own, which the page also gives.
- **The measurement.** The model supplied the commitment, all 5 proof steps and all 3 countermodels. The reviewer changed 2 declarations, one for its grounds and one for its evidence, and corrected no faults. The time was not recorded, and the guide now asks for it.
- **The format** is [part 5 of the review guide](../../translation-review.md#5-recording-the-work) ([AS-64](../../assumptions.md)). `edits.md` has the tables, and the test recounts them from the files. It cannot check the kind of a change or whether it was a fault.
- **For E16:** save an exchange in `fixtures/typed-translations/` and the test finds it. A first attempt that does not parse or resolve can be recorded and replayed too. No saved exchange shows that yet. It was tried on a temporary copy with an unknown step name, where the replay passed and the test asked for `declaration_error` in the record. Two attempts at one passage need two directories.
- **More than the task asked.** A third control breaks a countermodel, because the saved exchange has no unresolved claim to show.
- **Shared test code.** The part of the E11 test that follows a walkthrough's links is now in `tests/common/`. `tests/typed_translation.rs` reads the saved reports and no longer runs Lean itself.
- **For a person:** nobody has confirmed Claude's review of the exchange yet.
